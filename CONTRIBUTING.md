# Contributing to Alumnx FDE Assistant

Thanks for helping improve this project. It is an independent open-source project: contributions from anyone, anywhere are welcome.

## Ground rules

- Be respectful. Read [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
- Never commit credentials, personal tokens, production database URLs, `.env` files, or private MCP links. Use `.env.example` placeholders and your own local `.env`.
- Security issues go through [SECURITY.md](SECURITY.md), not a public issue.
- Small, focused pull requests are easier to review than large rewrites.

## Development setup

Prerequisites:

- Rust **1.85+** (Edition 2024) and Cargo
- Poppler `pdftotext` on `PATH` for PDF résumé parsing (optional for most tests)
- Optional: Docker + Docker Compose for the zero-account local stack
- Optional: Node.js 20+ for syntax-checking browser scripts and regenerating the architecture diagram

Fastest path (no cloud accounts, no API keys):

```bash
docker compose up --build
# open http://127.0.0.1:4318
```

Native development against your own Postgres:

```bash
cp .env.example .env
# fill in DATABASE_URL + DATABASE_URL_UNPOOLED (and DATABASE_SSL_MODE=disable for local Postgres)
# generate a stable encryption key: openssl rand -base64 32
cargo run -- --migrate
cargo run
```

Keep `ALUMNX_INFERENCE=local` while developing. It uses the deterministic `lexical-kb-v1` retriever and makes **no hosted model calls**. To exercise the model lanes you need your own Neon AI Gateway credentials (`NEON_AI_GATEWAY_BASE_URL` + `NEON_AI_GATEWAY_TOKEN`) or your own Gemini API key (`GEMINI_API_KEY`) — never someone else's.

## Tests and checks

```bash
cargo test --locked --all-targets     # offline suite; ~73 tests, live portal probe is #[ignore]
cargo check --locked
node --check web/app.js
node --check docs/architecture/render.mjs
```

CI runs the same checks on every pull request. A test that needs real credentials must stay `#[ignore]`d and opt-in.

## Architecture diagram

`docs/architecture/render.mjs` is the single source for the interactive explorer HTML, print HTML and SVG:

```bash
node docs/architecture/render.mjs
```

The PNG is a 3× capture of `docs/architecture/agent-architecture-print.html` at 1920×1500 (5760×4500). Do not hand-edit generated `agent-architecture.{html,css,js,svg,png}` files; edit `render.mjs` and regenerate. When you change code that the diagram describes (models, routes, providers), update both.

## Project layout

- `src/` — Rust/Axum server: `agent.rs` (retrieval-first selection, sentiment, metering), `retrieval.rs` (BM25), `main.rs` (routes, security middleware, startup), `mcp.rs`/`jobs.rs` (read-only Jobs/Exa/Context.dev), `crypto.rs`/`keys.rs` (encryption, BYOK vault), `rank.rs`, `resume.rs`, `ratelimit.rs`, `monitor.rs`, `auth.rs`.
- `web/` — browser SPA (no build step).
- `tests/` — `hardening_eval.rs` (grounding, abstention, prompt-injection, MCP allowlist, retrieval regression), `jobs_readonly.rs` (opt-in live probe).
- `knowledge.json` — curated 54-question Q&A corpus with source URLs, aliases and linked conflict evidence.
- `models.json` — model IDs and per-token meter rates.
- `docs/` — architecture explorer, evaluation report, design notes, static overview pages.

## What makes a good change

- Keep the grounding contract: the model may only select IDs from the retrieved shortlist; Rust renders reviewed text and citations; a retrieval miss performs zero model calls and returns the support handoff.
- Keep security defaults: `post_job` is never allowlisted, outbound MCP hosts are pinned, `.env` stays ignored, no secrets in prompts or logs.
- Add or adjust tests for behavior changes — especially retrieval, citation validation, abstention, and injection handling.
- Update docs (`README.md`, `docs/architecture/`, evaluation notes) when behavior, configuration, or models change.

## Commit and pull request workflow

1. Open an issue for anything non-trivial so design can be agreed first.
2. Fork, branch from `main` (`feat/...`, `fix/...`, `docs/...`), keep commits focused, write imperative commit messages.
3. Ensure `cargo test --locked --all-targets` passes locally.
4. Open a pull request using the template; link the issue and describe what you verified.

By contributing, you agree that your contributions are licensed under the project's [MIT License](LICENSE).
