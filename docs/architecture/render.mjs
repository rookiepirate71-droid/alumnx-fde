import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const icons = JSON.parse(fs.readFileSync(path.join(__dirname, "icons.json"), "utf8"));

function brandSvg(id, color, size = 18, x = 0, y = 0) {
  const item = icons[id];
  if (!item) return "";
  return `<svg x="${x}" y="${y}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="#${color}"><path d="${item.path}"/></svg>`;
}

function userIcon(x, y, size = 18) {
  return `<svg x="${x}" y="${y}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="#111111" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/></svg>`;
}

function shieldLockIcon(x, y, size = 18) {
  return `<svg x="${x}" y="${y}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="#0F766E" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><rect x="9" y="10.5" width="6" height="4.8" rx="1" fill="#0F766E" stroke="none"/><path d="M10.2 10.5V9a1.8 1.8 0 0 1 3.6 0v1.5" stroke="#0F766E" stroke-width="1.8"/></svg>`;
}

function mailAuthIcon(x, y, size = 18) {
  return `<svg x="${x}" y="${y}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="#111111" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="2.5" y="4.5" width="19" height="15" rx="2"/><path d="m3.5 6 8.5 6.5L20.5 6"/><circle cx="18.2" cy="17.2" r="3.6" fill="#00C982" stroke="#ffffff" stroke-width="1.2"/></svg>`;
}

function chartIcon(x, y, size = 18) {
  return `<svg x="${x}" y="${y}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="3" y1="20" x2="21" y2="20" stroke="#111111"/><rect x="5" y="11" width="3.5" height="9" rx="0.8" fill="#2563EB" stroke="none"/><rect x="10.25" y="6" width="3.5" height="14" rx="0.8" fill="#16A34A" stroke="none"/><rect x="15.5" y="9" width="3.5" height="11" rx="0.8" fill="#111111" stroke="none"/></svg>`;
}

function pdfDocxIcon(x, y, size = 18) {
  return `<svg x="${x}" y="${y}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none"><path d="M5 2h9l5 5v15a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1z" stroke="#111111" stroke-width="1.8"/><path d="M14 2v5h5" stroke="#111111" stroke-width="1.8"/><rect x="1.5" y="11" width="11" height="7" rx="1.4" fill="#DC2626"/><text x="7" y="16.1" text-anchor="middle" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="4.7" font-weight="800" fill="#ffffff">PDF</text><rect x="13" y="11" width="9.8" height="7" rx="1.4" fill="#2B579A"/><text x="17.9" y="16.1" text-anchor="middle" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="4.5" font-weight="800" fill="#ffffff">DOC</text></svg>`;
}

function ledgerIcon(x, y, size = 18) {
  return `<svg x="${x}" y="${y}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2.5" stroke="#111111"/><line x1="3" y1="9" x2="21" y2="9" stroke="#111111"/><line x1="9" y1="9" x2="9" y2="21" stroke="#111111"/><circle cx="15" cy="15" r="2.7" stroke="#16A34A"/><path d="M15 13.7v2.6" stroke="#16A34A"/></svg>`;
}

function exaMarkIcon(x, y, size = 18) {
  return `<svg x="${x}" y="${y}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none"><rect x="1.5" y="1.5" width="21" height="21" rx="4.5" fill="#1F40ED"/><path d="M6.8 7h10.4v2.3H9.5v2.3h6.4v2.2H9.5v2.4h7.9V18.5H6.8V7z" fill="#ffffff"/></svg>`;
}

function contextDevIcon(x, y, size = 18) {
  return `<svg x="${x}" y="${y}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="9.5" stroke="#0284C7" stroke-width="2"/><line x1="2.5" y1="12" x2="21.5" y2="12" stroke="#0284C7" stroke-width="1.7"/><path d="M12 2.5a14.5 14.5 0 0 1 0 19 14.5 14.5 0 0 1 0-19z" stroke="#0284C7" stroke-width="1.7"/><circle cx="18.2" cy="6.2" r="3" fill="#0D9488" stroke="#ffffff" stroke-width="1.2"/></svg>`;
}

function escapeXml(str) {
  return String(str)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function iconBox(x, y, content) {
  return `
    <rect x="${x}" y="${y}" width="28" height="28" rx="5" fill="#ffffff" stroke="#d4d4d8" stroke-width="1"/>
    ${content}
  `;
}

// Structured interactive metadata for every node & flow step
const INSPECTOR_DATA = {
  "node-user": {
    kind: "Client Actor",
    title: "User / Candidate",
    file: "Browser SPA · Zero Login Wall",
    scopes: ["all", "chat", "resume", "auth", "analytics", "public"],
    summary: "Interacts through a responsive WhatsApp-style web app without a mandatory login wall; optional Neon Auth sign-in unlocks cross-device sync and email follow-ups.",
    privacy: "HTTPS TLS 1.3 in transit; zero third-party ad trackers; optional email identity stored only in Neon Auth if explicitly opted in.",
    citations: ["[2] Participant Guide — General Requirements"],
  },
  "node-ui": {
    kind: "Scope 1, 2 & 3 Frontend",
    title: "WhatsApp-Style Web UI",
    file: "web/index.html · web/app.js · web/app.css",
    scopes: ["all", "chat", "resume", "auth", "analytics"],
    summary: "Replicates a clean WhatsApp chat interface with persistent multi-turn thread history, inline PDF/DOCX resume upload, grounded KB citation links, and explicit per-message ratings (Happy / Neutral / Unhappy).",
    privacy: "Same-origin X-Alumnx CSRF header, strict CSP (default-src 'self', frame-ancestors 'none'), no sensitive secrets in browser storage.",
    citations: ["[1] Alumnx Knowledge Base", "[2] Participant Guide — Scopes 1–3"],
  },
  "node-neon-auth": {
    kind: "Identity & Email Follow-Ups",
    title: "Neon Auth (Managed Better Auth)",
    file: "src/auth.rs · neon_auth.\"user\" + jwks (br-wispy-queen-br98p6oe)",
    scopes: ["all", "auth"],
    summary: "Provisioned Managed Better Auth on Neon Postgres 18 with Email OTP, 15-minute Magic Links (shared SMTP auth@mail.myneon.app), Google OAuth, and EdDSA (Ed25519) JWKS verification in src/auth.rs. Powers optional email follow-ups (/api/auth/magic-link) and cross-device sync while keeping anonymous guest mode frictionless.",
    privacy: "JWT verified via EdDSA JWKS (ed25519-dalek); follow-up emails and topics encrypted with AES-256-GCM (email_enc, topic_enc) inside follow_ups with Postgres RLS.",
    citations: ["[4] Neon Auth (Managed Better Auth) — Live Endpoint"],
  },
  "node-dashboard": {
    kind: "Scope 3 Analytics UI",
    title: "Live Analytics Dashboard",
    file: "GET /api/analytics · web/app.js",
    scopes: ["all", "analytics"],
    summary: "Monitors question categories, latency, per-query & per-conversation input/output tokens and estimated USD cost, and strictly separates Human Provided feedback from AI Evaluated conversation sentiment.",
    privacy: "Reads strictly session-scoped / authenticated user rows via SHA-256(uuid) owner_hash and RLS; cannot view other users' chats.",
    citations: ["[2] Participant Guide — Scope 3 Rubric"],
  },
  "node-guard": {
    kind: "Security & Crypto Layer",
    title: "Session, CSRF & Crypto Guard",
    file: "src/main.rs :: protect() · src/crypto.rs (AES-256-GCM)",
    scopes: ["all", "chat", "resume", "auth", "analytics"],
    summary: "Enforces HttpOnly SameSite=Strict UUIDv4 cookies (or verified Neon Auth EdDSA JWT), Origin/Sec-Fetch-Site CSRF protection, CSP/nosniff/no-store headers, 12 req/min per-session rate limit, and AES-256-GCM field encryption.",
    privacy: "SHA-256(uuid) owner_hash isolates browser sessions in SQL; AES-256-GCM encrypts stored question_enc, reply_enc, email_enc, and topic_enc with unique 96-bit nonces and owner_hash AAD.",
    citations: ["[2] Evaluation — Cost & Security (10 pts)", "[4] Neon VerifyFull TLS"],
  },
  "node-orchestrator": {
    kind: "Core Agent Runtime",
    title: "Rust Agent Orchestrator",
    file: "src/main.rs · src/agent.rs · src/jobs.rs (Axum 0.8 + Tokio)",
    scopes: ["all", "chat", "resume", "auth", "analytics", "public"],
    summary: "Central coordinator with Semaphore(6) backpressure. Decrypts the last 5 turns for multi-turn context, runs Answer Selection (Neon AI Gateway or GEMINI_API_KEY drop-in) and AI Sentiment concurrently via tokio::join!, and enforces strict routing boundaries across KB chat, resume matching, and public web MCP tools.",
    privacy: "Hard data-flow firewall: chat text and resume profiles never cross into Exa or Context.dev public MCP calls.",
    citations: ["[2] Participant Guide", "[7] Native Rust Benchmark (95 ms)"],
  },
  "node-parser": {
    kind: "Scope 2 Zero-PII Enclave",
    title: "In-Memory Resume Parser",
    file: "src/resume.rs (pdftotext + quick-xml ZIP)",
    scopes: ["all", "resume"],
    summary: "Parses PDF (up to 4 MB via env-cleared pdftotext subprocess with 6 s timeout & 256 KB stdout cap) and DOCX (ZIP-bomb & VBA macro guards, DOCTYPE rejection) entirely in RAM. Extracts only canonical skills, years of experience, and degrees.",
    privacy: "Zero-PII guarantee: candidate names, emails, phone numbers, and raw uploaded file bytes are discarded in memory and never stored in Postgres, logs, or external requests.",
    citations: ["[2] Rule 7 — Resume Safety & Privacy"],
  },
  "node-ranker": {
    kind: "Scope 2 Custom Ranking",
    title: "Rust Fit Ranker",
    file: "src/rank.rs :: fit() · bench/compare.py",
    scopes: ["all", "resume"],
    summary: "Goes beyond raw MCP search_jobs_by_resume output by scoring skill overlap and experience gaps deterministically: (100 * matched / listed) - min(missing_years * 8, 50), surfacing transparent fit scores, matched skills, and missing gaps.",
    privacy: "Runs locally in native Rust (95 ms median over 20M scores vs 100 ms Blood, 144 ms FTLC C++, 145 ms GCC C++).",
    citations: ["[2] Scope 2 — Ranking Beyond Raw MCP", "[7] Native Scoring Benchmark"],
  },
  "node-gateway": {
    kind: "AI Inference Plane",
    title: "Neon AI Gateway (Dual-Model + Gemini Credits Slot)",
    file: "src/agent.rs :: infer() · check_rates()",
    scopes: ["all", "chat", "analytics"],
    summary: "Live OpenAI-compatible gateway on branch br-wispy-queen-br98p6oe running deepseek-v4-1-flash-1214-fast ($0.00/1M) for KB fact selection + openjev-qwen35-4b ($0.042/1M input) via /typesafe/v1/systemone for parallel AI sentiment. Provider-agnostic slot lets Alumnx Gemini API credits plug right in.",
    privacy: "Startup rate check verifies live catalog pricing on neon.com/models.json before serving traffic; API tokens kept strictly in server env.",
    citations: ["[4] Neon AI Gateway & Catalog Rates"],
  },
  "node-kb": {
    kind: "Scope 1 Grounding Store",
    title: "Alumnx Curated Knowledge Base",
    file: "knowledge.json (54 Verified Facts)",
    scopes: ["all", "chat"],
    summary: "Compiled directly from Alumnx's official Knowledge Base and updated Company Overview / Participant Guide. The LLM only returns 1–3 Fact IDs; the Rust server renders verified text with #heading= deep links, flags the Dec 28/29 date discrepancy, and abstains cleanly to support@alumnx.com on misses.",
    privacy: "Zero free-form hallucination on fees, dates, or placement claims; treats all user input as untrusted data against prompt injection.",
    citations: ["[1] Alumnx Official KB Doc", "[2] Participant Guide Doc"],
  },
  "node-alumnx-mcp": {
    kind: "Scope 2 Read-Only Jobs MCP",
    title: "Alumnx Jobs MCP Portal",
    file: "src/mcp.rs :: job_search() · valid_portal()",
    scopes: ["all", "resume"],
    summary: "Connects over MCP Streamable HTTP (protocol 2025-06-18) to https://api.alumnx.com/mcp/<personal_id>. Dynamically validates tool schemas and invokes ONLY search_jobs_by_resume and search_jobs_by_keyword.",
    privacy: "Host strictly pinned to api.alumnx.com (blocks SSRF/redirects); post_job is completely unreachable by code whitelist; receives only extracted non-PII skill profile.",
    citations: ["[2] MCP Quick Guide", "[3] MCP Spec 2025-06-18"],
  },
  "node-exa-mcp": {
    kind: "Dedicated Public Tool #1",
    title: "Exa Public MCP (Alumnx Articles)",
    file: "src/mcp.rs :: articles() · mcp.exa.ai",
    scopes: ["all", "public"],
    summary: "Individually routed MCP connection to https://mcp.exa.ai/mcp running web_search_advanced_exa strictly pinned to includeDomains: ['alumnx.com'] for fresh Alumnx blog guides, workshop events, and public updates.",
    privacy: "Public-only airgap: NEVER receives private chat history, session IDs, user emails, or uploaded resume text.",
    citations: ["[5] Exa MCP — Domain-Pinned Public Search"],
  },
  "node-context-mcp": {
    kind: "Dedicated Public Tool #2",
    title: "Context.dev MCP (Live Market Context)",
    file: "https://mcp.context.dev/mcp · OAuth 2.1 PKCE",
    scopes: ["all", "public", "resume"],
    summary: "Separately routed OAuth 2.1 MCP server (search, scrape, answer, map) dedicated to enriching public career/role context (e.g., public company overview or skill-demand references for matched job titles).",
    privacy: "Receives strictly sanitized public role/company keywords ONLY — never private conversations, user emails, or resume files.",
    citations: ["[6] Context.dev MCP — Live Web & OAuth 2.1"],
  },
  "node-postgres": {
    kind: "Encrypted Persistence Layer",
    title: "Neon Lakebase Postgres 18 (Encrypted Vault)",
    file: "schema.sql · dark-wave-72648751 · aws-ap-southeast-1",
    scopes: ["all", "chat", "auth", "analytics"],
    summary: "Live Scale-plan Postgres 18 cluster (0.25–2 CU autoscale, suspend_timeout=-1 always-on, zero cold start). Stores encrypted turns, neon_auth.users_sync, and encrypted email follow-up queues with VerifyFull TLS and REVOKE ALL FROM PUBLIC.",
    privacy: "Double encryption: AES-256-GCM application-level ciphertext + Neon storage AES-256 + SHA-256(uuid) owner_hash + Postgres RLS.",
    citations: ["[4] Neon Scale Plan & Postgres 18"],
  },
  "node-ledger": {
    kind: "Scope 1 & 3 Metering Engine",
    title: "Stage-Wise Token, Cost & Dual-Sentiment Ledger",
    file: "turns.stages (JSONB) · turns.feedback vs turns.sentiment",
    scopes: ["all", "chat", "analytics"],
    summary: "Captures exact gateway usage metadata per stage (Answer Selection prompt/completion tokens + ms; Sentiment input/output tokens + nano_usd) for query-level and conversation-level totals, while keeping explicit Human Feedback strictly distinct from AI-Evaluated Sentiment.",
    privacy: "Zero estimated guesswork; aggregates cleanly inside SQL without exposing cross-session data.",
    citations: ["[2] Scope 1 & Scope 3 Metering Specs", "[4] Neon Gateway Usage Schema"],
  },
};

function card({
  id,
  x, y, w, h,
  title,
  sub,
  lines = [],
  badge,
  iconElements = [],
  emphasis = false,
  badgeDark = false,
}) {
  const stroke = emphasis ? "#09090b" : "#18181b";
  const strokeW = emphasis ? 2.2 : 1.4;
  const iconCount = iconElements.length;
  const iconStartX = x + 13;
  const iconY = y + 11;
  const titleX = iconCount > 0 ? iconStartX + iconCount * 33 + 3 : x + 14;
  const hasBottom = Boolean(badge);
  const bodyDividerY = y + 47;
  const footerY = y + h - 25;
  const meta = INSPECTOR_DATA[id];
  const scopeAttr = meta ? meta.scopes.join(" ") : "all";

  const iconsMarkup = iconElements
    .map((fn, i) => iconBox(iconStartX + i * 33, iconY, fn(iconStartX + i * 33 + 5, iconY + 5, 18)))
    .join("");

  const linesMarkup = lines
    .map((line, idx) => {
      const ly = bodyDividerY + 18 + idx * 18.5;
      return `<text x="${x + 14}" y="${ly}" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="11.3" font-weight="500" fill="#27272a">${escapeXml(line)}</text>`;
    })
    .join("");

  const footerMarkup = hasBottom
    ? `
      <line x1="${x}" y1="${footerY}" x2="${x + w}" y2="${footerY}" stroke="#e4e4e7" stroke-width="1"/>
      <path d="M ${x} ${footerY} H ${x + w} V ${y + h - 6} Q ${x + w} ${y + h} ${x + w - 6} ${y + h} H ${x + 6} Q ${x} ${y + h} ${x} ${y + h - 6} Z" fill="${badgeDark ? "#111111" : "#f4f4f5"}"/>
      <text x="${x + 13}" y="${footerY + 16.5}" font-family="JetBrains Mono, Cascadia Code, Consolas, monospace" font-size="10.1" font-weight="700" fill="${badgeDark ? "#ffffff" : "#18181b"}">${escapeXml(badge)}</text>
    `
    : "";

  return `
    <g class="arch-node" data-node="${id}" data-scopes="${scopeAttr}" filter="url(#shadow)">
      <rect class="node-bg" x="${x}" y="${y}" width="${w}" height="${h}" rx="7" fill="#ffffff" stroke="${stroke}" stroke-width="${strokeW}"/>
      ${iconsMarkup}
      <text x="${titleX}" y="${y + 23}" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="13" font-weight="800" fill="#09090b">${escapeXml(title)}</text>
      <text x="${titleX}" y="${y + 38}" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="10.6" font-weight="500" fill="#52525b">${escapeXml(sub)}</text>
      <line x1="${x + 12}" y1="${bodyDividerY}" x2="${x + w - 12}" y2="${bodyDividerY}" stroke="#e4e4e7" stroke-width="1"/>
      ${linesMarkup}
      ${footerMarkup}
      <rect class="node-ring" x="${x}" y="${y}" width="${w}" height="${h}" rx="7" fill="none" stroke="${stroke}" stroke-width="${strokeW}"/>
    </g>
  `;
}

function stepBadge(cx, cy, num, label = "", labelPos = "right", labelWidth = 0, scopes = "all") {
  let labelMarkup = "";
  if (label) {
    const estW = labelWidth || Math.max(40, Math.round(label.length * 6.2 + 12));
    if (labelPos === "right") {
      labelMarkup = `
        <rect x="${cx + 13}" y="${cy - 9.5}" width="${estW}" height="19" rx="3" fill="#ffffff" fill-opacity="0.96" stroke="#d4d4d8" stroke-width="0.9"/>
        <text x="${cx + 13 + estW / 2}" y="${cy + 3.4}" text-anchor="middle" font-family="JetBrains Mono, Consolas, monospace" font-size="9.5" font-weight="700" fill="#111111">${escapeXml(label)}</text>
      `;
    } else if (labelPos === "top") {
      labelMarkup = `
        <rect x="${cx - estW / 2}" y="${cy - 27}" width="${estW}" height="15.5" rx="3" fill="#ffffff" fill-opacity="0.96"/>
        <text x="${cx}" y="${cy - 16}" text-anchor="middle" font-family="JetBrains Mono, Consolas, monospace" font-size="9.3" font-weight="700" fill="#111111">${escapeXml(label)}</text>
      `;
    } else if (labelPos === "bottom") {
      labelMarkup = `
        <rect x="${cx - estW / 2}" y="${cy + 13}" width="${estW}" height="15.5" rx="3" fill="#ffffff" fill-opacity="0.96"/>
        <text x="${cx}" y="${cy + 24}" text-anchor="middle" font-family="JetBrains Mono, Consolas, monospace" font-size="9.3" font-weight="700" fill="#111111">${escapeXml(label)}</text>
      `;
    } else if (labelPos === "left") {
      labelMarkup = `
        <rect x="${cx - 13 - estW}" y="${cy - 9.5}" width="${estW}" height="19" rx="3" fill="#ffffff" fill-opacity="0.96" stroke="#d4d4d8" stroke-width="0.9"/>
        <text x="${cx - 13 - estW / 2}" y="${cy + 3.4}" text-anchor="middle" font-family="JetBrains Mono, Consolas, monospace" font-size="9.5" font-weight="700" fill="#111111">${escapeXml(label)}</text>
      `;
    }
  }
  return `
    <g class="arch-edge-badge" data-scopes="${scopes}">
      <circle cx="${cx}" cy="${cy}" r="10.2" fill="#111111" stroke="#ffffff" stroke-width="1.5"/>
      <text x="${cx}" y="${cy + 3.4}" text-anchor="middle" font-family="JetBrains Mono, Consolas, monospace" font-size="9" font-weight="800" fill="#ffffff">${escapeXml(num)}</text>
      ${labelMarkup}
    </g>
  `;
}

function edgePath(d, { scopes = "all", dashed = false, width = 1.9, bidir = false } = {}) {
  const stroke = dashed ? "#52525b" : "#111111";
  const markerEnd = dashed ? "url(#arrow-muted)" : "url(#arrow)";
  const markerStart = bidir ? ` marker-start="${markerEnd}"` : "";
  const dashAttr = dashed ? ` stroke-dasharray="6 4"` : "";
  return `<path class="arch-edge" data-scopes="${scopes}" d="${d}" stroke="${stroke}" stroke-width="${width}"${dashAttr} marker-end="${markerEnd}"${markerStart}/>`;
}

function zoneBox({ x, y, w, h, label, pillW, pillX = null, dark = false, dashed = "6 4" }) {
  const px = pillX ?? x + 14;
  return `
    <g class="arch-zone">
      <rect x="${x}" y="${y}" width="${w}" height="${h}" rx="8" fill="${dark ? "#ffffff" : "#fafafa"}" stroke="${dark ? "#111111" : "#71717a"}" stroke-width="${dark ? 1.6 : 1.25}" stroke-dasharray="${dashed}"/>
      <rect x="${px}" y="${y - 11}" width="${pillW}" height="21" rx="3" fill="${dark ? "#111111" : "#ffffff"}" stroke="${dark ? "#111111" : "#27272a"}" stroke-width="1.1"/>
      <text x="${px + pillW / 2}" y="${y + 3}" text-anchor="middle" font-family="JetBrains Mono, Consolas, monospace" font-size="10" font-weight="700" letter-spacing="0.35" fill="${dark ? "#ffffff" : "#111111"}">${escapeXml(label)}</text>
    </g>
  `;
}

const diagramSvg = `
<svg id="arch-svg" viewBox="0 0 1920 820" width="1920" height="820" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <pattern id="dotgrid" width="20" height="20" patternUnits="userSpaceOnUse">
      <circle cx="1" cy="1" r="0.8" fill="#e4e4e7"/>
    </pattern>
    <marker id="arrow" viewBox="0 0 10 10" refX="8.8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
      <path d="M 0 1.3 L 10 5 L 0 8.7 z" fill="#111111"/>
    </marker>
    <marker id="arrow-muted" viewBox="0 0 10 10" refX="8.8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
      <path d="M 0 1.3 L 10 5 L 0 8.7 z" fill="#52525b"/>
    </marker>
    <filter id="shadow" x="-3%" y="-3%" width="106%" height="112%">
      <feDropShadow dx="0" dy="1.5" stdDeviation="1.8" flood-color="#000000" flood-opacity="0.06"/>
    </filter>
  </defs>

  <rect width="1920" height="820" fill="#ffffff"/>
  <rect width="1920" height="820" fill="url(#dotgrid)"/>

  <!-- ==================== 5 NON-OVERLAPPING ZONES ==================== -->
  ${zoneBox({ x: 14, y: 24, w: 288, h: 780, label: "01 · CLIENT & IDENTITY", pillW: 170, dark: false })}
  ${zoneBox({ x: 344, y: 198, w: 1192, h: 210, label: "02 · RUST + AXUM ENCLAVE (AES-256-GCM & ZERO-PII)", pillW: 356, dark: true })}
  ${zoneBox({ x: 664, y: 24, w: 1242, h: 146, label: "03 · AI INFERENCE GATEWAY & CURATED KNOWLEDGE BASE [1][2][4]", pillW: 416, dark: false })}
  ${zoneBox({ x: 1578, y: 198, w: 328, h: 606, label: "04 · ISOLATED MCP SERVERS [3][5][6]", pillW: 244, dark: false })}
  ${zoneBox({ x: 344, y: 584, w: 1192, h: 220, label: "05 · NEON LAKEBASE POSTGRES 18 — ENCRYPTED VAULT & METERING [4]", pillW: 436, pillX: 988, dark: false })}

  <!-- ==================== 15 PLANAR ORTHOGONAL CONNECTIONS (ZERO CROSSINGS) ==================== -->
  <g fill="none" stroke-linecap="round" stroke-linejoin="round">
    <!-- (1) User -> WhatsApp UI -->
    ${edgePath("M 157 146 L 157 210", { scopes: "all chat resume auth analytics" })}

    <!-- (2) WhatsApp UI -> Session, CSRF & Crypto Guard -->
    ${edgePath("M 282 300 L 362 300", { scopes: "all chat resume auth analytics", width: 2.1 })}

    <!-- (3) Guard -> Rust Agent Orchestrator -->
    ${edgePath("M 598 300 L 662 300", { scopes: "all chat resume auth analytics", width: 2.1 })}

    <!-- (4) Orchestrator <-> Neon AI Gateway -->
    ${edgePath("M 800 214 L 800 158", { scopes: "all chat analytics", width: 2.0, bidir: true })}

    <!-- (5) Neon AI Gateway -> Alumnx Curated KB -->
    ${edgePath("M 1296 99 L 1366 99", { scopes: "all chat" })}

    <!-- (6) Orchestrator -> In-Memory Resume Parser -->
    ${edgePath("M 916 300 L 980 300", { scopes: "all resume" })}

    <!-- (7) In-Memory Resume Parser -> Rust Fit Ranker -->
    ${edgePath("M 1216 300 L 1280 300", { scopes: "all resume" })}

    <!-- (8) Rust Fit Ranker <-> Alumnx Jobs MCP -->
    ${edgePath("M 1512 300 L 1596 300", { scopes: "all resume", width: 2.0, bidir: true })}

    <!-- (9a) Orchestrator -> Exa Public MCP (Dedicated Route #1, outer-right x=882 -> higher corridor y=476) -->
    ${edgePath("M 882 386 L 882 476 L 1596 476", { scopes: "all public", dashed: true, width: 1.75 })}

    <!-- (9b) Orchestrator -> Context.dev MCP (Dedicated Route #2, inner x=832 -> lower corridor y=534 -> channel x=1556 -> y=698) -->
    ${edgePath("M 832 386 L 832 534 L 1556 534 L 1556 698 L 1596 698", { scopes: "all public resume", dashed: true, width: 1.75 })}

    <!-- (10) Orchestrator -> Neon Lakebase Postgres 18 (Encrypted Write) -->
    ${edgePath("M 730 386 L 730 608", { scopes: "all chat auth analytics", width: 2.0 })}

    <!-- (11) WhatsApp UI <-> Neon Auth (Email OTP / Magic Link / Follow-up Opt-In) -->
    ${edgePath("M 157 386 L 157 426", { scopes: "all auth", width: 1.8, bidir: true })}

    <!-- (12) Neon Auth -> Neon Lakebase Postgres 18 (neon_auth.users_sync + RLS + Follow-up Queue) -->
    ${edgePath("M 282 496 L 444 496 L 444 608", { scopes: "all auth", width: 1.9 })}

    <!-- (13) Neon Lakebase Postgres -> Token, Cost & Sentiment Ledger -->
    ${edgePath("M 916 698 L 986 698", { scopes: "all chat analytics", width: 1.9 })}

    <!-- (14) Neon Lakebase Postgres -> Live Analytics Dashboard -->
    ${edgePath("M 364 698 L 284 698", { scopes: "all analytics", width: 2.0 })}
  </g>

  <!-- ==================== 15 COMPONENT CARDS ==================== -->
  <!-- Zone 01: Client & Identity -->
  ${card({
    id: "node-user",
    x: 32, y: 44, w: 250, h: 102,
    title: "User / Candidate",
    sub: "Web Browser · Instant Access",
    lines: ["Chat, PDF/DOCX, opt-in email"],
    badge: "TLS 1.3 · Zero Login Wall",
    iconElements: [userIcon],
  })}

  ${card({
    id: "node-ui",
    x: 32, y: 214, w: 250, h: 170,
    title: "Alumnx Studio Web UI",
    sub: "Chat · MCP Lib · BYOK Vault",
    lines: [
      "• Grounded chat + 3D Studio UI",
      "• Dedicated Neon Auth card",
      "• Key Vault + MCP Probe UI",
    ],
    badge: "web/* · Blender 5.3 + Bloodshot",
    iconElements: [(x, y, s) => brandSvg("whatsapp", "25D366", s, x, y)],
  })}

  ${card({
    id: "node-neon-auth",
    x: 32, y: 430, w: 250, h: 132,
    title: "Neon Auth [4]",
    sub: "Managed Better Auth · Live",
    lines: [
      "• Magic Link & Email/Password",
      "• Encrypted follow-ups & sync",
    ],
    badge: "src/auth.rs · EdDSA JWKS",
    iconElements: [
      (x, y, s) => brandSvg("neon", "00C982", s, x, y),
      mailAuthIcon,
    ],
  })}

  ${card({
    id: "node-dashboard",
    x: 32, y: 612, w: 250, h: 174,
    title: "Analytics & Live Monitor",
    sub: "SSE Stream + Cost + Feedback",
    lines: [
      "• Human vs AI Sentiment split",
      "• Live SSE (/api/monitor/stream)",
      "• 400k tok guard & USD meter",
    ],
    badge: "src/monitor.rs · web/app.js",
    iconElements: [chartIcon],
  })}

  <!-- Zone 02: Rust + Axum Enclave -->
  ${card({
    id: "node-guard",
    x: 364, y: 214, w: 234, h: 172,
    title: "Rate, Auth & Crypto Guard",
    sub: "20 RPM · 400k Tok · AES-GCM",
    lines: [
      "• 20 RPM + 400k token window",
      "• AES-256-GCM + owner_hash AAD",
      "• Server-only keys + BYOK RAM",
    ],
    badge: "ratelimit.rs · crypto.rs · keys.rs",
    iconElements: [shieldLockIcon],
  })}

  ${card({
    id: "node-orchestrator",
    x: 664, y: 214, w: 252, h: 172,
    title: "Rust Agent Orchestrator",
    sub: "Axum 0.8 + Tokio Parallel Core",
    lines: [
      "• Last 5 turns · Sem(8) cap",
      "• tokio::join!(Answer, Mood)",
      "• Auto-fallback + PII firewall",
    ],
    badge: "main.rs · agent.rs · jobs.rs",
    badgeDark: true,
    emphasis: true,
    iconElements: [(x, y, s) => brandSvg("rust", "000000", s, x, y)],
  })}

  ${card({
    id: "node-parser",
    x: 982, y: 214, w: 234, h: 172,
    title: "In-Memory Parser",
    sub: "Zero-PII Resume Enclave",
    lines: [
      "• PDF: pdftotext (env_clear)",
      "• DOCX: quick-xml + ZIP guard",
      "• Skills, years, degrees ONLY",
    ],
    badge: "src/resume.rs · 0 PII Stored",
    iconElements: [pdfDocxIcon],
  })}

  ${card({
    id: "node-ranker",
    x: 1282, y: 214, w: 230, h: 172,
    title: "Rust Fit Ranker [7]",
    sub: "Deterministic Job Scorer",
    lines: [
      "• (100*m/listed) - exp gap",
      "• Caps seniority penalty -50",
      "• 95 ms / 20M scores (live)",
    ],
    badge: "src/rank.rs · src/jobs.rs",
    iconElements: [(x, y, s) => brandSvg("rust", "000000", s, x, y)],
  })}

  <!-- Zone 03: AI Gateway & Grounded KB -->
  ${card({
    id: "node-gateway",
    x: 684, y: 44, w: 612, h: 112,
    title: "Neon AI Gateway — Free DeepSeek Primary + Fallbacks + BYOK Gemini [4]",
    sub: "Living Agent $0.00/1M Verified at Startup · 400k Token Sliding Budget",
    lines: [
      "• Primary Answer + Mood: deepseek-v4-1-flash-1214-fast ($0/1M, 393k out)",
      "• Fallback Chain: kimi-k3-1-pro-fast ($0/1M) -> local lexical KB · BYOK Gemini ready",
    ],
    iconElements: [
      (x, y, s) => brandSvg("neon", "00C982", s, x, y),
      (x, y, s) => brandSvg("deepseek", "4D6BFE", s, x, y),
      (x, y, s) => brandSvg("google-gemini", "1A73E8", s, x, y),
    ],
  })}

  ${card({
    id: "node-kb",
    x: 1368, y: 44, w: 518, h: 112,
    title: "Alumnx Curated Knowledge Base [1]",
    sub: "Compiled Grounding Store · Zero Free-Form Hallucination",
    lines: [
      "• 54 verified Q&A facts (knowledge.json) w/ #heading= citations",
      "• Picks 1–3 Fact IDs or abstains -> support@alumnx.com",
    ],
    iconElements: [(x, y, s) => brandSvg("googledocs", "4285F4", s, x, y)],
  })}

  <!-- Zone 04: 3 Individually Routed Isolated MCP Servers -->
  ${card({
    id: "node-alumnx-mcp",
    x: 1598, y: 214, w: 288, h: 172,
    title: "Alumnx Jobs MCP [3]",
    sub: "api.alumnx.com/mcp/<id>",
    lines: [
      "• Streamable HTTP (2025-06-18)",
      "• search_jobs_by_resume + keyword",
      "• Host pinned; post_job blocked",
    ],
    badge: "READ-ONLY · src/mcp.rs",
    badgeDark: true,
    iconElements: [(x, y, s) => brandSvg("modelcontextprotocol", "111111", s, x, y)],
  })}

  ${card({
    id: "node-exa-mcp",
    x: 1598, y: 416, w: 288, h: 148,
    title: "Exa Public MCP [5]",
    sub: "Dedicated App · mcp.exa.ai",
    lines: [
      "• web_search_advanced_exa (live)",
      "• Domain-pinned: alumnx.com ONLY",
    ],
    badge: "src/mcp.rs · src/jobs.rs · 0 PII",
    iconElements: [
      (x, y, s) => brandSvg("modelcontextprotocol", "111111", s, x, y),
      exaMarkIcon,
    ],
  })}

  ${card({
    id: "node-context-mcp",
    x: 1598, y: 612, w: 288, h: 174,
    title: "Context.dev MCP [6]",
    sub: "Dedicated App · OAuth 2.1 / Key",
    lines: [
      "• mcp.context.dev/mcp (2025-06-18)",
      "• Public role & company context",
      "• PII-stripped titles ONLY",
    ],
    badge: "src/mcp.rs · src/jobs.rs · 0 PII",
    iconElements: [
      (x, y, s) => brandSvg("modelcontextprotocol", "111111", s, x, y),
      contextDevIcon,
    ],
  })}

  <!-- Zone 05: Neon Lakebase Postgres & Encrypted Ledger -->
  ${card({
    id: "node-postgres",
    x: 364, y: 612, w: 552, h: 174,
    title: "Neon Lakebase Postgres 18 — Encrypted Vault [4]",
    sub: "Project dark-wave-72648751 · aws-ap-southeast-1 · VerifyFull TLS",
    lines: [
      "• AES-256-GCM: turns, follow_ups, & dedicated user_api_keys (BYOK) + AAD",
      "• Live Audit: api_events + neon_auth.\"user\" · RLS Enabled · REVOKE PUBLIC",
      "• 0.25–2 CU autoscale · Always-on (suspend=-1) · Server secrets env-only",
    ],
    badge: "schema.sql · PgPoolOptions(max=6) · 4 RLS-Isolated Tables",
    iconElements: [
      (x, y, s) => brandSvg("postgresql", "4169E1", s, x, y),
      (x, y, s) => brandSvg("neon", "00C982", s, x, y),
    ],
  })}

  ${card({
    id: "node-ledger",
    x: 988, y: 612, w: 528, h: 174,
    title: "Stage-Wise Cost & Dual-Sentiment Ledger",
    sub: "Per-Query & Per-Thread Metering Inside turns.stages (JSONB)",
    lines: [
      "• Stage 1 (Answer): prompt/completion tokens, latency_ms, nano_usd",
      "• Stage 2 (Sentiment): input/output tokens, latency_ms, exact nano_usd",
      "• Strict Split: Human Rating (turns.feedback) vs AI Inferred (turns.sentiment)",
    ],
    badge: "Exact Gateway Usage · Per-Query & Conversation Totals",
    iconElements: [ledgerIcon],
  })}

  <!-- ==================== NUMBERED FLOW STEP BADGES ==================== -->
  ${stepBadge(157, 176, "1", "Chat / Resume", "right", 96, "all chat resume auth analytics")}
  ${stepBadge(323, 300, "2", "POST /api/*", "top", 72, "all chat resume auth analytics")}
  ${stepBadge(631, 300, "3", "Scoped", "top", 46, "all chat resume auth analytics")}
  ${stepBadge(800, 184, "4", "Parallel LLM + Mood", "right", 136, "all chat analytics")}
  ${stepBadge(1332, 99, "5", "1–3 IDs", "top", 54, "all chat")}
  ${stepBadge(949, 300, "6", "Bytes", "top", 40, "all resume")}
  ${stepBadge(1249, 300, "7", "Profile", "top", 48, "all resume")}
  ${stepBadge(1555, 300, "8", "search_jobs", "top", 72, "all resume")}
  ${stepBadge(1210, 476, "9a", "Exa Route: Public alumnx.com Articles ONLY (No PII)", "top", 330, "all public")}
  ${stepBadge(1210, 534, "9b", "Context.dev Route: Sanitized Role / Company Context ONLY (No PII)", "top", 412, "all public resume")}
  ${stepBadge(730, 514, "10", "AES-256 Write", "left", 96, "all chat auth analytics")}
  ${stepBadge(157, 405, "11", "OTP / Link", "right", 78, "all auth")}
  ${stepBadge(444, 540, "12", "neon_auth + RLS", "right", 108, "all auth")}
  ${stepBadge(952, 698, "13", "JSONB", "top", 44, "all chat analytics")}
  ${stepBadge(323, 698, "14", "Live SQL", "top", 56, "all analytics")}
</svg>
`.trim();

const sharedFooterHtml = `
  <div class="footer-grid">
    <div class="ref-box">
      <h3>Process Flow &amp; Privacy Boundaries</h3>
      <ul class="ref-list">
        <li><span class="cite">1→5</span><strong>Grounded Chat:</strong> Session-scoped turns load the last 5 messages, then run <code>tokio::join!</code> for KB fact-ID selection (1–3 IDs or strict abstention) and parallel AI sentiment.</li>
        <li><span class="cite">6→8</span><strong>Zero-PII Resume Matching:</strong> PDF/DOCX bytes parse strictly in RAM (<code>pdftotext</code> / <code>quick-xml</code>); only skills, years &amp; degrees hit read-only Alumnx MCP, then rank deterministically in Rust.</li>
        <li><span class="cite">9a·9b</span><strong>Split Public MCP Airgap:</strong> <strong>Exa MCP</strong> (<code>alumnx.com</code> articles) and <strong>Context.dev MCP</strong> (public role/company context) run on separate routes — zero chat text, emails, or résumé bytes ever cross out.</li>
        <li><span class="cite">10→14</span><strong>Auth, Encryption &amp; Analytics:</strong> Optional <strong>Neon Auth</strong> (Email OTP / Magic Link follow-ups) + <strong>AES-256-GCM</strong> encrypted Neon Postgres 18 store stage tokens, nano-USD cost, and Human vs AI sentiment.</li>
      </ul>
    </div>

    <div class="ref-box">
      <h3>Encryption, Identity &amp; Engineering Specs</h3>
      <ul class="ref-list">
        <li><strong>Double Encryption &amp; Dedicated Key Vault:</strong> TLS 1.3 (<code>VerifyFull</code>) in transit; <code>src/crypto.rs</code> <code>AES-256-GCM</code> (unique 96-bit nonce + <code>owner_hash</code> AAD) on <code>turns</code>, <code>follow_ups</code>, and dedicated <code>user_api_keys</code> + Postgres RLS + <code>REVOKE ALL FROM PUBLIC</code>.</li>
        <li><strong>Free Living Agent + 400k Cap + Fallbacks:</strong> Both Answer Selection &amp; Sentiment run on Neon's free <code>deepseek-v4-1-flash-1214-fast</code> (<code>$0/1M</code>, 400k sliding window, 20 RPM guard) with auto-fallback to free <code>kimi-k3-1-pro-fast</code> → local lexical KB, plus BYOK Gemini drop-in.</li>
        <li><strong>Live SSE API Monitor &amp; MCP Library:</strong> Real-time <code>/api/monitor/stream</code> SSE telemetry + <code>api_events</code> audit table, plus interactive Streamable HTTP MCP probing across Alumnx Jobs, Exa, and Context.dev.</li>
        <li><strong>Verified Native Speed &amp; 3D Studio Pipeline [7]:</strong> 14/14 Rust tests passing; 20M-score ranker at <code>95 ms</code> vs Blood (<code>100 ms</code>), FTLC C++ (<code>144 ms</code>), GCC C++ (<code>145 ms</code>); studio 3D UI plates rendered natively via Headless Blender 5.3 Cycles &amp; Bloodshot Studio.</li>
      </ul>
    </div>

    <div class="ref-box">
      <h3>References &amp; Primary Citations</h3>
      <ul class="ref-list">
        <li><span class="cite">[1]</span><strong>Alumnx Official KB &amp; Company Overview:</strong> Docs <code>12lz4L7r...cd84</code> &amp; <code>1XV5_rqB...rtyk</code> — 54 curated facts, <code>#heading=</code> deep links, Dec 28/29 date discrepancy flagged.</li>
        <li><span class="cite">[2]</span><strong>AI FDE Talent Hunt Problem Statement:</strong> Doc <code>1A3hEAn0...ykTE</code> — Scopes 1–3, MCP guide, 100-pt rubric, architecture due 2 Jan &amp; deliverables 3 Jan 2027 IST.</li>
        <li><span class="cite">[3]</span><strong>Alumnx Jobs MCP:</strong> Streamable HTTP JSON-RPC 2.0 spec <code>2025-06-18</code> (<code>src/mcp.rs</code>), host-pinned <code>api.alumnx.com</code>, read-only <code>search_jobs_by_resume</code> &amp; <code>search_jobs_by_keyword</code>.</li>
        <li><span class="cite">[4]</span><strong>Neon Cloud (Live):</strong> Postgres 18 (<code>scale_v3</code>, <code>0.25–2 CU</code> always-on), Managed Better Auth (<code>neon_auth</code>), &amp; AI Gateway (<code>deepseek-v4-1-flash-1214-fast</code> $0/1M + <code>openjev-qwen35-4b</code> $0.042/1M).</li>
        <li><span class="cite">[5]</span><strong>Exa Public MCP:</strong> <code>mcp.exa.ai</code> (<code>web_search_advanced_exa</code>, <code>alumnx.com</code> pinned) — public articles only.</li>
        <li><span class="cite">[6]</span><strong>Context.dev Public MCP:</strong> <code>mcp.context.dev/mcp</code> (OAuth 2.1 PKCE, 11 tools) — public job-market &amp; company context only.</li>
        <li><span class="cite">[7]</span><strong>Native Scoring Benchmark:</strong> <code>bench/compare.py</code> comparing Rust, Blood, FTLC C++, and GCC C++ across 20 runs on Windows 11.</li>
      </ul>
    </div>
  </div>
`;

// 1) STATIC PRINT / ULTRA-HIGH-RES PNG SHEET (1920x1260 logical -> 5760x3780 @ 3x DPR!)
const printHtml = `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Alumnx AI Labs — FDE Conversational Agent Architecture (Print Sheet)</title>
<style>
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body {
    width: 1920px;
    height: 1290px;
    background: #ffffff;
    color: #09090b;
    font-family: "Inter", "Segoe UI", -apple-system, BlinkMacSystemFont, Helvetica, Arial, sans-serif;
    -webkit-font-smoothing: antialiased;
    overflow: hidden;
  }
  .page {
    width: 1920px;
    height: 1290px;
    padding: 24px 36px 20px 36px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    background: #ffffff;
  }
  .header {
    display: flex;
    justify-content: space-between;
    align-items: flex-end;
    border-bottom: 2.5px solid #09090b;
    padding-bottom: 10px;
  }
  .title-block h1 {
    font-size: 26.5px;
    font-weight: 850;
    letter-spacing: -0.025em;
    color: #09090b;
    line-height: 1.15;
  }
  .title-block p {
    font-size: 13px;
    color: #3f3f46;
    margin-top: 4px;
    font-weight: 500;
  }
  .header-right {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 6px;
  }
  .meta-tags { display: flex; gap: 7px; align-items: center; }
  .pill {
    font-family: "JetBrains Mono", "Cascadia Code", Consolas, monospace;
    font-size: 10.8px;
    font-weight: 700;
    color: #111111;
    border: 1.5px solid #111111;
    padding: 3.5px 9px;
    border-radius: 4px;
    background: #ffffff;
  }
  .pill.solid { background: #111111; color: #ffffff; }
  .legend-inline {
    display: flex; gap: 15px; align-items: center;
    font-family: "JetBrains Mono", Consolas, monospace;
    font-size: 10.3px; color: #3f3f46;
  }
  .legend-item { display: inline-flex; align-items: center; gap: 6px; }
  .line-solid { width: 22px; height: 2px; background: #111111; display: inline-block; }
  .line-dashed { width: 22px; border-top: 2px dashed #52525b; display: inline-block; }
  .dot-step {
    width: 15px; height: 15px; border-radius: 50%;
    background: #111111; color: #ffffff;
    display: inline-flex; align-items: center; justify-content: center;
    font-size: 9px; font-weight: 800;
  }
  .diagram-frame {
    border: 1.5px solid #18181b;
    border-radius: 6px;
    background: #ffffff;
    overflow: hidden;
    line-height: 0;
  }
  .diagram-frame svg { width: 100%; height: auto; display: block; }
  .footer-grid {
    display: grid;
    grid-template-columns: 1.02fr 1.08fr 1.35fr;
    gap: 15px;
  }
  .ref-box {
    border: 1.5px solid #18181b;
    border-radius: 6px;
    padding: 10px 13px;
    background: #ffffff;
  }
  .ref-box h3 {
    font-family: "JetBrains Mono", Consolas, monospace;
    font-size: 10.8px; font-weight: 800; text-transform: uppercase;
    letter-spacing: 0.07em; color: #09090b;
    border-bottom: 1.2px solid #d4d4d8; padding-bottom: 5px; margin-bottom: 6px;
  }
  .ref-list { list-style: none; display: flex; flex-direction: column; gap: 4px; }
  .ref-list li { font-size: 11.1px; line-height: 1.34; color: #27272a; }
  .ref-list strong { color: #09090b; font-weight: 700; }
  .ref-list code {
    font-family: "JetBrains Mono", Consolas, monospace; font-size: 10.1px;
    background: #f4f4f5; border: 1px solid #e4e4e7; padding: 0 3.5px; border-radius: 3px; color: #09090b;
  }
  .cite { font-family: "JetBrains Mono", Consolas, monospace; font-weight: 800; color: #09090b; margin-right: 4px; }
  .bottom-bar {
    display: flex; justify-content: space-between; align-items: center;
    padding-top: 6px; border-top: 1.2px solid #d4d4d8;
    font-family: "JetBrains Mono", Consolas, monospace; font-size: 10.3px; color: #52525b;
  }
  .bottom-left { display: flex; align-items: center; gap: 8px; }
</style>
</head>
<body>
<div class="page">
  <div class="header">
    <div class="title-block">
      <h1>Alumnx AI Labs — FDE Conversational Agent Architecture</h1>
      <p>Grounded KB Chat · Zero-PII Resume Matching via Read-Only MCP · Neon Auth Follow-Ups &amp; AES-256-GCM Storage · Split Exa &amp; Context.dev Public MCPs · Dual-Source Analytics</p>
    </div>
    <div class="header-right">
      <div class="meta-tags">
        <span class="pill solid">RUST + AXUM 0.8</span>
        <span class="pill">NEON POSTGRES + AUTH + AI GW</span>
        <span class="pill">AES-256-GCM + TLS 1.3</span>
        <span class="pill">GEMINI CREDITS READY</span>
      </div>
      <div class="legend-inline">
        <span class="legend-item"><span class="line-solid"></span> Primary Encrypted Flow</span>
        <span class="legend-item"><span class="line-dashed"></span> Public Web MCP Only (Zero PII)</span>
        <span class="legend-item"><span class="dot-step">1</span> Flowchart Step</span>
        <span class="legend-item"><strong>[1]–[7]</strong> Primary Citations</span>
      </div>
    </div>
  </div>

  <div class="diagram-frame">
    ${diagramSvg}
  </div>

  ${sharedFooterHtml}

  <div class="bottom-bar">
    <div class="bottom-left">
      <svg width="13" height="13" viewBox="0 0 24 24" fill="#181717"><path d="${icons.github.path}"/></svg>
      <span>github.com/rookiepirate71-droid/alumnx-fde · Code-rendered schematic (docs/architecture/render.mjs)</span>
    </div>
    <span>Alumnx AI Labs · AI FDE Talent Hunt · Agent Architecture Submission (Due 2 Jan 2027 IST)</span>
  </div>
</div>
</body>
</html>
`;

// 2) SIZEABLE, ZOOMABLE, INTERACTIVE HTML EXPLORER (Pure B&W + Original Colored Icons)
const interactiveHtml = `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Alumnx AI Labs — Interactive FDE Agent Architecture</title>
<style>
  * { box-sizing: border-box; margin: 0; padding: 0; }
  :root {
    --ink: #09090b;
    --ink-2: #27272a;
    --muted: #52525b;
    --border: #18181b;
    --border-soft: #d4d4d8;
    --surface: #ffffff;
    --surface-2: #fafafa;
    --surface-3: #f4f4f5;
    --mono: "JetBrains Mono", "Cascadia Code", Consolas, monospace;
    --sans: "Inter", "Segoe UI", -apple-system, BlinkMacSystemFont, Helvetica, Arial, sans-serif;
  }
  html, body {
    width: 100%;
    height: 100%;
    background: var(--surface);
    color: var(--ink);
    font-family: var(--sans);
    -webkit-font-smoothing: antialiased;
    overflow: hidden;
  }
  .shell {
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
    background: var(--surface);
  }
  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 10px 18px;
    border-bottom: 2px solid var(--ink);
    background: var(--surface);
    flex-shrink: 0;
    flex-wrap: wrap;
  }
  .brand {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 260px;
  }
  .brand h1 {
    font-size: 16px;
    font-weight: 850;
    letter-spacing: -0.02em;
    color: var(--ink);
  }
  .brand p {
    font-size: 11.2px;
    color: var(--muted);
    font-weight: 500;
  }
  .controls {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .seg-group {
    display: inline-flex;
    align-items: center;
    border: 1.4px solid var(--border);
    border-radius: 5px;
    overflow: hidden;
    background: var(--surface);
  }
  .btn {
    appearance: none;
    border: none;
    background: var(--surface);
    color: var(--ink);
    font-family: var(--mono);
    font-size: 11px;
    font-weight: 700;
    padding: 6px 10px;
    cursor: pointer;
    border-right: 1px solid var(--border-soft);
    transition: background 110ms ease, color 110ms ease;
    white-space: nowrap;
  }
  .btn:last-child { border-right: none; }
  .btn:hover { background: var(--surface-3); }
  .btn.active { background: var(--ink); color: #ffffff; }
  .btn.solo {
    border: 1.4px solid var(--border);
    border-radius: 5px;
  }
  .btn.solo.solid {
    background: var(--ink);
    color: #ffffff;
  }
  .btn.solo.solid:hover { background: #27272a; }
  .zoom-readout {
    font-family: var(--mono);
    font-size: 11px;
    font-weight: 700;
    min-width: 48px;
    text-align: center;
    padding: 0 6px;
    color: var(--ink);
    border-right: 1px solid var(--border-soft);
    user-select: none;
  }

  .workspace {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
    background: var(--surface);
  }
  .viewport {
    position: relative;
    flex: 1;
    overflow: hidden;
    cursor: grab;
    background-color: #ffffff;
    background-image: radial-gradient(#e4e4e7 0.9px, transparent 0.9px);
    background-size: 20px 20px;
    user-select: none;
    touch-action: none;
  }
  .viewport.dragging { cursor: grabbing; }
  .stage {
    position: absolute;
    top: 0;
    left: 0;
    transform-origin: 0 0;
    will-change: transform;
  }
  .sheet-wrap {
    background: #ffffff;
    border: 1.5px solid #18181b;
    border-radius: 8px;
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.07);
    overflow: hidden;
  }
  .sheet-wrap svg { display: block; }

  /* Interactive node hover, selection & scope filtering (strictly monochrome!) */
  .arch-node { cursor: pointer; transition: opacity 150ms ease; }
  .arch-node:hover .node-ring { stroke: #000000; stroke-width: 2.6; }
  .arch-node.selected .node-ring { stroke: #000000; stroke-width: 3.2; }
  .arch-node.dimmed { opacity: 0.18; }
  .arch-edge, .arch-edge-badge { transition: opacity 150ms ease; }
  .arch-edge.dimmed, .arch-edge-badge.dimmed { opacity: 0.12; }

  /* Floating bottom-left legend & hint pill */
  .hud-hint {
    position: absolute;
    left: 16px;
    bottom: 14px;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 7px 12px;
    background: rgba(255, 255, 255, 0.96);
    border: 1.3px solid var(--border);
    border-radius: 5px;
    font-family: var(--mono);
    font-size: 10.5px;
    color: var(--ink-2);
    pointer-events: none;
    z-index: 5;
  }
  .hud-line-solid { width: 18px; height: 2px; background: #111111; display: inline-block; vertical-align: middle; margin-right: 5px; }
  .hud-line-dashed { width: 18px; border-top: 2px dashed #52525b; display: inline-block; vertical-align: middle; margin-right: 5px; }

  /* Slide-over Inspector Drawer (pure B&W) */
  .drawer {
    width: 360px;
    max-width: 92vw;
    border-left: 2px solid var(--ink);
    background: var(--surface);
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
    overflow-y: auto;
    transition: width 160ms ease, border-width 160ms ease;
  }
  .drawer.closed {
    width: 0;
    border-left-width: 0;
    overflow: hidden;
  }
  .drawer-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
    padding: 14px 16px 12px 16px;
    border-bottom: 1.5px solid var(--ink);
    background: var(--surface-2);
  }
  .drawer-kicker {
    font-family: var(--mono);
    font-size: 10px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--muted);
  }
  .drawer-title {
    font-size: 16px;
    font-weight: 850;
    margin-top: 3px;
    color: var(--ink);
    line-height: 1.25;
  }
  .drawer-file {
    display: inline-block;
    margin-top: 6px;
    font-family: var(--mono);
    font-size: 10.5px;
    font-weight: 600;
    padding: 2px 6px;
    border: 1px solid var(--border-soft);
    background: #ffffff;
    border-radius: 3px;
    color: var(--ink);
  }
  .drawer-close {
    appearance: none;
    border: 1.3px solid var(--border);
    background: #ffffff;
    color: var(--ink);
    font-family: var(--mono);
    font-size: 12px;
    font-weight: 800;
    width: 26px;
    height: 26px;
    border-radius: 4px;
    cursor: pointer;
    flex-shrink: 0;
  }
  .drawer-close:hover { background: var(--ink); color: #ffffff; }
  .drawer-body {
    padding: 14px 16px 20px 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .drawer-sec h4 {
    font-family: var(--mono);
    font-size: 10.5px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--ink);
    border-bottom: 1px solid var(--border-soft);
    padding-bottom: 4px;
    margin-bottom: 6px;
  }
  .drawer-sec p {
    font-size: 12.5px;
    line-height: 1.5;
    color: var(--ink-2);
  }
  .drawer-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .dtag {
    font-family: var(--mono);
    font-size: 10px;
    font-weight: 700;
    padding: 3px 7px;
    border: 1px solid var(--border);
    border-radius: 3px;
    background: var(--surface-3);
  }

  /* Expandable Citations & Specs Modal */
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(9, 9, 11, 0.42);
    display: none;
    align-items: center;
    justify-content: center;
    padding: 24px;
    z-index: 30;
  }
  .modal-backdrop.open { display: flex; }
  .modal-card {
    width: min(1440px, 96vw);
    max-height: 88vh;
    overflow-y: auto;
    background: #ffffff;
    border: 2px solid var(--ink);
    border-radius: 8px;
    padding: 18px 20px;
    box-shadow: 0 24px 60px rgba(0,0,0,0.18);
  }
  .modal-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    border-bottom: 2px solid var(--ink);
    padding-bottom: 10px;
    margin-bottom: 14px;
  }
  .modal-head h2 {
    font-size: 16px;
    font-weight: 850;
  }
  .footer-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
    gap: 14px;
  }
  .ref-box {
    border: 1.4px solid #18181b;
    border-radius: 6px;
    padding: 12px 14px;
    background: #ffffff;
  }
  .ref-box h3 {
    font-family: var(--mono);
    font-size: 11px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    border-bottom: 1px solid var(--border-soft);
    padding-bottom: 5px;
    margin-bottom: 8px;
  }
  .ref-list { list-style: none; display: flex; flex-direction: column; gap: 6px; }
  .ref-list li { font-size: 12px; line-height: 1.42; color: #27272a; }
  .ref-list strong { color: #09090b; }
  .ref-list code {
    font-family: var(--mono); font-size: 10.6px;
    background: #f4f4f5; border: 1px solid #e4e4e7; padding: 0 4px; border-radius: 3px;
  }
  .cite { font-family: var(--mono); font-weight: 800; margin-right: 4px; }
</style>
</head>
<body>
<div class="shell">
  <header class="topbar">
    <div class="brand">
      <h1>Alumnx AI Labs — FDE Conversational Agent Architecture</h1>
      <p>Interactive Schematic · Scroll to zoom · Drag to pan · Click any component to inspect encryption, code &amp; citations</p>
    </div>

    <div class="controls">
      <div class="seg-group" id="scope-filters" role="group" aria-label="Subsystem Filter">
        <button class="btn active" data-filter="all">All</button>
        <button class="btn" data-filter="chat">KB Chat</button>
        <button class="btn" data-filter="resume">Resume + MCP</button>
        <button class="btn" data-filter="auth">Neon Auth &amp; Crypto</button>
        <button class="btn" data-filter="public">Exa &amp; Context.dev</button>
        <button class="btn" data-filter="analytics">Analytics</button>
      </div>

      <div class="seg-group" role="group" aria-label="Zoom Controls">
        <button class="btn" id="btn-zoom-out" title="Zoom out (-)">−</button>
        <span class="zoom-readout" id="zoom-readout">100%</span>
        <button class="btn" id="btn-zoom-in" title="Zoom in (+)">+</button>
        <button class="btn" id="btn-fit" title="Fit diagram to screen (0)">Fit</button>
        <button class="btn" id="btn-100" title="100% native size">1:1</button>
      </div>

      <button class="btn solo" id="btn-refs">References [1–7]</button>
      <button class="btn solo" id="btn-dl-svg">SVG</button>
      <button class="btn solo solid" id="btn-dl-png">Export 3× PNG</button>
      <button class="btn solo" id="btn-fullscreen" title="Fullscreen">⛶</button>
    </div>
  </header>

  <main class="workspace">
    <div class="viewport" id="viewport">
      <div class="stage" id="stage">
        <div class="sheet-wrap">
          ${diagramSvg}
        </div>
      </div>

      <div class="hud-hint">
        <span><span class="hud-line-solid"></span>Encrypted Grounded Path</span>
        <span><span class="hud-line-dashed"></span>Public Web Only (Zero PII)</span>
        <span>Wheel: Zoom · Drag: Pan · Click Card: Inspect · Keys: + / − / 0</span>
      </div>
    </div>

    <aside class="drawer closed" id="drawer" aria-label="Component Inspector">
      <div class="drawer-head">
        <div>
          <div class="drawer-kicker" id="d-kind">Component</div>
          <div class="drawer-title" id="d-title">Select any node</div>
          <div class="drawer-file" id="d-file">—</div>
        </div>
        <button class="drawer-close" id="drawer-close" title="Close (Esc)">×</button>
      </div>
      <div class="drawer-body">
        <div class="drawer-sec">
          <h4>Role &amp; Data Flow</h4>
          <p id="d-summary"></p>
        </div>
        <div class="drawer-sec">
          <h4>Encryption &amp; Privacy Boundary</h4>
          <p id="d-privacy"></p>
        </div>
        <div class="drawer-sec">
          <h4>Primary Citations</h4>
          <div class="drawer-tags" id="d-citations"></div>
        </div>
      </div>
    </aside>
  </main>
</div>

<div class="modal-backdrop" id="refs-modal">
  <div class="modal-card">
    <div class="modal-head">
      <h2>Process Flow, Encryption Invariants &amp; Primary Citations [1]–[7]</h2>
      <button class="drawer-close" id="refs-close" title="Close">×</button>
    </div>
    ${sharedFooterHtml}
  </div>
</div>

<script>
(() => {
  const DATA = ${JSON.stringify(INSPECTOR_DATA)};
  const SVG_W = 1920, SVG_H = 820;
  const viewport = document.getElementById("viewport");
  const stage = document.getElementById("stage");
  const readout = document.getElementById("zoom-readout");
  const drawer = document.getElementById("drawer");
  const refsModal = document.getElementById("refs-modal");

  let scale = 1, tx = 0, ty = 0;
  let dragging = false, startX = 0, startY = 0, origTx = 0, origTy = 0, moved = false;

  function applyTransform() {
    stage.style.transform = "translate(" + tx.toFixed(1) + "px," + ty.toFixed(1) + "px) scale(" + scale.toFixed(4) + ")";
    readout.textContent = Math.round(scale * 100) + "%";
  }

  function fitToViewport(pad = 28) {
    const r = viewport.getBoundingClientRect();
    const sx = (r.width - pad * 2) / SVG_W;
    const sy = (r.height - pad * 2) / SVG_H;
    scale = Math.max(0.25, Math.min(2.0, Math.min(sx, sy)));
    tx = (r.width - SVG_W * scale) / 2;
    ty = Math.max(18, (r.height - SVG_H * scale) / 2 - 12);
    applyTransform();
  }

  function zoomAt(factor, cx, cy) {
    const next = Math.max(0.3, Math.min(4.0, scale * factor));
    const ratio = next / scale;
    tx = cx - (cx - tx) * ratio;
    ty = cy - (cy - ty) * ratio;
    scale = next;
    applyTransform();
  }

  viewport.addEventListener("wheel", (e) => {
    e.preventDefault();
    const r = viewport.getBoundingClientRect();
    const factor = e.deltaY < 0 ? 1.12 : 1 / 1.12;
    zoomAt(factor, e.clientX - r.left, e.clientY - r.top);
  }, { passive: false });

  viewport.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    dragging = true;
    moved = false;
    startX = e.clientX;
    startY = e.clientY;
    origTx = tx;
    origTy = ty;
    viewport.classList.add("dragging");
    viewport.setPointerCapture(e.pointerId);
  });

  viewport.addEventListener("pointermove", (e) => {
    if (!dragging) return;
    const dx = e.clientX - startX;
    const dy = e.clientY - startY;
    if (Math.abs(dx) > 4 || Math.abs(dy) > 4) moved = true;
    tx = origTx + dx;
    ty = origTy + dy;
    applyTransform();
  });

  function stopDrag(e) {
    if (!dragging) return;
    dragging = false;
    viewport.classList.remove("dragging");
    try { viewport.releasePointerCapture(e.pointerId); } catch {}
  }
  viewport.addEventListener("pointerup", stopDrag);
  viewport.addEventListener("pointercancel", stopDrag);

  // Zoom toolbar
  document.getElementById("btn-zoom-in").addEventListener("click", () => {
    const r = viewport.getBoundingClientRect();
    zoomAt(1.2, r.width / 2, r.height / 2);
  });
  document.getElementById("btn-zoom-out").addEventListener("click", () => {
    const r = viewport.getBoundingClientRect();
    zoomAt(1 / 1.2, r.width / 2, r.height / 2);
  });
  document.getElementById("btn-fit").addEventListener("click", () => fitToViewport());
  document.getElementById("btn-100").addEventListener("click", () => {
    const r = viewport.getBoundingClientRect();
    scale = 1;
    tx = (r.width - SVG_W) / 2;
    ty = Math.max(18, (r.height - SVG_H) / 2);
    applyTransform();
  });
  document.getElementById("btn-fullscreen").addEventListener("click", () => {
    if (!document.fullscreenElement) document.documentElement.requestFullscreen?.();
    else document.exitFullscreen?.();
  });

  // Subsystem scope filters
  const nodes = Array.from(document.querySelectorAll(".arch-node"));
  const edges = Array.from(document.querySelectorAll(".arch-edge, .arch-edge-badge"));
  document.querySelectorAll("#scope-filters .btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("#scope-filters .btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      const filter = btn.dataset.filter;
      nodes.forEach((n) => {
        const sc = (n.dataset.scopes || "").split(" ");
        n.classList.toggle("dimmed", filter !== "all" && !sc.includes(filter));
      });
      edges.forEach((ed) => {
        const sc = (ed.dataset.scopes || "").split(" ");
        ed.classList.toggle("dimmed", filter !== "all" && !sc.includes(filter));
      });
    });
  });

  // Click-to-inspect drawer
  function openNode(id) {
    const info = DATA[id];
    if (!info) return;
    nodes.forEach((n) => n.classList.toggle("selected", n.dataset.node === id));
    document.getElementById("d-kind").textContent = info.kind;
    document.getElementById("d-title").textContent = info.title;
    document.getElementById("d-file").textContent = info.file;
    document.getElementById("d-summary").textContent = info.summary;
    document.getElementById("d-privacy").textContent = info.privacy;
    const cwrap = document.getElementById("d-citations");
    cwrap.replaceChildren();
    info.citations.forEach((c) => {
      const span = document.createElement("span");
      span.className = "dtag";
      span.textContent = c;
      cwrap.appendChild(span);
    });
    drawer.classList.remove("closed");
    setTimeout(() => fitToViewport(), 170);
  }

  nodes.forEach((n) => {
    n.addEventListener("click", (e) => {
      if (moved) return;
      e.stopPropagation();
      openNode(n.dataset.node);
    });
  });

  document.getElementById("drawer-close").addEventListener("click", () => {
    drawer.classList.add("closed");
    nodes.forEach((n) => n.classList.remove("selected"));
    setTimeout(() => fitToViewport(), 170);
  });

  // References modal
  document.getElementById("btn-refs").addEventListener("click", () => refsModal.classList.add("open"));
  document.getElementById("refs-close").addEventListener("click", () => refsModal.classList.remove("open"));
  refsModal.addEventListener("click", (e) => { if (e.target === refsModal) refsModal.classList.remove("open"); });

  // Export SVG
  document.getElementById("btn-dl-svg").addEventListener("click", () => {
    const svgEl = document.getElementById("arch-svg");
    const blob = new Blob([new XMLSerializer().serializeToString(svgEl)], { type: "image/svg+xml;charset=utf-8" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = "alumnx-fde-agent-architecture.svg";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1500);
  });

  // Export 3x High-Res PNG right from browser
  document.getElementById("btn-dl-png").addEventListener("click", () => {
    const svgEl = document.getElementById("arch-svg");
    const xml = new XMLSerializer().serializeToString(svgEl);
    const img = new Image();
    img.onload = () => {
      const dpr = 3;
      const canvas = document.createElement("canvas");
      canvas.width = SVG_W * dpr;
      canvas.height = SVG_H * dpr;
      const ctx = canvas.getContext("2d");
      ctx.fillStyle = "#ffffff";
      ctx.fillRect(0, 0, canvas.width, canvas.height);
      ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
      canvas.toBlob((blob) => {
        if (!blob) return;
        const a = document.createElement("a");
        a.href = URL.createObjectURL(blob);
        a.download = "alumnx-fde-agent-architecture-5760x2460.png";
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      }, "image/png");
    };
    img.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(xml);
  });

  // Keyboard shortcuts
  window.addEventListener("keydown", (e) => {
    if (e.key === "=" || e.key === "+") { const r = viewport.getBoundingClientRect(); zoomAt(1.18, r.width / 2, r.height / 2); }
    else if (e.key === "-") { const r = viewport.getBoundingClientRect(); zoomAt(1 / 1.18, r.width / 2, r.height / 2); }
    else if (e.key === "0") fitToViewport();
    else if (e.key === "Escape") {
      refsModal.classList.remove("open");
      drawer.classList.add("closed");
      nodes.forEach((n) => n.classList.remove("selected"));
    }
  });

  window.addEventListener("resize", () => fitToViewport());
  fitToViewport();
})();
</script>
</body>
</html>
`;

fs.writeFileSync(path.join(__dirname, "agent-architecture.html"), interactiveHtml, "utf8");
fs.writeFileSync(path.join(__dirname, "agent-architecture-print.html"), printHtml, "utf8");
fs.writeFileSync(path.join(__dirname, "agent-architecture.svg"), diagramSvg, "utf8");
console.log("Wrote interactive agent-architecture.html, static agent-architecture-print.html, and agent-architecture.svg");
