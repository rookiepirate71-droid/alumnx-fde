
(() => {
  const DATA = {"node-user":{"kind":"Client Actor","title":"User / Candidate","file":"Browser SPA · Guest access","scopes":["all","chat","resume","auth","analytics","public"],"summary":"Interacts through a responsive WhatsApp-style web app without a mandatory login wall; optional Neon Auth sign-in unlocks cross-device sync and email follow-ups.","privacy":"HTTPS TLS in transit; zero third-party ad trackers; optional email identity stored only in Neon Auth if explicitly opted in.","citations":["[2] Participant Guide — General Requirements"]},"node-ui":{"kind":"Scope 1, 2 & 3 Frontend","title":"Alumnx web workspace","file":"web/index.html · web/app.js · web/app.css","scopes":["all","chat","resume","auth","analytics"],"summary":"Browser workspace with persistent multi-turn thread history, inline PDF/DOCX resume upload, grounded KB citation links, explicit per-message ratings (Happy / Neutral / Unhappy), an AlumnxAuth modal (/alumnx-loop.mp4 brand video · Magic Link + Password + Guest), a non-invasive Proof Drawer that shows the cited KB passage in-app, and a 90-second interactive tour.","privacy":"Same-origin X-Alumnx CSRF header, strict CSP (default-src 'self', frame-ancestors 'none'), no sensitive secrets in browser storage.","citations":["[1] Alumnx Knowledge Base","[2] Participant Guide — Scopes 1–3"]},"node-neon-auth":{"kind":"Identity & Email Follow-Ups","title":"Neon Auth (Managed Better Auth)","file":"src/auth.rs · neon_auth.\"user\" + jwks","scopes":["all","auth"],"summary":"Provisioned Managed Better Auth on Neon Postgres 18 (Lakebase) with 15-minute Magic Links (shared SMTP auth@mail.myneon.app), email/password sign-in and sign-up, Google OAuth advertised in /api/auth/config, and EdDSA (Ed25519) JWKS verification in src/auth.rs. Powers the AlumnxAuth modal (/alumnx-loop.mp4) · Magic Link + Password + Guest, optional email follow-ups (/api/auth/magic-link) and cross-device sync while keeping anonymous guest mode frictionless.","privacy":"JWT verified via EdDSA JWKS (ed25519-dalek); follow-up emails and topics encrypted with AES-256-GCM (email_enc, topic_enc) inside follow_ups with Postgres RLS.","citations":["[4] Neon Auth (Managed Better Auth) — Live Endpoint"]},"node-dashboard":{"kind":"Scope 3 Analytics UI","title":"Live Analytics Dashboard","file":"GET /api/analytics · web/app.js","scopes":["all","analytics"],"summary":"Monitors question categories, latency, per-query & per-conversation input/output tokens and estimated USD cost, and strictly separates Human Provided feedback from AI Evaluated conversation sentiment.","privacy":"Reads strictly session-scoped / authenticated user rows via SHA-256(uuid) owner_hash and RLS; cannot view other users' chats.","citations":["[2] Participant Guide — Scope 3 Rubric"]},"node-guard":{"kind":"Security & Crypto Layer","title":"Session, CSRF & Crypto Guard","file":"src/main.rs :: protect() · src/crypto.rs (AES-256-GCM)","scopes":["all","chat","resume","auth","analytics"],"summary":"Enforces HttpOnly SameSite=Strict UUIDv4 cookies (or verified Neon Auth EdDSA JWT), Origin/Sec-Fetch-Site CSRF protection, CSP/nosniff/no-store headers, a 20 req/min per-owner and 400,000-token sliding-window budget, and AES-256-GCM field encryption.","privacy":"SHA-256(uuid) owner_hash isolates browser sessions in SQL; AES-256-GCM encrypts stored question_enc, reply_enc, email_enc, and topic_enc with unique 96-bit nonces and owner_hash AAD.","citations":["[2] Evaluation — Cost & Security (10 pts)","[4] Neon VerifyFull TLS"]},"node-orchestrator":{"kind":"Core Agent Runtime","title":"Rust Agent Orchestrator","file":"src/main.rs · src/agent.rs · src/jobs.rs (Axum 0.8 + Tokio)","scopes":["all","chat","resume","auth","analytics","public"],"summary":"Routes hosted or loopback inference, grounded facts, job searches and file uploads. A bounded context is read from the current owner’s conversation. A normal question runs answer selection and sentiment concurrently.","privacy":"Public search accepts a filtered topic. Candidate files and conversation history are outside that route.","citations":["[2] Participant Guide","[7] Native Rust Benchmark (95 ms)"]},"node-parser":{"kind":"Scope 2 · Résumé extraction","title":"In-Memory Resume Parser","file":"src/resume.rs (pdftotext + quick-xml ZIP)","scopes":["all","resume"],"summary":"Parses PDF (up to 4 MB via env-cleared pdftotext subprocess with 6 s timeout & 256 KB stdout cap) and DOCX (ZIP-bomb & VBA macro guards, DOCTYPE rejection) entirely in RAM. Extracts only canonical skills, years of experience, and degrees.","privacy":"The uploaded bytes are processed in memory. The candidate profile and returned links are part of the encrypted reply. Job search gets a structured query, not the original document.","citations":["[2] Rule 7 — Resume Safety & Privacy"]},"node-ranker":{"kind":"Scope 2 Custom Ranking","title":"Rust Fit Ranker","file":"src/rank.rs :: fit() · bench/compare.py","scopes":["all","resume"],"summary":"Goes beyond raw MCP search_jobs_by_resume output by scoring skill overlap and experience gaps deterministically: (100 * matched / listed) - min(missing_years * 8, 50), surfacing transparent fit scores, matched skills, and missing gaps.","privacy":"Skill matches contribute to the score. Missing experience reduces it. Listings without recognized skills have no fit percentage.","citations":["[2] Scope 2 — Ranking Beyond Raw MCP","[7] Native Scoring Benchmark"]},"node-gateway":{"kind":"AI Inference Plane","title":"Inference: local Qwen3, guarded gateway or optional Gemini","file":"src/agent.rs :: answer() · sentiment() · check_rates()","scopes":["all","chat","analytics"],"summary":"Three inference lanes: local Qwen3-1.7B via llama.cpp when LOCAL_LLM_PORT is set; a Neon gateway model only when both configured models are verified $0/$0 at startup (the gate fails closed on current prices); optional Gemini 2.5 Flash ($0.30/$2.50 per 1M) when a server or BYOK key is provided; deterministic lexical-kb-v1 retrieval + lexicon-v1 sentiment answer when inference is unavailable. Answer selection returns evidence IDs for a curated response; sentiment is an independent classification on the same lane.","privacy":"Neon inference is skipped when the prices checked at startup are missing or nonzero. Optional provider keys have separate billing. Local inference is not a guarantee of free hosting.","citations":["[4] Neon AI Gateway & Catalog Rates"]},"node-kb":{"kind":"Scope 1 Grounding Store","title":"Alumnx Curated Knowledge Base","file":"knowledge.json (54 Verified Facts)","scopes":["all","chat"],"summary":"Compiled directly from Alumnx's official Knowledge Base and updated Company Overview / Participant Guide. The LLM only returns 1–3 Fact IDs; the Rust server renders verified text with #heading= deep links, flags the Dec 28/29 start and 6 vs 7 Jan results discrepancy, and abstains cleanly to support@alumnx.com on misses.","privacy":"Rust resolves valid identifiers to reviewed answers. A wrong identifier can still select the wrong answer; links make that visible.","citations":["[1] Alumnx Official KB Doc","[2] Participant Guide Doc"]},"node-alumnx-mcp":{"kind":"Scope 2 Read-Only Jobs MCP","title":"Alumnx Jobs MCP Portal","file":"src/mcp.rs :: job_search() · valid_portal()","scopes":["all","resume"],"summary":"Validates the negotiated protocol, pins the Alumnx host and permits two read-only searches: search_jobs_by_resume and search_jobs_by_keyword. The personalized connection stays on the server.","privacy":"Host strictly pinned to api.alumnx.com (blocks SSRF/redirects); post_job is completely unreachable by code whitelist; receives only extracted non-PII skill profile.","citations":["[2] MCP Quick Guide","[3] MCP negotiation"]},"node-exa-mcp":{"kind":"Dedicated Public Tool #1","title":"Exa Public MCP (Alumnx Articles)","file":"src/mcp.rs :: articles() · mcp.exa.ai","scopes":["all","public"],"summary":"Individually routed MCP connection to https://mcp.exa.ai/mcp running web_search_advanced_exa strictly pinned to includeDomains: ['alumnx.com'] for fresh Alumnx blog guides, workshop events, and public updates.","privacy":"Public-only airgap: NEVER receives private chat history, session IDs, user emails, or uploaded resume text.","citations":["[5] Exa MCP — Domain-Pinned Public Search"]},"node-context-mcp":{"kind":"Dedicated Public Tool #2","title":"Context.dev MCP (Live Market Context)","file":"https://mcp.context.dev/mcp · protected endpoint","scopes":["all","public","resume"],"summary":"A separate MCP search service dedicated to enriching public career/role context (e.g., public company overview or skill-demand references for matched job titles).","privacy":"Receives a filtered topic, not the uploaded file. Keep personal information out of public searches.","citations":["[6] Context.dev MCP — Live Web & OAuth 2.1"]},"node-postgres":{"kind":"Encrypted Persistence Layer","title":"Neon Postgres 18 (Lakebase) — Encrypted Vault","file":"schema.sql · Neon Postgres 18 (RLS + FORCE RLS)","scopes":["all","chat","auth","analytics"],"summary":"Neon Postgres persists scoped conversations, per-turn feedback, encrypted credential records and API events. Database billing is independent of model usage.","privacy":"Double encryption: AES-256-GCM application-level ciphertext + Neon storage AES-256 + SHA-256(uuid) owner_hash + Postgres RLS with FORCE ROW LEVEL SECURITY.","citations":["[4] Neon Scale Plan & Postgres 18"]},"node-ledger":{"kind":"Scope 1 & 3 Metering Engine","title":"Stage-Wise Token, Cost & Dual-Sentiment Ledger","file":"turns.stages (JSONB) · turns.feedback vs turns.sentiment","scopes":["all","chat","analytics"],"summary":"Each stage exposes its returned input and output token counts. Query and thread views include estimated model costs, latency and ratings where available.","privacy":"The analytics endpoint is scoped to the current user. An unanswered survey remains unrated.","citations":["[2] Scope 1 & Scope 3 Metering Specs","[4] Model usage"]},"engineering-0":{"title":"Hermes Kanban","kind":"Engineering only","file":"Work assignment and review","scopes":["all","build"],"summary":"The dispatcher scheduled implementation and review tasks. The route ledger records evidence from runs. The final documentation and film pass runs serially without workers.","privacy":"No access required from the chat request path. Keep credentials and user content out of engineering reports.","citations":["[8] Engineering guide"]},"engineering-1":{"title":"SiYuan","kind":"Engineering only","file":"Shared workspace","scopes":["all","build"],"summary":"The shared notebook keeps status, test reports and handoffs. Hermes owns scheduling. A notebook update does not execute a task.","privacy":"No access required from the chat request path. Keep credentials and user content out of engineering reports.","citations":["[8] Engineering guide"]},"engineering-2":{"title":"message-layer 1.4.0","kind":"Engineering only","file":"Agent communication","scopes":["all","build"],"summary":"An authenticated loopback service lets the operator and agents exchange task messages. It is independent of the candidate chat and the live SSE monitor.","privacy":"No access required from the chat request path. Keep credentials and user content out of engineering reports.","citations":["[8] Engineering guide"]},"engineering-3":{"title":"Neon Postgres 18","kind":"Engineering only","file":"Separate messaging project","scopes":["all","build"],"summary":"The messaging server uses its own Postgres database. Restart and suspend/resume tests checked durability. The organization shares billing, not application tables.","privacy":"No access required from the chat request path. Keep credentials and user content out of engineering reports.","citations":["[8] Engineering guide"]},"engineering-4":{"title":"Release and film","kind":"Engineering only","file":"Independent checks and capture","scopes":["all","build"],"summary":"Release checks exercise the Rust binary. Only staged sample data and reviewed screens belong in the demo. Film tools are not dependencies of the running assistant.","privacy":"No access required from the chat request path. Keep credentials and user content out of engineering reports.","citations":["[8] Engineering guide"]}};
  const SVG_W = 1920, SVG_H = 1024;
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
    scale = Math.max(0.05, Math.min(2.0, Math.min(sx, sy)));
    tx = (r.width - SVG_W * scale) / 2;
    ty = Math.max(18, (r.height - SVG_H * scale) / 2 - 12);
    applyTransform();
  }

  function zoomAt(factor, cx, cy) {
    const next = Math.max(0.05, Math.min(4.0, scale * factor));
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
    if (!e.target.closest(".arch-node")) viewport.setPointerCapture(e.pointerId);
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
    drawer.inert=false; drawer.classList.remove("closed"); document.getElementById("drawer-close").focus({preventScroll:true});
    setTimeout(() => fitToViewport(), 170);
  }

  const picker=document.getElementById('inspect-select');
  nodes.forEach(n=>picker.add(new Option(DATA[n.dataset.node].title,n.dataset.node)));
  picker.addEventListener('change',()=>{if(picker.value){previousNode=picker;openNode(picker.value);picker.value='';}});
  let previousNode;
  drawer.inert=true;
  nodes.forEach((n) => {
    n.setAttribute('tabindex','0'); n.setAttribute('role','button'); n.setAttribute('aria-label',DATA[n.dataset.node].title);
    n.addEventListener('keydown',e=>{ if(e.key==='Enter'||e.key===' '){e.preventDefault();previousNode=n;openNode(n.dataset.node);} });
    n.addEventListener("click", (e) => {
      if (moved) return; previousNode=n;
      e.stopPropagation();
      openNode(n.dataset.node);
    });
  });

  document.getElementById("drawer-close").addEventListener("click", () => {
    drawer.classList.add("closed"); drawer.inert=true; previousNode?.focus({preventScroll:true});
    nodes.forEach((n) => n.classList.remove("selected"));
    setTimeout(() => fitToViewport(), 170);
  });

  // References modal
  document.getElementById("btn-refs").addEventListener("click", () => {refsModal.classList.add("open");document.querySelector(".shell").inert=true;document.getElementById("refs-close").focus()});
  document.getElementById("refs-close").addEventListener("click", () => {refsModal.classList.remove("open");document.querySelector(".shell").inert=false;document.getElementById("btn-refs").focus()});
  refsModal.addEventListener("click", (e) => { if (e.target === refsModal) document.getElementById("refs-close").click(); });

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
        a.download = "alumnx-fde-agent-architecture-5760x3072.png";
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
      if(refsModal.classList.contains("open")) document.getElementById("refs-close").click(); else if(!drawer.inert) document.getElementById("drawer-close").click();
    }
  });

  window.addEventListener("resize", () => fitToViewport());
  fitToViewport();
})();
