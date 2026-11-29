# SyntraLang Roadmap

This roadmap is directional, not a delivery-date promise. A stage is complete only when its contract, implementation, negative/adversarial tests, documentation, and verification evidence are present.

## Stage 0 — Repository and engineering foundation

- [x] Establish SyntraLang identity and canonical main branch.
- [x] Preserve historical Astra material separately.
- [x] Establish Rust crate metadata and CI workflow.
- [ ] Confirm license-text files and release policy.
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
- [x] Run the full Rust gate on the maintainer's 8 GB fanless Linux rig (rustc/cargo 1.99.1; 200 tests passed, zero failures) at source checkpoint `de131804545a373378e0f8fab829bd0a65815efb`.
- [ ] Complete an independent adversarial audit of runtime authority transitions.
- [ ] Add property/state-machine tests for lifecycle and transfer invariants.
- [ ] Define trusted host bootstrap and audited host-effect adapter contract.
- [ ] Keep untrusted program execution disabled until runtime authority is independently reviewed.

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
