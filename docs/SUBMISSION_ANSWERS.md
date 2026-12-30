# Alumnx AI Labs — Architecture Form Submission Answers

Form: `https://forms.gle/6LDgVJLk9NKWiH869` — submit by **2 January 2027** (the guide gives the date only, no time).
Deliverables form: `https://forms.gle/qhPwLFgRcu87NuwNA` — final deadline **Sunday, 3 January 2027, 23:59:59 IST**.
Required deliverables: GitHub repository URL (this README explains how to run it), deployed application URL (guest access enabled; no test login needed), and a **2–3 minute explanation video** viewable by anyone with the link.

Deliverables in repo:
- Static ultra-high-res flowchart PNG (5760×4500): `docs/architecture/agent-architecture.png`
- Interactive zoomable flowchart HTML: `docs/architecture/agent-architecture.html` (also at `/architecture`)
- Vector flowchart SVG: `docs/architecture/agent-architecture.svg`
- Print sheet HTML: `docs/architecture/agent-architecture-print.html`
- Deployed application: pending deployment (guest access — click **Continue as guest**; no test credentials needed)
- Explanation video (2–3 min, link-viewable): pending publication
- GitHub repository: https://github.com/rookiepirate71-droid/alumnx-fde
- Automated security/eval evidence: `tests/hardening_eval.rs` · `docs/EVAL_REPORT.md`

---

## 1. Your agent
*What your agent does to solve the problem statement.*

A student sees different launch dates in two official documents: 28 vs 29 December 2026 for the Talent Hunt launch and 6 vs 7 January 2027 for results. Our assistant shows both sources and the submission deadline they agree on (3 January 2027, 23:59:59 IST). In the same chat a student can compare course fees, ask follow-up questions, or upload a PDF or Word résumé for current roles. Unsupported questions get a support contact instead of an invented answer.

1. Grounded chat. The model picks evidence from a 54-entry catalogue. Rust resolves valid IDs to reviewed text and source links. The student can reopen a conversation, see its token usage, or delete it. A sourced answer still needs checking: the model can choose the wrong record, so every answer carries its source link and a non-invasive Proof Drawer shows the stored passage in-app.
2. Job matching. A file up to 4 MB is parsed in memory. Only skills, years of experience and education go into the résumé query. The original document is not saved. The encrypted reply retains the structured profile and job links. Each ranked role shows matching skills and gaps; the percentage is a comparison with the listing, not a probability of getting hired.
3. Analytics. A human rating is optional. The agent classifies the tone of the incoming message separately. Unrated replies do not count as neutral ratings. Topic counts, stage tokens, conversation totals, model costs, human feedback distribution, AI-evaluated sentiment distribution and latency make a run inspectable.
4. Guest access, optional sign-in. The app is usable immediately as a guest; no test login is needed. The AlumnxAuth modal (with looping brand video `/alumnx-loop.mp4`) offers magic link, password, or Continue as guest. A "Take the 90-second tour" control runs three guided probes: a cited answer, an honest "I don't know", and a résumé match.

## 2. Architecture

Browser → Rust/Axum → session and rate checks → conversation context from Neon Postgres.

- Chat: run selection and sentiment concurrently. The configured inference lane picks 1–3 evidence IDs: Gemini 2.5 Flash when a server or user key is set, local Qwen3-1.7B via llama.cpp when `LOCAL_LLM_PORT` is set, or a Neon AI Gateway model only when both configured models are verifiably $0/$0 per 1M at startup. Rust validates the IDs and returns reviewed text with links. Missing evidence leads to support. When inference is unavailable, deterministic lexical retrieval (`lexical-kb-v1`) answers and `lexicon-v1` sentiment is recorded.
- Upload: parse a text PDF or DOCX → build a structured profile → communicate with the host-pinned Alumnx Jobs MCP → score and sort matches in Rust. Search tools only; the assistant cannot post a job or apply on anyone's behalf.
- Sources: Exa looks up public Alumnx articles. A separate optional Context.dev route can search a role; a successful handshake alone does not guarantee search access.
- Data: save the question and structured reply as encrypted fields with owner-bound authenticated encryption. Keep stage usage and feedback for analytics. Serve event summaries and a server-sent event stream to the monitor. Files stay out of storage. Postgres RLS policies are enforced with `FORCE ROW LEVEL SECURITY` and every query runs in a transaction bound to the session's `owner_hash`.

The runtime has a separate landing page (`/overview`), chat (`/`), engineering guide (`/stack.html`) and interactive diagram (`/architecture`). Eight processing slots, a five-second queue limit and a six-connection SQLx pool bound the single-instance design. HTTP 429 and 503 responses tell callers when to retry. The target is 200–300 daily users, not a sustained-load certification.

## 3. Tools

Engineering only: Hermes Kanban and advanced delegation tracked the work. SiYuan recorded handoffs. Node.js message-layer connects the team over MCP, REST and WebSocket using a separate Neon database. Neither the board nor team messages are in the runtime path. See [the stack and skills inventory](stack.html) for development, verification and video tooling. The two Neon projects share a delayed billing threshold, not a fixed-price guarantee.


- Rust, Axum, Tokio, SQLx, reqwest, a browser SPA, and server-sent events.
- Local demo inference is Qwen3-1.7B via llama.cpp on loopback (`LOCAL_LLM_PORT`), with no per-token API fee. A server or user Gemini key (Gemini 2.5 Flash, metered at $0.30 input / $2.50 output per 1M) enables provider answer selection. Automatic Neon Gateway inference runs only if both configured models (`deepseek-v4-1-flash-1214-fast`, `kimi-k3-1-pro-fast`) show $0 input and $0 output in `neon.com/models.json` at startup; on 29 Dec 2026 they list $0.50/$2.00 and $4.00/$20.00 per 1M, so the gate fails closed and a deployment without `LOCAL_LLM_PORT` or `GEMINI_API_KEY` answers from deterministic `lexical-kb-v1` retrieval with `lexicon-v1` sentiment. This is not a claim of free infrastructure.
- Neon Postgres 18 (Lakebase), AES-256-GCM fields with `owner_hash` AAD, row-level security with `FORCE ROW LEVEL SECURITY`, optional Neon Auth, and a scoped encrypted `user_api_keys` vault (BYOK).
- Poppler (`pdftotext` with `env_clear()`, 6 s timeout, 256 KB cap), quick-xml and ZIP parsing. Alumnx Jobs MCP with read-only `search_jobs_by_resume` and `search_jobs_by_keyword` and host pinning. Exa for public Alumnx posts. Context.dev is optional and did not provide keyless results during testing.

## 4. Rubric map (100 points)

| Guide area | Points | Evidence |
|---|---:|---|
| Working product | 30 | Local release (guest access; public URL pending): Scopes 1–3 — grounded chat, résumé → ranked jobs, dashboard + feedback |
| Answer and job-match quality | 25 | 54-entry `knowledge.json` with `#heading=` source links; abstains to `support@alumnx.com`; deterministic fit score with matched/missing skills |
| Technical decisions | 20 | README "Design Decisions & Trade-offs": Rust/Axum concurrency, evidence-ID grounding, read-only MCP, in-memory parsing, AES-256-GCM + RLS/FORCE RLS |
| Architecture, video and explanation | 15 | Interactive architecture (`docs/architecture/agent-architecture.html`), 5760×4500 PNG, and the 2–3 minute explanation video |
| Cost and security | 10 | Per-stage/per-thread `nano_usd`, 20 RPM + 400k tokens per hour, AES-256-GCM + RLS/FORCE RLS, encrypted BYOK vault, résumés never stored, keys in env vars |

## 5. Explanation video (2:50)

1. **0:00–0:14** Compare the launch dates in the two official documents.
2. **0:14–0:52** Ask about the conflict, follow the evidence IDs through Rust, inspect a source and see the support handoff.
3. **0:52–1:15** Compare fees, reopen the conversation and check placement terms.
4. **1:15–1:59** Parse a fictional résumé, search for roles and explain the 100% and 75% fit scores.
5. **1:59–2:32** Compare explicit ratings with estimated tone and check the first question’s token counts against its receipt.
6. **2:32–2:50** Separate local model fees from hosting costs and confirm the shared submission deadline.

`Alumnx-Explanation.mp4` (2:50) is the short submission cut. `Alumnx-Walkthrough.mp4` (6:00) is supplemental. Both include English captions. Release footage and the earlier local-model run are labeled separately. The sample résumé is fictional. Publish only reviewed video files, never the workspace, credentials or private MCP URL.

## 6. Security hardening (OWASP-informed & PostgreSQL FORCE RLS)

| Area | Control |
|---|---|
| Access control | `owner_hash = SHA-256(uuid)` scoping, RLS `USING`/`WITH CHECK` on all four tables, `FORCE ROW LEVEL SECURITY`, `REVOKE ALL FROM PUBLIC`, every query in a `set_config('app.owner_hash', …)` transaction |
| Cryptography | AES-256-GCM field encryption with 96-bit random nonces and `owner_hash` AAD; Postgres TLS `verify-full`; unique-nonce, tamper and cross-owner AAD tests |
| Injection | SQLx bound parameters; JSON validation of model output; evidence-ID allowlist; ZIP/VBA/DOCTYPE and pdftotext stream guards |
| Auth & session | HttpOnly `SameSite=Strict` cookies (+`Secure` off-loopback), EdDSA JWKS verification, `x-alumnx` + Origin + `Sec-Fetch-Site` CSRF guard, 15-minute magic links |
| Resource limits | 20 RPM + 400,000-token hourly window per owner, auth/key/probe rate limits, `Semaphore(8)`, body limits, 6 s `pdftotext` timeout, 256 KB stdout cap |
| Prompt injection / LLM | Untrusted-data framing, evidence-ID grounding with support handoff, sentiment classified independently of human rating, PII sanitizer for public MCP queries |
| SSRF / outbound | Host pinning to `api.alumnx.com`, redirects disabled, MCP tool allowlist (`post_job` unreachable), Exa domain pin, Context.dev sanitized topics |
| Headers & privacy | Strict CSP (`frame-ancestors 'none'`), `nosniff`, `no-referrer`, `Permissions-Policy`, `no-store`, zero third-party ad trackers, résumé bytes never persisted |

Verification: `tests/hardening_eval.rs` (OWASP-informed adversarial + golden RAG eval suite) and `docs/EVAL_REPORT.md` (measured results); opt-in read-only Jobs probe in `tests/jobs_readonly.rs`.