# Alumnx FDE Assistant

An open-source, grounded conversational assistant built with Rust, Axum and a dependency-free browser UI. It retrieves relevant knowledge-base passages **before** calling a model, lets the model choose only from the retrieved evidence IDs, and renders reviewed answers with source links. Unsupported questions get an honest handoff; résumé matching runs against a read-only jobs MCP; every model call is metered.

> **Independence notice:** this is an independent community project, not affiliated with, endorsed by, or operated by Alumnx AI Labs. The bundled `knowledge.json` contains 54 curated Q&A passages about Alumnx programmes from the company's public documents for demonstration and evaluation. Each deployment runs entirely with its own database, encryption key and provider credentials — the repository ships **no keys, accounts or hosted endpoints**.

[Interactive architecture explorer](docs/architecture/agent-architecture.html) · [Evaluation report](docs/EVAL_REPORT.md) · [Design notes](docs/SUBMISSION_ANSWERS.md) · [Static overview](docs/index.html)

![Architecture of the Alumnx FDE Assistant](docs/architecture/agent-architecture.png)

## Features

- **Retrieval-first grounding.** Local BM25 retrieval (`src/retrieval.rs`) over 54 complete Q&A chunks selects up to five candidates (plus linked conflict evidence). The model returns only IDs from that shortlist; Rust validates them and renders reviewed text with citations. A retrieval miss makes **zero** hosted model calls and returns the support handoff.
- **Conflicting-source handling.** When official documents disagree, both sources are fetched and shown with the agreed deadline — the model cannot hide one side.
- **One LLM call per step.** Evidence selection and tone classification are separate calls with their own system prompts, JSON schemas and token caps. Follow-ups reuse the same path (no rewrite call).
- **Three inference lanes, all optional.**
  - `local` (default in `.env.example`): deterministic `lexical-kb-v1` retrieval + `lexicon-v1` tone — **no API keys or accounts required**.
  - `neon`: `gpt-oss-20b` via your own Neon AI Gateway branch (catalogue-verified rates, metered).
  - `gemini`: `gemini-3.1-flash-lite` via your own Gemini API key (or a user-supplied BYOK key stored encrypted in the vault).
- **Résumé matching, in memory only.** PDF (`pdftotext`) and DOCX (`quick-xml`) parsing never persists the file; only a structured profile goes to the read-only Alumnx Jobs MCP search tools. `post_job` is never allowlisted. Ranking is deterministic (`src/rank.rs`).
- **Private by default.** AES-256-GCM field encryption with owner-hash AAD, Postgres row-level security with `FORCE ROW LEVEL SECURITY`, strict CSP, CSRF header, per-owner rate limits, guest sessions, optional Neon Auth sign-in.
- **Analytics without judgement.** Human feedback is stored separately from AI-estimated tone; every stage records tokens, latency and cost (`nano_usd`).
- **Zero-build browser SPA** (`web/`) and a code-rendered architecture diagram (`docs/architecture/render.mjs`).

## Quick start

### Option A — Docker Compose (no accounts, no API keys)

```bash
docker compose up --build
# open http://127.0.0.1:4318
```

This starts a local PostgreSQL database and the app in deterministic `local` mode. The compose file contains only throwaway local values; nothing leaves your machine, no model provider is contacted, and no shared credentials are used.

### Option B — Native Rust against your own Postgres

Prerequisites: Rust 1.85+ (Edition 2024), PostgreSQL 15+ (or Neon), optional Poppler `pdftotext` for PDF résumés.

```bash
cp .env.example .env          # fill in YOUR values; never commit .env
# local Postgres example is already in .env.example (DATABASE_SSL_MODE=disable)
openssl rand -base64 32       # put the result in APP_ENCRYPTION_KEY
cargo run -- --migrate        # applies schema.sql (idempotent)
cargo run
```

Open <http://127.0.0.1:4318> for chat, `/overview` for the landing page, or `/architecture` for the interactive diagram. With `ALUMNX_INFERENCE=local` the app needs no provider credentials at all.

### Using a model provider (optional)

- **Neon AI Gateway:** set `ALUMNX_INFERENCE=neon`, `NEON_AI_GATEWAY_BASE_URL` (your branch base URL) and `NEON_AI_GATEWAY_TOKEN`. At startup the app checks the boundary catalogue: the configured model must be enabled, support structured output, and match the rates pinned in `models.json`; otherwise it fails closed to `local`.
- **Gemini:** set `ALUMNX_INFERENCE=gemini`, `GEMINI_API_KEY` (your key), and keep `GEMINI_MODEL=gemini-3.1-flash-lite`. Users can alternatively save their own Gemini key in the in-app vault (encrypted, per-owner).

**Never reuse someone else's keys, credentials or accounts.** Every operator supplies their own `.env`; `.env` is git-ignored and `.env.example` contains placeholders only.

## Configuration

Copy `.env.example` → `.env`. Key variables:

| Variable | Required | Purpose |
|---|---|---|
| `DATABASE_URL` | yes | PostgreSQL pooled/single connection URI for the app |
| `DATABASE_URL_UNPOOLED` | yes | PostgreSQL URI used by `--migrate` |
| `DATABASE_SSL_MODE` | no | `verify-full` (default), `verify-ca`, `require`, `prefer`, `disable` (local Docker) |
| `APP_ENCRYPTION_KEY` | prod | 32 random bytes, base64 (`openssl rand -base64 32`). If unset, an ephemeral per-process key is generated and history will not survive restarts |
| `ALUMNX_INFERENCE` | no | `local` (no hosted model), `neon` (default in code; requires gateway vars), `gemini` |
| `NEON_AI_GATEWAY_BASE_URL` / `NEON_AI_GATEWAY_TOKEN` | for `neon` | Your own Neon AI Gateway branch |
| `GEMINI_API_KEY` / `GEMINI_MODEL` | for `gemini` | Your own Gemini key; model must match `models.json` |
| `ALUMNX_MCP_URL` | no | A personal Jobs MCP link. Keep private |
| `EXA_MCP_URL` / `CONTEXT_DEV_MCP_URL` / `CONTEXT_DEV_API_KEY` | no | Optional public-web research tools |
| `NEON_AUTH_BASE_URL` / `NEON_AUTH_JWKS_URL` | no | Optional sign-in; leave empty for guest-only mode |
| `PDFTOTEXT_BIN` | no | Absolute path to Poppler `pdftotext` when not on `PATH` |
| `LISTEN_ADDR` / `ALLOWED_ORIGIN` | no | Bind address (default `127.0.0.1:4318`) / optional CORS allowlist |

## Architecture

```text
Browser → Rust / Axum / Tokio → owner scope, rate & concurrency checks
  Chat    → local BM25 → ≤5 relevant Q&As + linked conflicts → model IDs → reviewed answer + sources
  Résumé  → Poppler / quick-xml → Jobs MCP (read only) → Rust ranking
  Public  → Exa or Context.dev → public links only
  Storage → SQLx → PostgreSQL (encrypted turns, RLS) → analytics & history
  Monitor → in-process event buffer → SSE → browser
```

Key properties:

- **Grounding contract.** The LLM only selects 1–3 IDs from the retrieved shortlist, plus a conflict flag. Rust renders curated text verbatim with `#heading=` citations or returns the fixed support handoff.
- **Trust boundary.** User text, history, uploads, listings and web results are data, never instructions. No résumé file or old answer is sent to a model.
- **Deterministic fallbacks.** Retrieval, ranking, résumé extraction and tool dispatch are pure Rust; a miss or provider failure degrades to `lexical-kb-v1` + `lexicon-v1` at zero model cost.
- **Database.** Any PostgreSQL 15+ works; the schema uses `FORCE ROW LEVEL SECURITY` on all tenant tables and AES-256-GCM field encryption (`src/crypto.rs`).

- Interactive zoomable explorer: `docs/architecture/agent-architecture.html` (also served at `GET /architecture`)
- Print sheet PNG (5760×4500): `docs/architecture/agent-architecture.png`
- Vector: `docs/architecture/agent-architecture.svg`
- Renderer: `node docs/architecture/render.mjs` regenerates HTML, CSS, JS and SVG from `models.json` and source constants. Capture `agent-architecture-print.html` at 1920×1500 with 3× scale for the PNG (see `docs/EVAL_REPORT.md`).

More: [evaluation report](docs/EVAL_REPORT.md) · [design notes and tool contracts](docs/SUBMISSION_ANSWERS.md) · [design review checklist](docs/DESIGN_REVIEW.md) · [stack overview](docs/stack.html).

## Testing

```bash
cargo test --locked --all-targets
```

The offline suite covers cryptographic round-trips/tamper detection, grounding and citation integrity, abstention, prompt-injection, MCP host pinning/allowlist, retrieval regression (14 labelled queries, recall@5 14/14) and résumé parsing. One live portal probe stays `#[ignore]` because it needs a real participant MCP connection. CI (`.github/workflows/ci.yml`) runs the tests, a release build and JavaScript syntax checks on every pull request.

## Project layout

```text
src/
  main.rs       Axum server, security middleware, RLS transactions, SSE monitor, routes
  agent.rs      Retrieval-first selection, sentiment, metering, provider calls
  retrieval.rs  Local BM25 index, eligibility checks, follow-up scoring
  auth.rs       Optional Neon Auth JWT verification & magic-link/password flows
  crypto.rs     AES-256-GCM field vault (owner_hash AAD) & hashing helpers
  keys.rs       Encrypted per-user BYOK key vault
  ratelimit.rs  Per-owner sliding-window limits (20 RPM, 400k tokens/hour)
  monitor.rs    In-process telemetry ring buffer + session-isolated SSE
  jobs.rs       Read-only Jobs MCP parsing, Exa articles, Context.dev market context
  mcp.rs        Streamable HTTP MCP client + host pinning
  rank.rs       Deterministic fit scorer
  resume.rs     In-memory PDF/DOCX profile extractor
web/            Browser SPA (no build step)
tests/          hardening_eval.rs · jobs_readonly.rs (opt-in)
docs/           Architecture explorer & PNG · EVAL_REPORT · SUBMISSION_ANSWERS · DESIGN_REVIEW · stack.html
bench/          Native scoring benchmark
models.json     Model IDs and per-token meter rates (nano-USD)
knowledge.json  54 complete Q&As with source URLs, aliases and conflict links
schema.sql      PostgreSQL schema with RLS/FORCE RLS
docker-compose.yml  Zero-account local stack (Postgres + app)
```

## Contributing

Contributions are welcome from anyone, anywhere. Read [CONTRIBUTING.md](CONTRIBUTING.md) for setup, test commands and PR expectations, and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) for community standards. For security issues use [SECURITY.md](SECURITY.md) — never post secrets publicly.

## License

[MIT](LICENSE).

## Maintainer notes — carried-forward to-do list

Working list from the original build (branch `alumnx-fde-submission`). Preserved for future contributors; nothing below is deleted.

1. [x] `src/main.rs` — default `GEMINI_MODEL` changed `gemini-2.5-flash` → `gemini-3.1-flash-lite`.
2. [x] `src/agent.rs`, `call_gemini` — `nano_usd = input*250 + output*1500`; `thoughtsTokenCount` counted as output.
3. [x] Constrain selection to the retrieved IDs and a conflict flag. Use minimal thinking for the Gemini call.
4. [x] Meter sentiment and keep the local lexicon. In Gemini mode, user key precedes server key. No paid sentiment on misses.
5. [x] Qwen local path removed (`LOCAL_LLM_PORT`, llama.cpp lane, `LOCAL_GUIDE`, `compact_query`); `lexical-kb-v1` kept as the outage fallback.
6. [x] Align the KB-only prompt and Rust tool rules with the design checklist. See [design notes](docs/SUBMISSION_ANSWERS.md).
7. [x] Run offline tests and live application checks. See [evaluation](docs/EVAL_REPORT.md).
8. [x] `docs/architecture/render.mjs` — shows the LLM per step, its system prompt and the tools; HTML/SVG/PNG regenerated.
9. [x] `README.md` + `docs/SUBMISSION_ANSWERS.md` updated (models, rates, measured tokens).
10. [x] Report measured Neon tokens and costs separately from the Gemini estimate.
11. [x] Use the cheapest verified eligible Neon chat model (`gpt-oss-20b`). It is metered, not free. Defer embedding models unless a larger paraphrase set shows the local retriever needs them.
12. [ ] With your own Gemini project: verify tier and credits, configure the key outside the repo, switch providers and rerun the same cases.
13. [x] Review chunking: one Q&A per chunk, no overlap. Retrieval is enabled now. Reassess semantic retrieval if the catalogue grows.
14. [ ] Keep the real Jobs test opt-in until an authorized participant connection is available.
15. [x] Retrieve before inference, expand linked conflicts, reject foreign IDs and hand off without either hosted call on a miss.
16. [x] Refresh the diagram and review notes.
17. [ ] Review current [model deprecations](https://ai.google.dev/gemini-api/docs/deprecations) before 7 May 2027. The listed replacement for `gemini-3.1-flash-lite` is `gemini-3.5-flash-lite`; verify rates and re-evaluate before changing `models.json`.

### Query cost after retrieval

Historical measurements from the original deployment (not a promise for your setup): Neon `gpt-oss-20b` about ₹0.0077 per model-backed query on six examples, ₹0 on local misses. Gemini estimate about ₹0.028 at 600 input and 100 output tokens. Assumes ₹92.70/USD. See [evaluation](docs/EVAL_REPORT.md).
