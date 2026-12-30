use reqwest::{Client, Url};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Instant;

pub const DEFAULT_EXA: &str = "https://mcp.exa.ai/mcp?tools=web_search_advanced_exa";
pub const DEFAULT_CONTEXT_DEV: &str = "https://mcp.context.dev/mcp";
const VERSION: &str = "2025-06-18";

#[derive(Debug, Serialize)]
pub struct ProbeResult {
    pub server: String,
    pub reachable: bool,
    pub protocol_version: Option<String>,
    pub latency_ms: u64,
    pub tools: Vec<String>,
    pub note: String,
}

struct Connection<'a> {
    http: &'a Client,
    url: &'a str,
    bearer: Option<&'a str>,
    session: Option<String>,
    version: String,
}

fn decode(body: &[u8], id: u64) -> Option<Value> {
    let response = |v: Value| {
        if v["id"] == id && v["error"].is_null() && v["result"]["isError"] != true {
            v.get("result").cloned()
        } else {
            None
        }
    };
    if let Ok(v) = serde_json::from_slice(body) {
        return response(v);
    }
    let s = std::str::from_utf8(body).ok()?;
    s.replace("\r\n", "\n").split("\n\n").find_map(|event| {
        let data = event
            .lines()
            .filter_map(|l| l.strip_prefix("data:"))
            .map(str::trim_start)
            .collect::<Vec<_>>()
            .join("\n");
        response(serde_json::from_str(&data).ok()?)
    })
}

impl<'a> Connection<'a> {
    async fn send(&mut self, id: u64, method: &str, params: Value) -> Option<Value> {
        let mut body = json!({"jsonrpc": "2.0", "method": method, "params": params});
        if id != 0 {
            body["id"] = json!(id);
        }
        let mut req = self
            .http
            .post(self.url)
            .header("accept", "application/json, text/event-stream")
            .json(&body);
        if let Some(tok) = self.bearer {
            req = req.bearer_auth(tok);
        }
        if id != 1 {
            req = req.header("mcp-protocol-version", &self.version);
        }
        if let Some(s) = &self.session {
            req = req.header("mcp-session-id", s);
        }
        let trace = cfg!(test) && std::env::var_os("ALUMNX_TEST_TRACE").is_some();
        let mut resp = req.send().await.map_err(|e| {
            if trace { eprintln!("MCP {method}: timeout={} connect={}",e.is_timeout(),e.is_connect()); }
        }).ok()?;
        if trace { eprintln!("MCP {method}: HTTP {}",resp.status().as_u16()); }
        if !resp.status().is_success() {
            return None;
        }
        if id == 0 {
            return Some(Value::Null);
        }
        if id == 1 {
            self.session = resp
                .headers()
                .get("mcp-session-id")
                .and_then(|h| h.to_str().ok())
                .map(str::to_owned);
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = resp.chunk().await.ok()? {
            if bytes.len() + chunk.len() > 1_500_000 {
                return None;
            }
            bytes.extend_from_slice(&chunk);
            if bytes.ends_with(b"\n\n") || bytes.ends_with(b"\r\n\r\n") {
                if let Some(data) = decode(&bytes, id) {
                    return Some(data);
                }
            }
        }
        let parsed = decode(&bytes,id);
        if trace && parsed.is_none() {
            let v=serde_json::from_slice::<Value>(&bytes).unwrap_or_default();
            eprintln!("MCP {method} no result; rpc error={:?} size={}",v["error"]["code"].as_i64(),bytes.len());
        }
        parsed
    }

    async fn open(http: &'a Client, url: &'a str, bearer: Option<&'a str>) -> Option<Self> {
        let mut c = Self {
            http,
            url,
            bearer,
            session: None,
            version: VERSION.into(),
        };
        let init = c
            .send(
                1,
                "initialize",
                json!({
                    "protocolVersion": VERSION,
                    "capabilities": {},
                    "clientInfo": {"name": "alumnx-fde", "version": env!("CARGO_PKG_VERSION")}
                }),
            )
            .await?;
        let version = init["protocolVersion"].as_str()?;
        if cfg!(test) && version.len()==10 && version.bytes().all(|b|b.is_ascii_digit() || b==b'-') { eprintln!("negotiated MCP {version}"); }
        if !(matches!(version, "2025-03-26" | "2025-06-18" | "2025-11-25")
            || (version == "2024-11-05" && valid_portal(url))) {
            return None;
        }
        c.version = version.into();
        c.send(0, "notifications/initialized", json!({})).await?;
        Some(c)
    }
}

pub fn valid_portal(url: &str) -> bool {
    let Ok(u) = Url::parse(url) else { return false };
    u.scheme() == "https"
        && u.host_str() == Some("api.alumnx.com")
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
        && url.starts_with("https://api.alumnx.com/mcp/")
        && u.path().strip_prefix("/mcp/").is_some_and(|tail| {
            matches!(tail.split('/').count(), 1 | 3) && tail.split('/').all(|segment|
                !segment.is_empty() && segment.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b)))
        })
        && !url.contains("/../") && !url.contains("/./") && !url.contains('\\')
        && u.query().is_none() && u.fragment().is_none()
}

pub fn sanitize_public_topic(raw: &str) -> Option<String> {
    // Count across separators before token trimming: phone fragments may be short.
    let many_digits = raw.chars().filter(|c| c.is_numeric()).take(6).count() == 6;
    let cleaned = raw
        .split_whitespace()
        .filter(|w| {
            let low = w.to_lowercase();
            !low.contains('@')
                && !low.starts_with("http://")
                && !low.starts_with("https://")
                && !low.contains("://")
                && !(many_digits && w.chars().any(char::is_numeric))
        })
        .map(|w| {
            w.chars()
                .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '+' | '#' | '.' | '/'))
                .collect::<String>()
        })
        .filter(|w| !w.is_empty())
        .take(8)
        .collect::<Vec<_>>()
        .join(" ");
    let trimmed = cleaned.trim();
    if trimmed.len() < 2 || trimmed.len() > 64 {
        return None;
    }
    Some(trimmed.to_string())
}

/// Live MCP Library probe: performs initialize + tools/list without exposing secrets.
pub async fn probe_server(
    http: &Client,
    name: &str,
    url: &str,
    bearer: Option<&str>,
    read_only_filter: Option<&[&str]>,
) -> ProbeResult {
    let start = Instant::now();
    let Some(mut conn) = Connection::open(http, url, bearer).await else {
        return ProbeResult {
            server: name.to_string(),
            reachable: false,
            protocol_version: None,
            latency_ms: start.elapsed().as_millis() as u64,
            tools: vec![],
            note: "Handshake failed or endpoint unreachable.".into(),
        };
    };
    let ver = conn.version.clone();
    let list = conn.send(2, "tools/list", json!({})).await;
    let tools: Vec<String> = list
        .as_ref()
        .and_then(|v| v["tools"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|t| t["name"].as_str().map(str::to_owned))
        .filter(|t| {
            read_only_filter
                .map(|allow| allow.contains(&t.as_str()))
                .unwrap_or(true)
        })
        .collect();
    ProbeResult {
        server: name.to_string(),
        reachable: list.is_some() && read_only_filter.is_none_or(|allow| allow.iter().all(|n| tools.iter().any(|t| t==n))),
        protocol_version: Some(ver),
        latency_ms: start.elapsed().as_millis() as u64,
        tools,
        note: "Streamable HTTP MCP handshake & tool schema verified.".into(),
    }
}

pub async fn job_search(http: &Client, url: &str, query: &str, resume: bool) -> Option<Value> {
    if !valid_portal(url) {
        return None;
    }
    let (name, fields): (&str, &[&str]) = if resume {
        (
            "search_jobs_by_resume",
            &["resume_text", "resumeText", "resume", "text", "resume_content"],
        )
    } else {
        (
            "search_jobs_by_keyword",
            &["keyword", "query", "keywords", "search_term"],
        )
    };
    let mut conn = Connection::open(http, url, None).await?;
    let list = conn.send(2, "tools/list", json!({})).await?;
    let schema = &list["tools"]
        .as_array()?
        .iter()
        .find(|t| t["name"] == name)?["inputSchema"]["properties"];
    let field = fields.iter().find(|k| schema[**k]["type"] == "string")?;
    conn.send(3, "tools/call", json!({"name": name, "arguments": {(*field): query}}))
        .await
}

pub async fn exa_articles(http: &Client, exa_url: Option<&str>) -> Option<Value> {
    let url = exa_url.unwrap_or(DEFAULT_EXA);
    let mut conn = Connection::open(http, url, None).await?;
    conn.send(
        2,
        "tools/call",
        json!({
            "name": "web_search_advanced_exa",
            "arguments": {
                "query": "Alumnx AI Labs blog applied AI engineering FDE workshops",
                "includeDomains": ["alumnx.com"],
                "numResults": 5,
                "type": "auto"
            }
        }),
    )
    .await
}

pub async fn context_market_search(
    http: &Client,
    context_url: Option<&str>,
    api_key: Option<&str>,
    topic: &str,
) -> Option<Value> {
    let safe_topic = sanitize_public_topic(topic)?;
    let url = context_url.unwrap_or(DEFAULT_CONTEXT_DEV);
    let mut conn = Connection::open(http, url, api_key).await?;
    let list = conn.send(2, "tools/list", json!({})).await?;
    let tools = list["tools"].as_array()?;
    let tool = tools
        .iter()
        .find(|t| matches!(t["name"].as_str(), Some("search" | "web-search")))?;
    let tool_name = tool["name"].as_str()?;
    let props = &tool["inputSchema"]["properties"];
    let query_field = ["query", "q", "search_query"]
        .into_iter()
        .find(|k| props[*k].is_object())
        .unwrap_or("query");
    let mut args = json!({
        query_field: format!("{safe_topic} AI engineering skills hiring expectations 2026 2027")
    });
    if props["limit"].is_object() {
        args["limit"] = json!(4);
    } else if props["max_results"].is_object() {
        args["max_results"] = json!(4);
    }
    conn.send(3, "tools/call", json!({"name": tool_name, "arguments": args}))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_private_portal_host() {
        assert!(valid_portal("https://api.alumnx.com/mcp/example"));
        assert!(valid_portal("https://api.alumnx.com/mcp/jobs/participant/example"));
        for u in [
            "http://api.alumnx.com/mcp/example",
            "https://api.alumnx.com.other.test/mcp/test",
            "https://any@api.alumnx.com/mcp/name",
            "https://api.alumnx.com/mcp/",
            "https://api.alumnx.com/mcp/example?redirect=other",
            "https://api.alumnx.com/mcp/a//b",
            "https://api.alumnx.com/mcp/a/%2F/other",
        ] {
            assert!(!valid_portal(u));
        }
    }

    #[test]
    fn reads_only_matching_response() {
        let stream =
            b"data: {\"method\":\"notify\"}\r\n\r\ndata: {\"id\":2,\"result\":{\"tools\":[]}}\r\n\r\n";
        assert_eq!(decode(stream, 2), Some(json!({"tools": []})));
        assert!(decode(stream, 1).is_none());
        assert!(decode(br#"{"id":2,"result":{"isError":true}}"#, 2).is_none());
    }

    #[test]
    fn strips_pii_from_public_context_topics() {
        let out = sanitize_public_topic("AI Engineer alice@example.com +919****3210 https://evil.test");
        assert_eq!(out.as_deref(), Some("AI Engineer"));
    }
}