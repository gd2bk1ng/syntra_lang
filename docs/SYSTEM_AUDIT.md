# SyntraLang System Audit

**Status (updated 2026-12-05):** SYS-001 through SYS-008 are closed for their approved bounded contracts. SYS-009 repository governance is integrated and verified. SYS-010 product architecture and supply-chain assurance is MERGED and VERIFIED through PR #10 (merge commit `6295e8c8b6144f3ff8a2ef899ec85b29538d087e`). SEC-02 static application security testing is MERGED and VERIFIED through PR #12 (merge commit `77ff133675e05e4072b0be144c4203e18521ae56`). Exact-head CodeQL analyses for Rust and GitHub Actions passed; the maintainer reviewed the Code Scanning findings view and reported no findings. SYS-011 observer-safe introspection/data minimization remains a separate planned audit.
**Source snapshot reviewed:** SYS-008 runtime-retention implementation at `04de02588858edee5f78227615cd85273fc54d16` on `sys-008-runtime-retention`, with the exact SYS-008 documentation checkpoint `10cc7bef726e4d943012a5f339997dd835aa2288` used as the comparison baseline.
**Documentation/governance snapshot:** SYS-009 was merged through PR #9 as `ee247966796f33a3887111e06f15b1c703328d6c`. SYS-010 was merged through PR #10 from exact head `4fa213f07c0839520a3ccead3d62684a6ef1c7ae` as `6295e8c8b6144f3ff8a2ef899ec85b29538d087e`; local verification and all six GitHub checks passed on that PR head. The active `Protect main` ruleset (ID `28747414`) and declared Rust 1.95 MSRV are verified. Full-repository formatting cleanup and independent external review remain separate limitations; this audit is not a security certification.
**Scope:** lexer, parser, AST, structural validation, semantic verification, provenance, semantic model, Cognitive IR, runtime/audit/capability boundaries, project documentation, CI, branches, pull requests, and repository settings.

This is a source-level audit, not a security certification. Findings below are grounded in the reviewed source and repository metadata. Where no safe reproduction was run, that is stated explicitly. The initial system-audit inspection was read-only; finding-specific source changes were made only after explicit approval and are recorded under their respective findings.

## Executive assessment

SyntraLang remains directionally aligned with its intended role: a provider-neutral language and semantic-contract layer that cooperates with existing model providers and leaves inference, memory, adaptive planning, telemetry, and host effects to Syntra Kernel/SMAL. The crate has a small dependency set and does not embed provider SDKs or require paid inference services.

The strongest engineering progress is in the canonical source pipeline, explicit proof-state wrappers, provenance indexing, the now-sealed public semantic/IR proof-state fields, separate verifier/runtime capability ledgers, host-gated provisioning, and adversarial runtime lifecycle/failure-atomicity tests.

The remaining bounded risks are broader observer/logging privacy contracts, byte-accurate memory accounting and host-owned archival for runtime records, inherited full-repository formatting debt, and the absence of an independent external security review. SYS-008 runtime-retention quotas and SYS-009 repository governance are implemented and verified for their approved contracts. These limitations do not justify expanding syntax or starting an interpreter.

## Findings

### SYS-001 — Unbounded recursive processing of nested source

**Severity:** High  
**Status:** CLOSED FOR THE REVIEWED FRONT-END/AST PATHS — VERIFIED LOCALLY (2026-12-04); broader system audit remains in progress.

The initial source audit confirmed unbounded recursive paths in parsing, structural validation, provenance indexing, and semantic verification. A test-only reproduction caused a stack-overflow abort, confirming the practical risk. The approved fix is implemented on R79; the final test-coverage checkpoint is `86238a9e837f0114415c2e8e087bb6502c3fc26a`.

The implementation defines `MAX_AST_NESTING_DEPTH = 64`, adds parser nesting guards and iterative unary parsing, and runs a shared non-recursive AST preflight before recursive structural/source-provenance validation and provenance indexing. The legacy raw-AST `SemanticVerifier::verify_program(&Program)` entry point independently preflights caller-built ASTs before recursive semantic verification. Excessive nesting returns deterministic diagnostic `SYN1003` rather than truncating input or proceeding into recursive processing.

Evidence:
- `src/parser.rs`: guarded recursive type, block, and expression parsing; unary prefixes are collected iteratively; ordinary and recovering parser entry points report excess depth.
- `src/nesting.rs`: iterative traversal over recursive type, block, and expression syntax.
- `src/invariants.rs`: preflight occurs before recursive invariant/source-provenance validation and provenance indexing.
- `src/verify.rs`: legacy `verify_program(&Program)` rejects over-depth caller-built ASTs before recursive verification.
- `src/diagnostics.rs`: deterministic diagnostic code `SYN1003`.
- `tests/depth_limits.rs`: 14 regression tests cover the boundary, over-limit inputs, mixed nesting, both parser entry points, caller-constructed expression/type/block ASTs, and the legacy verifier.

Local verification reported by the maintainer on the synchronized `86238a9` branch:
- `cargo test --test depth_limits` — **14 passed, 0 failed**.
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**.
- `cargo test --all-targets` — **305 passed, 0 failed** (168 library tests and 137 integration tests).
- `cargo check --all-targets` — **PASS** on the immediately preceding implementation/test checkpoint, before the final two test-only caller-AST cases were added.

The full `cargo fmt --all -- --check` gate was not rerun; inherited R-A28-era formatting differences in `src/engine/runtime.rs` remain a separate known limitation. No CI success or independent external security review is claimed. The result closes the reproduced SYS-001 nesting risk within the reviewed syntax/AST processing paths; it is not a general proof against all resource exhaustion and does not authorize untrusted execution.

### SYS-002 — Malformed numeric separator and signed integer boundary handling

**Severity:** Medium  
**Status: CLOSED FOR THE APPROVED LEXICAL/INTEGER CONTRACT — VERIFIED LOCALLY (2026-12-04).**

The lexer previously accepted `1._2`, contrary to the lexical contract, and could not represent the positive magnitude of `i64::MIN` before unary minus was applied.

**Implemented correction:**
- Numeric separators are valid only when surrounded by ASCII digits.
- Integer token payloads preserve checked `u64` magnitudes; the public `TokenKind::IntLiteral` payload changed from `i64` to `u64`.
- The parser accepts ordinary positive magnitudes only through `i64::MAX`.
- Exactly one unary minus may consume magnitude `i64::MAX + 1` to produce `i64::MIN`; positive overflow, negative overflow, and double negation of that magnitude are rejected.
- The AST and semantic integer representation remain `i64`.

**Regression and verification evidence:**
- Test-only regressions first reproduced the two original defects.
- Production checkpoint: `dad90df97d6d1140cd6186fe57d29f51745d9b1e`.
- `cargo test --test lexer_contract`: **9 passed**.
- `cargo test --test parser_hardening` at the SYS-002 checkpoint: **15 passed**.
- `cargo check --all-targets`, Clippy with `-D warnings`, and the then-current all-target suite passed; the latest SYS-003 checkpoint below provides the current full-suite count.

The public Rust token payload change is a downstream source-compatibility consideration for consumers matching `TokenKind::IntLiteral`. This finding closes only the approved numeric separator and signed-`i64` boundary contract; it is not a general numeric-format or floating-point semantics specification.

### SYS-003 — Numeric tokens accepted as outer type names

**Severity:** Medium  
**Status: CLOSED FOR THE REVIEWED TYPE-PARSING CONTRACT — VERIFIED LOCALLY (2026-12-04).**

The parser previously accepted integer and float literal tokens as outer type names even though the grammar requires an identifier. This allowed malformed declarations such as `fn f(value: 123) {}` and `fn f() -> 1.5 {}` to pass parsing and reach later stages as unknown type names.

**Implemented correction:**
- Outer type names must be identifier tokens.
- Numeric generic arguments remain supported, including `Int<64>`, `Float<1.5>`, and nested generic structures such as `Map<String, Vec<Int<64>>>`.
- No AST representation or public API redesign was required.
- The ordinary parser and canonical `compile_source` pipeline reject numeric outer type names at the parse stage.
- `syntra_grammar.ebnf` now expresses `TypeRef` and `GenericArgument` separately.

**Regression and verification evidence:**
- The three test-only regressions first reproduced parser and canonical-pipeline acceptance.
- Final source/grammar/test checkpoint: `75b183503a48027d1a98c352eb808e3cab0fd093`.
- `cargo test --test parser_hardening`: **19 passed, 0 failed**, including numeric outer parameter/return rejection, canonical pipeline rejection, existing nested generics, and explicit numeric generic-argument preservation.
- `cargo check --all-targets`: **PASS**.
- `cargo clippy --all-targets --all-features -- -D warnings`: **PASS**.
- `cargo test --all-targets`: **316 passed, 0 failed** (168 library tests and 148 integration tests).
- `git diff --check`: **PASS**.

This closes the demonstrated parser/grammar mismatch. It does not claim a complete type system or dedicated semantic diagnostics for every unknown identifier type.

### SYS-004 — Source coordinates are not consistently preserved

**Severity:** Medium  
**Status: CLOSED FOR THE REVIEWED LEXER/PARSER/AST-INVARIANT PATHS — VERIFIED LOCALLY (2026-12-04).** Production checkpoint `1e7795c09fbf0b71ed88605edf3ffb5d6e41e9c2`.

The original finding had three parts: invalid escape spans used the opening string's coordinates; several parser-created spans used hard-coded `(1, 1)` coordinates; and structural validation did not recompute line/column metadata from byte offsets.

**Correction:**
- `lex_string` captures the escape's one-based line and Unicode-character column before advancing, so the reported span identifies the actual invalid escape, including in multiline strings.
- Parser-created parameter, type-reference, statement, symbolic-expression, and self-modification spans preserve the originating token coordinates while retaining their byte ranges.
- Structural validation derives line starts from the source, recomputes one-based line and Unicode-character column from each valid byte offset, and reports `SourcePositionMismatch` when caller-built AST metadata disagrees.
- The public `Span` representation is unchanged.

**Regression evidence:**
- `invalid_escape_reports_its_own_multiline_source_position` reproduced and now verifies the exact invalid-escape source position and slice.
- `parser_generated_parameter_type_statement_and_special_expression_spans_keep_coordinates` checks multiline parameters, nested generic types, let/return/modify statements, `symbolic`, and `modify`; it also runs the generated AST through `validate_program_invariants`.
- `rejects_ast_spans_with_line_and_column_inconsistent_with_byte_offsets` verifies that caller-built coordinates are rejected.

**Local verification on `1e7795c`:** all three focused regressions passed; parser hardening **20 passed**; invariant hardening **12 passed**; `cargo check --all-targets`, Clippy with all targets/features and `-D warnings`, and `cargo test --all-targets` **319 passed, 0 failed** (169 library and 150 integration tests) passed; `git diff --check` passed. The full rustfmt check was not run; inherited R-A28-era differences in `src/engine/runtime.rs` remain a separate limitation. This is maintainer-reported local verification, not CI success or independent external security review.

The finding is closed only for the reviewed lexer/parser/AST-invariant source-coordinate paths. It does not establish correctness of every diagnostic's terminal display width or sanitize terminal control characters; those remain SYS-005.

### SYS-005 — Diagnostic rendering emits raw source lines to terminals

**Severity:** High for terminal-facing tools  
**Status: VERIFIED LOCALLY — CLOSED FOR THE REVIEWED TERMINAL-RENDERING AND UNEXPECTED-TOKEN DIAGNOSTIC PATHS (2026-12-04).** Implementation checkpoint `c8028bdfbafd87a2c8d7c1d1fcf5fc2eb47b3a62`; formatting checkpoint `7c327ca3b94d9a338ac159b4e69aa04231c52207`.

The renderer now escapes terminal control characters visibly, expands tabs to eight-column stops, and computes caret indentation/highlight width using terminal display columns. Printable Unicode is retained while wide and combining characters contribute their display widths. The original source and byte spans are not rewritten.

Unexpected-token parse diagnostics now use stable token-category labels instead of Debug-formatting token values, preventing identifier and string-literal payloads from being copied into those diagnostic messages. Diagnostic messages are sanitized for terminal controls as well.

Regression coverage includes C0/C1 control escaping, message sanitization, private identifier/string-literal payload exclusion, tab stops, wide Unicode, combining marks, empty highlights, and malformed span boundaries. The 14 diagnostic unit tests pass.

**Boundary and residual limitation:** `Diagnostic::source_line()` and the stored source remain raw by design; callers must not send that accessor directly to a terminal. This change does not establish global redaction for hypothetical telemetry, crash-reporting, or logging pipelines. No such pipeline was introduced or comprehensively audited in this SYS-005 scope; any future data-export path needs a separate privacy review.

Evidence: `src/diagnostics.rs`, `Cargo.toml` (`unicode-width` dependency), and the diagnostic regression tests.

**Maintainer-reported local verification:** 14 diagnostic tests; `cargo check --all-targets`; Clippy with all targets/features and `-D warnings`; all-target suite **326 passed, 0 failed** (176 library, 150 integration); `rustfmt --edition 2024 --check src/diagnostics.rs`; and `git diff --check` all passed. The full-repository rustfmt gate was not run; inherited R-A28-era formatting differences remain. No CI success or independent external security review is claimed.

### SYS-006 — SemanticProgram and CognitiveIrProgram proof-state boundary

**Severity:** High before downstream Kernel integration  
**Status: VERIFIED LOCALLY — CLOSED FOR THE REVIEWED PUBLIC API BOUNDARY (2026-12-04).** Implementation checkpoint `0600e8b271c4a8954bedd4fccc92b448feab9f3a`; formatting checkpoint `8210bc432b076ad104f3f7226ba62531c54be59c`.

The original gap allowed callers to construct or mutate semantic and Cognitive IR values through public fields, bypassing the intended verified-source construction path. The fix makes `SemanticProgram.provenance`, `.callables`, and `.intents` private and adds immutable `provenance()`, `callables()`, and `intents()` accessors. `SemanticProgram::from_verified` remains the public construction path. `CognitiveIrProgram.semantic` and `.provenance` are private with immutable accessors; `CognitiveIrProgram::from_semantic` remains the lowering path. Its `execution` field remains public because it is declarative policy, not proof-bearing state.

Four external-crate compile-fail doctests cover direct semantic construction/mutation and replacement of the Cognitive IR semantic/provenance fields. A positive integration test verifies public read access and canonical `compile_cognitive_ir` lowering. Internal runtime, audit, pipeline, and test call sites were migrated to accessors.

**Downstream API change:** field access must migrate to methods: `program.provenance()`, `program.callables()`, `program.intents()`, `ir.semantic()`, and `ir.provenance()`. `ir.execution` remains publicly configurable. This is an intentional Rust source-compatibility break.

**Maintainer-reported local verification:** four compile-fail doctests passed; focused semantic (4), Cognitive IR (3), and validation-pipeline (9) tests passed; `cargo check --all-targets` passed; Clippy with all targets/features and `-D warnings` passed; `cargo test --all-targets` **327 passed, 0 failed** (176 library and 151 integration); file-scoped rustfmt and `git diff --check` passed. The full-repository formatting gate was not run; inherited R-A28-era differences remain. No CI success or independent external security review is claimed.

**Residual boundary:** this closes the reviewed public API forgeability/mutation gap. It does not establish semantic soundness, provenance authenticity, runtime authorization, policy-value validation, or sandboxing. Untrusted execution remains disabled.

### SYS-007 — Cognitive IR policy values lack structural validation and versioning

**Severity:** Medium; downstream integration blocker before implementation
**Status: VERIFIED LOCALLY — CLOSED FOR THE APPROVED POLICY-STRUCTURE CONTRACT (2026-12-04).** Implementation checkpoint `d1b0657a0fead9d4e54b75a1a83017536d9ae3b1`; current branch documentation checkpoint `c29356338f4f1942816f6b4f5d9c381c2a064efb`.

The original gap was confirmed: public Cognitive IR policy values had no validation method or schema-version boundary. SYS-007 implements the approved contract in `src/cognitive_ir.rs` and exports it from `src/lib.rs`.

**Implemented contract:**
- CPU, memory, and minimum-reliability percentages are bounded to 0–100 inclusive, with typed field-specific errors.
- `None` remains distinct from `Some(0)`: unspecified policy limit versus explicit zero cap. Host defaults/limits remain applicable when a policy field is unspecified.
- Permitted mechanisms and capabilities are set-valued; duplicates are rejected and validated snapshots canonicalize these sets. Preferred mechanisms are ordered, unique, and must be a subset of permitted mechanisms.
- Empty permitted mechanisms is a valid fail-closed policy. Local-only/network contradiction is rejected. Remote mechanisms require network permission and are incompatible with local-only. Paid-service permission remains independent from network permission. Hybrid does not implicitly grant network access; the host must inspect its concrete components.
- A versioned envelope currently accepts schema v1 and rejects unknown versions. Validated policy wrappers own immutable snapshots with private fields and read-only accessors.
- Validation does not silently repair invalid input. No serialization dependency or permanent wire format was introduced.

**Trusted-host boundary:** SyntraLang validates internal policy consistency only. It does not authorize or enforce external effects, provider selection, paid-service restrictions, network, storage, data residency, audit retention, or hardware resource limits. Syntra Kernel is one trusted host implementation, not a required dependency. Other integrations must supply their own trusted authorization and enforcement layer; a host unable to enforce a restriction must not claim enforcement.

**Regression and verification evidence:** five characterization tests and 16 validation-contract tests pass. On the corrected implementation checkpoint, the maintainer reports file-scoped rustfmt checks, `git diff --check`, `cargo check --all-targets`, Clippy with all targets/features and `-D warnings`, and `cargo test --all-targets` (**325 passed, 0 failed**: 176 library and 149 integration) all passing. The all-target test/Clippy gates were run after the Clippy correction at `d1b0657`; the later `c293563` change only corrected stale test documentation. Full-repository rustfmt, CI success, and independent external security review are not claimed.

**Residual boundary:** this closes the policy value-structure and schema-versioning finding only. It does not implement planner behavior, hardware measurement, authorization, provider/network/storage enforcement, wire serialization, or retention quotas. Untrusted execution remains disabled.

### SYS-008 — Runtime retained state has no explicit quota or retention policy

**Severity:** Medium for long-lived runtimes  
**Status: VERIFIED LOCALLY — CLOSED FOR THE APPROVED LIFETIME-QUOTA, FAILURE-ATOMICITY, AND AUDIT-RESERVATION CONTRACT (2026-12-04).** Implementation checkpoint: `04de02588858edee5f78227615cd85273fc54d16` on `sys-008-runtime-retention`.

The source audit confirmed that invocation records, capability instances, transfer records, and audit events were retained without configured maxima. SYS-008 adds finite lifetime count quotas, immutable resource-usage snapshots, and fail-closed audit-capacity backpressure. Historical records are never silently pruned or evicted.

**Implemented contract:**
- `RuntimeResourceLimits` configures maximum retained invocation records, capability instances, transfer records, and audit events. Zero invocation or audit-event limits are rejected because the coordinator cannot perform an audited lifecycle with either set to zero. Zero capability-instance or transfer limits are valid explicit deny-all settings.
- `RuntimeCoordinator::new()` uses finite defaults: 4,096 invocations, 4,096 capability instances, 16,384 transfers, and 65,536 audit events. Hosts can supply explicit limits with `new_with_limits()` or `new_with_host_provision_manager_and_limits()`.
- `resource_limits()` and `resource_usage()` expose immutable configuration and usage snapshots.
- Invocation, capability-instance, and transfer quotas count lifetime retained records. Returned, abandoned, and consumed records continue to count against their respective quotas.
- Each accepted invocation reserves its remaining lifecycle audit events: three while Prepared, two while Committed, and one while Executing. Each active capability transfer reserves one terminal return/abandonment event.
- Grant and transfer operations preflight audit capacity before ledger mutation. Consuming an available capability preflights one event; consuming an in-transit capability uses its active transfer reservation for the `CapabilityConsumed` event. The transfer's unused return/abandonment reservation is thereby released.
- Invocation lifecycle transitions and transfer return/abandonment consume previously reserved capacity. Rejected quota/capacity operations leave the corresponding registry, ledger, and audit state unchanged.
- Hosts own archival and coordinator rotation. SyntraLang does not silently delete records and does not claim that retained in-memory audit events are durable, authenticated, or tamper-resistant.

**Independent source review:** the coordinator's public mutation paths were traced through invocation preparation/transitions, capability grant/transfer/consume, and staged return/abandonment. The lifetime counters are backed by retained maps/logs with no automatic deletion path. Reservation changes balance the corresponding emitted events across successful lifecycle transitions, transfers, and consumption. No blocking correctness issue was identified in the approved contract.

**Maintainer-reported local verification on the SYS-008 branch:** all 14 SYS-008 contract tests passed; `cargo check --all-targets` passed; Clippy with all targets/features and `-D warnings` passed; file-scoped rustfmt checks passed for `src/engine/runtime.rs`, `src/engine/capability_runtime.rs`, `tests/sys_008_runtime_retention_contract.rs`, and `src/engine/mod.rs` with `skip_children=true`; `git diff --check` passed; and `cargo test --all-targets` passed **362 tests, 0 failed** (176 library tests and 186 integration tests). The full-repository `cargo fmt --all -- --check` gate was not used because unrelated inherited formatting differences remain outside this scoped verification. The maintainer's local tree also contained formatting-only changes in SYS-008 files and preserved unrelated SYS-007 formatting changes plus an untracked `Cargo.lock`; those unrelated local files were not included in this documentation update.

**Scope and limitations:** these are lifetime record-count quotas, not byte-accurate memory ceilings. The audit log remains in-memory; no durable archive, serialization format, tamper-evidence, pruning, or archival API is introduced. Hosts must retain the relevant record identifiers/snapshots and own archival, persistence, and coordinator rotation. The quotas are runtime backpressure, not authorization or enforcement of external hardware/provider/network/storage constraints. This is maintainer-reported local verification, not CI success or independent external security certification.

### R-A31 — Historical terminal child transfers may block sequential capability reuse

**Severity:** High for the runtime capability contract  
**Status:** VERIFIED LOCALLY — production fix and full test/check/Clippy gates passed at `9f3018ee2d4f07d2990c3aa6a80c694b31736453` (2026-12-04).

Both sequential-retransfer regressions reproduced the failure: after a Returned or Abandoned child, a second child transfer under the still-Active parent mutated the ledger and then failed the post-mutation debug assertion in `CapabilityLedger::transfer_batch()`.

The approved contract permits sequential reuse after either Returned or Abandoned child termination. The production fix validates that the current in-transit or consumed capability path still descends from the Active parent, rather than requiring historical terminal siblings to match the current leaf transfer directly. This preserves historical records while validating current ownership ancestry.

The fix is committed on R79 and locally verified. Both targeted sequential-retransfer regressions passed; all 75 runtime tests and 30 capability-runtime tests passed; `cargo check --all-targets`, Clippy with `-D warnings`, and `cargo test --all-targets` passed. `git diff --check` passed and the working tree was clean apart from the intentionally preserved untracked `Cargo.lock`. The full formatting gate was not run in this verification cycle; the inherited R-A28 formatting issue remains separately tracked. This is local verification, not CI success or independent security review. Untrusted execution remains disabled.

See [R79 Adversarial Runtime Audit](R79_ADVERSARIAL_AUDIT.md), R-A31.

### SYS-009 — Repository governance, branch protection, and CI coverage

**Severity:** High governance risk  
**Status:** VERIFIED — branch-protection configuration and complete-range CI (2026-12-04).

**Initial findings:**
- Before remediation, CI ran only on pushes to `main` and pull requests targeting `main`; feature-branch pushes did not receive CI.
- `main` had no active protection ruleset.
- The repository lacked a clear declared MSRV and synchronized lockfile/dependency/license policy.
- Older draft PRs #5–#8 represented stale or divergent snapshots.

**Remediation on `sys-009-repository-governance`:**
- CI triggers on pushes to every branch and pull requests targeting `main`.
- The Rust toolchain matrix is Rust 1.95.0 (declared MSRV) and stable.
- The formatting gate checks all changed Rust files across the complete PR diff, or across the complete pushed commit range. It does not inspect only the last commit. The complete-range workflow passed both required toolchain lanes on the pre-documentation-correction PR head `c0ba6103cd1ed961c0e5dae7dbaa2519b71ddabe` in PR run #482 and push run #481; this audit correction itself requires fresh CI.
- CI runs `cargo check --all-targets`, `cargo test --all-targets`, and Clippy with `-D warnings`; Cargo build concurrency is capped at two.
- `Cargo.toml` declares `rust-version = "1.95"`. A Rust 1.85.0 probe passed check/tests but Clippy identified APIs requiring Rust 1.95.
- Added `docs/REPOSITORY_GOVERNANCE.md` and synchronized contributor instructions, README, changelog, implementation status, and this audit.
- Documented the library lockfile policy, dependency review, dual licensing, PR lifecycle, and inherited formatting limitation.
- PRs #5–#8 were closed as superseded; their branch refs remain preserved.

**Live branch-protection readback (2026-12-04):**
- Active ruleset: `Protect main`, ID `28747414`, targeting the default branch `main`.
- Require pull requests before merging.
- Require both exact status contexts: `SyntraLang CI / Format, check, test, clippy (1.95.0)` and `SyntraLang CI / Format, check, test, clippy (stable)`.
- Strict up-to-date status-check policy enabled.
- Force pushes and branch deletion blocked.
- Conversation resolution required.
- Required approving reviews: zero, appropriate for the current single-maintainer project.
- No bypass actors configured; GitHub readback reported `current_user_can_bypass: never`.

**Integration PR #9:**
- PR #9 remains open and draft against `main`; it has not been merged.
- GitHub reports 68 changed files and 715 commits ahead of `main`. The commit count reflects historical ancestry, not the scope of the governance delta; the merge base is the current `main` commit.
- Relative to SYS-008 documentation checkpoint `10cc7bef726e4d943012a5f339997dd835aa2288`, the governance delta includes CI and PR-template changes, synchronized project documentation/wiki pages, and formatting-only corrections to previously audited Rust source and test files.
- The integration review compared the full PR file set and the exact 26-file delta against SYS-008. All 12 Rust files in that delta were checked against the SYS-008 checkpoint and differ only in formatting (including import ordering, line wrapping, and trailing commas); no production behavior change was found. The prior SYS-001–SYS-008 implementation checkpoints and their maintainer-reported verification records remain the basis for the integrated foundation. The documentation review identified stale audit/changelog statements, corrected in this update. This review does not constitute an independent security review or a line-by-line re-audit of every historical commit.

**Formatting limitation:** full-repository `cargo fmt --all -- --check` still has inherited differences. The scoped gate does not prove every historical Rust file is formatted. A formatting-only cleanup remains separate.

**CI evidence and limitation:** on PR head `c0ba6103cd1ed961c0e5dae7dbaa2519b71ddabe`, GitHub Actions PR run #482 and push run #481 both passed the complete-range changed-file formatting check, `cargo check --all-targets`, `cargo test --all-targets`, and Clippy with `-D warnings` on Rust 1.95.0 and stable. This is CI evidence for that exact pre-documentation-correction head; the current documentation-only update must pass fresh required checks. No independent external security review or production-readiness claim is made.

### Build and release policy

**Severity:** Medium  
**Status:** VERIFIED IN CI — dual-license and lockfile policies documented; Rust 1.95 MSRV declared and tested (2026-12-04).

- `Cargo.toml` declares `MIT OR Apache-2.0`; both `LICENSE-MIT.txt` and `LICENSE-APACHE.txt` exist. The earlier claim that license text files were missing was stale.
- The crate uses Rust edition 2024 and declares `rust-version = "1.95"`. A Rust 1.85.0 probe passed formatting, `cargo check`, and tests, but Clippy identified APIs requiring Rust 1.95. Rust 1.95 is therefore the minimum supported compiler. The exact pre-documentation-correction PR head `c0ba6103cd1ed961c0e5dae7dbaa2519b71ddabe` passed both the Rust 1.95.0 and stable CI lanes in PR run #482 and push run #481. Fresh checks are required for this documentation-only update.
- The package currently has no application binary target and is a library crate. The documented policy is not to commit `Cargo.lock`; downstream applications own their lockfiles. The maintainer's local untracked `Cargo.lock` is preserved and must not be staged or deleted.
- Dependency additions remain subject to need, maintenance/security, license compatibility, and local/offline suitability review.
- The dual-license contribution model is documented; no CLA/DCO requirement is introduced.

The policy is recorded in `docs/REPOSITORY_GOVERNANCE.md`. The declared MSRV must remain covered by CI; changing it requires a deliberate compatibility decision. Release readiness and external legal review are outside this source audit.

## Direction check

**Aligned:**
- SyntraLang remains provider-neutral and does not depend on OpenAI, Anthropic, Gemini, or local-model SDKs.
- The crate's direct dependencies are small and generic: `serde`, `serde_json`, `unicode-ident`, and `unicode-width`.
- Static verification, semantic representation, Cognitive IR, and runtime capability authority are separate layers.
- Syntra Kernel/SMAL own provider adapters, inference routing, memory, adaptive planning, telemetry, and host effects.
- The default Cognitive IR policy is local-first, network-disabled, and paid-service-disabled; the code correctly documents that this is declarative, not enforced execution behavior.
- The project remains pre-alpha and does not claim to be a sandbox or production execution environment.

**Do not drift into yet:**
- a general-purpose interpreter or autonomous execution engine;
- provider SDKs or mandatory paid APIs in SyntraLang;
- persistent memory or adaptive planner implementation inside the language crate;
- untrusted program execution before the front-end, IR, host, and runtime boundaries are reviewed.

## Recommended next stages

1. **Front-end and proof-state hardening:** SYS-001 through SYS-006 are locally verified and closed for their stated scopes.
2. **IR trust and contract:** SYS-007 has implemented structural validation and schema-v1 envelopes; trusted-host authorization and actual enforcement remain downstream.
3. **Runtime resource policy:** SYS-008 lifetime quotas, audit reservations, and failure-atomic capacity exhaustion are closed for the approved contract; host-owned archival and byte-accurate memory accounting remain future work.
4. **Repository integration and supply-chain assurance:** SYS-009 (PR #9) and SYS-010 (PR #10) are merged and verified. Keep full-repository formatting cleanup, SBOM generation for a future supported release artifact, and independent external review as separate deliverables.
5. **SAST:** SEC-02 adds CodeQL analysis for Rust and GitHub Actions workflows. Keep it separate from the existing CI and SCA workflows; close the stage only after exact-head scans complete and findings are triaged.

## Remaining limitations and verification

This system audit is a bounded source-level review, not an independent external security assessment. SYS-008 maintainer-reported local verification at documentation checkpoint `10cc7bef726e4d943012a5f339997dd835aa2288` reports **362 passed, 0 failed** (176 library + 186 integration), plus all-target check, Clippy with warnings denied, scoped rustfmt, and `git diff --check`. SYS-009 ruleset configuration is read-back verified. SYS-010 exact PR head `4fa213f07c0839520a3ccead3d62684a6ef1c7ae` passed local formatting/check/test/Clippy/whitespace gates and all six GitHub checks before PR #10 merged. SEC-02 CodeQL analysis is merged and verified through PR #12; exact-head analyses completed successfully and the maintainer reported no findings in the Code Scanning view. Full-repository rustfmt, independent external security review, and production readiness are not claimed.

Any further implementation work should begin with a minimal regression or compile-fail test, preserve the verified checkpoints, and be verified on the exact resulting commit.


## SYS-010 — Product architecture and supply-chain assurance

**Status:** MERGED — PR #10 is closed and merged. Exact PR head `4fa213f07c0839520a3ccead3d62684a6ef1c7ae` passed local formatting, check, all-target tests (**372 passed, 0 failed**), Clippy, and `git diff --check`; all six GitHub checks, including the dedicated supply-chain workflow, passed. Merge commit: `6295e8c8b6144f3ff8a2ef899ec85b29538d087e`.

**Baseline:** main merge commit ee247966796f33a3887111e06f15b1c703328d6c.

### Product architecture decision

SyntraLang is a Rust-first, library-first language-core product:
- Rust library is the canonical implementation and primary dependency surface for Rust applications.
- Planned Python bindings must call the same Rust core; no second parser/verifier/policy implementation.
- A first-party CLI is planned as a separate consumer of the library, not the location of language semantics.
- The lexer demo was moved from src/main.rs to examples/lexer_demo.rs, and autobins=false was added to Cargo.toml. This removes accidental auto-discovery of an unfinished demonstration binary. There is no shipped CLI or Python package.
- Other languages/interfaces may be added only when real consumers justify a reviewed ownership, error, versioning, and security boundary.
- Syntra Kernel remains one optional trusted host implementation. Other SyntraLang hosts must supply their own trusted authorization and enforcement.
- The package is library-only for Cargo distribution today; downstream applications own Cargo.lock. A supported CLI/workspace must explicitly establish and commit its application lockfile before release. The maintainer's pre-existing untracked local Cargo.lock was not staged or modified.

The canonical decision and delivery order are documented in docs/PRODUCT_AND_INTEGRATION_STRATEGY.md.

### Supply-chain findings and remediation

1. **Mutable GitHub Action references:** pinned the current CI actions to full immutable commit SHAs. Current reviewed pins:
   - actions/checkout v7.0.0: 9c091bb21b7c1c1d1991bb908d89e4e9dddfe3e0
   - dtolnay/rust-toolchain master snapshot (2026-11-15): df2a88e9fe4098bad09cb42c3dec7187f15861fc
   - Swatinem/rust-cache v2.9.3: d1527c8f67ef9af357290475d4af4b0fab8f12e0
   Upstream version/tag comments remain beside each pin. Dependabot monitors GitHub Actions updates.

2. **Dependency advisory/license/source automation:** added a dedicated workflow that runs on PRs, main pushes, weekly schedule, and manual dispatch. It creates an ephemeral Cargo.lock for the library audit, installs pinned cargo-audit 0.23.0 and cargo-deny 0.22.3 tool versions, runs RustSec advisory checks, and checks dependency advisories, allowed licenses, and approved registry sources. These tools are CI-only and do not become SyntraLang runtime dependencies.

3. **Dependency update automation:** added weekly Dependabot updates for Cargo and GitHub Actions. Updates must pass normal CI and supply-chain checks; there is no automatic merge.

4. **Code ownership:** added .github/CODEOWNERS assigning the current maintainer to sensitive paths. This records ownership but does not itself require approval. Required code-owner approval remains intentionally disabled while there is only one maintainer and no independent reviewer; revisit when that changes.

5. **PR review contract:** expanded the template and contribution guidance to cover trust boundaries, security, privacy, dependency provenance, license/advisory exceptions, failure atomicity, and accurate SBOM/provenance claims.

6. **Lockfile and executable-target ambiguity:** corrected the earlier inaccurate description. Cargo had auto-discovered src/main.rs as a binary even though it was only a lexer demonstration. The demo now lives in examples/ and implicit binary discovery is disabled. The library lockfile remains untracked; no application lockfile is claimed.

7. **SBOM:** deliberately deferred until the first supported distributable CLI/release artifact exists. The release process must generate and retain a machine-readable SBOM tied to the exact artifact and source commit. An SBOM is an inventory, not proof of build provenance or an attestation.

### Residual limitations and deferred deliverables

- SBOM generation remains a release gate for the first supported distributable artifact, tied to the exact source commit and artifact.
- Required code-owner approval remains deferred until independent reviewers exist.
- Review dependency tool installation cost and workflow duration if the toolchain or policy changes; the current checks passed without introducing runtime dependencies.
- This is repository-level dependency hygiene, not proof of reproducible builds, provenance attestation, binary integrity, or independent security review.

## SEC-02 — Static application security testing (SAST)

**Status:** MERGED AND VERIFIED — PR #12 merged on 2026-12-05 as `77ff133675e05e4072b0be144c4203e18521ae56`. The exact PR head `a130d3db67ea89b2cf3895cbccdd7352d85dedb6` passed CodeQL analysis for Rust and GitHub Actions, CI, and supply-chain checks. The maintainer manually reviewed the Code Scanning findings view and reported no findings; no alert suppressions or exclusions were added.

### Scope and implementation

- The pre-SEC-02 CI and supply-chain workflows did not perform source-code security analysis; Cargo check, tests, Clippy, `cargo audit`, and `cargo deny` remain useful but serve different purposes.
- Added a dedicated CodeQL workflow for the `rust` and `actions` languages, triggered on pull requests to `main`, pushes to `main`, a weekly schedule, and manual dispatch.
- Uses the `security-extended` query suite and the supported `none` build mode for Rust. This avoids duplicating the normal Cargo build/test jobs and is faster, but CodeQL documents that no-build analysis can miss some findings where build-time code generation or dependency information is material. Reassess build mode if the codebase adds generated source or analysis gaps are found.
- Third-party actions are pinned to immutable full commit SHAs. The CodeQL Action is pinned to commit `915412ff23e8b7659517e607487dbeae018f2934` (release v4.39.5); checkout reuses the reviewed SYS-010 pin.
- Workflow permissions are limited to `contents: read` and `security-events: write`, the latter being required to publish code-scanning results. No secrets, paid APIs, AI scanning, or paid Code Security add-ons are used.
- This repository is public. GitHub documents CodeQL code scanning as available to public repositories and standard GitHub-hosted Actions runners as free for public repositories. The workflow deliberately uses standard `ubuntu-latest` runners, not larger runners.

### Verification and limitations

- Exact-head CodeQL analyses for Rust and GitHub Actions completed successfully on PR head `a130d3db67ea89b2cf3895cbccdd7352d85dedb6`; the corresponding CI and supply-chain workflows also passed.
- The maintainer manually reviewed the repository's Code Scanning findings view and reported no findings. No alerts were suppressed and no exclusions were added.
- The workflow is merged into `main` and runs on pull requests targeting `main`, pushes to `main`, a weekly schedule, and manual dispatch.
- CodeQL is static analysis. It does not replace fuzzing/adversarial tests, DAST when a network-facing service exists, IAST evaluation, trusted-host enforcement, or independent security review.
- No claim of vulnerability-free software or production readiness is made.

## SYS-011 — Observer-safe introspection and data minimization

**Status:** PLANNED — separate audit; no implementation is claimed here.

Review Debug/Display surfaces, token/source payload exposure, diagnostics and raw source accessors, runtime coordinator state, audit snapshots, future logs/traces/crash reports, and any process/model/plugin/telemetry/support export boundary. Preserve the SYS-005 terminal-rendering guarantees while distinguishing safe rendering from safe serialization or logging. Define field-level redaction, approved metadata, retention, and explicit export consent before adding telemetry or support bundles.

## Commercial and ecosystem direction (strategic; not an implementation claim)

The approved commercial direction is to keep SyntraLang's language core open source and independently adoptable, then evaluate paid developer tooling, hosted management/evidence workflows, enterprise governance, private deployment, integration, and support around it. The first market hypothesis is AI agent reliability and governance. No commercial product, customer traction, pricing, service commitment, compliance status, or product-market fit is claimed.

SyntraLang must remain usable without Syntra Kernel, Syntra OS, a hosted Syntra account, or a paid model API. Kernel is one optional trusted host; other adopters must provide their own authorization and enforcement. Syntra OS and Kernel remain connected but separate parts of the long-term Cognitive Cooperation research direction.

Developer integration and conformance, reproducible performance/security/reliability benchmarks, and external user validation should precede hosted infrastructure or regulated-industry offerings. Any future portable execution-evidence format must distinguish model assertions, language verification, policy decisions, trusted-host enforcement, and observed outcomes, and must undergo privacy and integrity design review.

Healthcare and other regulated-sector opportunities are hypotheses only. No HIPAA, PHIPA, SOC 2, ISO, or other compliance/certification claim follows from SyntraLang's language or audit features. Refer to [Commercial and Ecosystem Strategy](COMMERCIAL_STRATEGY.md) for the approved strategic framework.
