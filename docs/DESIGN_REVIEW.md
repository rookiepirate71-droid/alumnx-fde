# FDE Talent Hunt · design approval review

> **Archival note:** this page records the original application design review. The project is now maintained as an independent open-source project; "approval" and "planned" wording reflects that earlier context. Current setup lives in [README](../README.md).

Branch `alumnx-fde-submission` · 30 December 2026. Paths refer to the repository root or `docs/`.

**25 done, 4 partial.** The system now retrieves before model use. The old chart put inference before retrieval and showed Gemini as current. The running prototype uses Neon; Gemini is the proposed post-approval design. No Gemini usage was measured.

| Item | Status | Evidence | Fix needed / result |
|---|---|---|---|
| A1 · Model per step | DONE | models.json:1–12; src/agent.rs:306–334,376–408; diagram 5a | Neon gpt-oss-20b now. Proposed gemini-3.1-flash-lite for both calls. Follow-ups do not add a third call; no local Qwen. |
| A2 · Config and lifecycle | DONE | models.json:1–12; src/main.rs:1649–1679; src/agent.rs:13–19,61–95 | IDs and rates are build-time configuration, provider mode is runtime. Google lists 7 May 2027 shutdown; recheck gemini-3.5-flash-lite and its prices before migration. |
| A3 · Instructions and fixed text | DONE | src/agent.rs:20,42–58,342–374; knowledge.json:526–535; SUBMISSION_ANSWERS.md:59–70; 06 | Exact prompts are in the submission and explorer. Rust owns handoff and conflict copy. |
| A4 · Tool contracts and owner | DONE | SUBMISSION_ANSWERS.md:72–84; src/main.rs:802–826; 06 | Rust chooses explicit tools, not the LLM. The contracts cover inputs, output, exclusion and failure. |
| A5 · Chunk boundaries and metadata | DONE | knowledge.json:1–556; tests/hardening_eval.rs:347–415; diagram 4 | 54 distinct complete answers (5–57 words). Price comparisons, timelines and project lists each answer one question. No arbitrary splits or overlap. Dates include a bound Guide excerpt, not a 55th ranked record. |
| A6 · Threshold, top five and conflicts | DONE | src/retrieval.rs:9–178; src/agent.rs:376–411; tests/hardening_eval.rs:166–296; diagram 4 | No forced filler. Cap five plus companions. Miss: no selection or sentiment API. 14/14 at k=5; tuning on the same set is not held-out validation. |
| A7 · Per-call INR cost | PARTIAL | EVAL_REPORT.md:82–108; src/agent.rs:137–146,191–201,252–262; 06 | Neon receipts measured, including reasoning. Gemini is still an estimate. Replace with usageMetadata from the funded project after approval. |
| A8 · Diagram order | DONE | architecture/agent-architecture.png and .html, steps 4 → 5a → 5b, panel 06 | Question → local retrieval → shortlist and prompt → IDs → reviewed answer and citations. |
| B01 · Reject foreign IDs | DONE | src/agent.rs:409–421; tests/hardening_eval.rs:166–227 | Dynamic selection enum and Rust validation. Even one foreign ID rejects a mixed selection. |
| B02 · Empty IDs | DONE | src/agent.rs:20,342–374,389–391; tests/hardening_eval.rs:860–886 | Fixed support handoff with no fabricated citation. |
| B03 · Both sources | DONE | knowledge.json:526–535; src/agent.rs:49–58,342–374; tests/hardening_eval.rs:602–611 | Both source IDs enter the prompt. Either ID renders both linked accounts. Verified in live dates case. |
| B04 · Contextual follow-ups | DONE | src/main.rs:784–803; src/retrieval.rs:101–178; tests/hardening_eval.rs:231–253 | A prior question can disambiguate a follow-up. The mentorship fee follow-up passed live; older answers stay out. |
| B05 · Failure policy | DONE | src/agent.rs:114–147,301–339,398–421; SUBMISSION_ANSWERS.md:70 | On unavailable service or malformed JSON, fall back locally. On empty or invalid IDs, abstain. No paid provider escalation. |
| B06 · Untrusted content | DONE | src/agent.rs:42–58; src/main.rs:802–826; src/resume.rs:29–105; tests/hardening_eval.rs:907–1060 | Prompts treat text as data. Listing, web and upload content never enter a model request. |
| B07 · Read-only and pinned | DONE | src/mcp.rs:140–154,228–301; src/main.rs:1630–1654,1677–1679; tests/hardening_eval.rs:1250–1282 | Two read-only Jobs searches, fixed public endpoints and no redirects. The write action is excluded. |
| B08 · External payloads | DONE | SUBMISSION_ANSWERS.md:72–84; src/jobs.rs:301–316; src/mcp.rs:228–301 | The tool table lists negotiated query fields and payload content. Never put a full résumé or personal identifiers in a public search. |
| B09 · Exa scope | DONE | src/jobs.rs:414–442,492–503; diagram 9a and 06 | Return labeled official HTTPS links without snippets. Test rejects lookalike hosts and URL userinfo. |
| B10 · Timeouts, retries and errors | DONE | src/main.rs:1630–1634; src/agent.rs:75–80; web/app.js:262–267; SUBMISSION_ANSWERS.md:76–84 | HTTP connect 6 s, request 26 s, catalogue 10 s; zero application retries. Tool errors or local fallback are visible. No overall MCP-sequence deadline. |
| B11 · Gemini processing terms | PARTIAL | SUBMISSION_ANSWERS.md:88; Google terms linked below | Terms checked, actual future key tier unknown. Do not transmit personal or sensitive details to unpaid services. Confirm paid status before real candidate use. |
| B12 · Keys, retention and erasure | PARTIAL | src/main.rs:671–687,1659–1664; src/keys.rs:201–216; schema.sql:14–81; SUBMISSION_ANSWERS.md:88 | No TTL. Thread and saved-key deletion exist, but no complete user purge for follow-up records and events. Set a dedicated encryption secret and agree on retention before launch. |
| B13 · Tenant isolation | PARTIAL | schema.sql:86–120; EVAL_REPORT.md:88–104 | Guest A read its thread (200); guest B saw 404. Repeat with two authenticated owners and verify write isolation before claiming full coverage. |
| B14 · Rate windows | DONE | src/ratelimit.rs:9–17,142–170; README.md:104–106 | 20 requests per owner per 60 seconds and 400,000 tokens per rolling hour. In-process state only. |
| B15 · Trust boundary | DONE | Diagram zone 02 | No claim of a hardware enclave. |
| B16 · Question set | DONE | tests/hardening_eval.rs:231–277,560–734,738–816,907–940 | 40 distinct sweep questions plus labeled retrieval, follow-up, conflict, handoff and injection tests. Suites overlap. |
| B17 · Evaluation metrics | DONE | EVAL_REPORT.md:82–108 | Recall@5, citation and handoff checks, per-call tokens, p95 and mean cost are separated by sample. Live latency is a nine-case smoke test. |
| B18 · Email scope | DONE | Diagram 01 and 11; src/main.rs:1344–1443 | Diagram shows authentication only. Follow-up storage is not a content delivery service. |
| B19 · Built versus planned | DONE | Diagram 5a and 06; SUBMISSION_ANSWERS.md:51–57 | Current Neon inference and proposed Gemini are explicitly distinct. |
| B20 · Engineering appendix | DONE | stack.html:9–14; architecture explorer → Appendix | Engineering moved out of the candidate path. Panel 06 now contains review information. |
| B21 · No private model server | DONE | src/agent.rs:66–147; EVAL_REPORT.md:88–104 | Working local web app used hosted Neon inference. Public deployment and final sharing are separate and not verified here. |

## Changes and test results

- Rust now searches 54 curated Q&As and supplies up to five relevant records plus conflict companions. Both hosted calls are skipped on a miss. The selector can return only IDs from the shortlist. Rust owns the reply wording, citations and explicit tool dispatch. Instructions, config, model charges and candidate IDs are inspectable.
- Corrected the initial live failures on fee selection, conflicting dates and mentorship context. After revision: **73 test executions passed, zero failed, one opt-in portal test ignored.** A separate live run through the app passed 9/9 checks. Six were model-backed; three were local.
- [Evidence and per-call metering](EVAL_REPORT.md) · [Tool contracts and prompt](SUBMISSION_ANSWERS.md) · [Interactive diagram](architecture/agent-architecture.html) · [Print sheet](architecture/agent-architecture.png).
- [Google deprecations](https://ai.google.dev/gemini-api/docs/deprecations) · [Gemini pricing](https://ai.google.dev/gemini-api/docs/pricing#gemini-3.1-flash-lite) · [Gemini data-use terms](https://ai.google.dev/gemini-api/terms) · [Neon model reference](https://neon.com/docs/ai-gateway/models). The INR conversion uses ₹92.70/USD as supplied, not a spot quote.
