# SyntraLang System Audit

**Status:** IN PROGRESS — first-pass source, architecture, documentation, and repository-governance review  
**Source snapshot reviewed:** `r79-adversarial-ledger-identity` at `86238a9e837f0114415c2e8e087bb6502c3fc26a`  
**Documentation/governance snapshot:** audit documentation and reconciliation committed on this branch through the current audit-doc sequence. The reviewed source snapshot includes the approved SYS-001 front-end nesting changes; individual findings retain their own implementation and verification checkpoints.  
**Scope:** lexer, parser, AST, structural validation, semantic verification, provenance, semantic model, Cognitive IR, runtime/audit/capability boundaries, project documentation, CI, branches, pull requests, and repository settings.

This is a source-level audit, not a security certification. Findings below are grounded in the reviewed source and repository metadata. Where no safe reproduction was run, that is stated explicitly. The initial system-audit inspection was read-only; finding-specific source changes were made only after explicit approval and are recorded under their respective findings.

## Executive assessment

SyntraLang remains directionally aligned with its intended role: a provider-neutral language and semantic-contract layer that cooperates with existing model providers and leaves inference, memory, adaptive planning, telemetry, and host effects to Syntra Kernel/SMAL. The crate has a small dependency set and does not embed provider SDKs or require paid inference services.

The strongest engineering progress is in the canonical source pipeline, explicit proof-state wrappers, provenance indexing, separate verifier/runtime capability ledgers, host-gated provisioning, and adversarial runtime lifecycle/failure-atomicity tests.

The most important remaining risks are not a reason to expand syntax or start an interpreter. They are front-end resource safety, lexical/diagnostic correctness, a forgeable semantic/IR type boundary, and missing runtime resource-retention limits. Repository governance also needs attention before any merge or release.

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

### SYS-002 — Malformed numeric separator accepted despite the documented contract

**Severity:** Medium  
**Status:** CONFIRMED BY SOURCE INSPECTION; no executable reproduction run.

The lexical contract explicitly lists `1._2` as invalid. The current numeric scanner rejects `_.`, repeated underscores, and trailing underscores, but does not reject an underscore immediately after a decimal point. `parse_decimal_float` ignores underscores, so the current path can interpret `1._2` as a valid float.

Evidence:
- `docs/LEXICAL_CONTRACT_MATRIX.md` lists `1._2` among representative invalid forms.
- `src/lexer.rs`: `lex_number` validation and `parse_decimal_float`.
- Existing malformed-number tests cover `1_.2`, `1__2`, and `1.2.3`, but omit `1._2`.

**Recommended response:** add a focused regression for `1._2` and other separator-edge cases such as `._5`; correct the scanner so separators are accepted only between digits. Separately decide how the signed minimum `i64` value is represented, because the lexer parses the positive magnitude before unary minus and the positive magnitude exceeds `i64::MAX`.

### SYS-003 — Numeric tokens accepted as type names

**Severity:** Medium  
**Status:** CONFIRMED PARSER/GRAMMAR MISMATCH; full-pipeline acceptance not independently executed.

The implemented grammar defines `TypeRef ::= Identifier ...`, but `Parser::parse_type` also accepts `IntLiteral` and `FloatLiteral` tokens and uses their source lexemes as type names. The verifier maps unrecognized type names to `SemanticType::Unknown`; no dedicated unknown-type diagnostic was found in the reviewed path.

Evidence:
- `syntra_grammar.ebnf`, TypeRef production.
- `src/parser.rs`, `parse_type`.
- `src/verify.rs`, `semantic_type_from_name`.

**Recommended response:** restrict type-name tokens to the grammar's identifier contract and add parser plus canonical-pipeline negative fixtures for numeric type names.

### SYS-004 — Source coordinates are not consistently preserved

**Severity:** Medium  
**Status:** CONFIRMED BY SOURCE INSPECTION.

Two coordinate problems remain:
- Invalid escape spans use the opening string's line and column even though the byte range begins at the escape sequence. A multiline string or an escape later on the same line can therefore report the wrong location.
- Several parser-created spans use hard-coded line/column values of `1, 1`, including type references, statements, symbolic expressions, and self-modification expressions.

Structural validation checks byte bounds, UTF-8 boundaries, containment, and ordering, but does not recompute and verify line/column coordinates against the source.

Evidence:
- `src/lexer.rs`, `lex_string`.
- `src/parser.rs`, `parse_type`, `parse_statement`, and relevant `parse_primary` branches.
- `src/invariants.rs`, span validation.

**Recommended response:** derive every span's line/column from the token/source position and add multiline exact-coordinate tests for invalid escapes and parser-created nodes.

### SYS-005 — Diagnostic rendering emits raw source lines to terminals

**Severity:** High for terminal-facing tools  
**Status:** CONFIRMED BY SOURCE INSPECTION; no terminal payload executed.

`Diagnostic::render` includes `source_line()` directly in terminal-oriented output. `source_line()` returns a slice of the original source without escaping control characters. A source file containing terminal control sequences can therefore affect the terminal displaying a diagnostic.

The renderer also uses character counts for caret alignment; tabs, combining marks, and wide Unicode characters can misalign the caret.

Evidence:
- `src/diagnostics.rs`, `Diagnostic::render`, `source_line`, and caret-column calculation.

**Recommended response:** escape or visibly encode control characters before terminal rendering and use a display-width-aware column calculation. Keep the original source and byte offsets unchanged for machine-readable diagnostics.

### SYS-006 — SemanticProgram and CognitiveIrProgram do not enforce the claimed proof-state boundary

**Severity:** High before downstream Kernel integration  
**Status:** CONFIRMED API-SURFACE GAP; no runtime authorization bypass demonstrated.

The semantic module describes `SemanticProgram` as constructed only from `VerifiedProgram`, but its fields are public. `CognitiveIrProgram` also exposes public fields and has a public `from_semantic` constructor. A caller can therefore construct semantic/IR values directly instead of obtaining them through `compile_source` / `compile_cognitive_ir`. A provenance record can be obtained from a structurally validated AST; it does not certify that caller-supplied semantic contents passed semantic verification.

`RuntimeCoordinator::bind_cognitive_ir` accepts this IR type. Its documentation correctly says the binding is observational, not authorization; nevertheless, downstream consumers must not infer verified semantic contents merely from the type or its bound provenance root.

Evidence:
- `src/semantic.rs`, public `SemanticProgram` fields and `from_verified`.
- `src/cognitive_ir.rs`, public `CognitiveIrProgram` fields and public `from_semantic`.
- `src/pipeline.rs`, canonical compilation path.
- `src/engine/runtime.rs`, `bind_cognitive_ir`.

**Recommended response:** seal the semantic/IR construction boundary with private fields and controlled constructors/accessors or an explicit opaque verified-IR wrapper. Add external-crate compile-fail/API tests. Preserve the distinction between a verified program and provenance trust: provenance must not be silently upgraded.

### SYS-007 — Cognitive IR policy values lack structural validation and versioning

**Severity:** Medium; integration blocker  
**Status:** CONFIRMED DESIGN GAP.

Cognitive IR resource and execution-policy fields are public and currently have no validation method. Percentage fields use `u8` but are not constrained to 0–100; constraints can express contradictory combinations such as local-only with network allowed. The roadmap already leaves a versioned SyntraLang-to-Kernel contract open.

Evidence:
- `src/cognitive_ir.rs`, `ResourceBudget`, `ExecutionConstraints`, `ModelRequirements`, and `ExecutionPolicy`.
- `docs/ROADMAP.md`, Stage 6 versioned IR contract.

**Recommended response:** define and version the IR contract, specify canonical handling of contradictory policy fields, validate resource ranges, and require the Kernel to enforce policy against actual hardware and provider capabilities. Static declarations are not enforcement.

### SYS-008 — Runtime retained state has no explicit quota or retention policy

**Severity:** Medium for long-lived runtimes  
**Status:** CONFIRMED BY SOURCE INSPECTION.

Invocation records, capability instances, transfer records, and audit events are retained in maps/vectors with no configured maximum, pruning, archival, or backpressure contract. A long-lived coordinator can therefore grow monotonically with operations. This matters for the project's constrained-device goals.

Evidence:
- `src/engine/runtime.rs`, retained invocation registry and coordinator audit log.
- `src/engine/capability_runtime.rs`, retained instance and transfer maps.
- `src/engine/audit.rs`, `RuntimeAuditLog.events: Vec<RuntimeAuditEvent>` and unbounded append.

**Recommended response:** define host/Kernel-owned quotas and lifecycle/retention semantics before production use. Audit retention must not silently discard evidence while claiming exact retained-log validation. Define what happens when capacity is exhausted and ensure rejection happens before authority state mutates.

### SYS-011 — Historical terminal child transfers may block sequential capability reuse

**Severity:** High for the runtime capability contract  
**Status:** VERIFIED LOCALLY — production fix and full test/check/Clippy gates passed at `9f3018ee2d4f07d2990c3aa6a80c694b31736453` (2026-12-04).

Both sequential-retransfer regressions reproduced the failure: after a Returned or Abandoned child, a second child transfer under the still-Active parent mutated the ledger and then failed the post-mutation debug assertion in `CapabilityLedger::transfer_batch()`.

The approved contract permits sequential reuse after either Returned or Abandoned child termination. The production fix validates that the current in-transit or consumed capability path still descends from the Active parent, rather than requiring historical terminal siblings to match the current leaf transfer directly. This preserves historical records while validating current ownership ancestry.

The fix is committed on R79 and locally verified. Both targeted sequential-retransfer regressions passed; all 75 runtime tests and 30 capability-runtime tests passed; `cargo check --all-targets`, Clippy with `-D warnings`, and `cargo test --all-targets` passed. `git diff --check` passed and the working tree was clean apart from the intentionally preserved untracked `Cargo.lock`. The full formatting gate was not run in this verification cycle; the inherited R-A28 formatting issue remains separately tracked. This is local verification, not CI success or independent security review. Untrusted execution remains disabled.

See [R79 Adversarial Runtime Audit](R79_ADVERSARIAL_AUDIT.md), R-A31.

### SYS-009 — Branch protection and CI coverage do not protect the active work branch

**Severity:** High governance risk  
**Status:** VERIFIED FROM LIVE GITHUB METADATA.

- `main` is unprotected.
- `r79-adversarial-ledger-identity` is unprotected.
- The CI workflow triggers pushes to `main` and pull requests targeting `main`; the active R79 branch has no current PR and no check runs/status entries.
- Four open pull requests (#5–#8) are drafts based on older branches; none targets the current R79 head.
- The R79 branch is 444 commits ahead of `main`, so opening a broad PR without a consolidation/review plan would create a very large change set.

**Recommended response:** do not merge or create a broad PR yet. Decide branch-protection requirements, ensure active feature branches receive CI, and plan a reviewed integration strategy. Do not delete old branches or close draft PRs without an explicit decision.

### SYS-010 — Build and release policy remains incomplete

**Severity:** Medium  
**Status:** VERIFIED FROM REPOSITORY FILES.

- Both `LICENSE-MIT.txt` and `LICENSE-APACHE.txt` exist; the old claim that license texts were missing was stale and has been corrected.
- Contribution/release licensing policy is still undecided.
- `Cargo.toml` does not declare `rust-version`; README gives a lower bound but notes dependencies may require newer Rust.
- No committed `Cargo.lock` or explicit lockfile policy was found on this branch; the maintainer's local untracked `Cargo.lock` remains outside the repository and must be preserved.
- Dependency and MSRV policy remain open.

**Recommended response:** decide and document MSRV, lockfile policy for the crate/binary layout, dependency update policy, and release/contribution licensing policy.

## Direction check

**Aligned:**
- SyntraLang remains provider-neutral and does not depend on OpenAI, Anthropic, Gemini, or local-model SDKs.
- The crate's direct dependencies are small and generic: `serde`, `serde_json`, and `unicode-ident`.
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

1. **Front-end hardening:** depth limits, malformed numeric separators, type-token conformance, exact source coordinates, and safe terminal diagnostics.
2. **IR trust and contract:** seal the semantic/IR proof-state boundary, validate policy values, and version the Kernel-facing contract.
3. **Runtime resource policy:** define quotas, audit retention, and capacity-exhaustion semantics.
4. **Repository governance:** CI coverage for active branches, branch protection, MSRV/dependency/lockfile policy, and an integration plan for the four draft PRs and the 444-commit R79 branch.

## Verification still required

This review did not execute the Rust test suite. The maintainer's latest R-A30 local evidence remains: 73 runtime unit tests passed, Clippy with warnings denied passed, and `git diff --check` passed. The full all-target suite has not been recorded after R-A30. The full formatting check still reports inherited R-A28-era differences in `src/engine/runtime.rs`. Independent external security review remains open.

The next implementation step must begin with a minimal regression test or compile-fail test for the selected finding, be reviewed before production edits, and be verified on the exact resulting commit by the maintainer.
