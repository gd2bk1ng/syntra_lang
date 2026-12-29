# SyntraLang Roadmap

This roadmap is directional, not a delivery-date promise. A stage is complete only when its contract, implementation, negative/adversarial tests, documentation, and verification evidence are present.

## Stage 0 — Repository and engineering foundation

- [x] Establish SyntraLang identity and canonical main branch.
- [x] Preserve historical Astra material separately.
- [x] Establish Rust crate metadata and CI workflow.
- [x] Include MIT and Apache-2.0 license text files (`LICENSE-MIT.txt`, `LICENSE-APACHE.txt`).
- [ ] Confirm contribution/release licensing policy.
- [x] Add a pre-alpha vulnerability disclosure policy in `SECURITY.md`; review and maintain supported reporting/contact paths as the project matures.
- [x] Add `.github/CODEOWNERS` for security-sensitive source, CI, and release-policy ownership. The current single maintainer is assigned; CODEOWNERS does not require approval until the branch ruleset is deliberately configured for it.
- [x] Strengthen `.github/PULL_REQUEST_TEMPLATE.md` with security, privacy, invariant, provenance, failure-atomicity, dependency, and verification checklists.
- [x] Publish MSRV, dependency provenance/update, and lockfile policy. The package is explicitly library-first with examples and no implicit binary; downstream applications own their lockfiles. Revisit and commit an application/workspace lockfile when a supported CLI binary is introduced.
- [x] CI runs on every branch push and pull requests targeting `main`; the dedicated supply-chain workflow runs on PRs, main pushes, weekly schedule, and manual dispatch.
- [x] Pin every third-party GitHub Action currently used by CI and supply-chain workflows to reviewed full commit SHAs; retain upstream version/tag comments and Dependabot updates.
- [x] Keep `GITHUB_TOKEN` permissions read-only by default; current workflows require no write token.
- [x] Add scheduled and PR-triggered `cargo audit` and `cargo deny` checks. Advisory exceptions default to none; any future exception requires a scoped rationale, expiry/review date, and maintainer review.
- [x] SEC-02: add CodeQL SAST for Rust and GitHub Actions workflows. PR #12 merged as `77ff133675e05e4072b0be144c4203e18521ae56`; exact-head Rust and Actions analyses, CI, and supply-chain checks passed. The maintainer reviewed the Code Scanning findings view and reported no findings. The public-repository workflow uses standard runners without paid add-ons or larger runners.
- [ ] Generate and retain a machine-readable SBOM for the first supported distributable release. No supported CLI or release artifact exists yet; do not publish an SBOM detached from a defined artifact or imply it is provenance attestation.
- [x] Configure `.github/dependabot.yml` for Cargo dependencies and GitHub Actions; updates must pass the same CI and supply-chain gates.
- [x] `main` is protected by the verified `Protect main` ruleset with required dual-toolchain CI, strict up-to-date checks, no bypass actors, and force-push/deletion restrictions. Code-owner approval remains intentionally unrequired while the project has one maintainer; revisit when independent reviewers exist. No release branch currently exists.
- [ ] Treat SOC 2 change-management and ISO/IEC 27001 control mappings as engineering evidence objectives, not a certification or compliance claim.

## Stage 0.5 — Adoption, integration, and commercial validation

This stage is strategic and does not authorize premature hosted infrastructure or proprietary restrictions. Keep the core open source and validate the developer experience before building commercial services.

- [ ] Publish and maintain an independently usable Rust-library quick start with a minimal end-to-end application integration. Merged PR #14 provides a deterministic, provider-neutral governance reference example and three contract tests; it deliberately performs no model-provider call or external host effect, so the end-to-end adopter integration milestone remains open.
- [x] Define the supported integration boundary between SyntraLang, an adopter's model provider, and the adopter's trusted host. **Design contract merged in PR #38:** docs/TRUSTED_HOST_INTEGRATION_CONTRACT.md assigns policy, identity, provider, effect, resource, and durable-audit responsibilities; no host implementation or enforcement evidence is claimed.
- [ ] Design a conformance test suite for language contracts and host integration points; distinguish policy evaluation from actual host enforcement.
- [x] Publish the initial conformance suite design, function-level mapping, and adopter-owned host evidence template in merged PR #16. Public API/test slices through PR #39, including PRs #22–#26, are present in main. These tests remain partial evidence, not complete language conformance. Remaining assertion-level mapping and adopter-host enforcement evidence are still open.
- [x] Create an initial function-level map from existing tests to the proposed SL-CON catalogue; all core cases remain partial pending assertion-level review. See CONFORMANCE_TEST_MAPPING.md.
- [x] Replay the proposal set in an isolated integration tree. HISTORICAL LOCAL CHECKPOINT (2026-12-21; pre-merge base 43d2bb5): offline all-target suite 454 passed, 0 failed, check, strict Clippy, Rustfmt, the policy example, and a 10-second AddressSanitizer fuzz smoke (31,495 runs; no crash) passed. This was a scratch result, not the current mainline test count; individual PRs were subsequently reviewed and merged separately. See CONFORMANCE_TEST_MAPPING.md.
- [x] Provide a blank adopter-owned L5 host evidence template; no host has supplied completed enforcement evidence. See CONFORMANCE_HOST_EVIDENCE_TEMPLATE.md.
- [ ] Complete the initial offline Rust conformance cases and assertion-level mapping. Public test slices through PR #39 are merged, including PRs #22–#26; the function-level mapping records remaining partial/missing assertions. A passing test slice is not a complete conformance result.
- [ ] Establish an integration example using an existing model provider without making that provider a dependency of the language crate.
- [ ] Measure time-to-first-integration, dependency footprint, resource use, latency, and failure behavior.
- [ ] Publish benchmark methodology and reproducible baseline results before making comparative performance or safety claims.
- [ ] Conduct external developer discovery and obtain feedback from independent adopters.
- [ ] Identify one narrow agent reliability/governance workflow with measurable user value before building hosted services.
- [ ] Evaluate paid developer tooling, hosted evidence/policy management, enterprise support, and private deployment only after demand is demonstrated.
- [ ] Preserve the ability to use SyntraLang without Syntra Kernel, Syntra OS, a hosted account, or a paid model API.

## Stage 1 — Lexical and source model

- [x] Unicode-aware identifier scanning.
- [x] Strict malformed-input handling and source spans.
- [x] Borrowed token lexemes and numeric source preservation.
- [x] Numeric/string lexical contract and regression fixtures.
- [x] Add the initial bounded `cargo-fuzz` front-end harness in merged PR #39 (PR head `9235fd1b09ef8083747b4774457db9bbfe9cc931`; first-parent mainline inclusion commit `9648dea0c63ef9fd11376929c5a2e443d7b26628`). GitHub's PR merge metadata reports `799c9e00955a9ebfb2e31db692bed4c1656d7bb4`; the first-parent commit is recorded here for mainline provenance. Historical bounded smoke runs (2026-12-21): nightly + AddressSanitizer, four seeds, 30 seconds on the initial harness (98,668 executions; 1,962 corpus additions; 407 MB peak RSS) and a 10-second run on the then-integrated tree (31,495 runs; 987 corpus additions; 396 MB peak RSS); neither produced a crash or sanitizer artifact. These are smoke results, not complete coverage; sustained campaigns remain open.
- [ ] Expand property-based testing and sustained fuzz campaigns beyond the initial front-end harness.
- [ ] Expand property-based testing and sustained fuzz campaigns beyond the initial front-end harness.
  - **2026-12-22 bounded current-main smoke:** current main revision 0cab8c80ebbee5ca1cea075e5a7b52f2a9e0b9ab completed 62,179 AddressSanitizer-instrumented source_pipeline executions in 32.58 seconds from four copied seeds, with no crash or sanitizer finding; libFuzzer reported cov=2,189, ft=6,182, peak RSS=274 MiB. This is one bounded maintainer run, not sustained or project-wide coverage; see fuzz/README.md.
  - **2026-12-22 generated lexer properties (merged PR #47):** tests/lexer_property_invariants.rs adds three deterministic, dependency-free tests using 1,024 bounded arbitrary Unicode/operator strings plus 512 structured token/comment-fragment sources. They cover all five lexical error variants, UTF-8 span boundaries, source-bounded offsets, line/column provenance, non-overlapping tokens, borrowed-lexeme pointer identity, EOF shape, and collecting/streaming API agreement. The full branch suite passed 480 tests locally; hosted checks passed on the merged head.
  - **2026-12-22 generated parser-recovery properties (merged PR #48):** tests/parser_recovery_property_invariants.rs generates 256 mixed sequences with valid declarations surrounding malformed declarations, requiring EOF progress, bounded diagnostics, preservation of valid declarations in source order, and structural AST validity. A second property generates 512 valid programs and requires strict and recovering parsers to produce identical ASTs without diagnostics. The PR branch on top of #47 passed 482 tests locally; hosted checks passed on the merged head.
  - **2026-12-23 adversarial parser-recovery brace boundaries (PR #49):** tests/parser_recovery_brace_boundary_properties.rs adds three deterministic adversarial tests for 1–32 nested block-expression levels, unterminated failed blocks containing declaration-like text, and stray top-level closing braces/separators. It verifies EOF progress, intended recovery boundaries, following-declaration preservation when balanced, and structural AST validity. Local full-suite gates on the PR branch passed 485 tests across 46 binaries, zero failures, with Rustfmt, strict Clippy, and diff checks passing. Hosted checks must still pass on the synchronized exact head before this item is considered merged.
  - Remaining work: broader semantic/runtime state-machine properties, a shrink-capable property framework if justified, and sustained multi-target fuzz campaigns. Bounded smoke tests are not coverage-completion claims or proof that defects are absent.
- [ ] Benchmark throughput and allocations.

## Stage 2 — Parser and AST

- [x] Borrowed token cursor and AST substrate.
- [x] Initial recursive-descent parser for supported declarations/expressions.
- [x] Intent, goal, effects, uncertainty, and governance AST forms.
- [x] Fail-fast and recovering parse modes.
- [x] Source-aware diagnostics.
- [x] Initial structural AST validation.
- [ ] Version and freeze the implemented grammar subset. PR #41 fixed empty/trailing-comma generic argument lists and documented/tested operator precedence; PR #43 documented and tested square brackets, single pipe, fat arrow, standalone underscore, and double-colon as lexically recognized but parser-unsupported tokens. Broader grammar freeze, numeric generic argument representation, and the currently unparsed annotation AST form remain open.
- [ ] Expand malformed-input, invariant, property, and fuzz coverage. The initial source-pipeline fuzz harness is merged in PR #39; parser recovery tests are merged in PR #29, and the implemented grammar matrix is merged in PR #28. Sustained fuzz campaigns and broader property coverage remain open.

## Stage 3 — Canonical validation and semantic model

- [x] Explicit ValidatedProgram structural proof-state.
- [x] Canonical source-to-verified pipeline.
- [x] Semantic verification consumes validated input.
- [x] VerifiedProgram proof-state boundary.
- [x] Seal the public `SemanticProgram` / `CognitiveIrProgram` proof-state fields with read-only accessors and canonical constructors. **SYS-006 VERIFIED LOCALLY:** four compile-fail doctests, positive accessor/lowering coverage, check, Clippy, and all-target suite (**327 passed, 0 failed**); see `docs/SYSTEM_AUDIT.md`.
- [x] Normalized semantic model derived from verified programs.
- [x] Provider-neutral Cognitive IR contract, including versioned structural policy validation and immutable validated snapshots. **SYS-007 VERIFIED LOCALLY (2026-12-04):** five characterization tests and 16 policy-validation tests pass; all-target check passed before the final one-expression Clippy correction; Clippy (`-D warnings`) and all-target suite (**325 passed, 0 failed**) pass after it; see `docs/SYSTEM_AUDIT.md` and `docs/IMPLEMENTATION_STATUS.md`. Host authorization/enforcement remains downstream and is not implemented here.
- [x] Add deterministic generated reference-model coverage for epistemic lexical scopes and transition contracts. The new `tests/epistemic_state_machine_properties.rs` runs eight fixed seeds × 1,000 operations and compares declarations, duplicate rejection, nested scopes, shadowing/contract overlays, allowed/rejected transitions, type-state synchronization, and scope unwind against an independent model. This is transition-state evidence only; the full verifier-rule and semantic soundness audit remains open.
- [x] Make deterministic epistemic admission fail closed for unknown values. `verify_deterministic_gate` and deterministic gate calls now reject `Unknown` and every `Probabilistic` value, including confidence `1.0`, with `SYN2002`; public tests cover direct goal condition/target inputs, all four deterministic gate spellings, and deterministic literal acceptance. This does not yet provide evidence-backed resolution or bind intent confidence to source values.
- [x] Prevent syntax-only resolution markers from laundering epistemic state. `resolve` and `resolve_confidence` preserve the argument state; `assert_confidence` is a deterministic gate alias, including fail-closed rejection of missing arguments. Public conformance covers unknown arguments and deterministic literal preservation. Evidence-backed resolution and confidence-to-source binding remain open.
- [x] Merge the first declarative source-bound claim syntax/AST slice (PR #57, merge commit `ab7916832d22630e2ce07d5f7aec22ddd98e7df2`): named claims within uncertainty blocks, exact claim/member/type spans, intent-local uniqueness and let-binding collision checks, forward references scoped to the same intent, numeric-only [0, 1] confidence, claim provenance, and semantic-IR retention. Ten public integration tests cover that parser/AST boundary, including nested intent-local collision detection. **At the PR #57 checkpoint (2026-12-23), this slice did not yet detect claim-reference cycles.** PR #61 subsequently added opt-in cycle validation; evidence authentication, TypeRef runtime-value proof, host receipts, and effect authorization remain separate work.
- [x] Implement opt-in bounded intent-local claim-reference cycle validation. PR #61 is merged (`ecc5e7b3abbba8b7ee8c975bf6b78382f8f60db8`): `BaselineV1` remains the default and `ClaimReferenceGraphV1` performs iterative SCC checks with 1,024-claim, 4,096-reference, and 1 MiB measured-workspace per-intent limits. Stable/Rust 1.95 tests, strict Clippy, Supply Chain, bounded fuzz smoke, and CodeQL passed on the exact PR head.
- [ ] Complete source-bound semantic trust: a declared TypeRef is currently retained syntax only (no type registry/runtime-value proof); claim evidence references are local identifiers only (no external evidence validation; cycle rejection is opt-in under `ClaimReferenceGraphV1`, while `BaselineV1` preserves prior acceptance); source strings are descriptive only; confidence, including 1.0, does not promote state. A host-authenticated, replay-resistant resolution receipt and independent review remain required before deterministic admission or any effect/dispatch use. See docs/SOURCE_BOUND_CONFIDENCE_CONTRACT.md.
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
- [x] Run a fresh full all-target suite after SYS-004: **319 tests passed, 0 failed** (169 library and 150 integration tests) on checkpoint `1e7795c09fbf0b71ed88605edf3ffb5d6e41e9c2`. The preceding SYS-003 checkpoint recorded 316 passed; this later run includes the SYS-004 coordinate regressions.
- [ ] Resolve inherited R-A28-era rustfmt differences without broad unrelated reformatting.
- [ ] Define trusted host bootstrap and audited host-effect adapter implementation. **Design contract merged in PR #38** (docs/TRUSTED_HOST_INTEGRATION_CONTRACT.md); the proposed trust root, policy snapshot, approval, least-privilege capabilities, per-effect gates, durable evidence, and fail-closed requirements are documented, but no production host adapter is implemented. Host implementation, adopter-owned enforcement evidence, and independent adversarial review remain open.
- [x] Keep untrusted program execution disabled pending independent review of runtime authority, isolation, and host effects.

### Cross-cutting hardening before execution work

- [x] Bound parser, AST validation, provenance indexing, and semantic-verifier nesting depth; return a normal diagnostic on limit exhaustion. **SYS-001 VERIFIED LOCALLY (2026-12-04):** shared `MAX_AST_NESTING_DEPTH = 64`, parser guards, iterative AST preflight, and legacy raw-AST verifier protection. Fourteen depth regressions pass; Clippy and the all-target suite pass (305 tests, zero failures). `cargo check --all-targets` passed on the immediately preceding test checkpoint. The inherited R-A28 rustfmt limitation remains separate; no CI or independent security review is claimed.
- [x] SYS-002: enforce digit-surrounded numeric separators and preserve the complete signed `i64` boundary; lexer contract 9 tests and parser hardening 15 tests passed at the SYS-002 checkpoint. `TokenKind::IntLiteral` now carries `u64` magnitude while AST/semantic integers remain `i64`.
- [x] SYS-003: require identifiers for outer type names while preserving numeric generic arguments; parser hardening 19 tests passed, including canonical pipeline rejection and nested numeric generic preservation. Grammar, implementation, and tests synchronized at `75b183503a48027d1a98c352eb808e3cab0fd093`.
- [x] **SYS-004 VERIFIED LOCALLY:** correct invalid-escape and parser-generated source coordinates; independently validate line/column metadata against byte offsets; reject inconsistent caller-built AST spans. Focused regressions, check, Clippy, all-target tests (319 passed), and `git diff --check` pass at `1e7795c`.
- [x] **SYS-005 — terminal diagnostic safety (reviewed scope verified locally, 2026-12-04):** `Diagnostic::render` visibly escapes C0/C1 controls, expands tabs to eight-column stops, and aligns carets/highlights using terminal display width for wide and combining Unicode. Unexpected-token messages use safe token-category labels instead of copying identifier/string-literal payloads. Original source and byte spans remain intact; `source_line()` remains a raw accessor and must not be printed directly. 14 diagnostic tests, all-target check, Clippy (`-D warnings`), all-target tests (**326 passed, 0 failed**), file-scoped rustfmt, and `git diff --check` passed at `7c327ca`. Full-repository rustfmt remains unverified due inherited `src/engine/runtime.rs` differences. **Residual scope:** no telemetry/crash-report/logging pipeline was added or globally audited; any future such path requires a separate privacy/data-minimization review. No CI or independent security review is claimed.
- [ ] Define observer-safe introspection for SL2. Broader logging/telemetry/crash-report data minimization remains unverified and must be addressed before introducing those export paths. Introspection, tracing, and audit views must expose only approved metadata by default; apply field-level redaction and data minimization before data crosses process, model, plugin, telemetry, or support boundaries.
- [x] **SYS-006 VERIFIED LOCALLY:** protected semantic/IR fields are private and exposed through immutable accessors; canonical construction/lowering paths remain. Four compile-fail doctests and positive integration coverage pass. Downstream Rust field access is an intentional API break; see `docs/LANGUAGE_REFERENCE.md` for migration. This closes the reviewed API-surface gap only, not semantic soundness or runtime authorization.
- [x] Validate and version the Kernel-facing IR policy contract. **SYS-007 VERIFIED LOCALLY (2026-12-04):** typed structural validation, schema-v1 envelope, immutable validated snapshots, percentage bounds, duplicate/preference checks, and fail-closed handling of contradictory local/network and remote-mechanism settings. Unknown versions are rejected. No permanent wire format or serialization dependency is promised. Syntra Kernel/SMAL and other trusted hosts must enforce the validated policy against actual provider, network, storage, data-residency, and resource boundaries; declarations in SyntraLang are not themselves enforcement. See `docs/SYSTEM_AUDIT.md`.
- [x] **SYS-008 VERIFIED LOCALLY — runtime lifetime quotas and audit reservations:** host-configurable maxima for invocation records, capability instances, capability transfers, and audit events; failure-atomic rejection before mutation; reservations for accepted invocation and transfer lifecycle events; immutable resource-limit/usage snapshots; no automatic pruning or eviction. The maintainer reported 14 contract tests and the full suite (**362 passed, 0 failed: 176 library + 186 integration**), check, Clippy, scoped rustfmt, and `git diff --check` passing at documentation checkpoint `10cc7bef726e4d943012a5f339997dd835aa2288`. Hosts own archival and coordinator rotation. No durable export API, archival hooks, tamper-evident metadata, or byte-accurate memory ceiling is implemented.
- [x] R-A31 verified locally: returned-child and abandoned-child sequential re-transfer regressions pass; all 75 runtime tests, 30 capability-runtime tests, `cargo check --all-targets`, Clippy (`-D warnings`), and `cargo test --all-targets` pass. The SYS-003 full-suite run reports 316 tests passed, zero failures; `git diff --check` passes. The inherited R-A28 formatting limitation remains separate; no untrusted execution is enabled.
- [ ] Resolve the source-level findings in `docs/SYSTEM_AUDIT.md` before any untrusted execution or broad interpreter work.

## Stage 5 — Execution and developer tooling

- [ ] Define minimal interpreter/backend contract.
- [ ] Establish deterministic execution and resource-limit tests.
- [ ] Maintain the Rust library as the canonical dependency surface; define compatibility/versioning policy before promising API stability.
- [ ] Design Python bindings as a thin interface to the Rust core, with ownership/error/conformance contracts; do not duplicate language semantics.
- [ ] Build the official CLI as an explicit binary target consuming the Rust library; define input/output, exit-code, and packaging contracts.
- [ ] Add source formatter, LSP, and editor integrations.
- [ ] Define standard library and package/distribution story.
- [ ] Generate and retain an SBOM for each supported distributable artifact, tied to the exact source commit and artifact.
- [ ] Build examples and migration guides.

## Stage 6 — Syntra ecosystem interoperability

- [ ] Define versioned SyntraLang-to-Kernel Cognitive IR contract, including machine-verifiable data-residency, local-only, network/paid-service disablement, audit-required, and privacy/redaction policy fields; Kernel/SMAL enforcement and conformance tests are mandatory.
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

## Security, privacy, and open-source assurance alignment

SYS-010 supply-chain controls are being implemented and verified on the dedicated branch; do not mark the audit closed until its exact-head checks pass. These controls are intended to improve engineering evidence and prepare for independent assessment against relevant SOC 2, ISO/IEC 27001, HIPAA privacy/security obligations where legally applicable, and OpenSSF best practices. **A roadmap checklist is not certification, attestation, legal advice, or proof of HIPAA applicability/compliance.** A qualified compliance/privacy review is required before making any such claim.

- **Change management / supply chain (Stage 0; SYS-009/SYS-010):** active default-branch ruleset and dual-toolchain PR CI are verified. Remaining work includes code ownership, pinned CI actions, dependency/advisory automation, Dependabot review, and SBOM provenance.
- **Privacy / zero-egress (SYS-005/SYS-006):** terminal diagnostic rendering and unexpected-token payload reduction are implemented for the reviewed SYS-005 scope. Broader data minimization for future logs, telemetry, crash reports, and observer-safe introspection remains open. Preserve no implicit network/provider access, explicit machine-verifiable local-only/network-disabled/paid-services-disabled/audit-required policy, and downstream enforcement by Kernel/SMAL. SyntraLang itself must not collect, transmit, or persist sensitive payloads merely to produce diagnostics or telemetry.
- **Audit integrity (SYS-008):** lifetime-bounded record counts, failure-atomic capacity checks, and audit reservations are implemented. Historical events remain in memory for the coordinator lifetime; hosts own archival and rotation. Durable export, verifiable archive metadata, tamper evidence, and archival failure semantics remain future work.
- **Scope boundary:** implement language-level declarations, validation, and conformance tests without provider SDKs, mandatory network access, paid services, or runtime bloat. Host enforcement, secure storage, data residency, and operational compliance controls belong to Syntra Kernel/SMAL and deployment infrastructure.

The compliance alignment work must remain staged, measurable, and compatible with offline operation on constrained devices.

## Long-term ecosystem and research direction

These are strategic research directions, not commitments that the corresponding systems exist in this repository.

- [ ] Explore a portable execution-evidence record that distinguishes model assertions, language verification, policy decisions, trusted-host enforcement, and observed outcomes.
- [ ] Research interoperable AI-agent reliability and governance tooling across model providers and independent host environments.
- [ ] Evaluate regulated-industry integration requirements only with qualified legal, privacy, security, and operational review; never claim HIPAA/PHIPA compliance from language features alone.
- [ ] Explore private, on-premises, disconnected, and constrained-hardware deployment patterns without mandatory paid inference services.
- [ ] Maintain SyntraLang as an independently adoptable foundation while Syntra Kernel and Syntra OS continue as separate, optional parts of the broader Cognitive Cooperation research ecosystem.
- [ ] Pursue research partnerships, grants, and other funding only with concrete technical evidence, a defined project scope, and sustainable cost controls.

See [Commercial and Ecosystem Strategy](COMMERCIAL_STRATEGY.md).
