# Alumnx AI Labs — FDE Conversational Agent

A WhatsApp-style AI conversational agent built for the **Alumnx AI Labs AI FDE Talent Hunt**, combining a native **Rust + Axum** backend, **Neon Serverless Postgres 18** with **AES-256-GCM** field-level encryption and Row-Level Security, **Neon Auth** (Managed Better Auth), **Neon AI Gateway** (with drop-in **Gemini API** credit support), and three individually isolated **Model Context Protocol (MCP 2025-06-18)** integrations.

## Interactive Architecture & Schematic

- **Interactive zoomable explorer:** `docs/architecture/agent-architecture.html` (also served live at `GET /architecture`)
- **Ultra-high-resolution print PNG (5760×3870):** `docs/architecture/agent-architecture.png`
- **Reproducible code renderer:** `node docs/architecture/render.mjs`

![Alumnx AI Labs FDE Conversational Agent Architecture](docs/architecture/agent-architecture.png)

## Capabilities (Scopes 1–3)

1. **Scope 1 — Grounded Knowledge-Base Chat, Memory & Metering**
   - Grounded strictly in 54 curated passages (`knowledge.json`) extracted from Alumnx AI Labs' official Knowledge Base and Participant Guide, with `#heading=` deep-link citations and explicit flagging of the Dec 28/29 date discrepancy.
   - Strict abstention on unsupported questions (`support@alumnx.com`) — never hallucinates fees, dates, or placement guarantees.
   - Persistent multi-turn thread history across sessions stored with **AES-256-GCM** field encryption (`question_enc`, `reply_enc`) bound to `SHA-256` `owner_hash` AAD.
   - Exact per-query and per-conversation **input tokens, output tokens, stage-wise latency, and USD cost (`nano_usd`)**.
   - Runs **DeepSeek V4.1 Flash** (`$0/1M`) via Neon AI Gateway by default and auto-switches to **Google Gemini** (`src/agent.rs :: infer_gemini()`) when `GEMINI_API_KEY` is set.

2. **Scope 2 — Zero-PII Résumé Analysis & Deterministic Job Ranking**
   - In-memory **PDF** (`pdftotext` with `env_clear()`, 6 s timeout, 256 KB stdout cap) and **DOCX** (`quick-xml` with ZIP-bomb, VBA macro, and DOCTYPE rejection) parsing up to 4 MB.
   - Extracts **skills, years of experience, and degrees only** — names, emails, phones, and raw file bytes never touch Postgres, logs, LLMs, or external APIs.
   - Connects read-only to the **Alumnx Jobs MCP** (`https://api.alumnx.com/mcp/<id>`, `search_jobs_by_resume` & `search_jobs_by_keyword`; `post_job` unreachable by code allowlist).
   - Scores and re-ranks returned jobs deterministically in native Rust (`src/rank.rs`: `(100 * matched / listed) - min(missing_years * 8, 50)`, benchmarked at **95 ms / 20M scores** vs Blood 100 ms, FTLC C++ 144 ms, GCC C++ 145 ms).

3. **Scope 3 — Live Analytics Dashboard, Dual-Source Sentiment & Neon Auth**
   - Clearly separates **Human Provided Feedback** (`Happy` / `Neutral` / `Not happy` stored in `turns.feedback`) from **AI Evaluated Sentiment** inferred in parallel by **OpenJev Qwen 3.5 4B** (`$0.042/1M input`, `turns.sentiment`).
   - Displays question category distribution, latency, and conversation-level + query-level stage token/USD rollups.
   - Optional **Neon Auth** (Managed Better Auth, Email OTP + 15-min Magic Link via `auth@mail.myneon.app`, EdDSA JWKS verification in `src/auth.rs`) with AES-256-GCM encrypted follow-up storage (`follow_ups`), while preserving zero-login guest access.

4. **Dedicated Public Web MCP Airgap**
   - **Exa MCP** (`mcp.exa.ai`, `web_search_advanced_exa`, domain-pinned `alumnx.com`) for official public Alumnx articles.
   - **Context.dev MCP** (`mcp.context.dev/mcp`, `2025-06-18`) for public role/market research using strictly PII-stripped role titles.

## Prerequisites

- **Rust** (1.85+ / Edition 2024)
- **Poppler `pdftotext`** on `PATH` (for in-memory PDF résumé extraction)
- **Neon Postgres 18** database + **Neon AI Gateway** token (and optional **Neon Auth** branch URLs, **Alumnx Jobs MCP** link, **Gemini API key**, and **Context.dev API key**)

## Configuration

Copy `.env.example` to `.env` and fill in your credentials (never commit `.env`):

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
- `ALUMNX_MCP_URL` — Personal Alumnx Jobs MCP URL (`https://api.alumnx.com/mcp/<id>`)
- `GEMINI_API_KEY` & `GEMINI_MODEL` — Plugs Alumnx Gemini API credits directly into the primary answer stage
- `NEON_AUTH_BASE_URL` & `NEON_AUTH_JWKS_URL` — Enables Neon Auth Magic Link follow-ups and EdDSA JWT verification
- `CONTEXT_DEV_API_KEY` — Authenticated Context.dev MCP live web research
- `LISTEN_ADDR` — Bind address (default `127.0.0.1:4318`)

## Running Locally

```bash
# 1. Run unit tests (crypto, auth, grounding, MCP host pinning, PII sanitizer, ranking, résumé parser)
cargo test

# 2. Apply idempotent Neon Postgres 18 schema (encrypted turns, follow_ups, RLS policies)
cargo run -- --migrate

# 3. Start the server
cargo run
```

Open `http://127.0.0.1:4318` for the WhatsApp-style agent & Analytics Dashboard, or `http://127.0.0.1:4318/architecture` for the interactive architecture viewer.

## Running with Docker

```bash
docker build -t alumnx-fde .
docker run --rm -p 4318:4318 --env-file .env -e LISTEN_ADDR=0.0.0.0:4318 alumnx-fde
```

## Project Layout

```text
src/
  main.rs       Axum HTTP server, CSRF/CSP guard, RLS transactions, SSE live monitor, routes
  agent.rs      Grounded 54-fact KB selector, Free DeepSeek V4.1 Flash ($0/1M) + Kimi/local fallbacks + BYOK Gemini
  auth.rs       Neon Auth (Managed Better Auth) EdDSA JWKS verifier, Magic Link & Email/Password flows
  crypto.rs     AES-256-GCM field vault (96-bit nonce + owner_hash AAD) & SHA-256 helpers
  keys.rs       Dedicated encrypted user_api_keys table manager (BYOK AES-256-GCM + masked hints)
  ratelimit.rs  Sliding-window 20 RPM + 400,000-token budget limiter with X-RateLimit / X-TokenBudget headers
  monitor.rs    Live API telemetry ring buffer + session-isolated SSE broadcast (/api/monitor/stream)
  jobs.rs       Read-only Alumnx MCP job parser, fit ranking, Exa articles, Context.dev market context
  mcp.rs        Streamable HTTP MCP 2025-06-18 client + live MCP Library handshake/tools prober
  rank.rs       Deterministic native Rust fit scorer
  resume.rs     In-memory zero-PII PDF (pdftotext) & DOCX (quick-xml) extractor
studio/
  blender_emblem.py     Headless Blender 5.3 Cycles 3D Alumnx prism renderer
  alumnx_beacon.blood   Bloodshot Studio native OpenPBR 3D beacon renderer
web/            Studio-grade SPA (Alumnx host palette, Dedicated Auth Card, Analytics, Live Monitor, MCP Library, API Vault)
docs/           Interactive zoomable architecture explorer & 5760x3870 PNG schematic
bench/          20M-score native benchmark (Rust vs Blood vs FTLC C++ vs GCC C++)
knowledge.json  54 curated Alumnx Knowledge Base facts with Google Doc heading anchors
schema.sql      Neon Postgres 18 encrypted turns, follow_ups, user_api_keys, api_events + RLS DDL
```
