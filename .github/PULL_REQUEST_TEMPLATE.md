## Summary

Describe the change and why it is needed.

## Scope and repository boundary

- [ ] SyntraLang language/compiler concern
- [ ] No duplicate Syntra Kernel or SMAL subsystem introduced
- [ ] Existing provider/model choice remains independent

## Invariants and trust boundaries

Describe relevant invariants and authority boundaries.

- [ ] Parser/AST/verification/host authority boundaries remain separate
- [ ] SyntraLang policy validation is not represented as host enforcement
- [ ] Failure atomicity and retained-state invariants are preserved where relevant
- [ ] Provenance and audit claims match what is actually recorded

## Security, privacy, and supply chain

- [ ] No secrets, credentials, or private user/source payloads added to logs, fixtures, or artifacts
- [ ] Dependency changes have need, license, maintenance, advisory, provenance, and offline-suitability review
- [ ] GitHub Actions are pinned to full commit SHAs; update automation remains enabled
- [ ] Any advisory exception has a narrow rationale, expiry/review date, and maintainer approval
- [ ] Data crossing process/model/plugin/telemetry/support boundaries is minimized and redacted where required
- [ ] SBOM/provenance claims are limited to artifacts actually generated and retained

## Verification

- [ ] File-scoped rustfmt checks passed for every changed Rust file (see CONTRIBUTING.md)
- [ ] cargo check --all-targets
- [ ] cargo test --all-targets
- [ ] cargo clippy --all-targets --all-features -- -D warnings

Record exact commit, toolchain, and results. Do not check boxes for commands that were not run.

## Documentation

- [ ] README/docs updated where needed
- [ ] Examples match current parser/API
- [ ] Implemented vs planned status is explicit\n- [ ] Product interfaces and public API changes are documented

## Risk and compatibility

Describe failure modes, migration impact, and rollback considerations.
