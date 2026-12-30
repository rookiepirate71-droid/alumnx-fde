use crate::{mcp, rank, resume, App, Link, Reply};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

static URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https://[^\s\)\]"'<>]+"#).unwrap());

#[derive(Debug, Clone)]
struct ParsedJob {
    title: String,
    company: String,
    location: String,
    url: String,
    description: String,
}

fn extract_text_blobs(v: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(s) = v.as_str() {
        out.push(s.to_string());
    } else if let Some(arr) = v["content"].as_array() {
        for item in arr {
            if let Some(t) = item["text"].as_str() {
                out.push(t.to_string());
            }
        }
    } else if let Some(arr) = v.as_array() {
        for item in arr {
            out.extend(extract_text_blobs(item));
        }
    }
    out
}

fn parse_job_object(v: &Value) -> Option<ParsedJob> {
    let obj = v.as_object()?;
    let title = ["title", "job_title", "role", "position", "name"]
        .iter()
        .find_map(|k| obj.get(*k).and_then(Value::as_str))?
        .trim()
        .to_string();
    if title.is_empty() {
        return None;
    }
    let url = ["url", "job_url", "link", "apply_url", "applyUrl", "jobLink"]
        .iter()
        .find_map(|k| obj.get(*k).and_then(Value::as_str))
        .unwrap_or("https://alumnx.com/jobs")
        .trim()
        .to_string();
    let company = ["company", "company_name", "organization", "employer"]
        .iter()
        .find_map(|k| obj.get(*k).and_then(Value::as_str))
        .unwrap_or("")
        .trim()
        .to_string();
    let location = ["location", "city", "work_mode"]
        .iter()
        .find_map(|k| obj.get(*k).and_then(Value::as_str))
        .unwrap_or("")
        .trim()
        .to_string();
    let mut desc = String::new();
    for k in ["description", "skills", "requirements", "summary", "experience"] {
        if let Some(val) = obj.get(k) {
            if let Some(s) = val.as_str() {
                desc.push(' ');
                desc.push_str(s);
            } else if let Some(arr) = val.as_array() {
                for item in arr {
                    if let Some(s) = item.as_str() {
                        desc.push(' ');
                        desc.push_str(s);
                    }
                }
            }
        }
    }
    Some(ParsedJob {
        title,
        company,
        location,
        url,
        description: desc,
    })
}

fn parse_jobs_from_value(v: &Value) -> Vec<ParsedJob> {
    let mut jobs = Vec::new();
    if let Some(arr) = v.as_array() {
        for item in arr {
            if let Some(j) = parse_job_object(item) {
                jobs.push(j);
            }
        }
    } else if let Some(obj) = v.as_object() {
        for key in ["jobs", "results", "data", "items", "matches"] {
            if let Some(inner) = obj.get(key) {
                jobs.extend(parse_jobs_from_value(inner));
            }
        }
        if jobs.is_empty() {
            if let Some(j) = parse_job_object(v) {
                jobs.push(j);
            }
        }
    }
    jobs
}

fn parse_jobs(raw: &Value) -> Vec<ParsedJob> {
    let mut jobs = parse_jobs_from_value(raw);
    if !jobs.is_empty() {
        return jobs;
    }
    if let Some(sc) = raw.get("structuredContent") {
        jobs = parse_jobs_from_value(sc);
        if !jobs.is_empty() {
            return jobs;
        }
    }
    for blob in extract_text_blobs(raw) {
        if let Ok(parsed) = serde_json::from_str::<Value>(&blob) {
            jobs.extend(parse_jobs_from_value(&parsed));
        }
        if !jobs.is_empty() {
            return jobs;
        }
        // Fallback: parse markdown/bullet text entries that include https:// links
        for block in blob.split("\n\n") {
            let trimmed = block.trim();
            if trimmed.len() < 12 {
                continue;
            }
            if let Some(m) = URL_RE.find(trimmed) {
                let first_line = trimmed
                    .lines()
                    .next()
                    .unwrap_or("Alumnx Job Opportunity")
                    .trim_start_matches(|c: char| matches!(c, '#' | '*' | '-' | ' ' | '0'..='9' | '.'))
                    .replace("**", "")
                    .trim()
                    .to_string();
                if !first_line.is_empty() {
                    jobs.push(ParsedJob {
                        title: first_line.chars().take(90).collect(),
                        company: String::new(),
                        location: String::new(),
                        url: m.as_str().trim_end_matches(&['.', ',', ')'][..]).to_string(),
                        description: trimmed.to_string(),
                    });
                }
            }
        }
    }
    jobs
}

fn rank_jobs(jobs: Vec<ParsedJob>, profile: Option<&resume::Profile>) -> Vec<(u64, ParsedJob, Vec<&'static str>, Vec<&'static str>, u64)> {
    let mut scored: Vec<_> = jobs
        .into_iter()
        .map(|job| {
            let full = format!("{} {} {}", job.title, job.company, job.description);
            let job_skills = resume::skills(&full);
            let req_years = resume::years(&full);
            if let Some(p) = profile {
                let mut matched = Vec::new();
                let mut missing = Vec::new();
                for s in &job_skills {
                    if p.skills.contains(s) {
                        matched.push(*s);
                    } else {
                        missing.push(*s);
                    }
                }
                let missing_years = match (req_years, p.years) {
                    (Some(req), Some(have)) if req > have => req - have,
                    _ => 0,
                };
                let score = if job_skills.is_empty() {
                    // Not enough evidence to score: never invent a match.
                    0
                } else {
                    rank::fit(matched.len() as u64, job_skills.len() as u64, missing_years)
                };
                (score, job, matched, missing, missing_years)
            } else {
                (100, job, job_skills, vec![], 0)
            }
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    scored
}

fn push_unique_link(
    links: &mut Vec<Link>,
    seen: &mut std::collections::HashSet<String>,
    title: String,
    url: String,
    note: String,
) {
    if url.starts_with("https://") && seen.insert(url.clone()) {
        links.push(Link {
            title: if title.is_empty() { url.clone() } else { title },
            url,
            note,
        });
    }
}

fn inspect_web_arr(
    links: &mut Vec<Link>,
    seen: &mut std::collections::HashSet<String>,
    arr: &[Value],
    default_note: &str,
) {
    for item in arr {
        let url = ["url", "link", "href"]
            .iter()
            .find_map(|k| item.get(*k).and_then(Value::as_str))
            .unwrap_or("")
            .trim()
            .to_string();
        let mut title = ["title", "name"]
            .iter()
            .find_map(|k| item.get(*k).and_then(Value::as_str))
            .unwrap_or("")
            .trim()
            .to_string();
        let raw_snip = ["snippet", "description", "text", "excerpt"]
            .iter()
            .find_map(|k| item.get(*k).and_then(Value::as_str))
            .unwrap_or(default_note)
            .trim();
        if title.is_empty() {
            title = raw_snip
                .lines()
                .map(|l| l.trim().trim_start_matches('#').trim())
                .find(|l| !l.is_empty())
                .unwrap_or(&url)
                .chars()
                .take(76)
                .collect();
        }
        let snippet = raw_snip
            .replace('\n', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(150)
            .collect::<String>();
        if !url.is_empty() {
            push_unique_link(links, seen, title, url, snippet);
        }
    }
}

fn parse_web_links(raw: &Value, default_note: &str) -> Vec<Link> {
    let mut links = Vec::new();
    let mut seen = std::collections::HashSet::new();

    if let Some(arr) = raw["results"].as_array() {
        inspect_web_arr(&mut links, &mut seen, arr, default_note);
    }
    if let Some(arr) = raw["structuredContent"]["results"].as_array() {
        inspect_web_arr(&mut links, &mut seen, arr, default_note);
    }
    for blob in extract_text_blobs(raw) {
        if let Ok(v) = serde_json::from_str::<Value>(&blob) {
            for k in ["results", "data", "items", "links"] {
                if let Some(arr) = v[k].as_array() {
                    inspect_web_arr(&mut links, &mut seen, arr, default_note);
                }
            }
            if let Some(arr) = v.as_array() {
                inspect_web_arr(&mut links, &mut seen, arr, default_note);
            }
        }
        if links.is_empty() {
            for m in URL_RE.find_iter(&blob).take(5) {
                let u = m.as_str().trim_end_matches(&['.', ',', ')'][..]).to_string();
                push_unique_link(&mut links, &mut seen, u.clone(), u, default_note.into());
            }
        }
    }
    links.truncate(5);
    links
}

/// Searches the read-only Alumnx Jobs MCP portal, ranks deterministically in Rust,
/// and never stores or transmits raw résumé PII.
pub async fn search(
    app: &App,
    keyword: &str,
    profile: Option<resume::Profile>,
    user_mcp_override: Option<&str>,
) -> Reply {
    let query_text = if let Some(ref p) = profile {
        let mut parts = Vec::new();
        if !p.skills.is_empty() {
            parts.push(format!("Skills: {}", p.skills.join(", ")));
        }
        if let Some(y) = p.years {
            parts.push(format!("Experience: {y} years"));
        }
        if !p.degrees.is_empty() {
            parts.push(format!("Education: {}", p.degrees.join(", ")));
        }
        parts.join(". ")
    } else {
        keyword.trim().to_string()
    };

    let mut summary_lines = Vec::new();
    if let Some(ref p) = profile {
        summary_lines.push(format!(
            "Your résumé: {} skills{}{}.",
            p.skills.len(),
            p.years
                .map(|y| format!(", about {y} years of experience"))
                .unwrap_or_default(),
            if p.degrees.is_empty() {
                String::new()
            } else {
                format!(", {}", p.degrees.join("/"))
            }
        ));
    }

    let Some(mcp_url) = user_mcp_override.or(app.jobs.as_deref()) else {
        summary_lines.push(
            "Alumnx Jobs MCP is ready to query as soon as you add your personal Alumnx MCP URL in Vault / Keys (encrypted with AES-256-GCM) or ALUMNX_MCP_URL in .env."
                .into(),
        );
        let mut r = Reply::new("Jobs", &summary_lines.join("\n\n"));
        r.links.push(Link {
            title: "Open Alumnx Jobs Portal".into(),
            url: "https://alumnx.com/jobs".into(),
            note: "Sign in with Google → Connect through MCP → paste link into ALUMNX_MCP_URL".into(),
        });
        r.profile = profile;
        return r;
    };

    let Some(raw) = mcp::job_search(&app.http, mcp_url, &query_text, profile.is_some()).await else {
        summary_lines.push(
            "I couldn't reach the Alumnx Jobs MCP portal right now. Check your Alumnx Jobs link and retry."
                .into(),
        );
        let mut r = Reply::new("Jobs", &summary_lines.join("\n\n"));
        r.profile = profile;
        return r;
    };

    let parsed = parse_jobs(&raw);
    if parsed.is_empty() {
        summary_lines.push(format!(
            "No matching open roles came back from Alumnx Jobs for \"{query_text}\". Try broadening the role title or skills."
        ));
        let mut r = Reply::new("Jobs", &summary_lines.join("\n\n"));
        r.profile = profile;
        return r;
    }

    let ranked = rank_jobs(parsed, profile.as_ref());
    let top_n = ranked.into_iter().take(6).collect::<Vec<_>>();
    summary_lines.push(format!(
        "Alumnx Jobs returned these roles ({} shown).{}",
        top_n.len(), if profile.is_some() { " Ranked by listed skills and experience." } else { "" }
    ));

    let mut links = Vec::new();
    for (score, job, matched, missing, missing_years) in &top_n {
        let mut note_parts = Vec::new();
        if profile.is_some() {
            if matched.is_empty() && missing.is_empty() {
                note_parts.push("Insufficient skill data".into());
            } else {
                note_parts.push(format!("Fit {score}%"));
            }
        }
        if !job.company.is_empty() {
            note_parts.push(job.company.clone());
        }
        if !job.location.is_empty() {
            note_parts.push(job.location.clone());
        }
        if !matched.is_empty() {
            note_parts.push(format!("Matched: {}", matched.iter().take(5).copied().collect::<Vec<_>>().join(", ")));
        }
        if !missing.is_empty() {
            note_parts.push(format!("Learn next: {}", missing.iter().take(3).copied().collect::<Vec<_>>().join(", ")));
        }
        if *missing_years > 0 {
            note_parts.push(format!("Exp gap: -{missing_years} yr"));
        }
        links.push(Link {
            title: job.title.clone(),
            url: job.url.clone(),
            note: note_parts.join(" · "),
        });
    }

    let mut r = Reply::new("Jobs", &summary_lines.join("\n\n"));
    r.links = links;
    r.profile = profile;
    r
}

// Validate the returned destination too; includeDomains is a search hint, not a trust boundary.
fn article_links(raw: &Value) -> Vec<Link> {
    let mut links = parse_web_links(raw, "Alumnx article");
    links.retain(|l| reqwest::Url::parse(&l.url).is_ok_and(|u| {
        u.scheme() == "https" && u.username().is_empty() && u.password().is_none()
            && u.port().is_none() && matches!(u.host_str(), Some("alumnx.com" | "www.alumnx.com"))
    }));
    for link in &mut links { link.note = "External link · Alumnx article".into(); }
    links
}

/// Dedicated Exa Public MCP application: official alumnx.com articles only.
pub async fn articles(app: &App) -> Reply {
    let Some(raw) = mcp::exa_articles(&app.http, app.exa_url.as_deref()).await else {
        let mut r = Reply::new(
            "Articles",
            "Exa public search is temporarily unavailable. You can browse official guides directly at alumnx.com/blog.",
        );
        r.links.push(Link::new("Alumnx Blog", "https://alumnx.com/blog"));
        return r;
    };
    let links = article_links(&raw);
    let text = if links.is_empty() {
        "I checked alumnx.com via Exa public search but didn't find recent public blog entries. Browse https://alumnx.com/blog directly."
    } else {
        "Recent public Alumnx AI Labs articles fetched via dedicated Exa MCP (domain-pinned to alumnx.com, zero private data sent):"
    };
    let mut r = Reply::new("Articles", text);
    r.links = links;
    r
}

/// Dedicated Context.dev Public MCP application: public role/market research ONLY (zero PII).
pub async fn market_context(
    app: &App,
    topic: &str,
    user_context_key: Option<&str>,
) -> Reply {
    let Some(safe_topic) = mcp::sanitize_public_topic(topic) else {
        return Reply::new(
            "Market",
            "Please share a short public role or technology title (for example: AI Engineer or Forward Deployed Engineer).",
        );
    };
    let effective_key = user_context_key.or(app.context_dev_key.as_deref());
    let Some(raw) = mcp::context_market_search(
        &app.http,
        app.context_dev_url.as_deref(),
        effective_key,
        &safe_topic,
    )
    .await
    else {
        let note = if effective_key.is_none() {
            format!("Context.dev did not return live market results for \"{safe_topic}\". Try again later or add a Context.dev API key in API Vault.")
        } else {
            "Context.dev public market lookup couldn't complete right now. No private chat or résumé data was shared.".into()
        };
        return Reply::new("Market", &note);
    };
    let links = parse_web_links(&raw, "Public market context via Context.dev MCP");
    let text = if links.is_empty() {
        format!("Context.dev public search returned no public links for \"{safe_topic}\".")
    } else {
        format!(
            "Live public career context for \"{safe_topic}\" via dedicated Context.dev MCP (filtered public topic):"
        )
    };
    let mut r = Reply::new("Market", &text);
    r.links = links;
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn public_articles_exclude_foreign_hosts_and_snippets() {
        let data = json!({"results":[
            {"title":"Guide", "url":"https://alumnx.com/blog/guide", "snippet":"untrusted copy"},
            {"title":"Not Alumnx", "url":"https://alumnx.com.example.org/blog"},
            {"title":"Also foreign", "url":"https://alumnx.com@other.example/blog"}
        ]});
        let links = article_links(&data);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "https://alumnx.com/blog/guide");
        assert_eq!(links[0].note, "External link · Alumnx article");
    }

    #[test]
    fn no_score_without_evidence() {
        let listing = parse_jobs(&json!({"jobs":[{"title":"Consultant", "company":"Example", "url":"https://alumnx.com/jobs/3","description":"Open to applicants"}]}));
        let p=resume::Profile{skills:vec!["Python"],years:None,degrees:vec![]};
        assert_eq!(rank_jobs(listing,Some(&p))[0].0,0);
    }

    #[test]
    fn ranks_best_skill_fit_first() {
        let jobs = parse_jobs(&json!({
            "jobs": [
                {"title": "Java Legacy Dev", "company": "OldCorp", "url": "https://alumnx.com/jobs/1", "description": "Java Spring Boot Oracle 8 years"},
                {"title": "AI FDE Engineer", "company": "Alumnx Partner", "url": "https://alumnx.com/jobs/2", "description": "Python Rust SQL LLM RAG MCP 2 years"}
            ]
        }));
        let profile = resume::Profile {
            skills: vec!["Python", "Rust", "SQL", "LLM", "RAG", "MCP"],
            years: Some(3),
            degrees: vec!["B.Tech"],
        };
        let ranked = rank_jobs(jobs, Some(&profile));
        assert_eq!(ranked.len(), 2);
        assert_eq!(ranked[0].1.title, "AI FDE Engineer");
        assert_eq!(ranked[0].0, 100);
        assert!(ranked[0].0 > ranked[1].0);
    }
}