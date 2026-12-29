# Alumnx AI Labs — Architecture Form Submission Answers

Form: `https://forms.gle/6LDgVJLk9NKWiH869`
Deadline: **2 Jan 2027, 23:59:59 IST**
Deliverables in repo:
- Static ultra-high-res flowchart PNG (5760×3870): `docs/architecture/agent-architecture.png`
- Interactive zoomable flowchart HTML: `docs/architecture/agent-architecture.html`
- Vector flowchart SVG: `docs/architecture/agent-architecture.svg`

---

## 1. Your agent
*What your agent does to solve the problem statement.*

Alumnx FDE Assistant is a WhatsApp-style conversational AI agent built in Rust (Axum 0.8 + Tokio) and Neon Serverless Postgres 18 that delivers all three scopes of the Alumnx AI Labs problem statement:

1. Grounded Knowledge Base Q&A & Multi-Turn Memory (Scope 1): Answers questions about Alumnx AI Labs, the AI FDE Accelerator, programs, fees, careers, and Talent Hunt dates strictly from 54 curated facts extracted from the official Alumnx Knowledge Base and Participant Guide. Every reply returns verifiable `#heading=` document citations, flags date discrepancies transparently, and strictly abstains to `support@alumnx.com` when a question is outside the KB (zero hallucination). Persistent multi-turn conversations remember the last 5 turns and store all payloads encrypted with AES-256-GCM + PostgreSQL Row-Level Security (RLS).

2. Zero-PII In-Memory Résumé Analysis & Deterministic Job Matching (Scope 2): Candidates drop PDF or DOCX résumés (up to 4 MB) inline in chat. The Rust backend parses documents strictly in RAM (Poppler `pdftotext` with `env_clear()` for PDF; `quick-xml` with ZIP-bomb/macro guards for DOCX), extracting only non-PII skills, years of experience, and degrees — names, emails, phones, and file bytes are never persisted or sent to LLMs/MCPs. Extracted skills query the Alumnx Jobs MCP read-only (`search_jobs_by_resume` / `search_jobs_by_keyword`; `post_job` blocked by code allowlist), and a deterministic native Rust ranker (`95 ms / 20M scores`) ranks open roles with clear match explanations.

3. Live Analytics, Dual-Source Sentiment, Rate Limiting & Privacy Controls (Scope 3): A real-time dashboard tracks question categories, latency, and exact per-query and per-conversation input/output tokens and USD costs, strictly separating Human Provided Feedback (`Happy` / `Neutral` / `Not happy`) from AI Evaluated Sentiment. The agent also includes live SSE API monitoring, an interactive MCP Library with live tool probing, a 20 RPM + 400,000-token sliding budget guard, a dedicated Neon Auth card (15-min Magic Link & Email/Password follow-ups), and a dedicated AES-256-GCM encrypted `user_api_keys` BYOK vault where server keys never leave backend memory.

---

## 2. Architecture
*The process flow and how the main pieces connect, in a flowchart style.*

[1] User (Browser: Chat, Résumé Drop, Auth Card, Analytics, Live Monitor, MCP Library, API Vault)
  -> [2] Security, Rate & Crypto Guard (Rust/Axum `protect()` + `ratelimit.rs` + `crypto.rs`): verifies `HttpOnly SameSite=Strict` session cookie or Neon Auth EdDSA JWKS JWT, CSRF/Origin/CSP headers, enforces 20 req/min + 400,000-token sliding window, and computes `SHA-256` `owner_hash` AAD for AES-256-GCM encryption.
  -> [3] Rust Agent Orchestrator (`main.rs` + `agent.rs` + `jobs.rs`, Semaphore(8)): decrypts last 5 turns from Neon Postgres 18 for multi-turn context and dispatches parallel tasks via `tokio::join!`:
     - [4a] Answer Selection & Intent Router -> Neon AI Gateway running FREE `deepseek-v4-1-flash-1214-fast` ($0/1M, 393k output class) with automatic fallback to FREE `kimi-k3-1-pro-fast` ($0/1M) -> local lexical KB fallback (and automatic switch to Google Gemini when `GEMINI_API_KEY` or user's encrypted BYOK Gemini key in `user_api_keys` is configured). Selects 1–3 curated Fact IDs from `knowledge.json` (54 facts) with `#heading=` links, or abstains to `support@alumnx.com`, or routes to an isolated MCP tool.
     - [4b] Parallel AI Sentiment Classifier -> runs concurrently on FREE `deepseek-v4-1-flash-1214-fast` (with Kimi/lexicon fallback) to score `happy` / `neutral` / `unhappy` independently from human ratings.
  -> [5] Isolated Tool & Résumé Pipelines (Hard PII Firewall):
     - [5a] Résumé Upload (`POST /api/resume`) -> In-Memory Zero-PII Parser (`resume.rs`: PDF `pdftotext` / DOCX `quick-xml`) -> strips all PII -> Read-Only Alumnx Jobs MCP (`api.alumnx.com/mcp/<id>`, `post_job` blocked) -> Deterministic Native Rust Fit Ranker (`rank.rs`: `(100*matched/listed) - min(exp_gap*8, 50)`) -> ranked job cards.
     - [5b] Public Alumnx Articles -> Dedicated Exa Public MCP (`mcp.exa.ai`, `web_search_advanced_exa`, domain-pinned `alumnx.com` only, zero PII).
     - [5c] Public Role/Market Context -> Dedicated Context.dev MCP (`mcp.context.dev/mcp`, `2025-06-18`, strictly PII-stripped role titles only).
  -> [6] Encrypted Storage & Live Telemetry:
     - Writes AES-256-GCM encrypted rows (`question_enc`, `reply_enc`, `email_enc`, `topic_enc`, `secret_enc`) into Neon Serverless Postgres 18 (`turns`, `follow_ups`, `user_api_keys`, `api_events` — all RLS-enforced with `REVOKE ALL FROM PUBLIC`, `sslmode=verify-full`).
     - Streams real-time call status, latency, fallback state, tokens, and USD cost over SSE (`GET /api/monitor/stream`) to the Live Monitor and aggregates Scope 3 Analytics (`GET /api/analytics`).
  -> [7] Optional Identity & Email Follow-Ups: Neon Auth (Managed Better Auth on `br-wispy-queen-br98p6oe`, `neon_auth."user"`, EdDSA JWKS, `auth@mail.myneon.app` 15-min Magic Links & Email/Password) syncs threads and encrypted follow-ups without blocking anonymous guest usage.

---

## 3. Your tools
*The APIs, models and services your agent uses.*

- Core Runtime & Backend: Rust (Edition 2024), Axum 0.8, Tokio, SQLx 0.9, Reqwest 0.13, `aes-gcm` (AES-256-GCM field vault), `ed25519-dalek` (EdDSA JWKS verification), `sha2` (owner_hash AAD), `quick-xml` + `zip` (DOCX parser), Poppler `pdftotext` (sandboxed PDF parser).
- LLMs & Inference APIs:
  - Neon AI Gateway (`https://br-wispy-queen-br98p6oe-api.ai.c-6.ap-southeast-1.aws.neon.tech`, OpenAI-compatible API, startup rate verification against `neon.com/models.json`).
  - Living Agent Primary Model (Answer Selection + Parallel Sentiment): `deepseek-v4-1-flash-1214-fast` ($0.00/1M input & output, ~400k output token window).
  - Automatic Free Upstream Fallback: `kimi-k3-1-pro-fast` ($0.00/1M input & output) -> deterministic local lexical KB & lexicon sentiment fallback.
  - Gemini API Drop-In / BYOK (`generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash`): activates automatically via server `GEMINI_API_KEY` (for Alumnx Gemini API credits) or user's encrypted key in `user_api_keys`.
- Database, Auth & Encryption:
  - Neon Serverless Postgres 18 (Project `dark-wave-72648751`, `aws-ap-southeast-1`, TLS 1.3 `VerifyFull`, Row-Level Security across `turns`, `follow_ups`, `user_api_keys`, `api_events`).
  - Neon Auth (Managed Better Auth, live EdDSA JWKS, Email + Password, Email OTP, 15-minute Magic Links via `auth@mail.myneon.app`, Google OAuth).
- Model Context Protocol (MCP 2025-06-18 Streamable HTTP) Servers (3 Isolated Routes):
  - Alumnx Jobs MCP (`https://api.alumnx.com/mcp/<id>` — host-pinned, read-only `search_jobs_by_resume` & `search_jobs_by_keyword`, `post_job` unreachable).
  - Exa Public MCP (`https://mcp.exa.ai/mcp?tools=web_search_advanced_exa` — domain-pinned to `alumnx.com` articles, zero PII).
  - Context.dev MCP (`https://mcp.context.dev/mcp` — public role & hiring context, strictly PII-stripped topics only).
- Frontend, Visualization & 3D Studio Pipeline:
  - Single-binary Studio Web UI (`web/index.html`, `app.css`, `app.js`, SSE live monitor, Dedicated Auth Card, MCP Library, Encrypted API Vault).
  - Code-generated Interactive & 5760×3870 Static Architecture Diagram (`docs/architecture/render.mjs` + headless Chrome).
  - Headless Blender 5.3.1 Cycles (`studio/blender_emblem.py`) and Bloodshot Studio OpenPBR Path Tracer (`studio/alumnx_beacon.blood`) for 3D UI studio assets.
  - GitHub (`rookiepirate71-droid/alumnx-fde`) + Docker container deployment.
