use crate::crypto::Vault;
use serde::Serialize;
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use uuid::Uuid;

pub const ALLOWED_PROVIDERS: &[&str] = &[
    "gemini",
    "openai",
    "alumnx_mcp",
    "context_dev",
    "exa",
    "custom_mcp",
];

#[derive(Debug, Serialize)]
pub struct MaskedKey {
    pub id: Uuid,
    pub provider: String,
    pub label: String,
    pub key_hint: String,
    pub endpoint_url: Option<String>,
    pub enabled: bool,
    pub updated: String,
}

/// Produces a non-sensitive masked display hint (never exposes raw secret).
pub fn mask_hint(secret: &str) -> String {
    let trimmed = secret.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 6 {
        return "••••••".to_string();
    }
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("••••{tail}")
}

pub fn valid_provider(p: &str) -> bool {
    ALLOWED_PROVIDERS.contains(&p)
}

pub async fn upsert_user_key(
    db: &PgPool,
    vault: &Vault,
    owner_hash: &[u8; 32],
    owner_hex: &str,
    auth_user_id: Option<&str>,
    provider: &str,
    label: &str,
    secret: &str,
    endpoint_url: Option<&str>,
) -> Result<MaskedKey, sqlx::Error> {
    let enc = vault
        .encrypt_str(secret.trim(), owner_hash)
        .map_err(|e| sqlx::Error::Protocol(format!("AES-256-GCM encryption failed: {e}")))?;
    let hint = mask_hint(secret);
    let clean_label = if label.trim().is_empty() {
        "Default"
    } else {
        label.trim()
    };

    let mut tx = db.begin().await?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(owner_hex)
        .execute(&mut *tx)
        .await?;

    let row = sqlx::query(
        "INSERT INTO user_api_keys(owner_hash, auth_user_id, provider, label, secret_enc, key_hint, endpoint_url, enabled, updated)
         VALUES ($1, $2, $3, $4, $5, $6, $7, true, now())
         ON CONFLICT (owner_hash, provider, label)
         DO UPDATE SET secret_enc = EXCLUDED.secret_enc,
                       key_hint = EXCLUDED.key_hint,
                       endpoint_url = EXCLUDED.endpoint_url,
                       enabled = true,
                       updated = now()
         RETURNING id, provider, label, key_hint, endpoint_url, enabled,
                   to_char(updated AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS updated",
    )
    .bind(owner_hash.as_slice())
    .bind(auth_user_id)
    .bind(provider)
    .bind(clean_label)
    .bind(enc.as_slice())
    .bind(&hint)
    .bind(endpoint_url)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(MaskedKey {
        id: row.try_get("id")?,
        provider: row.try_get("provider")?,
        label: row.try_get("label")?,
        key_hint: row.try_get("key_hint")?,
        endpoint_url: row.try_get("endpoint_url")?,
        enabled: row.try_get("enabled")?,
        updated: row.try_get("updated")?,
    })
}

pub async fn list_user_keys(
    db: &PgPool,
    owner_hash: &[u8; 32],
    owner_hex: &str,
) -> Result<Vec<MaskedKey>, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(owner_hex)
        .execute(&mut *tx)
        .await?;
    let rows = sqlx::query(
        "SELECT id, provider, label, key_hint, endpoint_url, enabled,
                to_char(updated AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS updated
         FROM user_api_keys
         WHERE owner_hash = $1
         ORDER BY updated DESC",
    )
    .bind(owner_hash.as_slice())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(MaskedKey {
            id: row.try_get("id")?,
            provider: row.try_get("provider")?,
            label: row.try_get("label")?,
            key_hint: row.try_get("key_hint")?,
            endpoint_url: row.try_get("endpoint_url")?,
            enabled: row.try_get("enabled")?,
            updated: row.try_get("updated")?,
        });
    }
    Ok(out)
}

/// Decrypts a user's active secret strictly in ephemeral server RAM for an outbound call.
pub async fn resolve_user_secret(
    db: &PgPool,
    vault: &Vault,
    owner_hash: &[u8; 32],
    owner_hex: &str,
    provider: &str,
) -> Option<String> {
    resolve_user_secrets(db, vault, owner_hash, owner_hex, &[provider]).await.remove(provider)
}

/// Batch variant: resolves any number of providers in ONE transaction + ONE
/// query (`provider = ANY($2)`), so a turn uses 1 pooled connection instead of
/// N parallel transactions (Lane 1 BUG-1 — pool starvation fix).
pub async fn resolve_user_secrets(
    db: &PgPool,
    vault: &Vault,
    owner_hash: &[u8; 32],
    owner_hex: &str,
    providers: &[&str],
) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if providers.is_empty() {
        return out;
    }
    let Ok(mut tx) = db.begin().await else {
        return out;
    };
    if sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(owner_hex)
        .execute(&mut *tx)
        .await
        .is_err()
    {
        return out;
    }
    let rows = sqlx::query(
        "SELECT provider, secret_enc FROM user_api_keys
         WHERE owner_hash = $1 AND provider = ANY($2) AND enabled = true
         ORDER BY updated DESC",
    )
    .bind(owner_hash.as_slice())
    .bind(providers.iter().map(|s| s.to_string()).collect::<Vec<String>>())
    .fetch_all(&mut *tx)
    .await
    .unwrap_or_default();
    let _ = tx.commit().await;
    for row in rows {
        let provider: String = row.try_get("provider").unwrap_or_default();
        if out.contains_key(&provider) {
            // ordered by updated DESC → the first row is the newest.
            continue;
        }
        let enc: Vec<u8> = row.try_get("secret_enc").unwrap_or_default();
        if let Ok(secret) = vault.decrypt_string(&enc, owner_hash) {
            out.insert(provider, secret);
        }
    }
    out
}

pub async fn delete_user_key(
    db: &PgPool,
    owner_hash: &[u8; 32],
    owner_hex: &str,
    key_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(owner_hex)
        .execute(&mut *tx)
        .await?;
    let affected = sqlx::query("DELETE FROM user_api_keys WHERE owner_hash = $1 AND id = $2")
        .bind(owner_hash.as_slice())
        .bind(key_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    tx.commit().await?;
    Ok(affected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_secrets_without_leaking_prefix() {
        assert_eq!(mask_hint("demo-fixture-not-a-real-key-1234"), "••••1234");
        assert_eq!(mask_hint("short"), "••••••");
        assert!(!mask_hint("sk-live-secret-9988").contains("sk-"));
    }
}
