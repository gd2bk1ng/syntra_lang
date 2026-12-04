## Summary

Describe the change and why it is needed.

## Scope and repository boundary

- [ ] SyntraLang language/compiler concern
- [ ] No duplicate Syntra Kernel or SMAL subsystem introduced
- [ ] Existing provider/model choice remains independent

## Invariants and trust boundaries

Describe relevant invariants and authority boundaries.

## Verification

- [ ] File-scoped rustfmt checks passed for every changed Rust file (see CONTRIBUTING.md)
- [ ] cargo check --all-targets
- [ ] cargo test --all-targets
- [ ] cargo clippy --all-targets --all-features -- -D warnings

Record exact commit, toolchain, and results. Do not check boxes for commands that were not run.

## Documentation

- [ ] README/docs updated where needed
- [ ] Examples match current parser/API
- [ ] Implemented vs planned status is explicit

## Risk and compatibility

Describe failure modes, migration impact, and rollback considerations.
