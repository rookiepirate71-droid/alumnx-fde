# Alumnx AI Labs — FDE Conversational Agent

A Rust and Axum chat assistant for the Alumnx AI Labs FDE Talent Hunt. It answers from a curated knowledge base, compares a résumé with Alumnx Jobs, and keeps explicit feedback separate from inferred sentiment.

## Submission & Deliverables

- **Final deadline:** Sunday, 3 January 2027, 23:59:59 IST (Participant Guide §9). **Architecture form:** by 2 January 2027 (the guide gives the date only; no clock time).
- **Architecture form:** https://forms.gle/6LDgVJLk9NKWiH869
- **Deliverables form:** https://forms.gle/qhPwLFgRcu87NuwNA
- **Deployed application:** pending deployment — **guest access is enabled**. Click **Continue as guest**; no test login or test credentials are needed. Optional email magic-link / password sign-in enables cross-device history and email follow-ups.
- **GitHub repository:** https://github.com/rookiepirate71-droid/alumnx-fde
- **Explanation video (2–3 minutes, viewable by anyone with the link):** pending publication
  - `Alumnx-Explanation.mp4` (2:50) and supplemental `Alumnx-Walkthrough.mp4` (6:00), both 1080p24 with English captions. See [chapter times](docs/SUBMISSION_ANSWERS.md). Publish only the reviewed cuts.
- **Architecture flowchart:** `docs/architecture/agent-architecture.html` (interactive, also served at `/architecture`), `docs/architecture/agent-architecture.png` (5760×4500 print sheet), `docs/architecture/agent-architecture.svg` (vector), `docs/architecture/agent-architecture-print.html`.

## The Customer Problem

A student sees different Talent Hunt launch dates (28 vs 29 December 2026) and results dates (6 vs 7 January 2027) in Alumnx's own documents. Our agent shows both sources and the deadline they agree on (3 January 2027, 23:59:59 IST), answers program and fee questions with citations, and in the same WhatsApp-style chat compares a PDF/DOCX résumé against the read-only Alumnx Jobs MCP to rank current roles. Unsupported questions get a support handoff, never an invented answer.

## How to Review in 3 Minutes

1. Open the deployed URL (guest access, no login). Ask "When does the Talent Hunt start?" → both start dates, results dates and the agreed deadline with sources; ask a fee question → cited answer; reload → history persists; ask something off-KB → support handoff.
2. Upload your own PDF or DOCX résumé → structured profile + ranked jobs with portal links and matched/missing skills.
3. Rate a reply Happy/Neutral/Not happy → open the Analytics panel and confirm the **Human Provided** and **AI Evaluated** distributions are separate.
4. Click a cited link-card → the non-invasive **Proof Drawer** shows the stored passage for that heading; press **Take the 90-second tour** for 3 guided probes (cited answer, honest "I don't know", résumé match).
5. Open `https://<DEPLOYED-URL>/architecture` for the interactive architecture explorer.

## Architecture: runtime and engineering

[Overview](docs/index.html) · [Stack and skills](docs/stack.html) · [Explorer](docs/architecture/agent-architecture.html) · [Evaluation](docs/EVAL_REPORT.md) · [Submission notes](docs/SUBMISSION_ANSWERS.md)

```text
Browser → Rust / Axum / Tokio → owner scope, rate and concurrency checks
  Chat    → evidence selection + sentiment → reviewed answers and sources
  Résumé  → Poppler or quick-xml → Jobs MCP (read only) → Rust ranking
  Public  → Exa or Context.dev → public results
  Storage → SQLx → Neon Postgres 18 (application) → analytics and history
  Monitor → in-process event buffer → SSE → browser

Engineering only, outside the candidate request path
  Hermes Kanban → SiYuan board, reports and review notes
  Team clients → message-layer (REST, WebSocket, MCP) → separate Neon Postgres 18
  Cargo → Chrome / Playwright → sample capture → render and decode checks
```

Open `/overview` for the landing page. `/` still opens chat directly. `/stack.html` lists the tools and skills. `/architecture` includes a separate Engineering filter. A static copy of `docs/` links to local setup instead of assuming an active deployment.

Hermes Kanban handled dependencies and retries. Advanced delegation tracked DeepSeek (Nous) and GPT-6.3 Astra (Codex) runs. SiYuan stored handoffs. The authenticated Node.js message-layer 1.4.0 service exposes 14 MCP tools for team coordination, with threaded messages and an audit chain. Its initial PGlite store was replaced by a dedicated Neon project. The app does not forward candidate conversations to it. Team services are not required to run the agent.

Neon MCP configured both projects with 60-second idle suspension. The application can scale from 0.25 to 0.5 CU; the messaging database uses 0.25 CU. A shared $9 suspension threshold targets a $10 monthly budget. Billing can lag by 1–2 hours and storage continues during suspension, so this is not a guaranteed ceiling.

The film workspace uses BloodGrip camera paths, headless Blender, existing Voyager L4 plates, Bloodshot tooling, recorded browser interactions, Kokoro narration, Faster-Whisper alignments and FFmpeg. Only the demonstration uses these assets.

## Interactive Architecture & Schematic

- **Interactive zoomable explorer:** `docs/architecture/agent-architecture.html` (also served live at `GET /architecture`)
- **Print PNG (5760×4500):** `docs/architecture/agent-architecture.png`
- **Renderer:** `node docs/architecture/render.mjs` generates the HTML, CSS, JavaScript and SVG. Capture the print HTML at 1920×1500 with Chrome device scale 3 for the PNG. Keep the CSS and JS beside each HTML file.

![Alumnx AI Labs FDE Conversational Agent Architecture](docs/architecture/agent-architecture.png)

## Capabilities (Scopes 1–3)

1. **Scope 1 — Grounded Knowledge-Base Chat, Memory & Metering**
   - Grounded strictly in 54 curated passages (`knowledge.json`, repo root) extracted from Alumnx AI Labs' official Knowledge Base and Participant Guide, with `#heading=` deep-link citations. Where the two official documents disagree — 28 vs 29 Dec 2026 launch and 6 vs 7 Jan 2027 results — the assistant shows both and the submission deadline they agree on (3 Jan 2027, 23:59:59 IST).
   - Invalid or missing evidence IDs lead to a handoff to `support@alumnx.com`. A model may still choose the wrong passage; the linked source and the Proof Drawer make that visible.
   - Persistent multi-turn thread history across sessions stored with **AES-256-GCM** field encryption (`question_enc`, `reply_enc`) bound to `SHA-256` `owner_hash` AAD. Guest sessions survive reloads; optional Neon Auth sign-in unlocks cross-device sync and email follow-ups.
   - Per-query and per-thread input/output token counts, per-stage latency and estimated model cost (`nano_usd`). Metering covers model calls only, not database, hosting or hardware.
   - **Inference paths, in order:** (1) a server `GEMINI_API_KEY` or a user BYOK key → Gemini 2.5 Flash answer selection, metered at $0.30 input / $2.50 output per 1M tokens (`nano_usd = input×300 + output×2500`); (2) `LOCAL_LLM_PORT` set → Qwen3-1.7B via a loopback llama.cpp server, `nano_usd = 0`, Neon gateway disabled; (3) no local port → Neon AI Gateway is enabled only if `check_rates()` confirms at startup that **both** `deepseek-v4-1-flash-1214-fast` and `kimi-k3-1-pro-fast` are $0 input and $0 output per 1M in `neon.com/models.json`, otherwise the gate fails closed (on 29 Dec 2026 they list $0.50/$2.00 and $4.00/$20.00 per 1M); (4) if inference is unavailable, deterministic lexical retrieval (`lexical-kb-v1`) answers. Sentiment is classified in parallel on the same lane with a deterministic lexicon fallback (`lexicon-v1`), never from the human rating.
   - Because the shipped configuration has no `LOCAL_LLM_PORT` or `GEMINI_API_KEY` and the live gateway catalogue is not $0/$0, the app answers from the deterministic `lexical-kb-v1` lane and records `lexicon-v1` sentiment. Setting either variable or a zero-rated gateway model enables model-based selection; no claim of free infrastructure is made.

2. **Scope 2 — In-memory résumé analysis and deterministic job ranking**
   - In-memory **PDF** (`pdftotext` with `env_clear()`, 6 s timeout, 256 KB stdout cap) and **DOCX** (`quick-xml` with ZIP-bomb, VBA macro, and DOCTYPE rejection) parsing up to 4 MB.
   - Extracts skills, years of experience and education. The file is not persisted. The profile and job links appear in the encrypted stored reply.
   - Uses the complete portal-issued Alumnx Jobs link. Only `search_jobs_by_resume` and `search_jobs_by_keyword` are available; `post_job` is unreachable by code allowlist.
   - Rust uses the integer percentage of recognized skills matched, less eight points per missing year (penalty capped at 50), floored at zero. Missing listed skills means insufficient data, not a positive score.

3. **Scope 3 — Live Analytics Dashboard, Dual-Source Sentiment & Neon Auth**
   - Clearly separates **Human Provided Feedback** (`Happy` / `Neutral` / `Not happy`, stored in `turns.feedback`) from **AI Evaluated Sentiment** (`happy` / `neutral` / `unhappy`, stored in `turns.sentiment`), inferred in parallel on the configured inference lane with a deterministic lexicon fallback (`lexicon-v1`); the sentiment stage records `nano_usd = 0` on zero-rated and local lanes. Unrated turns are never counted as neutral.
   - Dashboard displays: question category distribution; user satisfaction and feedback distribution (Human Provided); AI Evaluated sentiment distribution kept separate; per-conversation analytics (turns, topics, tokens, latency, USD); per-query stage-wise token/USD breakdowns; and a live SSE monitor (`/api/monitor/stream`).
   - Optional **Neon Auth** (Managed Better Auth: 15-minute Magic Link via `auth@mail.myneon.app`, email + password sign-in/sign-up, Google OAuth advertised in `/api/auth/config`; EdDSA JWKS verification in `src/auth.rs`) with AES-256-GCM encrypted follow-up storage (`follow_ups`), while preserving zero-login guest access. Sign-in is the **AlumnxAuth modal** (`web/auth-card.js` → `dialog#ax-auth`) with a looping brand video (`/alumnx-loop.mp4`) and three choices: magic link, password, Continue as guest. No Google button is exposed in the modal.
   - **Proof Drawer & 90-second tour:** clicking a cited link-card opens an in-app drawer of the stored `knowledge.json` passage for that `heading=` (falling back to the source document link), without blocking the chat. A "Take the 90-second tour" button runs 3 guided prompts in the composer (cited answer, honest "I don't know", résumé match).

4. **Dedicated Public Web MCP Airgap**
   - **Exa MCP** (`mcp.exa.ai`, `web_search_advanced_exa`, domain-pinned `alumnx.com`) for official public Alumnx articles.
   - Context.dev provides optional market research. A protocol handshake is not proof of an available search quota. The demo does not depend on this route.

## Design Decisions & Trade-offs

- **Rust + Axum + Tokio** — single binary, predictable memory, no GC; `tokio::join!` runs answer selection and sentiment concurrently and a `Semaphore(8)` caps in-flight pipelines.
- **Evidence-ID grounding over free-form generation** — the model returns 1–3 IDs from the 54-entry `knowledge.json`; Rust resolves them to reviewed text and source links and abstains to `support@alumnx.com` on misses. Trade-off: a model can still pick a wrong-but-real record, which is why every answer carries its source link and the Proof Drawer.
- **Deterministic Rust job ranking** — the guide says returning `search_jobs_by_resume` unchanged earns only basic marks, so `src/rank.rs` re-scores: `(100 × matched / listed) − min(missing_years × 8, 50)`, floored at 0, and surfaces matched and missing skills. No LLM in the ranking path.
- **Neon Postgres 18 (Lakebase) + AES-256-GCM + RLS** — application-level field encryption with `owner_hash` AAD (`src/crypto.rs`) plus row-level security with `FORCE ROW LEVEL SECURITY` (policies enforced even for the table-owner role); BYOK keys live in the encrypted `user_api_keys` vault. Résumé bytes are never persisted.
- **Read-only MCP with host pinning** — `src/mcp.rs` pins `api.alumnx.com`, validates the negotiated protocol, and allow-lists only `search_jobs_by_resume` and `search_jobs_by_keyword`; `post_job` is unreachable by code.
- **In-memory résumé parsing** — `pdftotext` runs `env_clear()` with a 6 s timeout and 256 KB stdout cap; DOCX parsing rejects ZIP bombs (>350 entries), `vbaProject.bin`, and DOCTYPE.
- **Fail-closed inference gate** — local Qwen3-1.7B via llama.cpp keeps the demo free; Gemini credits are the optional billed path; the Neon gateway lane fails closed when prices are not $0/$0; deterministic lexical retrieval (`lexical-kb-v1`) is always available.
- **Non-invasive UI enhancements** — the Proof Drawer and 90-second tour are progressive add-ons (`web/wow.js`, `/wow.css`) that add no mandatory steps and no login wall; guest access stays one click.

## Capacity & Scaling (200–300 users/day)

The design target is 200–300 daily users on one instance. A short concurrency test does not establish sustained capacity.

- **Stateless HTTP** — each request resolves its own owner (cookie or EdDSA JWT) and reads only its RLS-scoped rows; no sticky sessions.
- **Postgres** — `PgPoolOptions::max_connections(6)` behind Neon's pooled endpoint; 5 s acquisition timeout, 120 s idle and 600 s maximum lifetime.
- **Concurrency** — `Semaphore(8)` caps simultaneous answer+sentiment pipelines. After 5 s without a slot, the app returns 503 with `Retry-After`. Auth, key writes and probes also have burst limits (429); each owner gets 20 requests/min and a 400,000-token rolling one-hour budget (`X-RateLimit-*`, `X-TokenBudget-*`).
- **Inference** — local llama.cpp (`--parallel 2`) configures two parallel slots; throughput depends on hardware; beyond that, Gemini or a zero-rated gateway model adds provider-side concurrency, and lexical retrieval still answers during inference outages.
- **Résumés** — parsed in RAM, 4 MB cap, 6 s subprocess timeout, nothing queued or stored.
- **Known limit** — the rate limiter, SSE ring buffer and monitor counters are in-process. Horizontal scaling to several instances needs a shared limiter store and a shared SSE bus; for a single FDE demo instance this is a deliberate simplification.

## Security Hardening — OWASP-informed & PostgreSQL FORCE RLS

| Risk area | Control implemented | Where |
|---|---|---|
| Broken access control / tenant isolation | `owner_hash = SHA-256(uuid)` scoping, RLS `USING`/`WITH CHECK` on all 4 tables, `FORCE ROW LEVEL SECURITY`, `REVOKE ALL FROM PUBLIC`, every query in a transaction with `set_config('app.owner_hash', …)` | `schema.sql`, `src/main.rs` |
| Cryptographic failures | AES-256-GCM field encryption (`question_enc`, `reply_enc`, `email_enc`, `topic_enc`, `secret_enc`) with 96-bit random nonces and `owner_hash` AAD; unique-nonce, tamper and cross-owner AAD tests; Postgres TLS `verify-full` | `src/crypto.rs`, `src/keys.rs` |
| Injection | SQLx bound parameters; JSON schema validation of model output; evidence-ID allowlist against `knowledge.json`; ZIP/VBA/DOCTYPE and pdftotext stream guards | `src/agent.rs`, `src/resume.rs` |
| Authentication & session | HttpOnly `SameSite=Strict` cookies (+`Secure` off-loopback), EdDSA (Ed25519) JWKS verification for Neon Auth, `x-alumnx` + Origin + `Sec-Fetch-Site` CSRF guard, 15-minute magic links | `src/main.rs`, `src/auth.rs` |
| Resource exhaustion / DoS | 20 RPM + 400,000-token hourly window per owner, auth/key/probe rate limits, `Semaphore(8)`, body limits (chat 8 KB, résumé 4 MB, auth 2 KB), 6 s `pdftotext` timeout, 256 KB stdout cap | `src/ratelimit.rs`, `src/main.rs` |
| Prompt injection / LLM misuse | Untrusted-data framing in system prompts, evidence-ID grounding with support handoff on miss, sentiment classified independently from human rating, PII sanitizer for public MCP queries | `src/agent.rs`, `src/jobs.rs` |
| SSRF / outbound abuse | Host pinning to `api.alumnx.com`, redirects disabled, MCP tool allowlist (`post_job` unreachable), Exa `includeDomains: ["alumnx.com"]`, Context.dev PII-stripped topics only | `src/mcp.rs`, `src/jobs.rs` |
| Security headers & privacy | Strict CSP (`frame-ancestors 'none'`), `nosniff`, `Referrer-Policy: no-referrer`, `Permissions-Policy`, `Cache-Control: no-store`, zero third-party ad trackers, résumé bytes never persisted | `src/main.rs :: protect()` |

**Verification:** `cargo test --offline --locked -j 2` ran 19 binary, 45 evaluation and 3 read-only integration tests successfully. The opt-in live probe was skipped. Some module tests also run inside the evaluation harness.

**Coverage:** automated adversarial prompt-injection, MCP allowlist, abstention and golden-RAG regression tests live in `tests/hardening_eval.rs`; measured results and the full security/eval summary are in `docs/EVAL_REPORT.md`. An opt-in read-only Jobs MCP probe lives in `tests/jobs_readonly.rs`.

## Prerequisites

- **Rust** (1.85+ / Edition 2024)
- Poppler `pdftotext` on `PATH` for PDFs. On Windows set `PDFTOTEXT_BIN` to its absolute path if Git supplies Xpdf first. Xpdf cannot read this stdin stream.
- **Neon Postgres 18 (Lakebase)** database + **Neon AI Gateway** token (and optional **Neon Auth** branch URLs, **Alumnx Jobs MCP** link, **Gemini API key**, and **Context.dev API key**)

## Configuration

Copy `.env.example` to `.env` and fill in your credentials (never commit `.env`; keys stay in environment variables only):

```bash
cp .env.example .env
```

Required variables:
- `DATABASE_URL` — Neon pooled Postgres URI (`sslmode=verify-full`)
- `DATABASE_URL_UNPOOLED` — Neon direct Postgres URI (used by `--migrate`)
- `NEON_AI_GATEWAY_BASE_URL` — Branch AI Gateway base URL (`https://br-....neon.tech`)
- `NEON_AI_GATEWAY_TOKEN` — Neon AI Gateway bearer token
- `APP_ENCRYPTION_KEY` — 32-byte base64 master key for AES-256-GCM field encryption

Optional integrations:
- `ALUMNX_MCP_URL` — full personal Jobs link from the Alumnx portal. Do not truncate it or share it.
- `LOCAL_LLM_PORT` — port of an existing llama.cpp server on `127.0.0.1` serving Qwen3-1.7B (`--alias Qwen3-1.7B --ctx-size 6144 --parallel 2 --reasoning off`). Use a dedicated loopback port, not a public proxy. Also present as a commented optional example in `.env.example`.
- `PDFTOTEXT_BIN` — optional absolute path to Poppler `pdftotext` (commented optional example in `.env.example`).
- `GEMINI_API_KEY` & `GEMINI_MODEL` — Plugs Alumnx Gemini API credits directly into the primary answer stage
- `NEON_AUTH_BASE_URL` & `NEON_AUTH_JWKS_URL` — Enables Neon Auth Magic Link follow-ups and EdDSA JWT verification
- `CONTEXT_DEV_API_KEY` — Authenticated Context.dev MCP live web research
- `LISTEN_ADDR` — Bind address (default `127.0.0.1:4318`)
- `ALLOWED_ORIGIN` — Optional explicit origin allowlist for CORS

## Running Locally

```bash
# 0. Optional: start a loopback llama.cpp server for local Qwen3-1.7B inference
#    llama-server -m qwen3-1.7b.gguf --alias Qwen3-1.7B --ctx-size 6144 --parallel 2 --reasoning off --port 8080
#    then set LOCAL_LLM_PORT=8080 in .env

# 1. Run unit tests (crypto, auth, grounding, MCP host pinning, PII sanitizer, ranking, résumé parser)
cargo test

# 2. Apply idempotent Neon Postgres 18 schema (encrypted turns, follow_ups, RLS + FORCE RLS policies)
cargo run -- --migrate

# 3. Start the server
cargo run
```

Open `http://127.0.0.1:4318` for the WhatsApp-style agent & Analytics Dashboard, or `http://127.0.0.1:4318/architecture` for the interactive architecture viewer. Without local, keyed or zero-rated inference the app runs the deterministic `lexical-kb-v1` retrieval lane.

## Running with Docker

```bash
docker build -t alumnx-fde .
docker run --rm -p 4318:4318 --env-file .env -e LISTEN_ADDR=0.0.0.0:4318 alumnx-fde
```

## Project Layout

```text
src/
  main.rs       Axum HTTP server, CSRF/CSP guard, RLS transactions, SSE live monitor, routes
  agent.rs      Evidence selector, loopback model, optional providers, sentiment and retrieval
  auth.rs       Neon Auth (Managed Better Auth) EdDSA JWKS verifier, Magic Link & Email/Password flows
  crypto.rs     AES-256-GCM field vault (96-bit nonce + owner_hash AAD) & SHA-256 helpers
  keys.rs       Dedicated encrypted user_api_keys table manager (BYOK AES-256-GCM + masked hints)
  ratelimit.rs  Sliding-window 20 RPM + 400,000-token hourly budget limiter with X-RateLimit / X-TokenBudget headers
  monitor.rs    Live API telemetry ring buffer + session-isolated SSE broadcast (/api/monitor/stream)
  jobs.rs       Read-only Alumnx MCP job parser, fit ranking, Exa articles, Context.dev market context
  mcp.rs        Streamable HTTP MCP 2025-06-18 client + live MCP Library handshake/tools prober
  rank.rs       Deterministic native Rust fit scorer
  resume.rs     In-memory PDF (pdftotext) & DOCX (quick-xml) extractor
web/            Browser SPA (Alumnx host palette, AlumnxAuth modal, Proof Drawer, 90-second tour, Analytics, Live Monitor, MCP Library, API Vault)
tests/          hardening_eval.rs (OWASP-informed + golden RAG eval suite) · jobs_readonly.rs (opt-in read-only MCP probe)
docs/           Interactive zoomable architecture explorer & 5760x4500 PNG schematic · EVAL_REPORT.md · SUBMISSION_ANSWERS.md
bench/          20M-score native benchmark (Rust vs Blood vs FTLC C++ vs GCC C++)
knowledge.json  54 curated Alumnx Knowledge Base facts with Google Doc heading anchors
schema.sql      Neon Postgres 18 encrypted turns, follow_ups, user_api_keys, api_events + RLS/FORCE RLS DDL
```