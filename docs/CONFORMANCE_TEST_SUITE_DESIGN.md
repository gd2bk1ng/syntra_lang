# SyntraLang Conformance Test Suite Design

**Status:** Proposed design; documentation-only; not an implemented conformance suite.
**Design checkpoint:** 2026-12-20
**Target:** Pre-alpha Rust library and independently supplied trusted hosts.
**Authority boundary:** Language validation is not host authorization or enforcement. Passing this suite must never be presented as proof that an adopter's operating-system, provider, storage, network, privacy, or operational controls are effective.

## 1. Purpose

Define a small, deterministic, provider-neutral conformance suite that lets an independent Rust application verify the language contracts it consumes and identify where its own trusted host must supply additional enforcement.

The suite is intended to improve reproducibility and integration quality before adding Python bindings, a CLI, hosted services, or performance claims. It is not a second implementation of SyntraLang, a general-purpose agent test harness, a security certification, or an end-to-end test of a provider or host that the language crate does not control.

The Rust library remains the canonical implementation. The suite must exercise the public API and documented behavior, rather than duplicating parser, verifier, policy, or runtime logic in a second test implementation.

## 2. Design principles

1. **One semantic implementation.** Tests call the canonical Rust crate APIs. Bindings and other interfaces must later reuse the same implementation and pass equivalent cases; they must not reimplement semantics.
2. **Versioned expectations, not premature stability.** SyntraLang is pre-alpha. The suite is versioned independently from the Cognitive IR policy schema. A suite version is a test-contract identifier, not a public API or permanent wire-format guarantee.
3. **Deterministic and offline by default.** Core cases use fixed source, values, fixtures, and expected outcomes. They need no model, provider account, network access, remote service, randomness, wall-clock timing, paid API, or Syntra Kernel/OS installation.
4. **Positive and negative behavior.** Every accepted contract has rejection cases, failure behavior, boundary conditions, and state-mutation expectations where those are part of the public contract.
5. **No inferred host guarantees.** A validated policy is a structurally valid declaration. A runtime capability record is not an operating-system permission or completed external effect. Tests and reports preserve these distinctions.
6. **No test-only public APIs.** Tests must not require production exports whose sole purpose is test access. Prefer existing public types, APIs, documented fixtures, and integration-test boundaries.
7. **Bounded and maintainable.** Begin with a small set of high-value contracts. Add cases when a contract changes or a documented gap is closed; do not create a broad fixture collection that duplicates implementation details.

## 3. Conformance layers

The suite separates five layers. A pass in one layer does not imply a pass in another.

| Layer | What it checks | What it does not prove |
|---|---|---|
| L1 — Source and front end | UTF-8 source handling, lexical token contracts, parser behavior, spans, structural invariants, bounded diagnostics | Semantic validity, execution, or host controls |
| L2 — Proof-state and semantic verification | Only validated input reaches semantic verification; only successful verification yields `VerifiedProgram`; supported semantic rules and provenance relationships | Correctness of unsupported syntax, model reasoning, or external truth |
| L3 — Cognitive IR policy | Version handling, structural policy validity, contradictory constraints, preference/set semantics, explicit zero vs unspecified limits, immutable validated snapshot | Network blocking, provider selection, billing restrictions, data residency, hardware limits, or other live enforcement |
| L4 — Runtime authority contracts | Coordinator lifecycle, identity domains, host provisioning ownership, capability instance/transfer transitions, resource quotas, failure atomicity, and retained audit observations | Host identity authentication, persistence, tamper evidence, real file/process/network effects, or safe external execution |
| L5 — Adopter host integration | An independently supplied host's documented mapping and enforcement evidence for each policy/authority boundary it claims to implement | General certification, other hosts' behavior, or guarantees outside the tested environment |

L1–L4 are candidates for the repository's offline Rust test suite. L5 is a separate adopter-owned conformance record and must not be reported as passing merely because the SyntraLang library tests pass.

## 4. Core case catalogue

The following IDs are proposed stable identifiers for the design and future result reports. They are not current test names or proof that all cases already exist. Existing tests can be mapped to an ID only after the exact assertion and expected contract are reviewed.

### 4.1 L1 — Source and front-end contracts

| ID | Contract | Required positive cases | Required rejection/boundary cases |
|---|---|---|---|
| `SL-CON-SRC-001` | Source and token ownership | Borrowed lexemes refer to the original source; token kinds and spans preserve spelling and positions | Invalid UTF-8 boundary spans, unknown characters, unsupported escapes, unterminated strings/comments |
| `SL-CON-SRC-002` | Numeric lexical boundary | Supported integers, decimal floats, and digit-surrounded separators | Positive/negative `i64` overflow, double negation of `i64::MIN`, malformed separators, unsupported exponent/trailing-dot forms |
| `SL-CON-PARSE-001` | Supported grammar subset | Representative intent, goal, function/rule, expression, and statement fixtures that are explicitly supported | Malformed declarations, bad delimiters, invalid control-flow forms, unsupported syntax, and deterministic recovery boundaries |
| `SL-CON-PARSE-002` | Source diagnostics | Stable diagnostic category and source location for representative errors | Multiline, Unicode, tab, invalid escape, EOF, and malformed-span cases; no panic or out-of-bounds slicing |
| `SL-CON-AST-001` | Structural invariants | Valid caller/source-built trees accepted when all documented invariants hold | Overlapping, inverted, out-of-range, wrong-owner, UTF-8-split, inconsistent line/column, or invalid child-order spans rejected |
| `SL-CON-DEPTH-001` | Bounded nesting | Inputs at the documented nesting boundary accepted | Inputs one level over the boundary rejected through normal diagnostics, not stack overflow or process failure |

The suite must state the implemented grammar subset precisely. It must not imply that every term in the broad language vision has parser syntax or semantic support.

### 4.2 L2 — Proof-state, semantic, and provenance contracts

| ID | Contract | Required positive cases | Required rejection/boundary cases |
|---|---|---|---|
| `SL-CON-PROOF-001` | Canonical proof-state progression | Valid source follows lex -> parse -> structural validation -> semantic verification -> verified state | Structural or semantic failure never yields a `VerifiedProgram` |
| `SL-CON-SEM-001` | Supported semantic rules | Fixtures for declared effects, callable signatures, scopes/shadowing, epistemic state, governance constraints, and type compatibility | Contradictory declarations, invalid confidence, capability leakage, duplicate declarations, invalid transitions, and unsatisfied callable contracts |
| `SL-CON-PROV-001` | Provenance identity and lineage | Valid nodes/edges share the proper context and preserve source/lowering relationships | Fabricated IDs, cross-context references, invalid origin, duplicate lookup keys, broken lineage endpoints, and unsupported trust escalation |
| `SL-CON-SEM-002` | Unknown/unspecified values remain explicit | Unknown types, unspecified limits, and absent provenance remain represented as such | No invented certainty, binding, resource value, or compiler-verified origin is inferred from missing information |

Semantic cases must be traced to documented rules. A test count is not a substitute for a rule-to-case coverage map.

### 4.3 L3 — Cognitive IR policy contracts

| ID | Contract | Required positive cases | Required rejection/boundary cases |
|---|---|---|---|
| `SL-CON-IR-001` | Versioned policy envelope | Current supported schema version accepted; canonical set-valued fields and preference order preserved | Unknown schema versions, duplicate set entries, invalid percentage/resource bounds, and malformed values rejected |
| `SL-CON-IR-002` | Network/local/paid policy coherence | Valid local-only, network-allowed, and paid-service-disabled combinations retain their explicit meaning | `local_only` with network enabled; remote mechanism with network disabled; remote preference outside permitted mechanisms |
| `SL-CON-IR-003` | Resource-limit semantics | `None` (unspecified) and `Some(0)` (explicit zero) remain distinguishable; inclusive/exclusive boundaries are tested | Out-of-range values and invalid preference/mechanism relationships rejected |
| `SL-CON-IR-004` | Validated immutable snapshot | Mutating caller-owned configuration after validation does not mutate the validated snapshot | No downstream consumer is permitted to treat a mutable configuration object as if it were the validated snapshot |

A successful L3 case establishes only that the policy object satisfies the language's declared structural contract. It does not establish that any provider, socket, filesystem, database, billing service, or hardware resource obeys it.

### 4.4 L4 — Runtime authority and observational audit contracts

| ID | Contract | Required positive cases | Required rejection/boundary cases |
|---|---|---|---|
| `SL-CON-RUN-001` | Invocation lifecycle | Legal forward transitions and parent/child lifecycle relationships | Replays, skipped states, foreign IDs, invalid ancestry, and terminal-state revival rejected without mutation |
| `SL-CON-RUN-002` | Host provisioning identity | A host manager provisions only within its bound coordinator/registry/ledger | Foreign manager and non-executing/foreign invocation rejected before ledger/audit mutation |
| `SL-CON-RUN-003` | Capability ownership and transfer | Available/in-transit/consumed state transitions and descendant-first return/abandonment preserve lineage | Forged owner, transfer, parent, destination, or sequence rejected atomically |
| `SL-CON-RUN-004` | Finite resource retention | Configured invocation, capability, transfer, and audit limits reject before mutation; completion reservations are honored | Exhaustion, zero/invalid limits, batch overflow, and terminal records counted against lifetime limits |
| `SL-CON-AUD-001` | Retained audit observation | Emitted event is consistent with retained identity, provenance, and runtime state | Fabricated, foreign, impossible, or incomplete event rejected without mutation |
| `SL-CON-FAIL-001` | Failure atomicity | Successful transitions update the documented ledgers and append their expected events | Rejected operations leave relevant records, versions, capacities, and audit sequence unchanged |

Runtime cases must explicitly label the current audit as in-memory and observational. Passing them does not prove durability, cryptographic integrity, a user identity, that an OS operation happened, or that an external effect was safe.

### 4.5 L5 — Trusted-host integration contracts (adopter-owned)

A host that claims to enforce SyntraLang policy must publish a separate environment-specific record mapping each applicable field to a concrete enforcement point and adversarial test. At minimum:

| ID | Host claim to test | Example evidence the host must supply |
|---|---|---|
| `SL-HOST-001` | Provider/network/paid-service policy | Requests to disallowed destinations/providers fail at the actual network/provider boundary; zero-egress mode is independently observed |
| `SL-HOST-002` | Data residency and privacy | Data flow and storage locations are constrained and verified at the host boundary; logs/telemetry are minimized and redacted |
| `SL-HOST-003` | Resource budgets | CPU/memory/latency/energy/cost limits are measured and violations fail safely; declarations are not treated as measurements |
| `SL-HOST-004` | Capability authorization | Host identity, user approval, capability lifetime, ownership, revocation, and operation adapters are enforced outside untrusted model/program input |
| `SL-HOST-005` | Audit persistence/integrity | Retention, integrity, export, access control, failure behavior, and recovery are tested for the host's chosen storage/evidence system |
| `SL-HOST-006` | External side effects | File/process/network/provider outcomes are independently observed and reconciled; an in-memory capability record is not treated as proof of an effect |

The host supplies its own harness and evidence. The SyntraLang project may define interface expectations and sample negative scenarios, but it must not ship a fake generic host test that purports to prove enforcement for arbitrary integrations.

### 4.6 Initial inventory of existing tests

This is a source inventory on the current `main` checkpoint `8eedb6edd185b40ba842fe822f978a38ac87023d`, not a completed case mapping. An existing file is marked **PARTIAL** until its exact functions, assertions, expected outcomes, and failure-atomicity guarantees are mapped to stable case IDs. Do not count a similar test name as conformance without reviewing its assertion.

| Proposed case IDs | Existing test files / source modules | Initial status and remaining work |
|---|---|---|
| `SL-CON-SRC-001` / `002` | `tests/lexer_contract.rs, tests/conformance_lexical.rs, tests/conformance_token_matrix.rs, tests/conformance_numeric.rs; parser boundary cases in tests/parser_hardening.rs` | **PARTIAL** — good lexical and integer-boundary regressions; map each supported token/escape/separator/span rule and identify missing fixture coverage. |
| `SL-CON-PARSE-001` / `002` | `tests/cognitive_parser_fixtures.rs, tests/parser_contract.rs, tests/parser_hardening.rs, tests/conformance_diagnostics.rs, tests/conformance_declarations.rs, tests/conformance_intent_members.rs, tests/conformance_effects_list.rs, tests/conformance_cognitive_semicolons.rs, tests/conformance_cognitive_repetition.rs, tests/conformance_parser_matrix.rs (including merged PR #41 generic-list boundaries and precedence/associativity assertions; PR #43 reserved-token parser rejections), tests/conformance_parser_errors.rs` | **PARTIAL** — grammar and recovery fixtures exist; freeze the implemented subset and map supported forms plus rejection/recovery expectations. |
| `SL-CON-AST-001` | `tests/invariant_hardening.rs`, `tests/conformance_ast_invariants.rs` | **PARTIAL** — invariant rejection cases exist; map every documented invariant and every no-panic/source-boundary expectation. |
| `SL-CON-DEPTH-001` | `tests/depth_limits.rs` | **PARTIAL** — documented depth boundaries have targeted tests; align the case catalogue with the single source-of-truth limit and all recursive/iterative paths. |
| `SL-CON-PROOF-001` | `tests/validation_pipeline.rs, tests/conformance_proof_state.rs`; unit tests in `src/pipeline.rs` | **PARTIAL** — canonical stage progression and failure-to-verified-state behavior have tests; map each proof-state construction boundary and failure category. |
| `SL-CON-SEM-001` / `002` | `tests/semantic_fixtures.rs`, `tests/epistemic_scope_hardening.rs`; unit tests in `src/verify.rs` and `src/epistemic.rs` | **PARTIAL** — broad semantic and scope coverage exists; build a rule-to-case map and call out unsupported grammar/semantic rules instead of implying completeness. |
| `SL-CON-PROV-001` | unit tests in `src/provenance.rs`; provenance cases in `tests/invariant_hardening.rs`, `tests/conformance_ast_invariants.rs` | **PARTIAL** — context isolation, identity, source ownership, and lineage endpoints are exercised; map every documented P-invariant to an explicit case. |
| `SL-CON-IR-001`–`004` | `tests/sys_007_policy_contract_audit.rs`, `tests/sys_007_policy_validation_contract.rs`; unit tests in `src/cognitive_ir.rs` | **PARTIAL** — schema-v1 structural validation, contradictory policy, preference/set behavior, explicit zero/unspecified, and immutable snapshot tests exist; map every public field and version/error contract. |
| `SL-CON-RUN-001`–`003` | `tests/runtime_host_provisioning.rs`; unit tests in `src/engine/runtime.rs` and `src/engine/capability_runtime.rs` | **PARTIAL** — lifecycle, registry identity, ownership, transfer, host-manager binding, and rejected-operation behavior are covered; map all legal/illegal edges and complete state-preservation assertions. |
| `SL-CON-RUN-004` / `SL-CON-AUD-001` / `SL-CON-FAIL-001` | `tests/sys_008_runtime_retention_contract.rs`; unit tests in `src/engine/audit.rs`, `src/engine/runtime.rs`, and `src/engine/capability_runtime.rs` | **PARTIAL** — lifetime quotas, reservations, event/state compatibility, and failure atomicity have tests; map exhaustion points and ensure the contract does not claim durable or tamper-evident audit. |
| `SL-HOST-001`–`006` | No generic host-enforcement suite exists in this crate | **MISSING by design** — each adopter must supply its own host record/harness; the language suite must not simulate arbitrary external enforcement. |

The `main` checkpoint at `8eedb6e` contains 39 Rust integration-test files, including 23 `tests/conformance_*.rs` files, plus a larger set of module unit tests. The PR #14 reference contract adds one non-conformance file, `tests/agent_governance_contract.rs`. The table groups related files; it is not a statement that all tests have been mapped or that every case above passes. A future inventory pass must identify exact test functions and gaps before claiming a conformance result. PR #14 is merged and included in this base-branch inventory as a deterministic reference example plus three library contract tests. It is not evidence of a real adopter-host implementation, provider integration, or external-effect enforcement.

## 5. Result format and versioning

Each implemented case should have:

- A stable case ID from this catalogue (or a reviewed new ID).
- Contract statement and layer (`L1`–`L5`).
- Exact public API or documented boundary under test.
- Deterministic input fixture and expected outcome category.
- Negative/boundary case and expected failure behavior.
- Whether mutation is permitted; for rejected operations, the exact observable state that must remain unchanged.
- Source test path and test function name after implementation.
- Exact crate commit and Rust toolchain used for the run.

The suite version is independent of `EXECUTION_POLICY_SCHEMA_VERSION`. Start this proposal as **design revision 0**. Before the suite is implemented, review case names, expected outcomes, API/version compatibility, and migration rules. A change to language semantics, an expected outcome, or the meaning of a case requires a documented revision; do not silently rewrite historical results.

Do not promise a stable public API or permanent wire format from this document. The Rust crate is pre-alpha, and the compatibility policy remains an open roadmap item.

## 6. Implementation sequence

1. **Inventory:** map existing tests to the case IDs above. Mark each `EXISTING`, `PARTIAL`, `MISSING`, or `NOT_APPLICABLE`; do not equate a similar test name with complete coverage.
2. **Close core gaps:** add only missing deterministic tests for documented public contracts, prioritizing proof-state rejection, semantic rule coverage, IR policy boundary behavior, provenance, and runtime failure atomicity.
3. **Public consumer check:** create a small downstream-consumer integration check using only public APIs, without a test-only production export or a new provider/host dependency. Keep it compatible with the library-first packaging/lockfile policy.
4. **Independent host template:** use the linked adopter evidence template to record L5 enforcement points, allowed/denied tests, independent observations, and retained evidence. The template is blank, not host evidence; keep all environment-specific tests outside the language verifier.
5. **Review:** have an independent developer attempt the quick start and report missing assumptions, installation friction, API confusion, and test reproducibility. Record their feedback as external evaluation, not as automated suite pass/fail.
6. **Release decision:** only after implementation, docs, independent reproduction, and exact-head checks should the conformance suite be described as implemented for a named revision.

## 7. Resource, privacy, and dependency constraints

- No provider SDK, inference framework, network client, test framework, benchmark framework, or paid service is required by the core suite.
- Prefer the standard Rust test harness and existing direct dependencies. Any proposed dependency needs a separate footprint, maintenance, license, advisory, MSRV, and offline-build review.
- The default conformance run must work offline and must not perform filesystem writes outside Cargo's normal build/test directories.
- Test fixtures must not contain credentials, private user data, or identifying operational details.
- Diagnostic tests may assert safe categories/spans and visible rendering behavior, but raw source accessors remain unsanitized and must not be sent to logs/telemetry.
- Generated/property/fuzz testing may supplement deterministic fixtures later, but its seed, corpus, resource budget, and reproduction procedure must be recorded. It does not replace stable regression cases.

## 8. Benchmark and adoption gate

Conformance is correctness evidence, not a performance benchmark. Do not add timing thresholds to the deterministic suite or make throughput/latency/resource claims from its pass status.

After an independent developer reproduces the integration and the conformance coverage is usable, define a separate benchmark workload and methodology that records exact source revision, Rust/toolchain, hardware, profile, input sizes, warm-up, measurement method, repeated runs, variance, memory/dependency footprint, failure behavior, and raw results. Include constrained and local/offline scenarios. Do not compare unlike workloads or infer security guarantees from performance results.

## 9. Completion criteria for this design

This design is ready for implementation planning when:

- The L1–L5 separation is understood and maintained in docs/tests.
- Existing tests can be mapped to stable case IDs without duplicating implementation logic.
- Negative cases and failure-atomicity expectations are explicit.
- Policy evaluation is visibly separated from host enforcement.
- Versioning, result metadata, resource, privacy, and offline constraints are documented.
- The implementation sequence begins with inventory and does not require provider/host infrastructure or paid services.

This document completes **design only**. It does not claim the conformance suite is implemented, API stability is promised, independent developer evaluation has occurred, benchmarks exist, or any trusted host enforces the declared policy.

## 10. Related contracts and current evidence

- [Roadmap](ROADMAP.md) — adoption, conformance, and benchmark goals.
- [Product and Integration Strategy](PRODUCT_AND_INTEGRATION_STRATEGY.md) — canonical Rust implementation and downstream host boundary.
- [Cognitive Compilation Contract](COGNITIVE_COMPILATION_CONTRACT.md) — proof-state pipeline and IR boundary.
- [Lexical Contract Matrix](LEXICAL_CONTRACT_MATRIX.md) — existing lexical behavior and regression policy.
- [Parser Cognitive Primitives Specification](PARSER_COGNITIVE_PRIMITIVES_SPEC.md) — implemented grammar subset and future syntax.
- [Provenance Architecture](PROVENANCE_ARCHITECTURE.md) — provenance identities, lineage, and trust classification.
- [System Audit](SYSTEM_AUDIT.md) — bounded source audit and open assurance gaps.
- [Adopter Host Evidence Template](CONFORMANCE_HOST_EVIDENCE_TEMPLATE.md) — blank L5 record; completion and host testing remain adopter-owned.
