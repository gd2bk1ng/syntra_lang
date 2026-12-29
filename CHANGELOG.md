# Changelog

All notable changes to SyntraLang are recorded here. The project is pre-1.0; entries summarize repository milestones and do not imply a published release unless a release link is provided.

## Unreleased

### Semantic verification — Claim Reference Graph v1 (PR #61)

- Added public non-exhaustive `SemanticVerificationProfile` with stable audit identifiers `baseline-v1` and `claim-reference-graph-v1`.
- Existing convenience APIs explicitly default to `BaselineV1`; `ClaimReferenceGraphV1` is a host-selected opt-in verifier profile and does not change source grammar.
- Added iterative, intent-local strongly connected component validation that rejects self-reference and multi-claim cycles under GraphV1.
- Enforced per-intent limits of 1,024 claim declarations, 4,096 evidence-reference occurrences, and 1 MiB measured graph workspace.
- Added deterministic cycle diagnostics and compatibility, boundary, long-identifier, diagnostic-capacity, and many-cycle regressions.
- Exact PR-head checks passed on stable and Rust 1.95: formatting, check, all tests, strict Clippy, Supply Chain, bounded front-end fuzz smoke, and CodeQL Rust/Actions. Merged as `ecc5e7b3abbba8b7ee8c975bf6b78382f8f60db8`.

The feature is structural validation only; it does not authenticate evidence, establish claim truth, promote confidence/epistemic state, or enable grants, effects, or provider execution.


### Product architecture and supply-chain assurance (SYS-010 merged)
- Established the Rust library as SyntraLang's canonical product interface; Python bindings and a first-party CLI are planned as consumers of the same Rust core, not separate implementations.
- Moved the lexer demonstration to examples/lexer_demo.rs and disabled implicit Cargo binary discovery so no unfinished demonstration executable is accidentally presented as a shipped CLI.
- Pinned current GitHub Actions to immutable commit SHAs, added weekly Dependabot updates, CODEOWNERS routing, a cargo-deny policy, and a scheduled/PR supply-chain workflow for RustSec and license/source checks.
- Updated product, architecture, governance, contribution, and PR-review documentation. SYS-010 merged through PR #10 at 6295e8c8b6144f3ff8a2ef899ec85b29538d087e. SBOM generation remains a first supported release deliverable; no release artifact or production CLI is claimed.

### Runtime retention and repository governance
- SYS-008 added host-configurable lifetime quotas for invocation records, capability instances, capability transfers, and audit events; failure-atomic capacity checks; and reservations that preserve capacity for accepted invocation/transfer lifecycle events. Records are retained for the coordinator lifetime without automatic pruning. Hosts own archival and coordinator rotation.
- SYS-009 added CI on every branch push and pull requests to `main`, checking the complete PR diff or pushed commit range for changed Rust-file formatting, then running all-target check, tests, and Clippy on Rust 1.95.0 and stable. The exact pre-documentation-correction PR head `c0ba6103cd1ed961c0e5dae7dbaa2519b71ddabe` passed both required lanes in PR run #482 and push run #481; documentation-only corrections are being revalidated.
- Declared Rust 1.95 as the MSRV after a Rust 1.85 probe exposed APIs requiring 1.95.
- Added repository governance documentation for branch protection, PR lifecycle, incremental formatting, lockfile handling, dependency policy, and licensing. On 2026-12-04, the repository owner activated ruleset `Protect main` (ID `28747414`) with required PRs, both CI checks, strict up-to-date enforcement, force-push/deletion protection, and conversation resolution.

### Language and compiler foundation
- Added explicit structural validation and ValidatedProgram proof-state.
- Added canonical source-to-verified and source-to-Cognitive-IR pipelines.
- Added a normalized semantic model derived from verified programs.
- Added provider-neutral Cognitive IR contracts for capabilities, execution mechanisms, resource budgets, and execution constraints.
- SYS-007 added typed Cognitive IR execution-policy validation, versioned schema-v1 envelopes, immutable validated snapshots, canonical set-valued lists, explicit zero-versus-unspecified limit semantics, and documented the trusted-host authorization/enforcement boundary.
- Integrated the R79 runtime invocation and capability authority foundation, keeping runtime ledger state separate from semantic verifier bookkeeping.

### Runtime audit hardening
- R-A29 added consumed-transfer ancestor lifecycle checks for retained-state audit validation.
- R-A30 refined the rule to accept legitimate historical `CapabilityConsumed` events after ancestor transfers become `Consumed`, while continuing to reject `Returned` and `Abandoned` ancestry.
- R-A31 fixed sequential child-transfer reuse after a returned or abandoned child under an active parent; the retained historical siblings remain structurally valid.
- SYS-001 bounded recursive parser/AST processing with a shared depth limit, iterative AST preflight, and legacy raw-AST verifier protection.
- SYS-002 corrected numeric separator validation and preserved the complete signed `i64` boundary by retaining checked `u64` token magnitudes. **Compatibility note:** public `TokenKind::IntLiteral` payload changed from `i64` to `u64`; AST/semantic integer values remain `i64`.
- SYS-003 now requires identifier tokens for outer type names while preserving numeric generic arguments; the canonical `compile_source` pipeline rejects malformed numeric outer type names.
- SYS-004 corrected source-coordinate propagation: invalid escape spans identify the escape itself; parser-created spans retain originating token coordinates; structural validation independently recomputes one-based line and Unicode-character column values from byte offsets and rejects mismatches.
- SYS-005 hardened terminal diagnostic rendering: C0/C1 control characters are visibly escaped, tabs expand to eight-column stops, and caret/highlight positions use terminal display width for wide and combining Unicode. Unexpected-token messages use safe token-category labels rather than copying identifier/string-literal payloads. Original source bytes and spans remain intact; the raw `source_line()` accessor is not a terminal-sanitized output API.
- SYS-005 scope note: this closes the reviewed diagnostic-rendering and unexpected-token payload paths only. No telemetry, crash-reporting, or logging pipeline was added or audited globally; any future such path requires its own data-minimization review.
- SYS-006 sealed the public proof-state boundary for `SemanticProgram` and `CognitiveIrProgram`: protected fields are private and exposed through read-only accessors; canonical construction remains through `SemanticProgram::from_verified` and `CognitiveIrProgram::from_semantic`. `CognitiveIrProgram.execution` remains publicly configurable. This is an intentional downstream Rust API change; see the migration note in the Language Reference.
- Latest maintainer-reported local verification at `1e7795c09fbf0b71ed88605edf3ffb5d6e41e9c2`: `cargo check --all-targets` passed; Clippy with all targets/features and warnings denied passed; all-target suite **319 passed, 0 failed** (169 library and 150 integration tests); `git diff --check` passed. The inherited R-A28-era formatting limitation remains separate. No CI success or independent security review is claimed for this checkpoint.

### Documentation and project presentation
- Reconciled README and developer documentation with the integrated implementation.
- Added getting-started guide, language reference, architecture, implementation status, roadmap, FAQ, and social media kit.
- Added version-controlled wiki-ready pages, security/support guidance, changelog, citation metadata, and contribution templates.
- Corrected CI branch targeting to canonical main.

### Verification

- SYS-007 maintainer-reported local verification on `sys-007-ir-policy-contract` (implementation `d1b0657a0fead9d4e54b75a1a83017536d9ae3b1`): SYS-007 characterization (5) and policy-validation (16) tests passed; `cargo check --all-targets`, Clippy with all targets/features and `-D warnings`, file-scoped rustfmt checks, and `git diff --check` passed; `cargo test --all-targets` **325 passed, 0 failed** (176 library and 149 integration). Full-repository rustfmt, CI success, and independent security review are not claimed.

- SYS-008 maintainer-reported local verification on `sys-008-runtime-retention`, documentation checkpoint `10cc7bef726e4d943012a5f339997dd835aa2288`: **362 tests passed, 0 failed** (176 library + 186 integration); `cargo check --all-targets`, Clippy with `-D warnings`, scoped rustfmt, and `git diff --check` passed. This is local verification for that exact checkpoint.

- SYS-009 CI verification on governance head `592da82563c915b1a8231908c39e604084196e64`: GitHub Actions push run #394 and pull-request run #395 both passed Rust 1.95.0 and stable lanes, including changed-file formatting, `cargo check --all-targets`, `cargo test --all-targets`, and Clippy with `-D warnings`. The complete-range formatting-gate correction passed both required toolchain lanes on PR head `0dd634191ae4a4f8057c755bd26b96dccbbeaa55` in GitHub Actions run #471.

- SYS-006 maintainer-reported local verification: four compile-fail doctests passed; focused semantic (4), Cognitive IR (3), and validation-pipeline (9) tests passed; `cargo check --all-targets` and Clippy with all targets/features and `-D warnings` passed; `cargo test --all-targets` **327 passed, 0 failed** (176 library and 151 integration); file-scoped rustfmt and `git diff --check` passed. Implementation checkpoint `0600e8b271c4a8954bedd4fccc92b448feab9f3a`; formatting checkpoint `8210bc432b076ad104f3f7226ba62531c54be59c`. Full-repository rustfmt, CI success, and independent external security review are not claimed.

- SYS-005 maintainer-reported local verification at `7c327ca3b94d9a338ac159b4e69aa04231c52207` (diagnostic implementation `c8028bdfbafd87a2c8d7c1d1fcf5fc2eb47b3a62`): 14 diagnostic tests passed; `cargo check --all-targets` and Clippy with warnings denied passed; `cargo test --all-targets` **326 passed, 0 failed** (176 library and 150 integration); file-scoped rustfmt check and `git diff --check` passed. The full-repository rustfmt gate was not run; inherited runtime formatting differences remain. No CI or independent security review is claimed.

- SYS-005 maintainer-reported local verification at `7c327ca3b94d9a338ac159b4e69aa04231c52207` (diagnostic implementation `c8028bdfbafd87a2c8d7c1d1fcf5fc2eb47b3a62`): 14 diagnostic tests passed; `cargo check --all-targets` and Clippy with warnings denied passed; `cargo test --all-targets` **326 passed, 0 failed** (176 library and 150 integration); file-scoped rustfmt check and `git diff --check` passed. The full-repository rustfmt gate was not run; inherited runtime formatting differences remain. No CI or independent security review is claimed.
- GitHub Actions run #347 passed formatting, cargo check, all tests (200 passed), and Clippy on source checkpoint f47e1d32567e12e04905628bdd41ec90b883b6c0. Run #349 repeated the full gate successfully on PR head 6469f63a7164e073ff56f1e90e550e47d9c8747f.
- Maintainer development-rig verification and independent runtime security review remain outstanding.

## 0.1.0

Initial package version declared in Cargo metadata. This records the crate metadata version, not a claim that a formal release artifact has been published.

### Open-source commercial and ecosystem strategy
- Added the approved commercial direction: keep SyntraLang's language foundation open source and independently adoptable; validate AI agent reliability/governance as the first commercial hypothesis; prioritize developer integration, conformance, reproducible benchmarks, and external user evidence before hosted products.
- Documented potential future revenue from developer tooling, hosted management/evidence, enterprise governance, private deployment, integration/support services, training, and research partnerships. These remain proposals, not available products or customer traction.
- Preserved Syntra Kernel and Syntra OS as optional, separate parts of the wider Cognitive Cooperation research vision rather than dependencies for SyntraLang adoption.
- Added the exploratory Syntra Execution Record concept with explicit privacy, identity, integrity, and trust-boundary caveats. No execution-record implementation or compliance claim is made.
