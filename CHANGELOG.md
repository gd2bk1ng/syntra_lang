# Changelog

All notable changes to SyntraLang are recorded here. The project is pre-1.0; entries summarize repository milestones and do not imply a published release unless a release link is provided.

## Unreleased

### Language and compiler foundation
- Added explicit structural validation and ValidatedProgram proof-state.
- Added canonical source-to-verified and source-to-Cognitive-IR pipelines.
- Added a normalized semantic model derived from verified programs.
- Added provider-neutral Cognitive IR contracts for capabilities, execution mechanisms, resource budgets, and execution constraints.
- Integrated the R79 runtime invocation and capability authority foundation, keeping runtime ledger state separate from semantic verifier bookkeeping.

### Runtime audit hardening
- R-A29 added consumed-transfer ancestor lifecycle checks for retained-state audit validation.
- R-A30 refined the rule to accept legitimate historical `CapabilityConsumed` events after ancestor transfers become `Consumed`, while continuing to reject `Returned` and `Abandoned` ancestry.
- R-A31 fixed sequential child-transfer reuse after a returned or abandoned child under an active parent; the retained historical siblings remain structurally valid.
- SYS-001 bounded recursive parser/AST processing with a shared depth limit, iterative AST preflight, and legacy raw-AST verifier protection.
- SYS-002 corrected numeric separator validation and preserved the complete signed `i64` boundary by retaining checked `u64` token magnitudes. **Compatibility note:** public `TokenKind::IntLiteral` payload changed from `i64` to `u64`; AST/semantic integer values remain `i64`.
- SYS-003 now requires identifier tokens for outer type names while preserving numeric generic arguments; the canonical `compile_source` pipeline rejects malformed numeric outer type names.
- SYS-004 corrected source-coordinate propagation: invalid escape spans identify the escape itself; parser-created spans retain originating token coordinates; structural validation independently recomputes one-based line and Unicode-character column values from byte offsets and rejects mismatches.
- Latest maintainer-reported local verification at `1e7795c09fbf0b71ed88605edf3ffb5d6e41e9c2`: `cargo check --all-targets` passed; Clippy with all targets/features and warnings denied passed; all-target suite **319 passed, 0 failed** (169 library and 150 integration tests); `git diff --check` passed. The inherited R-A28-era formatting limitation remains separate. No CI success or independent security review is claimed for this checkpoint.

### Documentation and project presentation
- Reconciled README and developer documentation with the integrated implementation.
- Added getting-started guide, language reference, architecture, implementation status, roadmap, FAQ, and social media kit.
- Added version-controlled wiki-ready pages, security/support guidance, changelog, citation metadata, and contribution templates.
- Corrected CI branch targeting to canonical main.

### Verification
- GitHub Actions run #347 passed formatting, cargo check, all tests (200 passed), and Clippy on source checkpoint f47e1d32567e12e04905628bdd41ec90b883b6c0. Run #349 repeated the full gate successfully on PR head 6469f63a7164e073ff56f1e90e550e47d9c8747f.
- Maintainer development-rig verification and independent runtime security review remain outstanding.

## 0.1.0

Initial package version declared in Cargo metadata. This records the crate metadata version, not a claim that a formal release artifact has been published.
