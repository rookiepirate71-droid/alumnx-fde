# Security Policy

## Supported versions

Only the latest `main` branch is supported with security fixes.

## Reporting a vulnerability

Please **do not** open a public issue for security problems.

Report privately through this repository's **Security → Report a vulnerability**
(GitHub private vulnerability reporting), or contact the maintainers directly via
the contact details on their GitHub profiles. Include:

- a short description of the issue and its impact,
- steps to reproduce (a minimal proof-of-concept if possible),
- affected version/commit and configuration,
- any suggested fix.

We aim to acknowledge reports within a few days and to coordinate disclosure
after a fix is available.

## Scope and secrets

- Never include real credentials, tokens, cookies, `.env` contents, private MCP
  links, or production database URLs in issues, PRs, logs, or screenshots.
- This repository ships **no keys or accounts**. Each operator supplies their
  own `.env`; `.env` is git-ignored and `.env.example` contains placeholders only.
- If you believe a secret has been committed, report it privately immediately so
  it can be rotated and removed.

## Security-relevant design invariants

Contributors must preserve these properties:

- Outbound MCP hosts are pinned; `post_job` is never allowlisted and has no call site.
- The model may select only IDs from the locally retrieved shortlist; Rust renders
  reviewed text and citations. Unsupported questions return the fixed handoff.
- A retrieval miss performs zero hosted model calls.
- Row-level security (`FORCE ROW LEVEL SECURITY`) and AES-256-GCM field encryption
  remain enabled for tenant data.
- Credentials stay in environment variables and user-supplied keys are stored
  encrypted (BYOK vault); they are never written to logs or prompts.
