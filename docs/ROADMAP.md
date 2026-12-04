# SyntraLang Roadmap

This roadmap is directional, not a delivery-date promise. A stage is complete only when its contract, implementation, negative/adversarial tests, documentation, and verification evidence are present.

## Stage 0 — Repository and engineering foundation

- [x] Establish SyntraLang identity and canonical main branch.
- [x] Preserve historical Astra material separately.
- [x] Establish Rust crate metadata and CI workflow.
- [x] Include MIT and Apache-2.0 license text files (`LICENSE-MIT.txt`, `LICENSE-APACHE.txt`).
- [ ] Confirm contribution/release licensing policy.
- [ ] Publish MSRV, dependency, and lockfile policy.
- [ ] Protect main with required CI/review rules.

## Stage 1 — Lexical and source model

- [x] Unicode-aware identifier scanning.
- [x] Strict malformed-input handling and source spans.
- [x] Borrowed token lexemes and numeric source preservation.
- [x] Numeric/string lexical contract and regression fixtures.
- [ ] Expand property-based/fuzz coverage.
- [ ] Benchmark throughput and allocations.

## Stage 2 — Parser and AST

- [x] Borrowed token cursor and AST substrate.
- [x] Initial recursive-descent parser for supported declarations/expressions.
- [x] Intent, goal, effects, uncertainty, and governance AST forms.
- [x] Fail-fast and recovering parse modes.
- [x] Source-aware diagnostics.
- [x] Initial structural AST validation.
- [ ] Version and freeze the implemented grammar subset.
- [ ] Expand malformed-input, invariant, property, and fuzz coverage.

## Stage 3 — Canonical validation and semantic model

- [x] Explicit ValidatedProgram structural proof-state.
- [x] Canonical source-to-verified pipeline.
- [x] Semantic verification consumes validated input.
- [x] VerifiedProgram proof-state boundary.
- [x] Normalized semantic model derived from verified programs.
- [x] Provider-neutral Cognitive IR contract.
- [ ] Audit semantic soundness and diagnostic completeness.
- [ ] Expand conformance fixtures for every semantic rule.
- [ ] Define compatibility/versioning policy for semantic and IR contracts.

## Stage 4 — Runtime authority foundation

- [x] Coordinator-owned invocation lifecycle.
- [x] Registry-qualified invocation identities.
- [x] Separate production runtime capability ledger from verifier ledger.
- [x] Unique capability instances and affine ownership states.
- [x] Staged transfer/return/abandonment architecture.
- [x] Complete the integrated branch CI gate: formatting, check, tests, and Clippy.
- [x] Preserve the historical integrated-baseline verification record (200 tests passed, zero failures) at source checkpoint `de131804545a373378e0f8fab829bd0a65815efb`.
- [x] Complete a targeted source audit and example-based regression hardening for R79 runtime authority transitions; see `docs/R79_ADVERSARIAL_AUDIT.md`.
- [x] Record the historical R79 Rust validation gate (213 tests passed, zero failures) at `f1c430e2022b24b641cb221db58644dd7feb62c0`; this is not the latest R-A30 test count.
- [ ] Complete an independent external adversarial review of runtime authority transitions.
- [x] Add deterministic generated state-model tests for invocation lifecycle and capability ownership/transfer/consume/return/abandonment, plus generated rejected-operation failure-atomicity checks; see `docs/R79_ADVERSARIAL_AUDIT.md`.
- [x] Complete R-A29/R-A30 targeted consumed-transfer ancestry and historical-event regressions; 73 runtime tests and Clippy passed at the R-A30 behavior checkpoint.
- [ ] Run a fresh full all-target suite on the post-R-A30 source checkpoint.
- [ ] Resolve inherited R-A28-era rustfmt differences without broad unrelated reformatting.
- [ ] Define trusted host bootstrap and audited host-effect adapter contract.
- [x] Keep untrusted program execution disabled pending independent review of runtime authority, isolation, and host effects.

### Cross-cutting hardening before execution work

- [ ] Bound parser, AST validation, provenance indexing, and semantic-verifier nesting depth; return a normal diagnostic on limit exhaustion.
- [ ] Reconcile numeric separator implementation with `docs/LEXICAL_CONTRACT_MATRIX.md` and reject numeric tokens in type positions.
- [ ] Correct source line/column propagation and sanitize terminal diagnostics.
- [ ] Seal the `SemanticProgram` / `CognitiveIrProgram` proof-state boundary and validate/version the Kernel-facing IR policy contract.
- [ ] Define runtime invocation, capability, transfer, and audit-log quotas/retention semantics.
- [ ] Resolve R-A31: test and define sequential child-transfer reuse after return/abandonment under an active parent.
- [ ] Resolve the source-level findings in `docs/SYSTEM_AUDIT.md` before any untrusted execution or broad interpreter work.

## Stage 5 — Execution and developer tooling

- [ ] Define minimal interpreter/backend contract.
- [ ] Establish deterministic execution and resource-limit tests.
- [ ] Add CLI and source formatter.
- [ ] Add LSP and editor integrations.
- [ ] Define standard library and package/distribution story.
- [ ] Build examples and migration guides.

## Stage 6 — Syntra ecosystem interoperability

- [ ] Define versioned SyntraLang-to-Kernel Cognitive IR contract.
- [ ] Keep SyntraLang usable independently of Kernel.
- [ ] Keep provider adapters in SMAL/Kernel, not the language crate.
- [ ] Support multiple cloud and local model providers without application rewrites.
- [ ] Preserve provider-specific capabilities while exposing common capability discovery.
- [ ] Add cross-process/platform integration tests.
- [ ] Ensure local/offline mode has no mandatory paid API dependency.

## Stage 7 — Adaptive and resource-aware execution (Kernel responsibility)

- [ ] Deterministic/cache/memory/local/hybrid/remote strategy selection.
- [ ] CPU, memory, thermal, energy, latency, and cost-aware scheduling.
- [ ] Fanless-device profiles and safe degradation.
- [ ] Execution measurement and strategy outcome history.
- [ ] Learn strategy selection from measured outcomes without unrestricted self-modifying code.

## Completion criteria

A checklist is not proof. Each milestone requires implementation evidence, tests, documentation, review of failure modes, and a recorded verification result for the exact commit.


## SL2 execution reliability design

- [x] Document the six proposed reliability patterns in `docs/SL2_EXECUTION_RELIABILITY_DESIGN.md`: resolution-bounded queries; pure operators and uncertainty propagation; causal separability/co-invalidation; bounded perturbative simulation; external boundary sanitization; observer-safe introspection.
- [x] Define layer ownership, prerequisites, invariants, failure modes, performance evidence, staged acceptance gates, and explicit exclusions.
- [ ] Freeze and version individual contracts before implementing any of the six patterns.
- [ ] Implement no broad execution-engine work until R79 property/state-machine coverage and the relevant Kernel-owned prerequisites are reviewed.

The six-pattern design is **DESIGN ONLY**. It does not mark any of the six capabilities as implemented and does not authorize untrusted execution, autonomous actions, or a general-purpose interpreter.
