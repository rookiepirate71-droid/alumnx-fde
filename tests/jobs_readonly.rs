//! Opt-in, read-only interface check. Never print payloads, credentials or URLs.
#[allow(dead_code)]
#[path = "../src/mcp.rs"]
mod mcp;
#[tokio::test]
#[ignore = "requires the participant's Alumnx connection"]
async fn live_jobs_readonly() {
    dotenvy::from_filename(".env").ok();
    let Ok(url) = std::env::var("ALUMNX_MCP_URL") else { panic!("Jobs MCP is not configured") };
    if !mcp::valid_portal(&url) {
        if let Ok(u) = reqwest::Url::parse(&url) {
            let host = match u.host_str() { Some("api.alumnx.com") => "official API", Some("alumnx.com" | "www.alumnx.com") => "official site", Some(h) if h.ends_with(".alumnx.com") => "other Alumnx subdomain", _ => "other host" };
            println!("Shape only: HTTPS={}, host={}, MCP prefix={}, prefix /api/mcp/={}, nonempty segments={}, trailing slash={}, query={}, fragment={}",u.scheme()=="https", host,u.path().starts_with("/mcp/"),u.path().starts_with("/api/mcp/"),u.path().split('/').filter(|i|!i.is_empty()).count(),u.path().ends_with('/'),u.query().is_some(),u.fragment().is_some());
        } else { println!("Not a URL; set only the portal's copied HTTPS address, not a JSON object or shell command."); }
        panic!("Jobs portal format not recognized; skipped network test");
    }
    let client = reqwest::Client::builder().user_agent("alumnx-fde/0.2").redirect(reqwest::redirect::Policy::none()).timeout(std::time::Duration::from_secs(25)).build().unwrap();
    let names = ["search_jobs_by_resume", "search_jobs_by_keyword"];
    let probe = mcp::probe_server(&client,"Alumnx Jobs MCP",&url,None,Some(&names)).await;
    println!("Jobs: reachable {}, allowed tools {}, {}ms",probe.reachable,probe.tools.len(),probe.latency_ms);
    assert!(probe.reachable && names.iter().all(|t|probe.tools.iter().any(|v|v==t)), "Jobs MCP did not return both search tools");
    for (query,is_resume) in [("Python",false),("Skills: Python, SQL, Docker, FastAPI and PostgreSQL. Experience: 3 years. Degree: B.Tech.",true)] {
        let result = mcp::job_search(&client,&url,query,is_resume).await.expect("search unavailable");
        let shape: Vec<&str> = result.as_object().into_iter().flat_map(|a| a.keys().map(String::as_str)).filter(|k|matches!(*k,"content"|"structuredContent"|"jobs"|"isError")).collect();
        let text=result["content"][0]["text"].as_str().unwrap_or("");
        println!("resume={is_resume}, shape={shape:?}, bytes={}, public links={}, JSON={}",text.len(),text.matches("https://").count(),serde_json::from_str::<serde_json::Value>(text).is_ok());
        assert!(result.get("content").is_some() || result.get("structuredContent").is_some());
    }
}
