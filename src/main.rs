mod agent;
mod auth;
mod crypto;
mod jobs;
mod mcp;
mod rank;
mod resume;

use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
    PgPool, Row,
};
use std::{
    env,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;
use uuid::Uuid;

struct App {
    db: PgPool,
    http: reqwest::Client,
    gateway: String,
    token: String,
    gemini_key: Option<String>,
    gemini_model: String,
    jobs: Option<String>,
    exa_url: Option<String>,
    context_dev_url: Option<String>,
    context_dev_key: Option<String>,
    auth: auth::NeonAuth,
    vault: crypto::Vault,
    allowed_origin: Option<String>,
    secure_cookie: bool,
    slots: Semaphore,
}

type Shared = Arc<App>;
type Error = (StatusCode, &'static str);
type Output = Result<Json<Value>, Error>;

#[derive(Serialize, Clone)]
struct Link {
    title: String,
    url: String,
    note: String,
}

impl Link {
    fn new(title: &str, url: &str) -> Self {
        Self {
            title: title.into(),
            url: url.into(),
            note: String::new(),
        }
    }
}

#[derive(Serialize)]
struct Reply {
    category: String,
    text: String,
    links: Vec<Link>,
    profile: Option<resume::Profile>,
}

impl Reply {
    fn new(category: &str, text: &str) -> Self {
        Self {
            category: category.into(),
            text: text.into(),
            links: vec![],
            profile: None,
        }
    }
}

struct SessionIdentity {
    cookie_uuid: Uuid,
    owner_hash: [u8; 32],
    owner_hex: String,
    auth_user: Option<auth::AuthUser>,
}

fn db_error(err: sqlx::Error) -> Error {
    eprintln!(
        "Database operation failed: {}",
        err.as_database_error()
            .and_then(|e| e.code())
            .as_deref()
            .unwrap_or("connection or decoding")
    );
    (
        StatusCode::SERVICE_UNAVAILABLE,
        "The database is unavailable. Please retry.",
    )
}

const MISSING: Error = (StatusCode::NOT_FOUND, "Conversation or message not found.");
const INVALID: Error = (StatusCode::BAD_REQUEST, "Check your message and try again.");
const BUSY: Error = (
    StatusCode::TOO_MANY_REQUESTS,
    "Too many requests. Try again in a moment.",
);

fn parse_cookie_uuid(headers: &HeaderMap) -> Option<Uuid> {
    headers
        .get(header::COOKIE)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.split(';').find_map(|v| v.trim().strip_prefix("alumnx_id=")))
        .and_then(|s| Uuid::parse_str(s).ok())
        .filter(|id| id.get_version_num() == 4)
}

async fn resolve_identity(app: &App, headers: &HeaderMap, allow_new: bool) -> Result<SessionIdentity, Error> {
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let auth_user = if let Some(tok) = bearer {
        app.auth.verify_jwt(&app.http, tok).await
    } else {
        None
    };

    let cookie_uuid = match parse_cookie_uuid(headers) {
        Some(id) => id,
        None if allow_new || auth_user.is_some() => Uuid::new_v4(),
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Please refresh to start a session.",
            ))
        }
    };

    // Authenticated Neon Auth users get stable cross-device owner_hash; guest users use session UUID
    let identity_key = if let Some(ref u) = auth_user {
        format!("neon-auth:{}", u.user_id)
    } else {
        format!("session:{cookie_uuid}")
    };
    let owner_hash = crypto::owner_hash_bytes(&identity_key);
    let owner_hex = crypto::hex_encode(&owner_hash);

    Ok(SessionIdentity {
        cookie_uuid,
        owner_hash,
        owner_hex,
        auth_user,
    })
}

async fn protect(State(app): State<Shared>, req: Request, next: Next) -> Response {
    let h = req.headers();
    let origin = h
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let origin_allowed = origin.as_deref().is_some_and(|o| {
        app.allowed_origin.as_deref().is_some_and(|a| a == o)
            || ["http://", "https://"].iter().any(|s| {
                o.strip_prefix(s)
                    .is_some_and(|rest| h.get(header::HOST).is_some_and(|host| host == rest))
            })
    });

    if req.method() == Method::OPTIONS && req.uri().path().starts_with("/api/") {
        if let Some(ref o) = origin {
            if origin_allowed {
                let mut r = StatusCode::NO_CONTENT.into_response();
                let headers = r.headers_mut();
                if let Ok(v) = HeaderValue::from_str(o) {
                    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, v);
                }
                headers.insert(
                    header::ACCESS_CONTROL_ALLOW_METHODS,
                    HeaderValue::from_static("GET, POST, DELETE, OPTIONS"),
                );
                headers.insert(
                    header::ACCESS_CONTROL_ALLOW_HEADERS,
                    HeaderValue::from_static("content-type, x-alumnx, x-thread, authorization"),
                );
                headers.insert(
                    header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
                    HeaderValue::from_static("true"),
                );
                return r;
            }
        }
        return StatusCode::FORBIDDEN.into_response();
    }

    let is_health = req.uri().path() == "/api/health";
    let is_arch = req.uri().path() == "/architecture";
    if req.uri().path().starts_with("/api/") && !is_health {
        let missing_header = h.get("x-alumnx").is_none_or(|v| v != "1");
        let bad_fetch_site = h
            .get("sec-fetch-site")
            .is_some_and(|v| v != "same-origin" && v != "none" && !origin_allowed);
        let bad_origin = req.method() != Method::GET && origin.is_some() && !origin_allowed;
        if missing_header || bad_fetch_site || bad_origin {
            return StatusCode::FORBIDDEN.into_response();
        }
    }

    let mut r = next.run(req).await;
    if let Some(ref o) = origin {
        if origin_allowed {
            if let Ok(v) = HeaderValue::from_str(o) {
                r.headers_mut().insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, v);
                r.headers_mut().insert(
                    header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
                    HeaderValue::from_static("true"),
                );
            }
        }
    }

    let csp = if is_arch {
        "default-src 'self' 'unsafe-inline' data: blob:; img-src 'self' data: blob:; object-src 'none'; frame-ancestors 'none'; base-uri 'none'"
    } else {
        "default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"
    };
    for (name, value) in [
        ("content-security-policy", csp),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        ("cache-control", "no-store"),
        ("permissions-policy", "camera=(), microphone=(), geolocation=()"),
    ] {
        r.headers_mut().insert(name, value.parse().unwrap());
    }
    r
}

async fn health(State(app): State<Shared>) -> Output {
    let db_ok = sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&app.db)
        .await
        .is_ok();
    Ok(Json(json!({
        "status": if db_ok { "ok" } else { "degraded" },
        "database": db_ok,
        "encryption": "AES-256-GCM + TLS 1.3 VerifyFull + RLS",
        "answer_provider": if app.gemini_key.is_some() { "gemini-api" } else { "neon-ai-gateway" },
        "answer_model": if app.gemini_key.is_some() { app.gemini_model.as_str() } else { agent::CHAT },
        "sentiment_model": agent::DECIDER,
        "neon_auth_enabled": app.auth.enabled(),
        "alumnx_jobs_mcp_configured": app.jobs.is_some(),
        "exa_mcp": true,
        "context_dev_mcp": true
    })))
}

async fn history(State(app): State<Shared>, h: HeaderMap) -> Result<Response, Error> {
    let id = resolve_identity(&app, &h, true).await?;
    let mut tx = app.db.begin().await.map_err(db_error)?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(&id.owner_hex)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;

    let rows = sqlx::query(
        "SELECT thread, question_enc, reply_enc, created
         FROM turns
         WHERE owner_hash = $1
         ORDER BY created ASC",
    )
    .bind(id.owner_hash.as_slice())
    .fetch_all(&mut *tx)
    .await
    .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;

    let mut map: std::collections::HashMap<Uuid, (String, String, String, usize)> =
        std::collections::HashMap::new();
    for row in rows {
        let thread: Uuid = row.try_get("thread").map_err(db_error)?;
        let q_enc: Vec<u8> = row.try_get("question_enc").map_err(db_error)?;
        let r_enc: Vec<u8> = row.try_get("reply_enc").map_err(db_error)?;
        let created: String = sqlx::query_scalar::<_, String>("SELECT to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')")
            .fetch_one(&app.db)
            .await
            .unwrap_or_default();
        let _ = created;
        let q = app
            .vault
            .decrypt_string(&q_enc, &id.owner_hash)
            .unwrap_or_else(|_| "[Encrypted message]".into());
        let reply_str = app
            .vault
            .decrypt_string(&r_enc, &id.owner_hash)
            .unwrap_or_else(|_| "{}".into());
        let reply_json: Value = serde_json::from_str(&reply_str).unwrap_or_default();
        let preview: String = reply_json["text"]
            .as_str()
            .unwrap_or("")
            .chars()
            .take(90)
            .collect();
        let entry = map.entry(thread).or_insert_with(|| {
            (
                q.chars().take(72).collect(),
                preview.clone(),
                String::new(),
                0,
            )
        });
        entry.1 = preview;
        entry.3 += 1;
    }

    // Fetch exact timestamps & ordering per thread in one lightweight SQL query
    let ordered = sqlx::query(
        "SELECT thread, to_char(max(created) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS updated
         FROM turns
         WHERE owner_hash = $1
         GROUP BY thread
         ORDER BY max(created) DESC",
    )
    .bind(id.owner_hash.as_slice())
    .fetch_all(&app.db)
    .await
    .map_err(db_error)?;

    let mut threads = Vec::new();
    for row in ordered {
        let tid: Uuid = row.try_get("thread").map_err(db_error)?;
        let updated: String = row.try_get("updated").map_err(db_error)?;
        if let Some((title, preview, _, count)) = map.remove(&tid) {
            threads.push(json!({
                "id": tid,
                "title": title,
                "preview": preview,
                "updated": updated,
                "count": count
            }));
        }
    }

    let cookie = format!(
        "alumnx_id={}; HttpOnly; Path=/; Max-Age=2592000; SameSite=Strict{}",
        id.cookie_uuid,
        if app.secure_cookie { "; Secure" } else { "" }
    );
    Ok((
        [(header::SET_COOKIE, cookie)],
        Json(json!({
            "threads": threads,
            "jobs": app.jobs.is_some(),
            "neon_auth": app.auth.enabled(),
            "auth_user": id.auth_user,
            "encryption": "AES-256-GCM"
        })),
    )
        .into_response())
}

async fn conversation(
    State(app): State<Shared>,
    headers: HeaderMap,
    Path(thread): Path<Uuid>,
) -> Output {
    let id = resolve_identity(&app, &headers, false).await?;
    let mut tx = app.db.begin().await.map_err(db_error)?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(&id.owner_hex)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;

    let rows = sqlx::query(
        "SELECT id, thread, to_char(created AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS created,
                category, question_enc, reply_enc, feedback, sentiment, stages, elapsed_ms
         FROM turns
         WHERE owner_hash = $1 AND thread = $2
         ORDER BY created ASC",
    )
    .bind(id.owner_hash.as_slice())
    .bind(thread)
    .fetch_all(&mut *tx)
    .await
    .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;

    if rows.is_empty() {
        return Err(MISSING);
    }

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let q_enc: Vec<u8> = row.try_get("question_enc").map_err(db_error)?;
        let r_enc: Vec<u8> = row.try_get("reply_enc").map_err(db_error)?;
        let question = app
            .vault
            .decrypt_string(&q_enc, &id.owner_hash)
            .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Failed to decrypt turn."))?;
        let reply_str = app
            .vault
            .decrypt_string(&r_enc, &id.owner_hash)
            .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Failed to decrypt reply."))?;
        let reply: Value = serde_json::from_str(&reply_str).unwrap_or_default();
        out.push(json!({
            "id": row.try_get::<Uuid, _>("id").map_err(db_error)?,
            "thread": row.try_get::<Uuid, _>("thread").map_err(db_error)?,
            "created": row.try_get::<String, _>("created").map_err(db_error)?,
            "category": row.try_get::<String, _>("category").map_err(db_error)?,
            "question": question,
            "reply": reply,
            "feedback": row.try_get::<Option<String>, _>("feedback").map_err(db_error)?,
            "sentiment": row.try_get::<Option<String>, _>("sentiment").map_err(db_error)?,
            "stages": row.try_get::<Value, _>("stages").map_err(db_error)?,
            "elapsed_ms": row.try_get::<i32, _>("elapsed_ms").map_err(db_error)?
        }));
    }
    Ok(Json(Value::Array(out)))
}

async fn forget(
    State(app): State<Shared>,
    headers: HeaderMap,
    Path(thread): Path<Uuid>,
) -> Output {
    let id = resolve_identity(&app, &headers, false).await?;
    let mut tx = app.db.begin().await.map_err(db_error)?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(&id.owner_hex)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    let count = sqlx::query("DELETE FROM turns WHERE owner_hash = $1 AND thread = $2")
        .bind(id.owner_hash.as_slice())
        .bind(thread)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?
        .rows_affected();
    tx.commit().await.map_err(db_error)?;
    if count == 0 {
        return Err(MISSING);
    }
    Ok(Json(json!({"deleted": count})))
}

#[derive(Deserialize)]
struct Ask {
    thread: Option<Uuid>,
    question: String,
}

async fn chat(State(app): State<Shared>, h: HeaderMap, Json(msg): Json<Ask>) -> Output {
    let id = resolve_identity(&app, &h, false).await?;
    let question = msg.question.trim();
    if question.is_empty() || question.chars().count() > 1400 || question.contains('\0') {
        return Err(INVALID);
    }
    turn(&app, &id, msg.thread, question, None).await
}

async fn upload(State(app): State<Shared>, h: HeaderMap, body: Bytes) -> Output {
    let id = resolve_identity(&app, &h, false).await?;
    let thread = h
        .get("x-thread")
        .map(|h| {
            h.to_str()
                .ok()
                .and_then(|v| Uuid::parse_str(v).ok())
                .ok_or(INVALID)
        })
        .transpose()?;
    turn(&app, &id, thread, "Find jobs for my résumé", Some(body)).await
}

async fn turn(
    app: &App,
    id: &SessionIdentity,
    thread: Option<Uuid>,
    question: &str,
    upload: Option<Bytes>,
) -> Output {
    let _slot = app.slots.try_acquire().map_err(|_| BUSY)?;
    let start = Instant::now();

    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM turns WHERE owner_hash = $1 AND created > now() - interval '1 minute'",
    )
    .bind(id.owner_hash.as_slice())
    .fetch_one(&app.db)
    .await
    .map_err(db_error)?;
    if count >= 12 {
        return Err(BUSY);
    }

    let mut context: Vec<Value> = if let Some(tid) = thread {
        let rows = sqlx::query(
            "SELECT question_enc, reply_enc
             FROM turns
             WHERE owner_hash = $1 AND thread = $2
             ORDER BY created DESC LIMIT 5",
        )
        .bind(id.owner_hash.as_slice())
        .bind(tid)
        .fetch_all(&app.db)
        .await
        .map_err(db_error)?;
        if rows.is_empty() {
            return Err(MISSING);
        }
        rows.into_iter()
            .filter_map(|row| {
                let q_enc: Vec<u8> = row.try_get("question_enc").ok()?;
                let r_enc: Vec<u8> = row.try_get("reply_enc").ok()?;
                let asked = app.vault.decrypt_string(&q_enc, &id.owner_hash).ok()?;
                let rstr = app.vault.decrypt_string(&r_enc, &id.owner_hash).ok()?;
                let rjson: Value = serde_json::from_str(&rstr).ok()?;
                let ans = rjson["text"].as_str().unwrap_or("");
                Some(json!({
                    "asked": asked.chars().take(350).collect::<String>(),
                    "answer": ans.chars().take(510).collect::<String>()
                }))
            })
            .collect()
    } else {
        vec![]
    };
    context.reverse();

    let state = json!({"previous": context, "latest": question});
    let mut stages = vec![];
    let is_upload = upload.is_some();

    let work = async {
        if let Some(bytes) = upload {
            let p = resume::extract(bytes)
                .await
                .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
            return Ok((jobs::search(app, "", Some(p)).await, None));
        }
        if question.eq_ignore_ascii_case("Find recent Alumnx articles") {
            return Ok((jobs::articles(app).await, None));
        }
        if let Some(topic) = question.strip_prefix("/market ") {
            return Ok((jobs::market_context(app, topic).await, None));
        }
        let (reply, stage) = agent::answer(app, &state).await;
        Ok::<_, Error>((reply, Some(stage)))
    };

    let ((reply, stage), (mood, meter)) = if is_upload {
        let out = work.await?;
        (out, agent::sentiment(app, &state).await)
    } else {
        let (out, meter) = tokio::join!(work, agent::sentiment(app, &state));
        (out?, meter)
    };

    if let Some(s) = stage {
        stages.push(s);
    }
    stages.push(meter);

    let thread_id = thread.unwrap_or_else(Uuid::new_v4);
    let reply_val = json!(reply);
    let category = reply.category.clone();
    let question_enc = app
        .vault
        .encrypt_str(question, &id.owner_hash)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Encryption failed."))?;
    let reply_enc = app
        .vault
        .encrypt_str(&reply_val.to_string(), &id.owner_hash)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Encryption failed."))?;
    let elapsed_ms = start.elapsed().as_millis() as i32;

    let mut tx = app.db.begin().await.map_err(db_error)?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(&id.owner_hex)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;

    let row = sqlx::query(
        "INSERT INTO turns(owner_hash, auth_user_id, thread, category, question_enc, reply_enc, sentiment, stages, elapsed_ms)
         SELECT $1, $2, $3, $4, $5, $6, $7, $8, $9
         WHERE $10 OR EXISTS(SELECT 1 FROM turns WHERE owner_hash = $1 AND thread = $3)
         RETURNING id, to_char(created AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS created",
    )
    .bind(id.owner_hash.as_slice())
    .bind(id.auth_user.as_ref().map(|u| u.user_id.as_str()))
    .bind(thread_id)
    .bind(&category)
    .bind(question_enc.as_slice())
    .bind(reply_enc.as_slice())
    .bind(&mood)
    .bind(json!(stages))
    .bind(elapsed_ms)
    .bind(thread.is_none())
    .fetch_optional(&mut *tx)
    .await
    .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;

    let row = row.ok_or(MISSING)?;
    let turn_id: Uuid = row.try_get("id").map_err(db_error)?;
    let created: String = row.try_get("created").map_err(db_error)?;

    Ok(Json(json!({
        "id": turn_id,
        "thread": thread_id,
        "created": created,
        "category": category,
        "question": question,
        "reply": reply_val,
        "feedback": Value::Null,
        "sentiment": mood,
        "stages": stages,
        "elapsed_ms": elapsed_ms
    })))
}

#[derive(Deserialize)]
struct Feedback {
    rating: Option<String>,
}

async fn feedback(
    State(app): State<Shared>,
    h: HeaderMap,
    Path(turn_id): Path<Uuid>,
    Json(f): Json<Feedback>,
) -> Output {
    let id = resolve_identity(&app, &h, false).await?;
    if !matches!(
        f.rating.as_deref(),
        None | Some("happy" | "neutral" | "unhappy")
    ) {
        return Err(INVALID);
    }
    let mut tx = app.db.begin().await.map_err(db_error)?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(&id.owner_hex)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    let updated = sqlx::query("UPDATE turns SET feedback = $3 WHERE owner_hash = $1 AND id = $2")
        .bind(id.owner_hash.as_slice())
        .bind(turn_id)
        .bind(&f.rating)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;
    if updated.rows_affected() != 1 {
        return Err(MISSING);
    }
    Ok(Json(json!({"rating": f.rating})))
}

async fn analytics(State(app): State<Shared>, h: HeaderMap) -> Output {
    let id = resolve_identity(&app, &h, false).await?;
    let mut tx = app.db.begin().await.map_err(db_error)?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(&id.owner_hex)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    let rows: Vec<Value> = sqlx::query_scalar(
        "SELECT jsonb_build_object(
            'id', id,
            'thread', thread,
            'category', category,
            'sentiment', sentiment,
            'feedback', feedback,
            'stages', stages,
            'elapsed_ms', elapsed_ms,
            'created', to_char(created AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
         )
         FROM turns
         WHERE owner_hash = $1
         ORDER BY created DESC",
    )
    .bind(id.owner_hash.as_slice())
    .fetch_all(&mut *tx)
    .await
    .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;
    Ok(Json(Value::Array(rows)))
}

async fn auth_config(State(app): State<Shared>) -> Output {
    Ok(Json(json!({
        "enabled": app.auth.enabled(),
        "provider": "Neon Auth (Managed Better Auth)",
        "methods": ["magic_link", "email_otp", "google_oauth"],
        "sender": "auth@mail.myneon.app"
    })))
}

#[derive(Deserialize)]
struct MagicLinkReq {
    email: String,
    topic: Option<String>,
}

async fn auth_magic_link(
    State(app): State<Shared>,
    h: HeaderMap,
    Json(body): Json<MagicLinkReq>,
) -> Output {
    let id = resolve_identity(&app, &h, true).await?;
    let email = body.email.trim().to_lowercase();
    if email.len() < 5 || email.len() > 254 || !email.contains('@') || !email.contains('.') {
        return Err(INVALID);
    }
    let callback = h
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
        .or_else(|| app.allowed_origin.clone())
        .unwrap_or_else(|| "http://127.0.0.1:4318".into());

    // Store encrypted follow-up preference in Neon Postgres (AES-256-GCM)
    let topic = body
        .topic
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Alumnx FDE Program & Job Match Follow-Up");
    let email_enc = app
        .vault
        .encrypt_str(&email, &id.owner_hash)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Encryption failed."))?;
    let topic_enc = app
        .vault
        .encrypt_str(topic, &id.owner_hash)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Encryption failed."))?;

    let mut tx = app.db.begin().await.map_err(db_error)?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(&id.owner_hex)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    sqlx::query(
        "INSERT INTO follow_ups(owner_hash, auth_user_id, email_enc, topic_enc, channel, status)
         VALUES ($1, $2, $3, $4, 'neon_auth_email', 'subscribed')",
    )
    .bind(id.owner_hash.as_slice())
    .bind(id.auth_user.as_ref().map(|u| u.user_id.as_str()))
    .bind(email_enc.as_slice())
    .bind(topic_enc.as_slice())
    .execute(&mut *tx)
    .await
    .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;

    match app.auth.send_magic_link(&app.http, &email, &callback).await {
        Ok(()) => Ok(Json(json!({
            "sent": true,
            "stored_encrypted": true,
            "message": "Magic link sent via Neon Auth (auth@mail.myneon.app) and follow-up stored with AES-256-GCM encryption."
        }))),
        Err(reason) => Ok(Json(json!({
            "sent": false,
            "stored_encrypted": true,
            "message": format!("Follow-up saved with AES-256-GCM encryption in Neon Postgres. Magic-link dispatch note: {reason}")
        }))),
    }
}

fn var(name: &str) -> String {
    env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| panic!("Set {name} in .env"))
}

fn opt_var(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[tokio::main]
async fn main() {
    dotenvy::from_filename(".env").ok();
    let migrate = env::args().nth(1).as_deref() == Some("--migrate");
    let url = if migrate {
        var("DATABASE_URL_UNPOOLED")
    } else {
        var("DATABASE_URL")
    };
    let opts = url
        .parse::<PgConnectOptions>()
        .expect("Invalid Postgres configuration")
        .ssl_mode(PgSslMode::VerifyFull);
    let db = PgPoolOptions::new()
        .max_connections(6)
        .connect_with(opts)
        .await
        .expect("Postgres unavailable");
    if migrate {
        sqlx::raw_sql(include_str!("../schema.sql"))
            .execute(&db)
            .await
            .expect("Migration failed");
        println!("Schema ready (AES-256-GCM encrypted turns + follow_ups + RLS).");
        return;
    }

    let http = reqwest::Client::builder()
        .user_agent("alumnx-fde/0.1")
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(6))
        .timeout(Duration::from_secs(26))
        .build()
        .unwrap();

    let gateway = var("NEON_AI_GATEWAY_BASE_URL")
        .trim_end_matches('/')
        .to_string();
    assert!(
        gateway.starts_with("https://br-")
            && gateway.ends_with(".neon.tech")
            && gateway[8..]
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-')),
        "Invalid Neon AI Gateway URL"
    );
    assert!(
        agent::check_rates(&http).await,
        "Cannot verify expected Neon rates. Check the catalog before starting."
    );

    let enc_secret = opt_var("APP_ENCRYPTION_KEY").unwrap_or_else(|| {
        eprintln!("Warning: APP_ENCRYPTION_KEY unset — deriving local key from NEON_AI_GATEWAY_TOKEN. Set APP_ENCRYPTION_KEY in .env for production.");
        var("NEON_AI_GATEWAY_TOKEN")
    });

    let addr: std::net::SocketAddr = env::var("LISTEN_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:4318".into())
        .parse()
        .expect("Invalid LISTEN_ADDR");

    let state = Arc::new(App {
        db,
        http,
        gateway,
        token: var("NEON_AI_GATEWAY_TOKEN"),
        gemini_key: opt_var("GEMINI_API_KEY"),
        gemini_model: opt_var("GEMINI_MODEL").unwrap_or_else(|| "gemini-2.5-flash".into()),
        jobs: opt_var("ALUMNX_MCP_URL"),
        exa_url: opt_var("EXA_MCP_URL"),
        context_dev_url: opt_var("CONTEXT_DEV_MCP_URL"),
        context_dev_key: opt_var("CONTEXT_DEV_API_KEY"),
        auth: auth::NeonAuth::new(opt_var("NEON_AUTH_BASE_URL"), opt_var("NEON_AUTH_JWKS_URL")),
        vault: crypto::Vault::from_secret(&enc_secret),
        allowed_origin: opt_var("ALLOWED_ORIGIN"),
        slots: Semaphore::new(6),
        secure_cookie: !addr.ip().is_loopback(),
    });

    let routes = Router::new()
        .route("/api/health", get(health))
        .route("/api/session", get(history))
        .route("/api/analytics", get(analytics))
        .route("/api/auth/config", get(auth_config))
        .route(
            "/api/auth/magic-link",
            post(auth_magic_link).layer(DefaultBodyLimit::max(2048)),
        )
        .route("/api/chats/{thread}", get(conversation).delete(forget))
        .route("/api/chat", post(chat).layer(DefaultBodyLimit::max(8000)))
        .route(
            "/api/resume",
            post(upload).layer(DefaultBodyLimit::max(4 * 1024 * 1024)),
        )
        .route(
            "/api/feedback/{id}",
            post(feedback).layer(DefaultBodyLimit::max(256)),
        )
        .route(
            "/",
            get(|| async { axum::response::Html(include_str!("../web/index.html")) }),
        )
        .route(
            "/app.css",
            get(|| async { ([(header::CONTENT_TYPE, "text/css")], include_str!("../web/app.css")) }),
        )
        .route(
            "/app.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript")],
                    include_str!("../web/app.js"),
                )
            }),
        )
        .route(
            "/pattern.svg",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "image/svg+xml")],
                    include_str!("../web/pattern.svg"),
                )
            }),
        )
        .route(
            "/architecture",
            get(|| async {
                axum::response::Html(include_str!("../docs/architecture/agent-architecture.html"))
            }),
        )
        .layer(middleware::from_fn_with_state(state.clone(), protect))
        .with_state(state);

    let server = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Cannot bind LISTEN_ADDR");
    println!("Alumnx FDE Agent listening on http://{addr}");
    axum::serve(server, routes).await.unwrap();
}
