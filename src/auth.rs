use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;

#[derive(Clone, Debug, Serialize)]
pub struct AuthUser {
    pub user_id: String,
    pub email: Option<String>,
}

struct CachedKeys {
    fetched: Instant,
    keys: Vec<(Option<String>, VerifyingKey)>,
}

pub struct NeonAuth {
    pub base_url: Option<String>,
    pub jwks_url: Option<String>,
    cache: RwLock<Option<CachedKeys>>,
}

impl NeonAuth {
    pub fn new(base_url: Option<String>, jwks_url: Option<String>) -> Self {
        Self {
            base_url: base_url.map(|s| s.trim_end_matches('/').to_string()),
            jwks_url: jwks_url.map(|s| s.trim().to_string()),
            cache: RwLock::new(None),
        }
    }

    pub fn enabled(&self) -> bool {
        self.base_url.is_some() && self.jwks_url.is_some()
    }

    async fn load_keys(&self, http: &Client) -> Vec<(Option<String>, VerifyingKey)> {
        {
            let guard = self.cache.read().await;
            if let Some(c) = guard.as_ref() {
                if c.fetched.elapsed() < Duration::from_secs(300) {
                    return c.keys.clone();
                }
            }
        }
        let Some(url) = self.jwks_url.as_deref() else {
            return vec![];
        };
        let Ok(resp) = http.get(url).timeout(Duration::from_secs(8)).send().await else {
            return vec![];
        };
        let Ok(body) = resp.json::<Value>().await else {
            return vec![];
        };
        let mut parsed = Vec::new();
        for key in body["keys"].as_array().into_iter().flatten() {
            if key["kty"] == "OKP" && key["crv"] == "Ed25519" {
                if let Some(x) = key["x"].as_str() {
                    if let Ok(bytes) = URL_SAFE_NO_PAD.decode(x) {
                        if let Ok(arr) = <[u8; 32]>::try_from(bytes) {
                            if let Ok(vk) = VerifyingKey::from_bytes(&arr) {
                                parsed.push((key["kid"].as_str().map(str::to_owned), vk));
                            }
                        }
                    }
                }
            }
        }
        let mut guard = self.cache.write().await;
        *guard = Some(CachedKeys {
            fetched: Instant::now(),
            keys: parsed.clone(),
        });
        parsed
    }

    pub async fn verify_jwt(&self, http: &Client, token: &str) -> Option<AuthUser> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return None;
        }
        let header: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).ok()?).ok()?;
        if header["alg"] != "EdDSA" {
            return None;
        }
        let claims: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).ok()?).ok()?;
        let sig_bytes = URL_SAFE_NO_PAD.decode(parts[2]).ok()?;
        let sig = Signature::from_slice(&sig_bytes).ok()?;
        let signing_input = format!("{}.{}", parts[0], parts[1]);

        let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
        if let Some(exp) = claims["exp"].as_u64() {
            if exp <= now {
                return None;
            }
        }
        if let (Some(iss), Some(base)) = (claims["iss"].as_str(), self.base_url.as_deref()) {
            let base_origin = base.split("/neondb").next().unwrap_or(base);
            if !iss.starts_with(base_origin) {
                return None;
            }
        }

        let kid = header["kid"].as_str();
        let keys = self.load_keys(http).await;
        let verified = keys.iter().any(|(k, vk)| {
            (kid.is_none() || k.as_deref() == kid)
                && vk.verify(signing_input.as_bytes(), &sig).is_ok()
        });
        if !verified {
            return None;
        }
        let sub = claims["sub"].as_str()?.to_string();
        let email = claims["email"].as_str().map(str::to_owned);
        Some(AuthUser {
            user_id: sub,
            email,
        })
    }

    pub async fn send_magic_link(
        &self,
        http: &Client,
        email: &str,
        callback_url: &str,
    ) -> Result<(), String> {
        let Some(base) = self.base_url.as_deref() else {
            return Err("Neon Auth is not configured on this server.".into());
        };
        let url = format!("{base}/sign-in/magic-link");
        let resp = http
            .post(&url)
            .header("origin", callback_url)
            .json(&json!({ "email": email, "callbackURL": callback_url }))
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .map_err(|_| "Could not reach Neon Auth endpoint.".to_string())?;
        if resp.status().is_success() {
            Ok(())
        } else {
            let status = resp.status();
            let detail = resp.text().await.unwrap_or_default();
            Err(format!(
                "Neon Auth returned HTTP {status}: {}",
                detail.chars().take(160).collect::<String>()
            ))
        }
    }

    pub async fn email_password_call(
        &self,
        http: &Client,
        signup: bool,
        email: &str,
        password: &str,
        name: Option<&str>,
        origin: &str,
    ) -> Result<Value, String> {
        let Some(base) = self.base_url.as_deref() else {
            return Err("Neon Auth is not configured on this server.".into());
        };
        let path = if signup {
            "/sign-up/email"
        } else {
            "/sign-in/email"
        };
        let mut payload = json!({ "email": email, "password": password });
        if signup {
            payload["name"] = json!(name.unwrap_or("Alumnx Candidate"));
        }
        let resp = http
            .post(format!("{base}{path}"))
            .header("origin", origin)
            .json(&payload)
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .map_err(|_| "Could not reach Neon Auth endpoint.".to_string())?;
        let status = resp.status();
        let jwt = resp
            .headers()
            .get("set-auth-jwt")
            .and_then(|v| v.to_str().ok())
            .filter(|s| s.split('.').count() == 3)
            .map(str::to_owned);
        let mut data = resp.json::<Value>().await.unwrap_or_default();
        if status.is_success() {
            if let Some(tok) = jwt {
                if let Some(obj) = data.as_object_mut() {
                    obj.insert("jwt".into(), json!(tok));
                }
            }
            Ok(data)
        } else {
            let msg = data["message"]
                .as_str()
                .or_else(|| data["error"].as_str())
                .unwrap_or("Authentication rejected.");
            Err(format!("{msg} (HTTP {})", status.as_u16()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn verifies_valid_eddsa_signature_locally() {
        let signing = SigningKey::from_bytes(&[7u8; 32]);
        let verifying = signing.verifying_key();
        let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"EdDSA","kid":"k1"}"#);
        let payload = URL_SAFE_NO_PAD
            .encode(br#"{"sub":"user_123","email":"a@example.com","exp":4102444800}"#);
        let msg = format!("{header}.{payload}");
        let sig = signing.sign(msg.as_bytes());
        assert!(verifying.verify(msg.as_bytes(), &sig).is_ok());
    }
}
