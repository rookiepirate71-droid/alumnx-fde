## Summary

<!-- What does this change and why? Link the issue: Closes #123 -->

## Type

- [ ] Bug fix
- [ ] Feature
- [ ] Documentation
- [ ] Chore / refactor

## Verification

<!-- Commands you ran and what they returned. Real output, not "works". -->

- [ ] `cargo test --locked --all-targets` passes
- [ ] `node --check` passes for any changed browser/renderer scripts
- [ ] If the architecture diagram changed: `node docs/architecture/render.mjs` was run and generated files are included

## Checklist

- [ ] No credentials, tokens, `.env` values, private links, or personal data in the diff, logs, or screenshots
- [ ] Grounding/security invariants preserved (see `SECURITY.md`)
- [ ] Tests and docs updated where behavior/config changed
