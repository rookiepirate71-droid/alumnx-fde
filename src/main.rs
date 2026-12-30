mod agent;
mod auth;
mod crypto;
mod jobs;
mod keys;
mod mcp;
mod monitor;
mod rank;
mod ratelimit;
mod resume;

use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse, Response,
    },
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
    PgPool, Row,
};
use std::{
    convert::Infallible,
    env,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;
use tokio_stream::{wrappers::BroadcastStream, StreamExt};
use uuid::Uuid;

struct App {
    db: PgPool,
    http: reqwest::Client,
    gateway: String,
    inference: agent::Inference,
    token: String,
    gemini_key: Option<String>,
    gemini_model: String,
    jobs: Option<String>,
    exa_url: Option<String>,
    context_dev_url: Option<String>,
    context_dev_key: Option<String>,
    auth: auth::NeonAuth,
    vault: crypto::Vault,
    limiter: ratelimit::RateLimiter,
    monitor: monitor::Monitor,
    allowed_origin: Option<String>,
    secure_cookie: bool,
    slots: Semaphore,
    burst: ratelimit::BurstLimiter,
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

const MISSING: Error = (StatusCode::NOT_FOUND, "Conversation or item not found.");
const INVALID: Error = (StatusCode::BAD_REQUEST, "Check your input and try again.");
const BUSY: Error = (
    StatusCode::TOO_MANY_REQUESTS,
    "Rate limit or 400k token budget reached. Please retry in a moment.",
);

/// Max wait for a concurrency slot before the server sheds the request (503).
const SLOT_ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);
/// Distinct overload text: slot saturation is 503, never the 429 BUSY string.
const OVERLOAD: &str = "The agent is at capacity. Please retry in a couple of seconds.";
const BURST_BLOCKED: &str = "Too many requests. Please wait a minute and retry.";

/// Bounded slot acquisition with load shedding: requesters waiting longer than
/// SLOT_ACQUIRE_TIMEOUT get HTTP 503 + `Retry-After: 2` instead of queuing
/// forever (OWASP LLM06:2026 — unbounded consumption).
async fn acquire_slot(app: &App) -> Result<tokio::sync::SemaphorePermit<'_>, Response> {
    match tokio::time::timeout(SLOT_ACQUIRE_TIMEOUT, app.slots.acquire()).await {
        Ok(Ok(permit)) => Ok(permit),
        _ => Err((
            StatusCode::SERVICE_UNAVAILABLE,
            [(header::RETRY_AFTER, HeaderValue::from_static("2"))],
            OVERLOAD,
        )
            .into_response()),
    }
}

/// Begins a transaction and binds the caller's tenancy setting so every
/// statement against a tenant table is scoped by FORCE RLS (fail-closed).
/// Every tenant query must run inside one of these.
async fn begin_owner_tx(
    app: &App,
    owner_hex: &str,
) -> Result<sqlx::Transaction<'static, sqlx::Postgres>, Error> {
    let mut tx = app.db.begin().await.map_err(db_error)?;
    sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(owner_hex)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    Ok(tx)
}

/// Attaches burst-limiter rate headers + Retry-After to a response.
fn attach_burst_headers(resp: &mut Response, st: &ratelimit::BurstStatus) {
    let h = resp.headers_mut();
    for (k, v) in [
        ("x-ratelimit-limit", st.limit.to_string()),
        ("x-ratelimit-remaining", st.remaining.to_string()),
        ("x-ratelimit-reset", st.reset_in_secs.to_string()),
    ] {
        if let Ok(hv) = HeaderValue::from_str(&v) {
            h.insert(k, hv);
        }
    }
    if let Ok(hv) = HeaderValue::from_str(&st.reset_in_secs.min(60).to_string()) {
        h.insert(header::RETRY_AFTER, hv);
    }
}

/// Emits an in-memory monitor event AND persists it to `api_events`
/// (Lane 1 BUG-7 — those paths only emitted, so /api/monitor/summary undercounted).
async fn emit_and_persist(
    app: &App,
    id: &SessionIdentity,
    route: &str,
    method: &str,
    status: u16,
    latency_ms: u64,
    provider: &str,
    model: &str,
    fallback_used: bool,
    input_tokens: u64,
    output_tokens: u64,
    nano_usd: u64,
) {
    let ev = app.monitor.emit(
        id.owner_hash,
        route,
        method,
        status,
        latency_ms,
        provider,
        model,
        fallback_used,
        input_tokens,
        output_tokens,
        nano_usd,
    );
    persist_api_event(app, id, &ev).await;
}

/// Idempotent boot DDL that converges an existing database onto the
/// fail-closed FORCE RLS posture (schema.sql is the fresh-install source).
const RLS_BOOT_DDL: &str = r#"
ALTER TABLE turns FORCE ROW LEVEL SECURITY;
ALTER TABLE follow_ups FORCE ROW LEVEL SECURITY;
ALTER TABLE user_api_keys FORCE ROW LEVEL SECURITY;
ALTER TABLE api_events FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS turns_owner_isolation ON turns;
CREATE POLICY turns_owner_isolation ON turns
    USING ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') )
    WITH CHECK ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') );
DROP POLICY IF EXISTS follow_ups_owner_isolation ON follow_ups;
CREATE POLICY follow_ups_owner_isolation ON follow_ups
    USING ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') )
    WITH CHECK ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') );
DROP POLICY IF EXISTS user_api_keys_owner_isolation ON user_api_keys;
CREATE POLICY user_api_keys_owner_isolation ON user_api_keys
    USING ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') )
    WITH CHECK ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') );
DROP POLICY IF EXISTS api_events_owner_isolation ON api_events;
CREATE POLICY api_events_owner_isolation ON api_events
    USING ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') )
    WITH CHECK ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') );
"#;

/// Fail closed: if RLS cannot be enforced at boot, do not serve.
async fn ensure_rls(db: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(RLS_BOOT_DDL).execute(db).await?;
    Ok(())
}

async fn shutdown_signal() {
    if let Err(e) = tokio::signal::ctrl_c().await {
        eprintln!("Failed to install Ctrl+C handler: {e}");
        return;
    }
    println!("Shutdown signal received — draining in-flight requests and SSE streams.");
}

fn parse_cookie_uuid(headers: &HeaderMap) -> Option<Uuid> {
    headers
        .get(header::COOKIE)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.split(';').find_map(|v| v.trim().strip_prefix("alumnx_id=")))
        .and_then(|s| Uuid::parse_str(s).ok())
        .filter(|id| id.get_version_num() == 4)
}

async fn resolve_identity(
    app: &App,
    headers: &HeaderMap,
    allow_new: bool,
) -> Result<SessionIdentity, Error> {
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

async fn persist_api_event(app: &App, id: &SessionIdentity, ev: &monitor::ApiEvent) {
    let Ok(mut tx) = app.db.begin().await else {
        return;
    };
    if sqlx::query("SELECT set_config('app.owner_hash', $1, true)")
        .bind(&id.owner_hex)
        .execute(&mut *tx)
        .await
        .is_err()
    {
        return;
    }
    let _ = sqlx::query(
        "INSERT INTO api_events(owner_hash, route, method, status, latency_ms, provider, model, fallback_used, input_tokens, output_tokens, nano_usd)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(id.owner_hash.as_slice())
    .bind(&ev.route)
    .bind(&ev.method)
    .bind(ev.status as i16)
    .bind(ev.latency_ms as i32)
    .bind(&ev.provider)
    .bind(&ev.model)
    .bind(ev.fallback_used)
    .bind(ev.input_tokens as i32)
    .bind(ev.output_tokens as i32)
    .bind(ev.nano_usd as i64)
    .execute(&mut *tx)
    .await;
    let _ = tx.commit().await;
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

    let path = req.uri().path();
    let is_health = path == "/api/health";
    let is_sse = path == "/api/monitor/stream";

    if path.starts_with("/api/") && !is_health && !is_sse {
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

    let csp = "default-src 'self'; img-src 'self' data:; media-src 'self'; style-src 'self' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com; script-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'";
    for (name, value) in [
        ("content-security-policy", csp),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        ("permissions-policy", "camera=(), microphone=(), geolocation=()"),
    ] {
        r.headers_mut().insert(name, value.parse().unwrap());
    }
    if !r.headers().contains_key(header::CACHE_CONTROL) {
        r.headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    r
}

static AUTH_LOOP_MP4: &[u8] = include_bytes!("../web/auth/alumnx-loop.mp4");

async fn serve_auth_video(headers: HeaderMap) -> Response {
    let total = AUTH_LOOP_MP4.len();
    if let Some(range) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        if let Some(spec) = range.strip_prefix("bytes=") {
            let first = spec.split(',').next().unwrap_or("");
            if let Some((s, e)) = first.split_once('-') {
                let start = s.parse::<usize>().ok();
                let end = if e.is_empty() {
                    Some(total.saturating_sub(1))
                } else {
                    e.parse::<usize>().ok().map(|v| v.min(total.saturating_sub(1)))
                };
                if let (Some(a), Some(b)) = (start, end) {
                    if a <= b && a < total {
                        let slice = &AUTH_LOOP_MP4[a..=b];
                        let cr = format!("bytes {a}-{b}/{total}");
                        return (
                            StatusCode::PARTIAL_CONTENT,
                            [
                                (header::CONTENT_TYPE, HeaderValue::from_static("video/mp4")),
                                (header::ACCEPT_RANGES, HeaderValue::from_static("bytes")),
                                (header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400")),
                                (header::CONTENT_RANGE, HeaderValue::from_str(&cr).unwrap()),
                                (header::CONTENT_LENGTH, HeaderValue::from_str(&slice.len().to_string()).unwrap()),
                            ],
                            slice,
                        )
                            .into_response();
                    }
                }
            }
        }
    }
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("video/mp4")),
            (header::ACCEPT_RANGES, HeaderValue::from_static("bytes")),
            (header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400")),
            (header::CONTENT_LENGTH, HeaderValue::from_str(&total.to_string()).unwrap()),
        ],
        AUTH_LOOP_MP4,
    )
        .into_response()
}

fn attach_rate_headers(resp: &mut Response, st: &ratelimit::RateStatus) {
    let h = resp.headers_mut();
    for (k, v) in [
        ("x-ratelimit-limit", st.rpm_limit.to_string()),
        ("x-ratelimit-remaining", st.rpm_remaining.to_string()),
        ("x-ratelimit-reset", st.reset_in_secs.to_string()),
        ("x-tokenbudget-limit", st.token_limit.to_string()),
        ("x-tokenbudget-remaining", st.tokens_remaining.to_string()),
    ] {
        if let Ok(hv) = HeaderValue::from_str(&v) {
            h.insert(k, hv);
        }
    }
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
        "living_agent_model": agent::model_label(&app),
        "living_agent_fallback": "lexical-kb-v1",
        "neon_rate_verified": app.inference == agent::Inference::Neon,
        "input_cost_per_1m_usd": agent::rates(&app).0,
        "output_cost_per_1m_usd": agent::rates(&app).1,
        "rate_limit_rpm": ratelimit::RPM_LIMIT,
        "token_budget_window": ratelimit::TOKEN_BUDGET_LIMIT,
        "neon_auth_enabled": app.auth.enabled(),
        "alumnx_jobs_mcp_configured": app.jobs.is_some(),
        "server_gemini_configured": app.gemini_key.is_some(),
        "exa_mcp": true,
        "context_dev_mcp": true
    })))
}

async fn history(State(app): State<Shared>, h: HeaderMap) -> Result<Response, Error> {
    let id = resolve_identity(&app, &h, true).await?;
    let mut tx = begin_owner_tx(&app, &id.owner_hex).await?;

    let rows = sqlx::query(
        "SELECT thread, question_enc, reply_enc
         FROM turns
         WHERE owner_hash = $1
         ORDER BY created ASC",
    )
    .bind(id.owner_hash.as_slice())
    .fetch_all(&mut *tx)
    .await
    .map_err(db_error)?;

    let ordered = sqlx::query(
        "SELECT thread, to_char(max(created) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS updated
         FROM turns
         WHERE owner_hash = $1
         GROUP BY thread
         ORDER BY max(created) DESC",
    )
    .bind(id.owner_hash.as_slice())
    .fetch_all(&mut *tx)
    .await
    .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;

    let mut map: std::collections::HashMap<Uuid, (String, String, usize)> =
        std::collections::HashMap::new();
    for row in rows {
        let thread: Uuid = row.try_get("thread").map_err(db_error)?;
        let q_enc: Vec<u8> = row.try_get("question_enc").map_err(db_error)?;
        let r_enc: Vec<u8> = row.try_get("reply_enc").map_err(db_error)?;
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
        let entry = map
            .entry(thread)
            .or_insert_with(|| (q.chars().take(72).collect(), preview.clone(), 0));
        entry.1 = preview;
        entry.2 += 1;
    }

    let mut threads = Vec::new();
    for row in ordered {
        let tid: Uuid = row.try_get("thread").map_err(db_error)?;
        let updated: String = row.try_get("updated").map_err(db_error)?;
        if let Some((title, preview, count)) = map.remove(&tid) {
            threads.push(json!({
                "id": tid,
                "title": title,
                "preview": preview,
                "updated": updated,
                "count": count
            }));
        }
    }

    let user_has_mcp = keys::resolve_user_secret(
        &app.db,
        &app.vault,
        &id.owner_hash,
        &id.owner_hex,
        "alumnx_mcp",
    )
    .await
    .is_some();
    let rate = app.limiter.snapshot(id.owner_hash);

    let cookie = format!(
        "alumnx_id={}; HttpOnly; Path=/; Max-Age=2592000; SameSite=Strict{}",
        id.cookie_uuid,
        if app.secure_cookie { "; Secure" } else { "" }
    );
    let mut resp = (
        [(header::SET_COOKIE, cookie)],
        Json(json!({
            "threads": threads,
            "jobs": app.jobs.is_some() || user_has_mcp,
            "neon_auth": app.auth.enabled(),
            "auth_user": id.auth_user,
            "encryption": "AES-256-GCM",
            "living_model": agent::model_label(&app),
            "rate": rate
        })),
    )
        .into_response();
    attach_rate_headers(&mut resp, &rate);
    Ok(resp)
}

async fn conversation(
    State(app): State<Shared>,
    headers: HeaderMap,
    Path(thread): Path<Uuid>,
) -> Output {
    let id = resolve_identity(&app, &headers, false).await?;
    let mut tx = begin_owner_tx(&app, &id.owner_hex).await?;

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
    let mut tx = begin_owner_tx(&app, &id.owner_hex).await?;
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

async fn chat(State(app): State<Shared>, h: HeaderMap, Json(msg): Json<Ask>) -> Result<Response, Error> {
    let id = resolve_identity(&app, &h, false).await?;
    let question = msg.question.trim();
    if question.is_empty() || question.chars().count() > 1400 || question.contains('\0') {
        return Err(INVALID);
    }
    turn(&app, &id, msg.thread, question, None, "/api/chat").await
}

async fn upload(State(app): State<Shared>, h: HeaderMap, body: Bytes) -> Result<Response, Error> {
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
    turn(
        &app,
        &id,
        thread,
        "Find jobs for my résumé",
        Some(body),
        "/api/resume",
    )
    .await
}

async fn turn(
    app: &App,
    id: &SessionIdentity,
    thread: Option<Uuid>,
    question: &str,
    upload: Option<Bytes>,
    route_label: &str,
) -> Result<Response, Error> {
    let _slot = match acquire_slot(app).await {
        Ok(permit) => permit,
        Err(resp) => return Ok(resp),
    };
    let start = Instant::now();

    // Enforce easy RPM + 400k token sliding window
    if let Err(rate_st) = app.limiter.check_and_consume_request(id.owner_hash) {
        emit_and_persist(
            app,
            id,
            route_label,
            "POST",
            429,
            start.elapsed().as_millis() as u64,
            "rate-limiter",
            agent::model_label(&app),
            false,
            0,
            0,
            0,
        )
        .await;
        let mut r = (StatusCode::TOO_MANY_REQUESTS, BUSY.1).into_response();
        attach_rate_headers(&mut r, &rate_st);
        return Ok(r);
    }

    // One transaction + one `provider = ANY($2)` query replaces the three
    // parallel resolve_user_secret transactions per turn (Lane 1 BUG-1).
    // Secrets stay strictly in ephemeral RAM for the outbound calls.
    let secrets = keys::resolve_user_secrets(
        &app.db,
        &app.vault,
        &id.owner_hash,
        &id.owner_hex,
        if app.inference == agent::Inference::Gemini {
            &["gemini", "alumnx_mcp", "context_dev"]
        } else {
            &["alumnx_mcp", "context_dev"]
        },
    )
    .await;
    let user_gemini = secrets.get("gemini").cloned();
    let user_mcp = secrets.get("alumnx_mcp").cloned();
    let user_context = secrets.get("context_dev").cloned();

    // Retrieval may use just the last question. No old reply text or attachments go to a model.
    let context = if let Some(tid) = thread {
        let mut tx = begin_owner_tx(app, &id.owner_hex).await?;
        let encrypted: Option<Vec<u8>> = sqlx::query_scalar(
            "SELECT question_enc FROM turns WHERE owner_hash = $1 AND thread = $2
             ORDER BY created DESC LIMIT 1",
        )
        .bind(id.owner_hash.as_slice())
        .bind(tid)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        let asked = app.vault.decrypt_string(&encrypted.ok_or(MISSING)?, &id.owner_hash).unwrap_or_default();
        vec![json!({"asked": asked.chars().take(350).collect::<String>()})]
    } else {
        vec![]
    };

    let state = json!({"previous": context, "latest": question});
    // Explicit UI actions and commands are not KB questions. Only Rust invokes tools.
    let explicit = if let Some(bytes) = upload {
        let profile = resume::extract(bytes).await.map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
        Some(jobs::search(app, "", Some(profile), user_mcp.as_deref()).await)
    } else if question.eq_ignore_ascii_case("Find recent Alumnx articles") {
        Some(jobs::articles(app).await)
    } else if let Some(topic) = question.strip_prefix("/market ") {
        Some(jobs::market_context(app, topic, user_context.as_deref()).await)
    } else if let Some(role) = question.strip_prefix("/jobs ") {
        Some(match mcp::sanitize_public_topic(role) {
            Some(role) => jobs::search(app, &role, None, user_mcp.as_deref()).await,
            None => Reply::new("Jobs", "Enter /jobs followed by a role or skill, without personal details."),
        })
    } else if matches!(question.to_ascii_lowercase().trim_end_matches(['!', '.', '?']), "hi" | "hi there" | "hello" | "thanks" | "thank you") {
        Some(Reply::new("Conversation", "Ask about Alumnx, type /jobs followed by a role, or upload a résumé to find matches."))
    } else { None };
    let (reply, mood, stages) = if let Some(reply) = explicit {
        let (mood, meter) = agent::local_mood(&state, false);
        (reply, mood, vec![meter])
    } else {
        let (reply, stage, (mood, meter)) = agent::answer(app, &state, user_gemini.as_deref()).await;
        (reply, mood, vec![stage, meter])
    };

    let mut total_in = 0u64;
    let mut total_out = 0u64;
    let mut total_nano = 0u64;
    let mut fallback_used = false;
    let mut primary_provider = "local".to_string();
    let mut primary_model = agent::model_label(&app).to_string();

    for (idx, s) in stages.iter().enumerate() {
        total_in += s["input"].as_u64().unwrap_or(0);
        total_out += s["output"].as_u64().unwrap_or(0);
        total_nano += s["nano_usd"].as_u64().unwrap_or(0);
        if s["fallback_used"].as_bool() == Some(true) {
            fallback_used = true;
        }
        if idx == 0 {
            if let Some(p) = s["provider"].as_str() {
                primary_provider = p.to_string();
            }
            if let Some(m) = s["model"].as_str() {
                primary_model = m.to_string();
            }
        }
    }

    let rate_st = app
        .limiter
        .record_tokens(id.owner_hash, total_in + total_out);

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

    let mut tx = begin_owner_tx(&app, &id.owner_hex).await?;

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

    emit_and_persist(
        app,
        id,
        route_label,
        "POST",
        200,
        elapsed_ms as u64,
        &primary_provider,
        &primary_model,
        fallback_used,
        total_in,
        total_out,
        total_nano,
    )
    .await;

    let mut resp = Json(json!({
        "id": turn_id,
        "thread": thread_id,
        "created": created,
        "category": category,
        "question": question,
        "reply": reply_val,
        "feedback": Value::Null,
        "sentiment": mood,
        "stages": stages,
        "elapsed_ms": elapsed_ms,
        "rate": rate_st
    }))
    .into_response();
    attach_rate_headers(&mut resp, &rate_st);
    Ok(resp)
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
    let mut tx = begin_owner_tx(&app, &id.owner_hex).await?;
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
    emit_and_persist(
        &app,
        &id,
        "/api/feedback",
        "POST",
        200,
        2,
        "neon-postgres",
        "human-rating",
        false,
        0,
        0,
        0,
    )
    .await;
    Ok(Json(json!({"rating": f.rating})))
}

async fn analytics(State(app): State<Shared>, h: HeaderMap) -> Output {
    let id = resolve_identity(&app, &h, false).await?;
    let mut tx = begin_owner_tx(&app, &id.owner_hex).await?;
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

async fn monitor_summary(State(app): State<Shared>, h: HeaderMap) -> Output {
    let id = resolve_identity(&app, &h, true).await?;
    let rate = app.limiter.snapshot(id.owner_hash);
    let recent = app.monitor.recent_for_owner(id.owner_hash, 40);

    let mut tx = begin_owner_tx(&app, &id.owner_hex).await?;
    let row = sqlx::query(
        "SELECT
            count(*)::bigint AS total_calls,
            count(*) FILTER (WHERE status >= 400)::bigint AS error_calls,
            count(*) FILTER (WHERE fallback_used)::bigint AS fallback_calls,
            coalesce(sum(input_tokens), 0)::bigint AS input_tokens,
            coalesce(sum(output_tokens), 0)::bigint AS output_tokens,
            coalesce(sum(nano_usd), 0)::bigint AS nano_usd,
            coalesce(percentile_cont(0.5) WITHIN GROUP (ORDER BY latency_ms), 0)::double precision AS p50_ms,
            coalesce(percentile_cont(0.95) WITHIN GROUP (ORDER BY latency_ms), 0)::double precision AS p95_ms
         FROM api_events
         WHERE owner_hash = $1",
    )
    .bind(id.owner_hash.as_slice())
    .fetch_one(&mut *tx)
    .await
    .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;

    Ok(Json(json!({
        "rate": rate,
        "living_agent": {
            "primary_model": agent::model_label(&app),
            "fallback_model": "lexical-kb-v1",
            "local_fallback": "lexical-kb-v1 + lexicon-v1",
            "input_cost_per_1m_usd": agent::rates(&app).0,
            "output_cost_per_1m_usd": agent::rates(&app).1,
            "token_window_cap": ratelimit::TOKEN_BUDGET_LIMIT
        },
        "totals": {
            "calls": row.try_get::<i64, _>("total_calls").unwrap_or(0),
            "errors": row.try_get::<i64, _>("error_calls").unwrap_or(0),
            "fallbacks": row.try_get::<i64, _>("fallback_calls").unwrap_or(0),
            "input_tokens": row.try_get::<i64, _>("input_tokens").unwrap_or(0),
            "output_tokens": row.try_get::<i64, _>("output_tokens").unwrap_or(0),
            "nano_usd": row.try_get::<i64, _>("nano_usd").unwrap_or(0),
            "p50_ms": row.try_get::<f64, _>("p50_ms").unwrap_or(0.0).round(),
            "p95_ms": row.try_get::<f64, _>("p95_ms").unwrap_or(0.0).round()
        },
        "recent": recent
    })))
}

async fn monitor_stream(
    State(app): State<Shared>,
    h: HeaderMap,
) -> Result<Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>>, Error> {
    let id = resolve_identity(&app, &h, true).await?;
    let owner = id.owner_hash;
    let rx = app.monitor.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(move |msg| match msg {
        Ok(ev) if ev.owner_hash == owner => {
            let data = serde_json::to_string(&ev).unwrap_or_else(|_| "{}".into());
            Some(Ok(Event::default().event("api_event").data(data)))
        }
        _ => None,
    });
    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)).text("ping")))
}

async fn list_keys(State(app): State<Shared>, h: HeaderMap) -> Output {
    let id = resolve_identity(&app, &h, true).await?;
    let user_keys = keys::list_user_keys(&app.db, &id.owner_hash, &id.owner_hex)
        .await
        .map_err(db_error)?;
    Ok(Json(json!({
        "encryption": "AES-256-GCM (96-bit nonce + owner_hash AAD + Postgres RLS)",
        "server_env_status": {
            "neon_ai_gateway": app.inference == agent::Inference::Neon,
            "neon_postgres": true,
            "neon_auth": app.auth.enabled(),
            "alumnx_jobs_mcp": app.jobs.is_some(),
            "gemini_api": app.gemini_key.is_some(),
            "context_dev": app.context_dev_key.is_some(),
            "exa_public_mcp": true
        },
        "user_keys": user_keys
    })))
}

#[derive(Deserialize)]
struct SaveKeyReq {
    provider: String,
    label: Option<String>,
    secret: String,
    endpoint_url: Option<String>,
}

async fn save_key(
    State(app): State<Shared>,
    h: HeaderMap,
    Json(body): Json<SaveKeyReq>,
) -> Result<Response, Error> {
    let id = resolve_identity(&app, &h, true).await?;
    if let Err(st) = app.burst.check(id.owner_hash, "/api/keys") {
        let mut r = (StatusCode::TOO_MANY_REQUESTS, BURST_BLOCKED).into_response();
        attach_burst_headers(&mut r, &st);
        return Ok(r);
    }
    let provider = body.provider.trim();
    let secret = body.secret.trim();
    if !keys::valid_provider(provider) || secret.len() < 8 || secret.len() > 512 {
        return Err(INVALID);
    }
    if provider == "alumnx_mcp" && !mcp::valid_portal(secret) {
        return Err((
            StatusCode::BAD_REQUEST,
            "Alumnx MCP URL must start with https://api.alumnx.com/mcp/<id>",
        ));
    }
    let endpoint = body
        .endpoint_url
        .as_deref()
        .map(str::trim)
        .filter(|s| s.starts_with("https://"));
    let saved = keys::upsert_user_key(
        &app.db,
        &app.vault,
        &id.owner_hash,
        &id.owner_hex,
        id.auth_user.as_ref().map(|u| u.user_id.as_str()),
        provider,
        body.label.as_deref().unwrap_or("Default"),
        secret,
        endpoint,
    )
    .await
    .map_err(|e| match e {
        sqlx::Error::Protocol(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to protect the key. Please retry.",
        ),
        other => db_error(other),
    })?;
    emit_and_persist(
        &app, &id, "/api/keys", "POST", 200, 4, "aes256gcm-vault", provider, false, 0, 0, 0,
    )
    .await;
    Ok(Json(json!({ "saved": saved })).into_response())
}

async fn remove_key(
    State(app): State<Shared>,
    h: HeaderMap,
    Path(key_id): Path<Uuid>,
) -> Output {
    let id = resolve_identity(&app, &h, false).await?;
    let affected = keys::delete_user_key(&app.db, &id.owner_hash, &id.owner_hex, key_id)
        .await
        .map_err(db_error)?;
    if affected == 0 {
        return Err(MISSING);
    }
    Ok(Json(json!({ "deleted": true })))
}

async fn mcp_library(State(app): State<Shared>, h: HeaderMap) -> Output {
    let id = resolve_identity(&app, &h, true).await?;
    let secrets = keys::resolve_user_secrets(
        &app.db,
        &app.vault,
        &id.owner_hash,
        &id.owner_hex,
        &["alumnx_mcp", "context_dev"],
    )
    .await;
    let user_mcp = secrets.get("alumnx_mcp").cloned();
    let user_ctx = secrets.get("context_dev").cloned();
    Ok(Json(json!({
        "protocol": "MCP Streamable HTTP 2025-06-18",
        "servers": [
            {
                "id": "alumnx_jobs",
                "name": "Alumnx Jobs MCP Portal",
                "category": "Job Matching (Read-Only)",
                "host": "https://api.alumnx.com/mcp/<personal-id>",
                "configured": app.jobs.is_some() || user_mcp.is_some(),
                "source": if user_mcp.is_some() { "User Encrypted Vault" } else if app.jobs.is_some() { "Server Env" } else { "Not Configured" },
                "allowed_tools": ["search_jobs_by_resume", "search_jobs_by_keyword"],
                "blocked_tools": ["post_job"],
                "privacy": "Receives non-PII extracted skills/years/degrees only; host-pinned."
            },
            {
                "id": "exa_public",
                "name": "Exa Public Articles MCP",
                "category": "Official Public Content",
                "host": "https://mcp.exa.ai/mcp",
                "configured": true,
                "source": "Dedicated Public Route",
                "allowed_tools": ["web_search_advanced_exa"],
                "blocked_tools": [],
                "privacy": "Domain-pinned strictly to alumnx.com; zero private chat or résumé PII."
            },
            {
                "id": "context_dev",
                "name": "Context.dev Live Web MCP",
                "category": "Public Role & Market Context",
                "host": "https://mcp.context.dev/mcp",
                "configured": true,
                "source": if user_ctx.is_some() { "User Encrypted Vault" } else if app.context_dev_key.is_some() { "Server Env" } else { "Keyless / Add Vault Key" },
                "allowed_tools": ["search", "scrape", "answer", "map"],
                "blocked_tools": [],
                "privacy": "Receives PII-stripped public job titles only; zero chat or résumé data."
            }
        ]
    })))
}

#[derive(Deserialize)]
struct ProbeReq {
    server_id: String,
}

async fn mcp_probe(
    State(app): State<Shared>,
    h: HeaderMap,
    Json(body): Json<ProbeReq>,
) -> Result<Response, Error> {
    let id = resolve_identity(&app, &h, true).await?;
    let start = Instant::now();
    if let Err(st) = app.burst.check(id.owner_hash, "/api/mcp/probe") {
        app.monitor.emit(
            id.owner_hash,
            "/api/mcp/probe",
            "POST",
            429,
            start.elapsed().as_millis() as u64,
            "burst-limiter",
            &body.server_id,
            false,
            0,
            0,
            0,
        );
        let mut r = (StatusCode::TOO_MANY_REQUESTS, BURST_BLOCKED).into_response();
        attach_burst_headers(&mut r, &st);
        return Ok(r);
    }
    let res = match body.server_id.as_str() {
        "alumnx_jobs" => {
            let user_mcp = keys::resolve_user_secret(
                &app.db,
                &app.vault,
                &id.owner_hash,
                &id.owner_hex,
                "alumnx_mcp",
            )
            .await;
            match user_mcp.as_deref().or(app.jobs.as_deref()) {
                Some(url) => {
                    mcp::probe_server(
                        &app.http,
                        "Alumnx Jobs MCP",
                        url,
                        None,
                        Some(&["search_jobs_by_resume", "search_jobs_by_keyword"]),
                    )
                    .await
                }
                None => mcp::ProbeResult {
                    server: "Alumnx Jobs MCP".into(),
                    reachable: false,
                    protocol_version: None,
                    latency_ms: 0,
                    tools: vec![],
                    note: "Add your personal Alumnx MCP URL in Vault / Keys to probe live.".into(),
                },
            }
        }
        "exa_public" => {
            mcp::probe_server(
                &app.http,
                "Exa Public MCP",
                app.exa_url.as_deref().unwrap_or(mcp::DEFAULT_EXA),
                None,
                None,
            )
            .await
        }
        "context_dev" => {
            let user_ctx = keys::resolve_user_secret(
                &app.db,
                &app.vault,
                &id.owner_hash,
                &id.owner_hex,
                "context_dev",
            )
            .await;
            mcp::probe_server(
                &app.http,
                "Context.dev MCP",
                app.context_dev_url
                    .as_deref()
                    .unwrap_or(mcp::DEFAULT_CONTEXT_DEV),
                user_ctx.as_deref().or(app.context_dev_key.as_deref()),
                None,
            )
            .await
        }
        _ => return Err(INVALID),
    };
    emit_and_persist(
        &app,
        &id,
        "/api/mcp/probe",
        "POST",
        if res.reachable { 200 } else { 502 },
        res.latency_ms,
        "mcp-library",
        &body.server_id,
        false,
        0,
        0,
        0,
    )
    .await;
    Ok(Json(json!(res)).into_response())
}

async fn auth_config(State(app): State<Shared>) -> Output {
    Ok(Json(json!({
        "enabled": app.auth.enabled(),
        "provider": "Neon Auth (Managed Better Auth)",
        "methods": ["magic_link", "email_password", "google_oauth"],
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
) -> Result<Response, Error> {
    let start = Instant::now();
    let had_cookie = parse_cookie_uuid(&h).is_some();
    let id = resolve_identity(&app, &h, true).await?;
    if let Err(st) = app.burst.check(id.owner_hash, "/api/auth/magic-link") {
        app.monitor.emit(
            id.owner_hash,
            "/api/auth/magic-link",
            "POST",
            429,
            start.elapsed().as_millis() as u64,
            "burst-limiter",
            "magic-link",
            false,
            0,
            0,
            0,
        );
        let mut r = (StatusCode::TOO_MANY_REQUESTS, BURST_BLOCKED).into_response();
        attach_burst_headers(&mut r, &st);
        return Ok(r);
    }
    let email = body.email.trim().to_lowercase();
    if email.len() < 5 || email.len() > 254 || !email.contains('@') || !email.contains('.') {
        return Err(INVALID);
    }
    // Lane 1 BUG-5: the magic-link callbackURL must come from the configured
    // deployment origin when one exists — never from an unvalidated header.
    // protect() already rejects cross-origin POSTs, so Origin is only a
    // same-host fallback.
    let callback = app
        .allowed_origin
        .clone()
        .or_else(|| {
            h.get(header::ORIGIN)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "http://127.0.0.1:4318".into());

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

    let mut tx = begin_owner_tx(&app, &id.owner_hex).await?;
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

    let (status_code, payload) = match app.auth.send_magic_link(&app.http, &email, &callback).await {
        Ok(()) => (
            200u16,
            json!({
                "sent": true,
                "stored_encrypted": true,
                "message": "15-minute Magic Link sent via Neon Auth (auth@mail.myneon.app) and follow-up stored with AES-256-GCM encryption."
            }),
        ),
        Err(reason) => (
            200u16,
            json!({
                "sent": false,
                "stored_encrypted": true,
                "message": format!("Follow-up saved with AES-256-GCM encryption in Neon Postgres. Neon Auth dispatch note: {reason}")
            }),
        ),
    };
    emit_and_persist(
        &app,
        &id,
        "/api/auth/magic-link",
        "POST",
        status_code,
        start.elapsed().as_millis() as u64,
        "neon-auth",
        "magic-link",
        false,
        0,
        0,
        0,
    )
    .await;
    let mut resp = Json(payload).into_response();
    if !had_cookie {
        let cookie = format!(
            "alumnx_id={}; HttpOnly; Path=/; Max-Age=2592000; SameSite=Strict{}",
            id.cookie_uuid,
            if app.secure_cookie { "; Secure" } else { "" }
        );
        if let Ok(hv) = HeaderValue::from_str(&cookie) {
            resp.headers_mut().insert(header::SET_COOKIE, hv);
        }
    }
    Ok(resp)
}

#[derive(Deserialize)]
struct EmailPassReq {
    email: String,
    password: String,
    name: Option<String>,
}

async fn auth_email_signin(
    State(app): State<Shared>,
    h: HeaderMap,
    Json(body): Json<EmailPassReq>,
) -> Result<Response, Error> {
    let start = Instant::now();
    let id = resolve_identity(&app, &h, true).await?;
    if let Err(st) = app.burst.check(id.owner_hash, "/api/auth/email-signin") {
        let mut r = (StatusCode::TOO_MANY_REQUESTS, BURST_BLOCKED).into_response();
        attach_burst_headers(&mut r, &st);
        return Ok(r);
    }
    let origin = h
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("http://127.0.0.1:4318");
    let res = app
        .auth
        .email_password_call(&app.http, false, body.email.trim(), &body.password, None, origin)
        .await;
    emit_and_persist(
        &app,
        &id,
        "/api/auth/email-signin",
        "POST",
        if res.is_ok() { 200 } else { 401 },
        start.elapsed().as_millis() as u64,
        "neon-auth",
        "email-signin",
        false,
        0,
        0,
        0,
    )
    .await;
    match res {
        Ok(data) => Ok(Json(json!({ "ok": true, "user": data["user"], "jwt": data["jwt"] })).into_response()),
        Err(msg) => Ok(Json(json!({ "ok": false, "error": msg })).into_response()),
    }
}

async fn auth_email_signup(
    State(app): State<Shared>,
    h: HeaderMap,
    Json(body): Json<EmailPassReq>,
) -> Result<Response, Error> {
    let start = Instant::now();
    let id = resolve_identity(&app, &h, true).await?;
    if let Err(st) = app.burst.check(id.owner_hash, "/api/auth/email-signup") {
        let mut r = (StatusCode::TOO_MANY_REQUESTS, BURST_BLOCKED).into_response();
        attach_burst_headers(&mut r, &st);
        return Ok(r);
    }
    let origin = h
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("http://127.0.0.1:4318");
    let res = app
        .auth
        .email_password_call(
            &app.http,
            true,
            body.email.trim(),
            &body.password,
            body.name.as_deref(),
            origin,
        )
        .await;
    emit_and_persist(
        &app,
        &id,
        "/api/auth/email-signup",
        "POST",
        if res.is_ok() { 200 } else { 400 },
        start.elapsed().as_millis() as u64,
        "neon-auth",
        "email-signup",
        false,
        0,
        0,
        0,
    )
    .await;
    match res {
        Ok(data) => Ok(Json(json!({ "ok": true, "user": data["user"], "jwt": data["jwt"] })).into_response()),
        Err(msg) => Ok(Json(json!({ "ok": false, "error": msg })).into_response()),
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

async fn overview() -> axum::response::Html<&'static str> {
    axum::response::Html(include_str!("../docs/index.html"))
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
    // verify-full is the safe default for hosted Postgres; local Docker dev sets disable.
    let ssl_mode = match opt_var("DATABASE_SSL_MODE").as_deref().unwrap_or("verify-full") {
        "verify-full" => PgSslMode::VerifyFull,
        "verify-ca" => PgSslMode::VerifyCa,
        "require" => PgSslMode::Require,
        "prefer" => PgSslMode::Prefer,
        "disable" => PgSslMode::Disable,
        other => panic!(
            "Invalid DATABASE_SSL_MODE={other}: use verify-full, verify-ca, require, prefer or disable"
        ),
    };
    let opts = url
        .parse::<PgConnectOptions>()
        .expect("Invalid Postgres configuration")
        .ssl_mode(ssl_mode);
    let db = PgPoolOptions::new()
        .max_connections(6)
        .acquire_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(120))
        .max_lifetime(Duration::from_secs(600))
        .test_before_acquire(true)
        .connect_with(opts)
        .await
        .expect("Postgres unavailable");
    if migrate {
        sqlx::raw_sql(include_str!("../schema.sql"))
            .execute(&db)
            .await
            .expect("Migration failed");
        println!("Schema ready (AES-256-GCM turns, follow_ups, user_api_keys, api_events + FORCE RLS).");
        return;
    }

    // Converge any pre-existing database onto the fail-closed RLS posture.
    match ensure_rls(&db).await {
        Ok(()) => {
            println!("RLS verified: FORCE ROW LEVEL SECURITY + fail-closed owner policies on turns, follow_ups, user_api_keys, api_events.");
        }
        Err(e) => {
            eprintln!(
                "Refusing to start: could not enforce RLS — {}",
                e.as_database_error()
                    .and_then(|e| e.code())
                    .as_deref()
                    .unwrap_or("connection or DDL error")
            );
            std::process::exit(1);
        }
    }

    let http = reqwest::Client::builder()
        .user_agent("alumnx-fde/0.2")
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(6))
        .timeout(Duration::from_secs(26))
        .build()
        .unwrap();

    let gateway = opt_var("NEON_AI_GATEWAY_BASE_URL")
        .map(|u| u.trim_end_matches('/').to_string())
        .unwrap_or_default();
    if !gateway.is_empty() {
        assert!(
            gateway.starts_with("https://br-")
                && gateway.ends_with(".neon.tech")
                && gateway[8..]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-')),
            "Invalid Neon AI Gateway URL"
        );
    }
    let token = opt_var("NEON_AI_GATEWAY_TOKEN").unwrap_or_default();
    let inference = match opt_var("ALUMNX_INFERENCE").as_deref().unwrap_or("neon") {
        "neon" if !gateway.is_empty()
            && !token.is_empty()
            && agent::check_rates(&http, &gateway, &token).await =>
        {
            agent::Inference::Neon
        }
        "neon" => {
            eprintln!("Neon AI Gateway is not configured or its rates are not verified; using local lexical-kb-v1. Set NEON_AI_GATEWAY_BASE_URL + NEON_AI_GATEWAY_TOKEN, or ALUMNX_INFERENCE=local.");
            agent::Inference::Local
        }
        "gemini" => {
            if opt_var("GEMINI_API_KEY").is_none() {
                eprintln!("GEMINI_API_KEY is unset; the local lexical-kb-v1 fallback will answer.");
            }
            agent::Inference::Gemini
        }
        "local" => agent::Inference::Local,
        other => panic!("Unsupported ALUMNX_INFERENCE={other}: use neon, gemini or local"),
    };

    let enc_secret = opt_var("APP_ENCRYPTION_KEY").unwrap_or_else(|| {
        use base64::{engine::general_purpose::STANDARD, Engine};
        use rand::RngCore;
        let mut key = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut key);
        eprintln!("Warning: APP_ENCRYPTION_KEY unset — generated an ephemeral key for this process. Existing encrypted history will not decrypt after restart. Generate a stable key with `openssl rand -base64 32` and set APP_ENCRYPTION_KEY.");
        STANDARD.encode(key)
    });

    let addr: std::net::SocketAddr = env::var("LISTEN_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:4318".into())
        .parse()
        .expect("Invalid LISTEN_ADDR");

    let state = Arc::new(App {
        db,
        http,
        gateway,
        inference,
        token,
        gemini_key: if inference == agent::Inference::Gemini { opt_var("GEMINI_API_KEY") } else { None },
        gemini_model: opt_var("GEMINI_MODEL").filter(|id| id == agent::planned_model()).unwrap_or_else(|| agent::planned_model().into()),
        jobs: opt_var("ALUMNX_MCP_URL").filter(|url| mcp::valid_portal(url)),
        exa_url: opt_var("EXA_MCP_URL").filter(|u| u == mcp::DEFAULT_EXA),
        context_dev_url: opt_var("CONTEXT_DEV_MCP_URL").filter(|u| u == mcp::DEFAULT_CONTEXT_DEV),
        context_dev_key: opt_var("CONTEXT_DEV_API_KEY"),
        auth: auth::NeonAuth::new(opt_var("NEON_AUTH_BASE_URL"), opt_var("NEON_AUTH_JWKS_URL")),
        vault: crypto::Vault::from_secret(&enc_secret),
        limiter: ratelimit::RateLimiter::new(),
        burst: ratelimit::BurstLimiter::new(),
        monitor: monitor::Monitor::new(),
        allowed_origin: opt_var("ALLOWED_ORIGIN"),
        slots: Semaphore::new(8),
        secure_cookie: !addr.ip().is_loopback(),
    });

    let routes = Router::new()
        .route("/api/health", get(health))
        .route("/api/session", get(history))
        .route("/api/analytics", get(analytics))
        .route("/api/monitor/summary", get(monitor_summary))
        .route("/api/monitor/stream", get(monitor_stream))
        .route("/api/keys", get(list_keys).post(save_key).layer(DefaultBodyLimit::max(4096)))
        .route("/api/keys/{id}", delete(remove_key))
        .route("/api/mcp/library", get(mcp_library))
        .route("/api/mcp/probe", post(mcp_probe).layer(DefaultBodyLimit::max(1024)))
        .route("/api/auth/config", get(auth_config))
        .route("/api/auth/magic-link", post(auth_magic_link).layer(DefaultBodyLimit::max(2048)))
        .route("/api/auth/email-signin", post(auth_email_signin).layer(DefaultBodyLimit::max(2048)))
        .route("/api/auth/email-signup", post(auth_email_signup).layer(DefaultBodyLimit::max(2048)))
        .route("/api/chats/{thread}", get(conversation).delete(forget))
        .route("/api/chat", post(chat).layer(DefaultBodyLimit::max(8000)))
        .route("/api/resume", post(upload).layer(DefaultBodyLimit::max(4 * 1024 * 1024)))
        .route("/api/feedback/{id}", post(feedback).layer(DefaultBodyLimit::max(256)))
        .route("/", get(|| async { axum::response::Html(include_str!("../web/index.html")) }))
        .route("/app.css", get(|| async { ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], include_str!("../web/app.css")) }))
        .route("/app.js", get(|| async { ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], include_str!("../web/app.js")) }))
        .route("/auth-card.css", get(|| async { ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], include_str!("../web/auth-card.css")) }))
        .route("/auth-card.js", get(|| async { ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], include_str!("../web/auth-card.js")) }))
        .route("/auth/logo.png", get(|| async { ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=86400")], include_bytes!("../web/auth/logo.png").as_slice()) }))
        .route("/auth/plus-jakarta-sans-latin-500-normal.woff", get(|| async { ([(header::CONTENT_TYPE, "font/woff"), (header::CACHE_CONTROL, "public, max-age=86400")], include_bytes!("../web/auth/plus-jakarta-sans-latin-500-normal.woff").as_slice()) }))
        .route("/auth/plus-jakarta-sans-latin-700-normal.woff", get(|| async { ([(header::CONTENT_TYPE, "font/woff"), (header::CACHE_CONTROL, "public, max-age=86400")], include_bytes!("../web/auth/plus-jakarta-sans-latin-700-normal.woff").as_slice()) }))
        .route("/auth/plus-jakarta-sans-latin-800-normal.woff", get(|| async { ([(header::CONTENT_TYPE, "font/woff"), (header::CACHE_CONTROL, "public, max-age=86400")], include_bytes!("../web/auth/plus-jakarta-sans-latin-800-normal.woff").as_slice()) }))
        .route("/alumnx-loop.mp4", get(serve_auth_video))
        .route("/alumnx-icon.png", get(|| async { ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=86400")], include_bytes!("../web/alumnx-icon.png").as_slice()) }))
        .route("/favicon.ico", get(|| async { ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=86400")], include_bytes!("../web/alumnx-icon.png").as_slice()) }))
        .route("/pattern.svg", get(|| async { ([(header::CONTENT_TYPE, "image/svg+xml")], include_str!("../web/pattern.svg")) }))
        .route("/wow.css", get(|| async { ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], include_str!("../web/wow.css")) }))
        .route("/wow.js", get(|| async { ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], include_str!("../web/wow.js")) }))
        .route("/knowledge.json", get(|| async { ([(header::CONTENT_TYPE, "application/json; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=3600")], include_str!("../knowledge.json")) }))
        .route("/architecture", get(|| async { axum::response::Html(include_str!("../docs/architecture/agent-architecture.html")) }))
        .route("/overview", get(overview))
        .route("/index.html", get(overview))
        .route("/stack.html", get(|| async { axum::response::Html(include_str!("../docs/stack.html")) }))
        .route("/architecture/agent-architecture.html", get(|| async { axum::response::Redirect::temporary("/architecture") }))
        .route("/guide.css", get(|| async { ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], include_str!("../docs/guide.css")) }))
        .route("/agent-architecture.css", get(|| async { ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], include_str!("../docs/architecture/agent-architecture.css")) }))
        .route("/agent-architecture.js", get(|| async { ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], include_str!("../docs/architecture/agent-architecture.js")) }))
        .route("/setup.html", get(|| async { axum::response::Html(include_str!("../docs/setup.html")) }))
        .route("/contributing.html", get(|| async { axum::response::Html(include_str!("../docs/contributing.html")) }))
        .route("/EVAL_REPORT.html", get(|| async { axum::response::Html(include_str!("../docs/EVAL_REPORT.html")) }))
        .route("/SUBMISSION_ANSWERS.html", get(|| async { axum::response::Html(include_str!("../docs/SUBMISSION_ANSWERS.html")) }))
        .route("/DESIGN_REVIEW.html", get(|| async { axum::response::Html(include_str!("../docs/DESIGN_REVIEW.html")) }))
        .route("/architecture/agent-architecture.png", get(|| async { ([(header::CONTENT_TYPE, "image/png")], include_bytes!("../docs/architecture/agent-architecture.png").as_slice()) }))
        .route("/architecture/agent-architecture.svg", get(|| async { ([(header::CONTENT_TYPE, "image/svg+xml")], include_str!("../docs/architecture/agent-architecture.svg")) }))
        .route("/EVAL_REPORT.md", get(|| async { ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], include_str!("../docs/EVAL_REPORT.md")) }))
        .route("/SUBMISSION_ANSWERS.md", get(|| async { ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], include_str!("../docs/SUBMISSION_ANSWERS.md")) }))
        .layer(middleware::from_fn_with_state(state.clone(), protect))
        .with_state(state);

    let server = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Cannot bind LISTEN_ADDR");
    println!("Alumnx FDE Agent listening on http://{addr}");
    if let Err(e) = axum::serve(server, routes)
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        eprintln!("HTTP server exited with an error: {e}");
    }
    println!("Server shut down cleanly.");
}