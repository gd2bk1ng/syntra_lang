# SyntraLang Implementation Status

Historical baseline: the general implementation matrix below was last reconciled against `docs-and-publication-integration` at source checkpoint `de131804545a373378e0f8fab829bd0a65815efb` on 2026-11-29. The R79 and cross-cutting audit sections at the end record newer runtime-authority, front-end, and semantic/IR proof-state hardening checkpoints. Historical verification records are retained as historical records and must not be mistaken for the latest branch state. Current cross-cutting source-level findings and repository-governance risks are tracked in [`docs/SYSTEM_AUDIT.md`](SYSTEM_AUDIT.md).

## Product interface direction

The canonical product surface is the Rust library. Rust applications may import the crate directly. Python bindings are planned as a thin bridge to the same Rust implementation; an official CLI is planned as a separate consumer of the library. Neither Python bindings nor a supported/shipped CLI currently exists. The lexer demonstration is an example target, not a product binary. See [Product and Integration Strategy](PRODUCT_AND_INTEGRATION_STRATEGY.md).

## Commercial and adoption status

The approved strategic direction is to keep the language core open source and independently adoptable, with potential paid products around developer integration, conformance, governance, evidence management, enterprise administration, private deployment, integration, and support. The first commercial hypothesis is an AI agent reliability/governance toolkit. These remain proposals: no hosted product, paid support operation, customer traction, pricing, compliance claim, or product-market fit is asserted. Syntra Kernel and Syntra OS remain optional, separate parts of the wider Cognitive Cooperation research ecosystem; neither is required to adopt SyntraLang. See [Commercial and Ecosystem Strategy](COMMERCIAL_STRATEGY.md).

## Status definitions

- **Implemented foundation:** code and a bounded contract exist; production completeness is not implied.
- **Partial / experimental:** only part of the intended behavior exists.
- **Planned / not implemented:** design direction only.
- **Unverified:** no successful check is claimed for the exact commit or behavior in question.

## Component matrix

| Component | Status | Boundary |
|---|---|---|
| Unicode-aware lexer and borrowed token lexemes | Implemented foundation | Source spans and malformed-input errors; token collection allocates |
| Recursive-descent parser and borrowed AST | Partial foundation | Functions, rules, intents, goals, effects, uncertainty, governance, blocks, bounded expressions/statements |
| Parser recovery and diagnostics | Implemented foundation | Fail-fast/recovering modes and source-aware diagnostics; recovery is conservative |
| AST invariant validation | Implemented foundation | Structural/source-provenance checks before semantic verification |
| Provenance primitives and compiler preservation | Implemented foundation (P0–P4.5 locally verified) | Context-scoped identities, source origins, trust classifications, immutable recursive AST index on `ValidatedProgram`, semantic-node lineage, semantic root provenance carried into `CognitiveIrProgram`, and index-bound validation for lineage-edge endpoints; per-node IR propagation is deferred until a distinct IR node graph or transformation boundary exists |
| ValidatedProgram proof-state | Implemented foundation | Created through structural validation; owns immutable P1.1/P1.2 AST provenance sidecar |
| Semantic verifier and VerifiedProgram | Partial foundation | Bounded callable/type/return-flow, epistemic, effect/capability, and governance checks |
| Canonical source pipeline | Implemented foundation | validate_source, compile_source, compile_cognitive_ir |
| Normalized semantic model | Implemented foundation | Derived from verified programs; proof-state fields are private and exposed through read-only accessors |
| Provider-neutral Cognitive IR | Implemented contract | Capabilities, execution mechanisms, resource budgets, network/cost/audit constraints; no inference engine |
| Invocation lifecycle coordinator | Implemented foundation | Registry-qualified IDs, parent-child lifecycle, terminal-state constraints |
| Runtime capability ledger | Implemented foundation | Separate from verifier ledger; unique instances, ownership, affine transfer/consume, staged termination/abandonment, and host-manager-gated provisioning |
| Runtime audit boundary | Implemented foundation (R-A1–R-A31 targeted local verification; see audit record) | Observational event vocabulary, typed cross-domain references, coordinator-bound program provenance, lifecycle and capability observations; generated audit/reference-model comparison and deterministic batch/nested termination ordering coverage; no authority, effect proof, persistence, or host authentication |
| Foundation-model/provider adapters | Not implemented here | Syntra Kernel / SMAL responsibility |
| Local inference engines | Not implemented here | Kernel/provider integration responsibility |
| Persistent semantic/episodic memory | Not implemented here | Kernel responsibility |
| Adaptive execution planner and strategy learning | Not implemented here | Kernel responsibility |
| Hardware/thermal/energy telemetry | Not implemented here | Kernel responsibility |
| Complete compiler backend/interpreter | Not implemented | Future stage |
| Rust library | Implemented foundation | Canonical language and compiler-facing API; pre-alpha, no stable compatibility promise |
| Python bindings | Planned / not implemented | Must reuse the canonical Rust implementation; no separate semantic implementation |
| Official CLI | Planned / not implemented | Separate explicit binary target consuming the Rust library; no shipped executable |
| Formatter, LSP, package manager | Not implemented | Future developer tooling |



## R-A3 runtime program binding checkpoint

**Published branch:** `r79-adversarial-ledger-identity`.

R-A3 adds an immutable `RuntimeProgramBinding` that carries the existing Cognitive IR provenance root together with the coordinator's registry and capability-ledger identities. The binding validates observational audit events for identity-domain compatibility only. It does not authorize execution, prove provenance authenticity, or prove external effects.

**Local verification:** **VERIFIED** on effective published checkpoint `369daca`. The maintainer reported:

- `cargo fmt --all -- --check` — PASS;
- `cargo check --all-targets` — PASS;
- `cargo test --all-targets` — **239 passed, 0 failed**;
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS;
- `git diff --check` — PASS.

The working tree retained only the untracked local `Cargo.lock`.

## R-A4 coordinator lifecycle audit integration

**Status:** **VERIFIED LOCALLY** on effective checkpoint `369daca`.

R-A4 extends the observational audit boundary with a coordinator-owned, read-only `RuntimeAuditLog`. Successful invocation lifecycle transitions emit typed audit events for Prepared, Committed, Started, Returned, and Abandoned. Failed lifecycle operations do not append events. Abandonment remains distinct from return and receives no synthetic return event. The log is observational only and does not participate in authorization or runtime state mutation decisions.

The R-A4 implementation was verified by the full repository gates above. Capability grant/transfer/consume audit events were intentionally deferred to R-A5.

## R-A5 capability lifecycle audit integration

**Status:** **VERIFIED LOCALLY** on published checkpoint `1dd88e3`.

R-A5 extends the same coordinator-owned observational log to successful capability lifecycle observations:

- `CapabilityGranted` after host-manager-authorized provisioning succeeds;
- `CapabilityTransferStarted` after a validated transfer batch commits;
- `CapabilityConsumed` after irreversible consumption succeeds;
- `CapabilityTransferReturned` after a successful invocation termination restores an active incoming transfer;
- `CapabilityTransferAbandoned` after successful invocation abandonment restores an active incoming transfer without return chronology.

Failed capability operations do not append audit events. Capability/provenance associations remain `None` unless an explicit binding is supplied; R-A5 does not fabricate compiler provenance. Audit recording remains observational and cannot authorize capability use or prove external effects.

**Local verification:** **VERIFIED** on `1dd88e3`. The maintainer reported `cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo test --all-targets` (**121 library tests and 123 integration tests; 244 passed, 0 failed**), `cargo clippy --all-targets --all-features -- -D warnings`, and `git diff --check` passing. The working tree retained only the untracked local `Cargo.lock`.


## R-A6 adversarial audit-boundary hardening

**Status:** **VERIFIED LOCALLY** on published checkpoint `06312349`.

R-A6 adds adversarial regression coverage around the runtime audit boundary without changing runtime authority semantics. The tests cover:

- foreign capability references rejected by audit validation without mutating the receiving coordinator's audit log or capability-ledger version;
- failed invocation transitions rejected without appending audit events;
- preservation of the existing cross-registry, cross-ledger, and cross-provenance identity-boundary tests.

The implementation remains observational: audit validation does not mutate execution state, grant authority, or establish external-effect proof.

Local verification on the maintainer rig: `cargo fmt --all -- --check` PASS; `cargo test engine::audit::tests --lib` 8 passed; `cargo test engine::runtime::tests --lib` 37 passed; `cargo check --all-targets` PASS; `cargo test --all-targets` 123 library + 123 integration tests passed, 0 failed; `cargo clippy --all-targets --all-features -- -D warnings` PASS; `git diff --check` PASS. Working tree contains only the pre-existing untracked `Cargo.lock`.

## R-A7 bound and structurally validated audit events

**Status:** **VERIFIED LOCALLY** on published checkpoint `13605ed` (full implementation at `dc4972b`; formatting-only follow-up commits `975f853` and `13605ed`).

R-A7 completes the first coordinator-side connection between Cognitive IR provenance and the emitted audit stream:

- a coordinator may bind exactly one Cognitive IR program, and only before its first invocation is prepared;
- the coordinator retains that immutable program binding and includes its existing provenance root on subsequent lifecycle and capability audit events;
- an unbound coordinator continues to emit events with `None` provenance;
- rebinding and late binding are rejected without changing coordinator state;
- event-shape validation requires capability references for grant/consume events, both capability and transfer references for transfer events, and forbids capability/transfer references on invocation lifecycle events; a consumed capability may also carry the active transfer ID when consumption terminates an in-transit transfer;
- provenance references are rejected when the supplied audit binding has no provenance context;
- validation remains observational and does not prove object existence, source-level attribution, host authenticity, authorization, or external effects.

The binding is a program-root association, not a claim that each event originated at that exact source construct. Durable audit storage, cryptographic attestation, and host authentication remain out of scope.

**Local verification:** **VERIFIED** by the maintainer on the implementation checkpoint `dc4972b` and formatting-only follow-up `13605ed`. Reported results: `cargo fmt --all -- --check` PASS on `13605ed`; `cargo test engine::audit::tests --lib` 12 passed; `cargo test engine::runtime::tests --lib` 37 passed; `cargo check --all-targets` PASS; `cargo test --all-targets` 127 library + 126 integration tests (**253 passed, 0 failed**); `cargo clippy --all-targets --all-features -- -D warnings` PASS; `git diff --check` PASS on `13605ed`. The branch was synchronized with origin and the only untracked file was the pre-existing local `Cargo.lock`. The full test/check/clippy gates ran before the two formatting-only commits; the final formatting and whitespace gates ran after them.


## R-A8 audit completeness and ordering hardening

**Status:** **VERIFIED LOCALLY** on published checkpoint `400e793` (R-A8 implementation `414fb77`; formatting-only follow-ups `54b439e` and `400e793`).

The read-only R-A8 audit identified a concrete attribution gap: consuming a capability while it is in transit changes the active transfer record to `Consumed`, but the emitted `CapabilityConsumed` event previously omitted the `TransferId`. That made the terminal transfer transition impossible to correlate from the audit stream alone.

### R-A8.1 — Preserve transfer identity on in-transit consumption

The coordinator captures the active transfer before consumption and includes that transfer ID in the successful `CapabilityConsumed` event. Available-capability consumption continues to emit the same event with no transfer reference. Event-shape validation permits the optional transfer reference for consumption while preserving the required capability reference. A focused regression test checks that an in-transit consumption event identifies the exact transfer that becomes `Consumed`.

**Local verification:** **VERIFIED** by the maintainer on published checkpoint `e69f764`: formatting PASS; audit tests 12 passed; runtime tests 38 passed; `cargo check --all-targets` PASS; `cargo test --all-targets` **128 library + 126 integration tests (254 passed, 0 failed)**; Clippy with warnings denied PASS; `git diff --check` PASS. The only untracked file was the pre-existing local `Cargo.lock`.

### R-A8.2 — Independent generated audit/reference-model comparison

The generated invocation lifecycle test now maintains a separate expected audit-event sequence alongside its independent invocation-state model. After every generated operation, it compares the coordinator's complete audit history with the expected sequence. Successful prepare, commit, start, return, and abandon operations must append exactly the corresponding event in order; rejected operations must leave the sequence unchanged.

### R-A8.3 — Deterministic batch and nested termination ordering

New regression tests assert that multi-capability transfer events preserve request order and that nested return/abandonment emit the relevant transfer-terminal event before the invocation-terminal event at each descendant-first level. The tests check invocation, capability, and exact transfer identities, not only event kinds or counts.

**R-A8.2/R-A8.3 local verification:** **VERIFIED** by the maintainer on implementation checkpoint `414fb77`: `cargo test engine::runtime::tests --lib` — 41 passed; `cargo test engine::audit::tests --lib` — 12 passed; `cargo check --all-targets` — PASS; `cargo test --all-targets` — **131 library + 126 integration tests (257 passed, 0 failed)**; `cargo clippy --all-targets --all-features -- -D warnings` — PASS; `git diff --check` — PASS. The maintainer then pulled formatting-only commits `54b439e` and `400e793` and confirmed `cargo fmt --all -- --check` and `git diff --check` PASS on `400e793`. The working tree was clean apart from the intentionally preserved untracked `Cargo.lock`. The full test/check/clippy gates ran before the formatting-only commits; formatting and whitespace gates passed after them.

R-A8 does not add persistence, stable event IDs, cryptographic integrity, host authentication, or external-effect proof.


## Provenance P1.1 checkpoint

**Published branch:** `r79-adversarial-ledger-identity`.

P1.1 established an immutable `AstProvenanceIndex` owned by `ValidatedProgram`.
It indexes the program root and top-level function, intent, and rule declarations.
IDs are assigned in declaration order within a fresh process-unique compiler context,
and origins reuse existing AST spans. The sidecar is created only after structural
validation succeeds. Records remain `Asserted`; semantic verification does not
silently upgrade provenance trust.

**Local verification:** **VERIFIED** on published checkpoint `3e4c1b1`.
The maintainer reported `cargo fmt --all -- --check`, Clippy with warnings denied,
`git diff --check`, and `cargo test --all-targets` passing, with **221 tests
passed and 0 failed**. The working tree retained only the untracked local
`Cargo.lock`.

## Provenance P1.2 checkpoint

**Published branch:** `r79-adversarial-ledger-identity`.

P1.2 extends `AstProvenanceIndex` recursively across every source-bearing AST node
represented by the current borrowed AST. Records cover declarations, parameters,
generic type references, intent members, goals, goal members, effects, uncertainty,
governance, blocks, statements, annotations, and expressions. IDs remain scoped to
the compilation context and are assigned in deterministic preorder; origins continue
to reuse existing AST spans and compiler-created trust remains `Asserted`.

Recursive indexing integrity tests cover nested-node ordering, contiguous local IDs,
context ownership, record lookup, and representative coverage of the nested AST.
Semantic and Cognitive IR propagation remain future stages.

**Local verification:** **VERIFIED** on published checkpoint `a7eca56`.
The maintainer reported `cargo fmt --all -- --check`, the focused
`cargo test --test invariant_hardening` suite with **11 passed and 0 failed**,
`cargo check --all-targets`, `cargo clippy --all-targets --all-features -- -D warnings`,
`git diff --check`, and `cargo test --all-targets` passing. The full suite reported
**223 tests passed and 0 failed** across the library and integration targets. The
working tree retained only the untracked local `Cargo.lock`.

The verification covers the recursive AST index implementation and its invariant
hardening fixtures. It does not establish semantic/Cognitive IR propagation,
runtime provenance auditing, cryptographic attestation, or production readiness.

## Provenance P2 checkpoint

**Published branch:** `r79-adversarial-ledger-identity`.

P2 carries compiler-established AST provenance from `VerifiedProgram` into the normalized
`SemanticProgram`. Program, callable, parameter, return-type, intent, goal, goal-member,
effect-item, uncertainty, governance, text-member, and expression representations retain
the corresponding immutable provenance record or optional container provenance where the
semantic model can be absent. The lowering reuses the validated AST provenance sidecar;
it does not mint a second provenance identity space or upgrade compiler provenance trust.

A focused semantic regression test covers representative callable and cognitive constructs,
checks provenance kinds, and verifies that semantic records remain in the same provenance
context as the validated source program.

**Local verification:** **VERIFIED** on published checkpoint `f6aaf32`.
The maintainer reported the focused semantic provenance tests and repository gates passing on the implementation checkpoint, including formatting, `cargo check --all-targets`, `cargo test --all-targets`, Clippy with warnings denied, and `git diff --check`. The full suite reported **224 tests passed and 0 failed**. The working tree retained only the untracked local `Cargo.lock`.

## Provenance P4.1/P4.2 checkpoint

**Published branch:** `r79-adversarial-ledger-identity`.

P4.1 adds `AstProvenanceIndex::validate_edge`, a read-only operation that verifies
both lineage-edge endpoint IDs resolve in the receiving immutable index. It rejects
context mismatches and fabricated same-context IDs, distinguishing unknown source
and target endpoints. `LineageEdge::new` remains a constructor-level check of
endpoint context agreement only; it does not imply that the IDs exist.

P4.2 adds regression tests for valid same-index edges, fabricated source and target
IDs, cross-compilation references, and index immutability after rejected validation.
These tests do not claim that caller-assigned numeric context labels are authentic
or that provenance is an authorization credential.

**Maintainer test report at source checkpoint `9276b9a`:** the focused
provenance suite passed **9/9**, the full suite passed **105 library tests and all
integration tests**, `cargo check --all-targets`, Clippy with warnings denied,
and `git diff --check` passed. `cargo fmt --all -- --check` identified one
formatting-only difference; that exact rustfmt adjustment was published in
`f34b7d4`. The subsequent P4.3/P4.4 changes were locally verified at the final source checkpoint described below.

## Provenance P4.3/P4.4 checkpoint

**Published branch:** `r79-adversarial-ledger-identity`.

P4.3 documents and tests the public trust/origin boundary. Caller-created origins
are descriptive metadata: matching context labels do not validate source spans or
establish membership in a compiler-owned index. Public callers remain limited to
`Asserted` and `Unknown` trust construction.

P4.4 adds semantic-lowering regression coverage. It checks that lowered semantic
records retain the exact indexed provenance IDs, expected kinds and source spans,
and that expression source slices match their original source ranges. The fixture
also checks uniqueness of the current artifact-kind/span lookup keys.

**Local verification:** **VERIFIED** on effective source checkpoint `18d9dc0`.
The maintainer reported the focused provenance suite (**10 passed**) and semantic
suite (**4 passed**), `cargo check --all-targets`, the full suite (**230 passed, 0
failed**: 107 library tests and 123 integration tests), Clippy with warnings denied,
and `git diff --check` passing on the immediately preceding source checkpoint
`70aaf98`. The only subsequent source change through `18d9dc0` was formatting; the
maintainer then reran `cargo fmt --all -- --check` successfully on `18d9dc0`.
The working tree retained only the untracked local `Cargo.lock`, which is not part
of the published branch. This chronology records exactly which gates ran on which
checkpoint; it does not claim the full suite was rerun after the formatting-only commit.

## Provenance P4.5 checkpoint

**Published branch:** `r79-adversarial-ledger-identity`.

P4.5 adds an index-level duplicate lookup-key check. Before `ValidatedProgram` is
constructed, structural validation now rejects duplicate `(artifact kind, complete
source span)` keys with `DuplicateProvenanceLookupKey`. This makes the uniqueness
assumption used by semantic provenance lookup an enforced validated-program
invariant rather than a property demonstrated only by one fixture. A focused unit
test injects a second record with a distinct provenance ID but the same lookup key
and confirms detection.

Semantic expression lowering now fails explicitly if a validated expression span
cannot be sliced from its source buffer, instead of silently substituting an empty
string. This remains an invariant-failure path; successful behavior relies on the
existing structural validation of source bounds and UTF-8 boundaries.

**Local verification:** **VERIFIED LOCALLY** on published checkpoint `f0a5a04`.
The maintainer reported formatting, focused provenance tests (11 passed), focused
semantic tests (4 passed), `cargo check --all-targets`, the full suite (**108 unit
and 123 integration tests; 231 passed, 0 failed**), Clippy with warnings denied, and
`git diff --check` passing. The working tree retained only the untracked local
`Cargo.lock`.

## Canonical pipeline

~~~text
Source -> Lexer -> Parser -> Raw AST
       -> structural invariant validation
       -> ValidatedProgram
       -> SemanticVerifier
       -> VerifiedProgram
       -> SemanticProgram
       -> CognitiveIrProgram
~~~

Semantic verification consumes structurally validated input. The semantic model is derived from verified input. Cognitive IR declares requirements; it does not perform inference or runtime orchestration.

## Model independence and offline policy

The language layer does not depend on paid APIs or provider SDKs. The IR describes model capabilities rather than vendor names and includes deterministic, cache, memory, local, hybrid, and remote execution mechanisms. Default constraints are local-only, network-disabled, paid-services-disabled, and audit-required.

This is a declared policy contract, not proof that Kernel execution already enforces those constraints. The Kernel must enforce them at the actual execution boundary.

## Fanless and constrained hardware

The IR includes CPU, memory, latency, energy, and cost budgets. It does not collect telemetry or guarantee a workload will fit a device. The Kernel planner must combine these constraints with measured hardware availability and thermal/power policy.

## Security boundaries

- Parsed effects/governance declarations are not grants of authority.
- The verifier capability ledger and runtime capability ledger have different purposes and must remain decoupled.
- The runtime ledger is a foundational authority mechanism, not a complete sandbox.
- Public capability provisioning requires a non-cloneable host manager bound to the target coordinator; possession of that token is itself authority and must remain inside the trusted host boundary.
- Do not execute untrusted programs or expose host effects on the strength of language syntax alone.

## Historical verification record — integrated baseline

- Integrated source branch: `docs-and-publication-integration`.
- Verified source checkpoint: `de131804545a373378e0f8fab829bd0a65815efb`.
- GitHub Actions run: **#350 — success** on that exact commit.
- Local hardware: maintainer's 8 GB fanless Linux rig.
- Local toolchain: rustc **1.99.1**, cargo **1.99.1**.
- Passed steps: `cargo fmt --all -- --check`; `cargo check --all-targets`; `cargo test --all-targets`; `cargo clippy --all-targets --all-features -- -D warnings`.
- Local test results: **200 passed, 0 failed** (82 unit tests and 118 integration tests).
- All four local gates completed successfully on the exact source checkpoint; the local working tree had no tracked or staged changes. An untracked local `Cargo.lock` was preserved and is not part of the repository checkpoint.
- Earlier failed integration attempts were resolved before this checkpoint; the successful CI and local runs supersede those attempts.

This is a historical verification record for that exact source checkpoint. Production readiness and security assurance were not claimed.

## Release-readiness gaps

- Independent adversarial review of the runtime capability ledger and invocation lifecycle.
- Reconcile grammar and examples against parser fixtures.
- Fuzz/property testing for lexer, parser, invariants, and runtime state machines.
- Publish a deliberate MSRV/dependency policy.
- Add license text files matching Cargo metadata (MIT OR Apache-2.0) after maintainer confirmation.
- Establish versioned language/API/IR compatibility policy.
- Document a reproducible release process and publish release notes only for actual releases.

## Historical R79 runtime review checkpoint

The dedicated `r79-adversarial-ledger-identity` branch previously recorded:

- `302f4fd`: cross-ledger capability transfer regression test, asserting rejection without mutation.
- `5c4fb98`: non-cloneable, coordinator-bound `HostProvisionManager`; public capability grants require the matching manager; mismatched-manager rejection and no-mutation unit tests.
- `7d234d6`: integration tests exercise the exported host-provisioning API through the public crate surface.

The historical checkpoint `c663863061dcd334e9dc4fbd360ce59caee983b2` passed local verification, including **209 passed, 0 failed**. This entry is retained to preserve the chronology of the review; it is superseded by the latest R79 checkpoint below.

## Latest R79 runtime-authority checkpoint

**Branch:** `r79-adversarial-ledger-identity`  
**Published checkpoint:** `f1c430e2022b24b641cb221db58644dd7feb62c0`.

The R79 work now includes generated deterministic regression coverage for invocation lifecycle, capability ownership/lineage, and rejected-operation failure atomicity, in addition to the earlier targeted adversarial cases. The latest regression-hardening work adds or strengthens:

- provisioning rejection assertions for prepared, committed, foreign-invocation, and wrong-manager cases, including preservation of pre-existing instance and transfer records;
- stale return-plan rejection checks over complete instance and transfer maps and the return-sequence cursor;
- stale abandonment-plan rejection checks over complete instance and transfer maps and the return-sequence cursor;
- non-owner consumption rejection checks over the error, ledger version, complete instance map, and complete transfer map;
- retention of the existing multi-entry transfer atomicity test, which already demonstrates that a later invalid request does not partially mutate earlier entries.

### Latest local verification

At `f1c430e2022b24b641cb221db58644dd7feb62c0`, the maintainer reported:

- `cargo fmt --all -- --check` — PASS
- `cargo test --all-targets` — **213 passed, 0 failed** (95 library tests and 118 integration tests)
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS

The focused capability-runtime suite passed **29 tests, 0 failed** at the immediately preceding source/test checkpoint; the final commit after that was formatting-only. The local branch was synchronized with origin. The working tree retained an untracked local `Cargo.lock`, not part of the published branch.

No CI success or independent external review is claimed for this checkpoint.

### Current assessment and remaining gates

- **VERIFIED LOCALLY:** formatting, full test suite, and Clippy at the current R79 checkpoint.
- **COMPLETE:** deterministic generated state-model coverage for invocation lifecycle and capability ownership/lineage, plus generated failure-atomicity coverage for rejected capability operations. Details are recorded in `docs/R79_ADVERSARIAL_AUDIT.md`.
- **NOT ESTABLISHED:** independent external security review, durable identity/recovery, a complete sandbox, or production readiness.

Untrusted program execution remains disabled. The verifier ledger remains separate from the production runtime capability ledger. No merge to `main` is implied by this feature-branch checkpoint.


## Historical provenance implementation checkpoint — P0 baseline

**Historical status:** P0 primitives were initially implemented on `r79-adversarial-ledger-identity`; this early checkpoint predates AST, semantic, and Cognitive IR integration and is superseded by the P1–P4 records above.

The initial `src/provenance.rs` module defines context-scoped provenance identities,
source origins using the existing `Span` type, directed lineage relationships, and
opaque trust classifications. Cross-context node/origin and lineage-edge construction
is rejected.

The public API can construct only `Asserted` and `Unknown` trust states. `Verified`
and `Derived` classifications are not externally constructible and will require
trusted compiler verification/transformation integration.

At this historical P0 stage, provenance was not yet attached to AST nodes,
`ValidatedProgram`, `VerifiedProgram`, `SemanticProgram`, or `CognitiveIrProgram`.
Those integrations were delivered in the later P1–P3 stages and hardened in P4.
The enduring non-goals remain persistent storage, source attestation, evidence
verification, runtime audit records, and authority enforcement.




## R-A10 — Coordinator-retained audit event validation

**Status:** **VERIFIED LOCALLY** on `r79-adversarial-ledger-identity` at implementation checkpoint `fb25983`, with final formatting checkpoint `877011e`.

R-A10 adds `RuntimeCoordinator::validate_audit_event_recorded`. It first runs the R-A9 state-backed validator, then requires exact value equality with an event retained in that coordinator's immutable audit-log view. Structurally valid, state-consistent events fabricated by a caller are rejected with `RuntimeAuditError::UnrecordedAuditEvent` when they are not present in the retained log.

The existing contracts remain separate: `RuntimeAuditEvent::validate_against` checks shape and identity domains; `validate_audit_event_state` checks retained runtime references and available relationships; `validate_audit_event_recorded` additionally checks exact membership in this coordinator's retained event history.

The membership check is read-only. It does not provide cryptographic integrity, tamper-resistant or durable storage, stable event IDs, host authentication, provenance authenticity, or proof that an external effect occurred. It must not be described as a security attestation.

Focused tests cover acceptance of a genuine retained event and rejection of fabricated lifecycle and capability events whose referenced runtime records exist, including assertions that audit history and registry/ledger versions remain unchanged.


**Local verification record (2026-12-02):**
- `cargo fmt --all -- --check` — PASS at final formatting checkpoint `877011e`.
- `cargo test engine::runtime::tests --lib` — **49 passed, 0 failed**.
- `cargo test engine::audit::tests --lib` — **12 passed, 0 failed**.
- `cargo check --all-targets` — PASS.
- `cargo test --all-targets` — **262 passed, 0 failed** (139 library tests and 123 integration tests).
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS.
- `git diff --check` — PASS.

The full test, check, Clippy, and diff gates were run against the R-A10 implementation before the final formatting-only commits; the final `877011e` update changed only rustfmt layout, and `cargo fmt --all -- --check` passed after it was pulled. The working tree was synchronized with the feature branch; the only untracked item was local `Cargo.lock`, which was preserved and not committed. This is local verification, not a claim of CI success or independent security review.

## R-A9 — State-backed runtime audit reference validation

**Status:** **VERIFIED LOCALLY** on the current feature branch at source checkpoint `ba01cb276069acbdbd83e97846553f807190ba30`, with formatting-only follow-up through `47cc0dc9ed2a2bbf574ca2e0de571462737d302d`.

R-A9 adds a read-only RuntimeCoordinator::validate_audit_event_state boundary. It first applies the existing event-shape, registry/ledger namespace, and provenance-context checks, then resolves the invocation and any capability/transfer references against the coordinator's retained registry and capability-ledger records.

The validator checks event-specific relationships:
- Invocation events must reference an invocation retained by this registry.
- Capability events must reference a retained capability instance.
- Transfer-start events must match the retained transfer's capability and source invocation.
- Transfer-return and transfer-abandon events must match the retained transfer's capability, destination invocation, and corresponding terminal state.
- Consumption events require a consumed capability; when a transfer is attached, it must be the same capability's consumed transfer with the consuming invocation as destination. Direct consumption also checks the retained owner against the consuming invocation.

The validator deliberately does not infer grant-time ownership from the capability's current owner, because ownership can change through later transfers. A grant event's retained capability reference is checked for existence only. This layer does not establish provenance authenticity, source-level causal attribution, external-effect completion, host trust, persistence, or tamper resistance.

Focused tests cover historical invocation events, rejection of a fabricated same-registry invocation, mismatched capability/transfer references, wrong transfer invocation, and returned, abandoned, and consumed transfer terminal states.

### Local verification — 2026-12-02

The maintainer verified the implementation on the feature branch:

- `cargo fmt --all -- --check` — PASS (after formatting-only commits).
- `cargo test engine::runtime::tests --lib` — **46 passed, 0 failed**.
- `cargo test engine::audit::tests --lib` — **12 passed, 0 failed**.
- `cargo check --all-targets` — PASS.
- `cargo test --all-targets` — **262 passed, 0 failed** (136 library tests and 126 integration tests).
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS.
- `git diff --check` — PASS.

The working tree was synchronized with the feature branch; the only reported untracked item was the local `Cargo.lock`, which was preserved and not committed. R-A9 is verified locally. No CI success, independent security review, persistence, tamper resistance, host authentication, or production readiness is claimed.


## R-A11 — Lifecycle audit event/state compatibility

**Status:** **VERIFIED LOCALLY** on feature branch checkpoint `b82cefddcf7fa2622389b93e815a6e0aac043185` (final formatting-only follow-up included).

R-A11 strengthens `RuntimeCoordinator::validate_audit_event_state` for invocation lifecycle events. The validator now checks whether the retained invocation state could have reached the event being validated under the monotonic lifecycle:

- `InvocationPrepared` is compatible with every later state.
- `InvocationCommitted` requires a state beyond `Prepared`.
- `InvocationStarted` requires `Executing`, `Returned`, or `Abandoned`.
- `InvocationReturned` requires `Returned`.
- `InvocationAbandoned` requires `Abandoned`.

Valid historical prefix events remain accepted after later transitions. Impossible event/state pairs return the additive `RuntimeAuditError::InvocationStateMismatch`, including the invocation, event kind, and actual retained state. Capability-event validation is unchanged because later ownership and lifecycle transitions can make current state insufficient to reconstruct grant-time or transfer-start-time facts. Exact retained-log membership remains the stronger R-A10 check.

A focused adversarial test covers fabricated return while prepared, start while committed, abandonment while executing, and abandonment after return. No runtime mutation, audit-log mutation, capability-ledger mutation, persistence, host authentication, or external-effect proof is introduced.

### Local verification — 2026-12-02

The maintainer verified the R-A11 implementation on the feature branch:

- `cargo fmt --all -- --check` — PASS after final formatting-only commit `b82cefd`.
- `cargo test engine::runtime::tests --lib` — **50 passed, 0 failed**.
- `cargo test engine::audit::tests --lib` — **12 passed, 0 failed**.
- `cargo check --all-targets` — PASS.
- `cargo test --all-targets` — **250 passed, 0 failed** (140 library tests and 110 integration tests).
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS.
- `git diff --check` — PASS.

The test, check, Clippy, and diff gates were run against the R-A11 implementation before the final formatting-only commit; the maintainer pulled that commit and confirmed formatting passed afterward. The branch was synchronized with origin. The only untracked item was local `Cargo.lock`, which was preserved and not committed. This is local verification, not a claim of CI success or independent security review.


## R-A12 — Capability audit event/state compatibility

**Status: VERIFIED LOCALLY — feature-branch checkpoint `ff2587812391fb6b6a8e1bb67a9368269209450b` (2026-12-02).** The maintainer confirmed `cargo fmt --all -- --check` and `git diff --check` pass after the final formatting-only correction. Against the same R-A12 logic immediately before that correction: runtime tests 52 passed; audit tests 12 passed; `cargo check --all-targets` passed; the full suite passed (264 total: 142 library and 122 integration); Clippy with `-D warnings` passed. The final formatting commit changed only one brace indentation and was inspected. Branch synchronized; local untracked `Cargo.lock` preserved. Local verification only; no CI or independent security-review claim.

R-A12 extends the R-A11 state-backed audit consistency check to capability events. Grant, transfer-start, and consume events require the associated invocation to have reached `Executing`; later terminal states remain compatible with these historical events. Transfer-return events require `Returned`, while transfer-abandon events require `Abandoned`. The validator continues to accept valid historical prefixes and remains read-only.

Regression coverage includes a table-driven matrix of all ten event kinds across all five invocation states, plus fabricated capability-grant events referencing a real capability but a `Prepared` or `Committed` invocation. The coordinator-level test asserts rejection with `InvocationStateMismatch` and unchanged registry/ledger versions and audit history.

Local verification passed as recorded above: formatting, focused tests, the full test suite, check, Clippy, and diff checks were confirmed by the maintainer. This is not a CI-success or independent security-review claim.

## R-A13 — Capability grant origin binding

**Status: VERIFIED LOCALLY — feature-branch checkpoint `1cd7f6507ef4098548431f5fa0c860655006d90f` (2026-12-02).**

The state-backed audit validator checks that a `CapabilityGranted` event names the capability's original owner. With no transfer history, the current capability owner is the grant owner. When transfers exist, the earliest transfer record preserves the original source invocation and owner, including when a transfer is returned and the capability is later transferred again. Fabricated grant attribution to another invocation is rejected with `CapabilityGrantOwnerMismatch`.

Regression coverage exercises both a capability with no transfer history and a capability transferred twice from the original owner, with a return between transfers. It verifies that original grant events remain state-consistent and that fabricated grant events attributed to the later recipient are rejected without mutating the audit log or registry/ledger versions.

### Local verification — 2026-12-02

The maintainer reported:
- `cargo fmt --all -- --check` — PASS.
- `cargo test engine::runtime::tests --lib` — **53 passed, 0 failed**.
- `cargo test --all-targets` — **265 passed, 0 failed** (143 library tests and 122 integration tests).
- `git diff --check` — PASS.
- Working tree synchronized with origin; only the untracked local `Cargo.lock` remained and was preserved.

The full suite includes the audit unit tests (12 passed). The earlier R-A13 implementation run also passed `cargo check --all-targets` and Clippy with warnings denied; the final changes after that run corrected test assertion placement and formatting only. No CI success or independent security review is claimed. This remains local verification, not proof of cryptographic integrity, host authentication, persistence, or external effects.

## R-A14 — Transfer endpoint owner binding

**Status: VERIFIED LOCALLY — feature-branch checkpoint `c29a4f8b6ed09181cc3fd7534c01446943968033` (2026-12-02).** Source commits: `7bdd78f` (diagnostic), `6fdfaa4` (coordinator validation and tests), followed by formatting-only corrections through `c29a4f8`.

The state-backed audit validator now checks both endpoint relationships for every referenced capability transfer: the retained source invocation's registry owner must equal the transfer's source owner, and the retained destination invocation's registry owner must equal the transfer's destination owner. The check is applied to transfer-start, transfer-return, transfer-abandon, consumed-in-transit, and the earliest transfer used by R-A13 to reconstruct original grant attribution. A mismatch returns `TransferOwnerMismatch { transfer, invocation }`; a missing endpoint returns `UnknownInvocation`.

The capability ledger already validates transfer-to-transfer owner continuity, but it does not own the invocation registry. R-A14 closes this cross-domain validation gap at the coordinator boundary. It is read-only and does not change capability authority or transfer lifecycle behavior.

Two adversarial tests corrupt the retained source and destination invocation owner records independently, then assert rejection without audit-log, registry-version, or ledger-version mutation. These are internal invariant-corruption tests; public callers cannot mutate these private records.

### Local verification — 2026-12-02

The maintainer reported:
- `cargo fmt --all -- --check` — PASS at final formatting checkpoint `c29a4f8`.
- `cargo test engine::runtime::tests --lib` — **55 passed, 0 failed**.
- `cargo test engine::audit::tests --lib` — **12 passed, 0 failed**.
- `cargo check --all-targets` — PASS.
- `cargo test --all-targets` — **268 passed, 0 failed** (145 library tests and 123 integration tests).
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS.
- `git diff --check` — PASS.
- Branch synchronized with origin; only the untracked local `Cargo.lock` remained and was preserved.

The full test, check, and Clippy gates were run against the R-A14 implementation before the final formatting-only commits; formatting and diff checks passed after those commits were pulled. This is local verification, not CI success or independent security review. It does not establish cryptographic integrity, host authentication, persistence, external-effect proof, or production readiness.


## R-A15 — Consumed-in-transit audit reference completeness

**Status: VERIFIED LOCALLY — feature-branch checkpoint `10f455fdaac235f9439ca63fca1512dbcc43cfbe` (2026-12-02).** Source commits: `af27633` (diagnostic), `d651a28` (state-backed validation and regression test), followed by formatting-only correction `10f455f`.

A `CapabilityConsumed` event may omit a transfer reference for direct consumption, but consumption while a capability is in transit must retain the transfer that was terminated. The validator detects retained transfer history for the same capability whose destination is the event invocation and whose state is `Consumed`; if the event omits that transfer reference, it returns `MissingConsumedTransferReference { invocation, capability }`. Existing validation still checks a supplied transfer's capability, destination invocation, owner bindings, and terminal state.

The regression test performs an actual in-transit consumption, confirms the emitted event validates, then submits an otherwise equivalent event with no transfer reference. It asserts the new error and confirms the audit log, registry version, and capability-ledger version remain unchanged. A direct-consumption test also confirms that an event without a transfer reference remains valid when no consumed transfer is associated with that invocation.

### Local verification — 2026-12-02

The maintainer reported:
- `cargo test engine::runtime::tests --lib` — **56 passed, 0 failed**.
- `cargo test engine::audit::tests --lib` — **12 passed, 0 failed**.
- `cargo check --all-targets` — PASS.
- `cargo test --all-targets` — **269 passed, 0 failed** (146 library tests and 123 integration tests).
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS.
- `git diff --check` — PASS.
- `cargo fmt --all -- --check` — PASS after pulling `10f455f`.
- `git diff --check` — PASS.
- Branch synchronized at `8506c82542ad9ef5613059ee49cefad0fce6a63b`; only the untracked local `Cargo.lock` remained and was preserved.

The full test, check, and Clippy gates were run against the implementation before the final formatting-only correction; the maintainer subsequently confirmed formatting and diff checks on the final checkpoint. This is local verification, not CI success or independent security review. It does not establish cryptographic integrity, host authentication, persistence, external-effect proof, or production readiness.

## R-A16 — Exact bound program-provenance identity

**Status: VERIFIED LOCALLY — feature-branch checkpoint `c20130d98dc932d1dacccadcc472ca5f4d9e0e16` (2026-12-02).**

A coordinator bound to a `CognitiveIrProgram` now requires each audit event to carry exactly the provenance root captured by that binding. Matching only the `ProvenanceContextId` is insufficient: a different `ProvenanceId` from the same context, or a missing provenance reference, is rejected with `ProgramProvenanceMismatch { expected, actual }`. The check is applied both through `RuntimeProgramBinding::validate_event` and `RuntimeCoordinator::validate_audit_event_state`. Unbound coordinators retain the existing no-provenance contract.

Regression tests cover a same-context alternate provenance ID and an omitted provenance reference. Coordinator-level rejection is asserted not to mutate the audit log, registry version, or capability-ledger version. This remains an exact association check against the supplied program binding; it does not authenticate provenance records, prove semantic attribution, establish host trust, or prove external effects.

### Local verification — 2026-12-02

The maintainer verified:
- `cargo fmt --all -- --check` — **PASS**.
- `git diff --check` — **PASS**.
- `cargo test --all-targets` — **275 passed, 0 failed** (148 library tests and 123 integration tests).
- `cargo check --all-targets` — **PASS**.
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**.
- Branch synchronized with origin; only the preserved untracked local `Cargo.lock` remains.

No CI success, independent security review, cryptographic integrity, host authentication, persistence, external-effect proof, or production-readiness certification is claimed.

## R-A17 — Transfer-start lifecycle-state binding

**Status: VERIFIED LOCALLY — feature-branch checkpoint `6ed228f8b7e9b1e557e8a88cdf6a8fbe646721df` (2026-12-02).**

The state-backed audit validator now requires a `CapabilityTransferStarted` event to reference a retained transfer whose lifecycle state is `Active`. Previously, transfer-start validation checked the transfer's capability, source invocation, and endpoint-owner relationships but did not constrain the retained transfer state. That allowed a structurally valid fabricated start event to refer to a transfer already in a terminal state.

The event-state mapping now associates `CapabilityTransferStarted` with the retained transfer's source invocation and expected `CapabilityTransferState::Active`. A fabricated start event referencing a returned transfer is rejected with `RuntimeAuditError::TransferStateMismatch`, while the validator remains read-only.

The regression test `state_backed_audit_validation_rejects_non_active_transfer_start` constructs a real transfer, returns the destination invocation so the transfer becomes `Returned`, then validates a fabricated start event against that retained transfer. It asserts the expected `TransferStateMismatch` and confirms the audit log, registry version, and capability-ledger version remain unchanged.

### Local verification — 2026-12-02

The maintainer reported:
- `cargo test engine::runtime::tests --lib` — **58 passed, 0 failed**.
- `cargo fmt --all -- --check` — **PASS** after the one rustfmt-only layout difference identified in `src/engine/runtime.rs`.
- `git diff --check` — **PASS**.
- `cargo check --all-targets` — **PASS**.
- `cargo test --all-targets` — **275 passed, 0 failed** (149 library tests, 123 integration tests, and 0 binary tests).
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**.
- Branch synchronized with origin at `6ed228f8b7e9b1e557e8a88cdf6a8fbe646721df`; only the intentionally preserved untracked local `Cargo.lock` remained.

R-A17 is therefore **VERIFIED LOCALLY**. This verification establishes the tested state-backed audit invariant only; it does not establish CI success, independent security review, cryptographic integrity, host authentication, persistence, external-effect proof, or production readiness.


## R-A18 — Parent transfer lifecycle-state binding

**Status: VERIFIED LOCALLY — feature-branch checkpoint `ffc898d7b6e3c5430d3975f733560808d6b7c1fc` (2026-12-02).**

R-A18 closes a state-backed audit validation gap for `CapabilityTransferStarted`: when the referenced transfer has a parent transfer, the parent must also be retained in `CapabilityTransferState::Active`. Previously the validator required the child transfer itself to be active but did not enforce the parent transfer's lifecycle state at this audit boundary.

The validator now resolves the parent transfer for a `CapabilityTransferStarted` event and rejects a missing parent with `UnknownTransfer` or a non-active parent with `TransferStateMismatch`. This is a read-only consistency check; it does not change transfer authority or normal runtime lifecycle semantics.

The adversarial regression `state_backed_audit_validation_rejects_active_child_transfer_with_terminal_parent` creates nested transfers, deliberately corrupts the retained parent transfer to `Returned` through a private test-only seam, then validates a fabricated child start event. It expects `TransferStateMismatch { expected: Active, actual: Returned }` and confirms the audit log, registry version, and capability-ledger version remain unchanged. The test-only seam is crate-private and absent from non-test builds; it does not weaken the production ledger API.

### Local verification — 2026-12-02

The maintainer verified:
- `cargo test engine::runtime::tests --lib` — **59 passed, 0 failed**.
- `cargo fmt --all -- --check` — **PASS**.
- `git diff --check` — **PASS**.
- `cargo check --all-targets` — **PASS**.
- `cargo test --all-targets` — **275 passed, 0 failed** (150 library tests, 125 integration tests, and 0 binary tests).
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**.
- Branch synchronized with origin at `ffc898d7b6e3c5430d3975f733560808d6b7c1fc`; only the intentionally preserved untracked local `Cargo.lock` remains.

The full suite and check gates passed before the final behavior-preserving Clippy correction; after that correction, the maintainer reran formatting, diff, and Clippy, all of which passed. This is local verification only, not CI success or independent security review.


## R-A19 — Parent transfer return chronology binding

**Status: VERIFIED LOCALLY** — feature-branch checkpoint `b215442d6ebe3fc0c77a7e47b9896491394cc661` (2026-12-02).

R-A19 closes the parent/child return-chronology gap in state-backed audit validation for `CapabilityTransferReturned`. When a retained child transfer has a returned parent, the validator now requires the child's `returned_at` sequence to precede the parent's. Missing chronology fails closed with `TransferStateMismatch`; an incompatible ordering returns `ChildReturnedAfterParent { child, child_returned_at, parent, parent_returned_at }`. R-A19 does not replace the capability-ledger structural invariant; it independently enforces the relationship at the audit-validation boundary.

The regression test `state_backed_audit_validation_rejects_child_return_after_parent` constructs nested transfers, performs legitimate descendant-first returns, corrupts the retained child return sequence through the private test-only seam, and fabricates a child return event. Validation rejects the incompatible chronology while preserving the audit log, registry version, and capability-ledger version.

Local verification basis:
- `cargo test engine::runtime::tests --lib` — **60 passed, 0 failed**
- `cargo fmt --all -- --check` — the only reported difference was the guarded-match rustfmt layout, corrected in the final formatting-only checkpoint
- `git diff --check` — **PASS**
- `cargo check --all-targets` — **PASS**
- `cargo test --all-targets` — **276 passed, 0 failed** (151 library, 125 integration, 0 binary)
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS** after the behavior-preserving guarded-match correction
- final source checkpoint `b215442d` changes formatting only after those behavior gates

R-A19 is an audit-consistency invariant, not an authorization rule, provenance-authentication mechanism, host-trust guarantee, cryptographic integrity mechanism, persistence guarantee, or proof of external effects.


## R-A20 — Terminal child transfer parent-state binding

**Status: VERIFIED LOCALLY — feature-branch source checkpoint `0f52fbea2c77c1deafbc45912e19b1b3cdf284e2` (2026-12-02).**

R-A20 closes a state-backed audit-validation gap for terminal child transfer events. When a `CapabilityTransferReturned` or `CapabilityTransferAbandoned` event references a child transfer whose retained parent transfer is `Consumed`, validation now rejects the relationship with `RuntimeAuditError::InvalidTerminalParentState { child, parent, event, actual }`. This independently enforces the parent-state relationship at the coordinator audit boundary; it does not replace capability-ledger structural validation or change normal transfer authority and lifecycle operations.

The regression test `state_backed_audit_validation_rejects_terminal_transfer_with_consumed_parent` exercises both terminal event kinds using separate coordinators, ensuring each invocation is in the matching returned or abandoned lifecycle state before the parent transfer is deliberately corrupted through the private `#[cfg(test)] pub(super)` seam. Both fabricated terminal events are rejected with the expected error, and both cases verify that audit history, registry version, and capability-ledger version remain unchanged. The test seam is absent from non-test builds and does not weaken the production ledger API.

### Local verification — 2026-12-02

The maintainer verified:
- `cargo test engine::runtime::tests --lib` — **61 passed, 0 failed**.
- `cargo fmt --all -- --check` — **PASS** at final formatting checkpoint `0f52fbe`.
- `git diff --check` — **PASS**.
- `cargo check --all-targets` — **PASS**.
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**.
- `cargo test --all-targets` — **275 passed, 0 failed** (152 library tests, 123 integration tests, and 0 binary tests).

The final full-suite run was performed on the formatting checkpoint. The branch was reported synchronized with origin before that run, with only the intentionally preserved untracked local `Cargo.lock`. This is local verification, not CI success or independent security review. It does not establish cryptographic integrity, host authentication, persistence, external-effect proof, or production readiness.

## R-A21 — Parent transfer identity and owner-continuity binding

**Status: VERIFIED LOCALLY — feature-branch source checkpoint `3f6b2e1f9b9b7e9a93bcb4a879a0d0df496933f6` (2026-12-02).**

R-A21 closes a coordinator audit-validation gap in retained transfer ancestry. When a transfer has a parent, state-backed audit validation now independently requires the parent and child to refer to the same capability, the parent's destination invocation to equal the child's source invocation, and the parent's destination owner to equal the child's source owner. A mismatch is rejected with `RuntimeAuditError::TransferAncestryMismatch { child, parent }`. The validator also checks the parent transfer's owner bindings. These checks complement, rather than replace, capability-ledger structural validation.

The regression test `state_backed_audit_validation_rejects_parent_transfer_identity_mismatch` creates a legitimate nested transfer and a separate transfer for an unrelated capability, corrupts the child's retained parent reference through a private `#[cfg(test)] pub(super)` seam, and validates a fabricated transfer-start event. It confirms rejection with `TransferAncestryMismatch` and verifies that audit history, registry version, and capability-ledger version remain unchanged. The seam is absent from non-test builds.

### Local verification — 2026-12-02

The maintainer verified:
- `cargo test engine::runtime::tests --lib` — **62 passed, 0 failed**.
- `cargo fmt --all -- --check` — **PASS**.
- `git diff --check` — **PASS**.
- `cargo check --all-targets` — **PASS**.
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**.
- `cargo test --all-targets` — **276 passed, 0 failed** (153 library tests, 123 integration tests, and 0 binary tests).

The full-suite run was performed after pulling the final formatting-only checkpoint. Check and Clippy passed on the behavior-identical source immediately before that formatting-only commit. The branch was synchronized with origin; the only remaining local item was the intentionally preserved untracked `Cargo.lock`. This is local verification, not CI success or independent security review.

R-A21 is an audit-consistency invariant, not an authorization rule, provenance-authentication mechanism, host-trust guarantee, cryptographic integrity mechanism, persistence guarantee, proof of external effects, or production-readiness certification.

## R-A22 — Consumed-transfer ancestry identity at the audit boundary

**Status: VERIFIED LOCALLY — feature-branch source checkpoint `f28d1de44061da4ff8bc9112a5d121a8ea3132f8` (2026-12-02).**

R-A22 closes a coordinator audit-validation gap specific to `CapabilityConsumed` events that reference a consumed in-transit transfer. The consumed-transfer validation path now independently resolves a retained parent transfer, requires matching capability identity, requires the parent's destination invocation and owner to match the child's source invocation and owner, and validates the parent's invocation-owner bindings. Missing parents fail closed as `UnknownTransfer`; inconsistent parent/child identity is rejected with `RuntimeAuditError::TransferAncestryMismatch { child, parent }`. This complements the ledger's existing structural validation and the broader R-A21 ancestry checks on transfer lifecycle event paths.

The regression test `state_backed_audit_validation_rejects_consumed_transfer_parent_identity_mismatch` creates a nested ReadFile transfer and a separate WriteFile transfer, consumes the nested capability, then corrupts the consumed child's retained parent pointer to the unrelated transfer through the private test-only seam. The fabricated consumed event is rejected with `TransferAncestryMismatch`; audit history, registry version, and capability-ledger version remain unchanged. The seam is absent from non-test builds.

### Local verification — 2026-12-02

The maintainer verified on the source checkpoint above:
- `cargo test engine::runtime::tests --lib` — **63 passed, 0 failed**.
- `cargo fmt --all -- --check` — **PASS**.
- `git diff --check` — **PASS**.
- `cargo check --all-targets` — **PASS**.
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**.
- `cargo test --all-targets` — **276 passed, 0 failed** (154 library tests, 122 integration tests, and 0 binary tests).

The branch was synchronized with origin. The only remaining local item reported was the intentionally preserved untracked `Cargo.lock`. This is local verification only, not CI success or independent security review.

R-A22 is an audit-consistency invariant, not an authorization rule, provenance-authentication mechanism, host-trust guarantee, cryptographic integrity mechanism, persistence guarantee, proof of external effects, or production-readiness certification.


## R-A23 — Consumed child transfer parent-state validation

**Status: VERIFIED LOCALLY — feature-branch source checkpoint `6db66d7dc5a644ffb56b4bf4b3cdaba1cb5504a5` (2026-12-02).**

R-A23 strengthens `CapabilityLedger::validate_structure()` for retained transfers in the `Consumed` state. When a consumed child transfer has a parent transfer, the parent must not be `Returned` or `Abandoned`. Those terminal parent states are incompatible with descendant-first consumption: a nested child cannot remain consumed beneath a parent transfer that has already terminated by return or abandonment. An absent parent continues to fail closed as `InvalidTerminationAncestry`; `Active` and `Consumed` parent states remain permitted.

The regression test `consumed_child_transfer_rejects_terminal_parent_state` exercises both invalid parent states. It constructs nested transfers, consumes the child transfer, then uses the private test-only state seam to set the parent to `Returned` (with return chronology) or `Abandoned`. Structural validation rejects each case with `InvalidTerminationAncestry(child_transfer)` and verifies the ledger version and relevant transfer states remain unchanged. The seam is absent from non-test builds.

### Local verification — 2026-12-02

The maintainer verified the behavior implementation before the final formatting-only commit:
- focused regression test — **1 passed, 0 failed**;
- `cargo test engine::capability_runtime::tests --lib` — **30 passed, 0 failed**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **278 passed, 0 failed** (156 library, 123 integration, 0 binary tests);
- `git diff --check` — **PASS**.

The initial format check identified one rustfmt-only layout difference. The correction was committed as `6db66d7`; the maintainer then confirmed `cargo fmt --all -- --check` and `git diff --check` passed on that final checkpoint. The branch was synchronized with origin, and only the intentionally preserved untracked local `Cargo.lock` remained.

R-A23 is local verification only. It does not establish CI success, independent security review, authorization, provenance authenticity, host authentication, cryptographic integrity, durable persistence, external-effect proof, or production readiness.


## R-A24 — Transfer invocation-ancestry binding

**Status: VERIFIED LOCALLY** — implementation checkpoint `c2c9ae491b968b89712ab7a4677df6963c6be92e`, followed by formatting-only checkpoint `86a196356d179a733ce527d6227601e46b8b72bd` (2026-12-02).

R-A24 closes a retained-state consistency gap in coordinator audit validation. Endpoint owner IDs could still match their invocation records after a child invocation's retained parent link was corrupted, even though the source invocation was no longer an ancestor of the destination. The normal transfer-creation path already enforces invocation ancestry; this change adds the corresponding read-only check when validating retained transfer state.

The validator now checks source-to-destination invocation ancestry for `CapabilityTransferStarted`, `CapabilityTransferReturned`, `CapabilityTransferAbandoned`, and `CapabilityConsumed` events that reference a transfer. An invalid relationship returns `RuntimeAuditError::InvocationAncestryMismatch { source, destination }`. The check is applied after endpoint owner binding validation and does not mutate runtime state.

The regression test creates two unrelated executing roots, creates a child beneath the first root, and transfers a capability from that root to the child. It then reparents the retained child record to the unrelated root through a private test-only seam while preserving structurally valid registry ordering/state. Validation rejects the retained transfer event with the exact ancestry error and verifies that audit history, registry version, and capability-ledger version remain unchanged. The seam is excluded from non-test builds.

### Local verification — 2026-12-02

The maintainer verified the behavior implementation:
- focused invocation-ancestry regression — **1 passed, 0 failed**;
- `cargo test engine::runtime::tests --lib` — **65 passed, 0 failed**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **280 passed, 0 failed** (157 library tests, 123 integration tests, 0 binary tests);
- `git diff --check` — **PASS**.

The maintainer then pulled formatting-only checkpoint `86a1963` and confirmed `cargo fmt --all -- --check` and `git diff --check` passed. The branch was synchronized with origin; only the intentionally preserved untracked local `Cargo.lock` remained.

R-A24 is local verification only. It does not establish CI success, independent security review, authorization, provenance authenticity, host authentication, cryptographic integrity, durable persistence, external-effect proof, or production readiness.


## R-A25 — Complete retained parent-transfer ancestry validation

**Status: VERIFIED LOCALLY** — feature-branch source checkpoint `43d338385ec3befcd0915ec8a719246404784c21` (2026-12-02).

### Finding

R-A24 validated invocation ancestry for the transfer referenced by an audit event and checked the immediate parent-transfer identity/owner relationship. It did not walk the complete retained `parent_transfer` chain. Consequently, a descendant transfer could remain locally ancestry-valid even when an earlier transfer in its parent chain had become invalid after retained invocation ancestry was corrupted.

### Correction

`validate_transfer_invocation_ancestry` now iteratively traverses the complete parent-transfer chain. For every transfer it validates endpoint owner bindings and source-to-destination invocation ancestry, then checks parent/child capability identity, invocation continuity, and owner continuity before proceeding to the parent. A visited-transfer set rejects cycles rather than allowing unbounded traversal. Missing parent references continue to fail closed.

The expanded read-only check applies to `CapabilityTransferStarted`, `CapabilityTransferReturned`, `CapabilityTransferAbandoned`, and `CapabilityConsumed` events that reference a transfer. It does not change capability-transfer creation or lifecycle semantics.

### Adversarial coverage

`state_backed_audit_validation_rejects_invalid_ancestor_transfer_invocation_ancestry` creates a three-level invocation/transfer chain. It reparents the intermediate invocation beneath an unrelated executing root through a private test-only seam. The descendant transfer's direct source-to-destination ancestry remains valid, but its ancestor transfer's ancestry is invalid. Validation rejects the descendant transfer event with `InvocationAncestryMismatch`. The regression also verifies that audit history, registry version, and capability-ledger version remain unchanged. The seam is excluded from non-test builds.

### Local verification — 2026-12-02

The maintainer verified feature-branch checkpoint `43d338385ec3befcd0915ec8a719246404784c21`:

- `cargo fmt --all -- --check` — **PASS**;
- focused R-A25 regression — **1 passed, 0 failed**;
- `cargo test engine::runtime::tests --lib` — **66 passed, 0 failed**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **281 passed, 0 failed** (158 library tests, 123 integration tests, 0 binary tests);
- `git diff --check` — **PASS**.

The branch was synchronized with origin. The only reported untracked local item was the intentionally preserved `Cargo.lock`.

R-A25 is local verification only. It does not establish CI success, independent security review, authorization, provenance authenticity, host authentication, cryptographic integrity, durable persistence, external-effect proof, or production readiness.


## R-A26 — Lifecycle state of every ancestor transfer

**Status: VERIFIED LOCALLY** — feature-branch production checkpoint `9c1f050f86b2d5625b7c42394b3718fa82b57117` (2026-12-02).

### Finding

R-A25 validated the complete retained parent-transfer chain for identity, owner bindings, and invocation ancestry. However, for a `CapabilityTransferStarted` event, state-backed coordinator audit validation checked the lifecycle state of the referenced transfer and its direct parent, but did not require every higher ancestor transfer to remain `Active`.

A chain could therefore contain an active directly referenced transfer and active direct parent while an earlier ancestor transfer was already `Returned` or `Abandoned`. The full ancestry walk validated the links but did not reject that terminal ancestor state. This was a retained-state audit-consistency gap; it is not evidence that normal public runtime transitions can create such a chain.

### Correction

The transfer ancestry validator now receives the audit event kind. While walking the full parent-transfer chain for `CapabilityTransferStarted`, it requires every ancestor above the direct parent to remain `CapabilityTransferState::Active`. A terminal ancestor is rejected with `RuntimeAuditError::InvalidTerminalParentState`, identifying the originally referenced child transfer, the invalid ancestor transfer, the event kind, and the actual state.

The direct parent retains its existing event-specific validation, including its more specific state checks. The added check is limited to transfer-start events and does not bundle performance changes or alter capability-transfer creation and lifecycle transitions. Validation remains read-only.

### Adversarial coverage

`state_backed_audit_validation_rejects_terminal_ancestor_transfer_state` constructs a four-level invocation chain and three nested transfers. It captures a transfer-start event for the deepest transfer, then uses the private test-only ledger seam to change the oldest ancestor transfer to `Returned`, leaving the direct parent and referenced transfer `Active`. Validation rejects the event with the expected `InvalidTerminalParentState`. The regression also verifies that audit history, registry version, and capability-ledger version remain unchanged. The test-only seam is excluded from non-test builds.

### Local verification — 2026-12-02

The maintainer verified the production checkpoint locally:

- `cargo fmt --all -- --check` — **PASS**;
- focused R-A26 regression — **1 passed, 0 failed**;
- `cargo test engine::runtime::tests --lib` — **67 passed, 0 failed**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **282 passed, 0 failed** (159 library tests, 123 integration tests, and 0 binary tests);
- `git diff --check` — **PASS**.

The feature branch was synchronized with origin at the production checkpoint. The only tracked working-tree change reported afterward was a rustfmt-only adjustment to the regression test; the intentionally preserved untracked local `Cargo.lock` remained untouched. This is maintainer-reported local verification, not CI success or independent security review.

R-A26 is a bounded coordinator audit-consistency invariant. It does not establish authorization, provenance authenticity, host authentication, cryptographic integrity, durable persistence, proof of external effects, or production readiness.


## R-A27 — Invocation registry structural preflight at runtime boundaries

**Status: VERIFIED LOCALLY** — production checkpoint `30ce76ddfa6740dd7ec5e7baf5400529d5272d3c` (2026-12-02).

### Finding

The invocation registry's `validate_structure()` checks the complete retained parent graph, but `is_ancestor_or_self()` can return as soon as it reaches the requested ancestor without validating that ancestor's own parent chain. Two runtime boundaries relied on ancestry or retained-state checks without first validating the complete registry structure:

- state-backed coordinator audit validation could accept a transfer event when the source invocation's retained parent link was malformed;
- `transfer_batch()` could commit a transfer against the same malformed registry.

This was a retained-state consistency gap exercised through private test-only corruption seams. It is not evidence that public APIs permit arbitrary mutation of invocation ancestry.

### Regression coverage

Two tests reproduced the gap before the fix:

- `state_backed_audit_validation_rejects_transfer_when_source_ancestry_is_malformed` corrupts a root invocation's parent reference to a missing invocation and verifies audit validation rejects the event without changing audit history, registry version, or capability-ledger version.
- `transfer_batch_rejects_malformed_registry_ancestry_without_mutation` applies the same malformed registry condition to transfer creation and verifies `RegistryInvariantViolation`, unchanged history and versions, and an unchanged available capability.

The regression-only checkpoint was `0797d0effe3eaebf6140c410b8d9b78a29b62fe0`. Both tests initially failed because the operations incorrectly succeeded.

### Correction

Both boundaries now preflight the complete invocation registry with `RuntimeInvocationRegistry::validate_structure()`:

- `validate_audit_event_state()` maps structural failure to the explicit `RuntimeAuditError::InvalidInvocationRegistryStructure`;
- `transfer_batch()` maps structural failure to `CapabilityRuntimeError::RegistryInvariantViolation`.

The audit error variant is documented in `src/engine/audit.rs`. The correction is narrowly scoped to `src/engine/runtime.rs` and `src/engine/audit.rs`; it does not change normal invocation or capability lifecycle semantics.

### Local verification

The maintainer synchronized the feature branch and reported:

- focused R-A27a regression — **1 passed, 0 failed**;
- focused R-A27b regression — **1 passed, 0 failed**;
- `cargo test engine::runtime::tests --lib` — **69 passed, 0 failed**;
- `cargo fmt --all -- --check` — **PASS**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **282 passed, 0 failed** (161 library, 121 integration, 0 binary);
- `git diff --check` — **PASS**.

The maintainer reported the branch synchronized with origin at the production checkpoint. A pre-existing local rustfmt-only modification to `src/engine/runtime.rs` and the intentionally preserved untracked `Cargo.lock` were retained.

R-A27 is a bounded registry-structure preflight at the audit-validation and transfer-batch boundaries. It does not establish host authentication, authorization beyond the existing runtime contracts, provenance authenticity, cryptographic integrity, durable persistence, external-effect proof, CI success, independent security review, or production readiness.


## R-A28 — Invocation-registry preflight before capability grant and consume

**Status: VERIFIED LOCALLY** — production fix checkpoint `492c3194444b2fe0609ce88efc7aabacaefcd985` (2026-12-02).

### Finding

R-A27 added complete invocation-registry structural preflight to state-backed audit validation and `transfer_batch()`. A follow-up boundary review found that `RuntimeCoordinator::grant_capability()` and `consume_capability()` also mutate the capability ledger while relying on invocation ownership/state. Neither operation independently validated the complete retained invocation parent graph before entering the ledger mutation path.

This was a retained-state consistency gap reproduced through private test-only corruption seams. It is not evidence that public callers can arbitrarily rewrite invocation ancestry.

### Regression coverage

Two regressions were added and first run against the unfixed implementation:

- `grant_capability_rejects_malformed_invocation_registry_without_mutation` corrupts the executing root's retained parent link to a missing invocation. Before the fix, grant unexpectedly succeeded and created a capability instance.
- `consume_capability_rejects_malformed_invocation_registry_without_mutation` grants a capability while the registry is valid, corrupts the root's parent link, and then attempts consumption. Before the fix, consumption unexpectedly succeeded.

Both tests verify that rejected operations preserve audit history and registry/ledger versions; the grant test also checks the instance count, and the consume test confirms the capability remains Available.

### Correction

`RuntimeCoordinator::grant_capability()` and `consume_capability()` now call `RuntimeInvocationRegistry::validate_structure()` at entry, before host-provisioning checks or capability-ledger operations respectively. Structural failure maps to `CapabilityRuntimeError::RegistryInvariantViolation`. The production correction is confined to `src/engine/runtime.rs` and rejects malformed retained state before mutation.

Production fix: `492c3194444b2fe0609ce88efc7aabacaefcd985`.

### Local verification

The maintainer synchronized the feature branch and reported:

- focused grant regression — **1 passed, 0 failed**;
- focused consume regression — **1 passed, 0 failed**;
- `cargo test engine::runtime::tests --lib` — **71 passed, 0 failed**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **283 passed, 0 failed** (163 library tests, 120 integration tests, 0 binary tests);
- after applying the preserved local rustfmt changes, `cargo fmt --all -- --check` — **PASS**;
- `git diff --check` — **PASS**.

The behavior gates were run on the synchronized production fix before the final formatting-only reconciliation; formatting and whitespace gates passed afterward. The working tree retains the local rustfmt-only changes in `src/engine/runtime.rs` and the intentionally preserved untracked `Cargo.lock`. This is maintainer-reported local verification, not CI success or independent security review.

R-A28 is a bounded structural-consistency preflight at capability grant and consume boundaries. It does not establish host authentication, provenance authenticity, cryptographic integrity, durable persistence, proof of external effects, CI success, independent security review, or production readiness.


## R-A29 — Consumed-transfer ancestor lifecycle validation

**Status: VERIFIED LOCALLY; compatibility refined by R-A30** — production checkpoint `060ae8acc16138b50d1c41e34d4dda9147225148` (2026-12-03).

### Finding and correction

State-backed validation checked the lifecycle state of a consumed transfer's direct parent and higher ancestors. The initial R-A29 correction rejected non-Active parents and ancestors. That closed a retained-state consistency gap for Returned and Abandoned ancestors, but it also treated `Consumed` as invalid. R-A30 subsequently established that `Consumed` can be a legitimate historical state after normal descendant-first invocation termination. The final rule is recorded under R-A30 below.

The original negative cases used private test-only retained-state mutation. They do not show that public APIs permit arbitrary transfer-state mutation.

## R-A30 — Preserve valid historical consumed events after ancestor consumption

**Status: VERIFIED LOCALLY (targeted runtime gates)** — final formatting checkpoint `9bd5ec438a08059146cdd5b75b0708de1cf73a19` (2026-12-04 UTC).

### Finding

The R-A29 lifecycle check was too strict for historical `CapabilityConsumed` events. A legitimate descendant consumption can be followed by normal descendant-first invocation termination, which changes an ancestor transfer to `Consumed`. State-backed validation must accept that historical event while still rejecting ancestry containing `Returned` or `Abandoned` transfers.

### Final invariant

- For `CapabilityTransferStarted`, every non-direct ancestor transfer must remain `Active`.
- For `CapabilityConsumed`, ancestors in `Active` or `Consumed` are compatible with the retained historical event.
- `Returned` and `Abandoned` direct parents or higher ancestors remain incompatible.
- Transfer identity, ledger qualification, owner binding, capability association, and invocation ancestry checks remain in force.

This is a retained-state compatibility check. It does not reconstruct exact chronology or prove causal ordering, host trust, authorization, or external effects.

### Regression coverage

- `state_backed_audit_validation_accepts_consumed_event_after_ancestor_termination` reproduces normal descendant consumption followed by ancestor termination and requires the historical event to remain valid.
- `state_backed_audit_validation_rejects_consumed_transfer_with_terminal_parent` rejects both Returned and Abandoned direct parents.
- `state_backed_audit_validation_rejects_consumed_transfer_with_terminal_ancestor` rejects both Returned and Abandoned higher ancestors.

The obsolete synthetic expectation that a Consumed parent must be rejected was removed because it contradicted the legitimate historical lifecycle.

### Local verification

The maintainer reported on the R-A30 behavior checkpoint:

- all three focused R-A30 regressions — **PASS**;
- `cargo test --lib engine::runtime::tests` — **73 passed, 0 failed**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `git diff --check` — **PASS**.

The final commit `9bd5ec4` contains only formatting corrections to the R-A30 regression tests after those behavior gates. `cargo fmt --all -- --check` still reports inherited R-A28-era formatting differences elsewhere in `src/engine/runtime.rs`; no R-A30-specific formatting differences remain. A full `cargo test --all-targets` run has not been recorded after R-A30 and is not claimed here.

R-A30 is bounded audit-consistency validation. It does not establish independent security review, production readiness, host authentication, cryptographic integrity, durable persistence, or proof of external effects.
## Cross-cutting system-audit milestones — 2026-12-04

Latest locally verified source checkpoint for this sequence: SYS-006 implementation `0600e8b271c4a8954bedd4fccc92b448feab9f3a`, formatting checkpoint `8210bc432b076ad104f3f7226ba62531c54be59c` on `sys-006-proof-state-boundary`. SYS-001 through SYS-006 are closed for their explicitly reviewed scopes. These entries supplement the historical implementation matrix above; they do not replace the separate R-A runtime audit history.

### SYS-001 — Bounded recursive front-end processing

**Status: VERIFIED LOCALLY — CLOSED FOR REVIEWED FRONT-END/AST PATHS.** Shared `MAX_AST_NESTING_DEPTH = 64`, parser nesting guards, iterative AST preflight before recursive validation/provenance traversal, and protection for the legacy raw-AST verifier are implemented. Fourteen depth-limit regressions cover parser entry points, mixed nesting, and caller-constructed ASTs. At the SYS-001 checkpoint, all-target tests reported 305 passed; the latest SYS-004 checkpoint below reports 319 passed. This is not a general resource-exhaustion proof and does not enable untrusted execution.

### SYS-002 — Numeric separator and signed integer boundary

**Status: VERIFIED LOCALLY — CLOSED FOR APPROVED CONTRACT.** Separators must occur between ASCII digits. Integer tokens retain checked `u64` magnitudes so exactly one unary minus can represent `i64::MIN`; positive/negative overflow and double negation are rejected. Public `TokenKind::IntLiteral` payload changed from `i64` to `u64`; AST/semantic values remain `i64`. Production checkpoint: `dad90df97d6d1140cd6186fe57d29f51745d9b1e`. The downstream token-payload compatibility change is intentional and should be noted by Rust API consumers.

### SYS-003 — Numeric outer type names

**Status: VERIFIED LOCALLY — CLOSED FOR REVIEWED PARSER/GRAMMAR CONTRACT.** Outer type names require identifiers; numeric generic arguments remain valid, including nested generic forms. No AST/public API redesign was needed. The canonical `compile_source` pipeline rejects malformed numeric outer type names during parsing. Grammar, implementation, and regression tests are synchronized at `75b183503a48027d1a98c352eb808e3cab0fd093`.

### SYS-004 — Source-coordinate integrity

**Status: VERIFIED LOCALLY — CLOSED FOR THE REVIEWED LEXER/PARSER/AST-INVARIANT PATHS.** Production checkpoint `1e7795c09fbf0b71ed88605edf3ffb5d6e41e9c2` (2026-12-04).

Invalid escape spans now retain the escape sequence's own line and column, including in multiline strings. Parser-created parameter, type-reference, statement, symbolic-expression, and self-modification spans derive coordinates from their originating token rather than hard-coded `(1, 1)` values. Structural validation recomputes one-based line and Unicode-character column coordinates from source byte offsets and rejects inconsistent caller-built AST metadata with `SourcePositionMismatch`. The public `Span` representation is unchanged.

Three regression paths first reproduced the defects: multiline invalid-escape coordinates, parser-generated coordinates across multiline/nested syntax, and rejection of a caller-mutated AST span with inconsistent coordinates. The parser regression also validates the complete generated AST through `validate_program_invariants`.

### SYS-004 maintainer-reported verification

On the synchronized R79 branch at `1e7795c`:
- Focused invalid-escape, parser-span, and caller-AST coordinate regressions: **1 passed each**.
- `cargo test --test parser_hardening`: **20 passed, 0 failed**.
- `cargo test --test invariant_hardening`: **12 passed, 0 failed**.
- `cargo check --all-targets`: **PASS**.
- `cargo clippy --all-targets --all-features -- -D warnings`: **PASS**, with warnings denied.
- `cargo test --all-targets`: **319 passed, 0 failed** (169 library tests and 150 integration tests).
- `git diff --check`: **PASS**.
- Working tree: no tracked local changes; intentionally untracked `Cargo.lock` preserved.

The full `cargo fmt --all -- --check` gate was not run in this cycle; inherited R-A28-era formatting differences in `src/engine/runtime.rs` remain a separate known limitation. These are maintainer-reported local results, not CI success or independent external security review. Untrusted program execution remains disabled.

## SYS-005 — Terminal diagnostic safety and payload minimization

**Status: VERIFIED LOCALLY — CLOSED FOR THE REVIEWED TERMINAL-RENDERING AND UNEXPECTED-TOKEN DIAGNOSTIC PATHS (2026-12-04).** Diagnostic implementation checkpoint `c8028bdfbafd87a2c8d7c1d1fcf5fc2eb47b3a62`; formatting checkpoint `7c327ca3b94d9a338ac159b4e69aa04231c52207` on `sys-005-diagnostic-regressions`.

`Diagnostic::render` now visibly escapes terminal control characters (including C0/C1), expands tabs at eight-column stops, and uses terminal display width for caret indentation and highlighted width. Printable Unicode is retained; wide and combining characters contribute their terminal display widths. Original source bytes and byte spans remain unchanged.

Unexpected-token diagnostics use stable token-category labels rather than Debug-formatting token values, avoiding identifier and string-literal payload disclosure in that diagnostic path. Message rendering also escapes terminal controls. The `unicode-width` dependency supplies display-width calculations.

The 14 diagnostic tests cover C0/C1 escaping, message sanitization, identifier/string-literal payload exclusion, tab expansion, wide Unicode, combining marks, empty highlights, and malformed span boundaries.

Maintainer-reported local verification on branch `sys-005-diagnostic-regressions`, formatting checkpoint `7c327ca3b94d9a338ac159b4e69aa04231c52207` (diagnostic implementation `c8028bdfbafd87a2c8d7c1d1fcf5fc2eb47b3a62`): 14 diagnostic tests passed; `cargo check --all-targets` passed; Clippy with all targets/features and `-D warnings` passed; `cargo test --all-targets` **326 passed, 0 failed** (176 library and 150 integration); `rustfmt --edition 2024 --check src/diagnostics.rs` passed; and `git diff --check` passed. The full-repository rustfmt gate was not run; inherited R-A28-era differences in `src/engine/runtime.rs` remain a separate limitation. These are maintainer-reported local results, not CI success or independent security review.

**Residual boundary:** `Diagnostic::source_line()` and the stored source remain raw by design; the accessor is not terminal-safe and callers must sanitize before display. This work does not establish global privacy controls for telemetry, crash reports, or logging systems. No such pipeline was introduced or comprehensively audited in this scope. Future data-export paths require a separate data-minimization review. The full-repository rustfmt gate was not run; inherited R-A28-era runtime formatting differences remain. No CI or independent external security review is claimed.


### SYS-006 — SemanticProgram and CognitiveIrProgram proof-state boundary

**Status: VERIFIED LOCALLY — CLOSED FOR THE REVIEWED PUBLIC API BOUNDARY (2026-12-04).** Implementation checkpoint `0600e8b271c4a8954bedd4fccc92b448feab9f3a`; formatting-only checkpoint `8210bc432b076ad104f3f7226ba62531c54be59c`.

The approved fix makes the proof-bearing fields private while preserving read-only inspection and canonical construction:

- `SemanticProgram`: `provenance`, `callables`, and `intents` are private; `provenance()`, `callables()`, and `intents()` expose immutable references/slices. `SemanticProgram::from_verified` remains the public construction path.
- `CognitiveIrProgram`: `provenance` and `semantic` are private; `provenance()` and `semantic()` expose immutable references. `CognitiveIrProgram::from_semantic` remains the lowering path.
- `CognitiveIrProgram.execution` remains publicly configurable because it is declarative execution policy, not proof-bearing semantic state.
- Internal runtime, audit, pipeline, and tests were migrated to the accessors.

Four external-crate compile-fail doctests cover mutation/direct construction of `SemanticProgram` and replacement of `CognitiveIrProgram.semantic` or `.provenance`. A positive integration test verifies read-only access and canonical `compile_cognitive_ir` lowering.

**Downstream Rust API migration:** replace `program.provenance`, `program.callables`, and `program.intents` with `program.provenance()`, `program.callables()`, and `program.intents()`. Replace `ir.semantic` and `ir.provenance` with `ir.semantic()` and `ir.provenance()`. `ir.execution` remains writable. This is an intentional source-compatibility break for downstream consumers; no semantic representation or verification rules were changed.

**Maintainer-reported local verification:** four compile-fail doctests passed; focused semantic tests (4), Cognitive IR tests (3), and validation-pipeline integration tests (9) passed; `cargo check --all-targets` passed; Clippy with all targets/features and `-D warnings` passed; `cargo test --all-targets` **327 passed, 0 failed** (176 library and 151 integration); file-scoped rustfmt and `git diff --check` passed. The final formatting-only commit changed one blank line; no full test rerun was needed for that whitespace-only change. Full-repository rustfmt, CI success, and independent external security review are not claimed.

**Boundary:** this closes the reviewed Rust API construction/mutation gap. It does not prove semantic soundness, authenticate provenance, authorize runtime execution, validate Cognitive IR policy values, or make the crate a sandbox. Untrusted execution remains disabled.


## SYS-007 — Cognitive IR execution-policy validation and versioning

**Status: VERIFIED LOCALLY — CLOSED FOR THE APPROVED POLICY-STRUCTURE CONTRACT (2026-12-04).** Implementation checkpoint `d1b0657a0fead9d4e54b75a1a83017536d9ae3b1`; with documentation synchronized on `sys-007-ir-policy-contract`.

SYS-007 adds deterministic structural validation and immutable snapshots for the public Cognitive IR execution-policy configuration:

- CPU, memory, and minimum-reliability percentages accept the inclusive range 0–100; out-of-range values produce field-specific typed errors.
- `None` means a limit is unspecified by the policy and leaves host defaults/limits applicable. `Some(0)` is an explicit zero cap. This distinction is preserved for CPU, memory, latency, energy, and cost; zero minimum reliability is a trivially satisfied threshold, not a resource cap.
- `ExecutionPolicy.mechanisms` is the complete permitted set. Preferred mechanisms are ordered preferences and must be members of that set. Capabilities and permitted mechanisms are set-valued; duplicate entries are rejected. Empty permitted mechanisms is valid and means no mechanism is permitted.
- Contradictory `local_only` plus `allow_network` is rejected. A permitted `RemoteModel` requires network permission and is incompatible with `local_only`. Network permission does not imply paid-service permission. `Hybrid` is a strategy; its concrete components must still be inspected against host constraints.
- `ValidatedExecutionPolicy` and `ValidatedVersionedExecutionPolicy` own immutable validated snapshots. Set-valued lists are canonicalized; preferred-mechanism order is retained. The versioned envelope currently accepts schema version 1 and rejects unknown versions.
- No serialization dependency or permanent wire format was introduced.

The public API is exported from the crate root: `ExecutionPolicy::validate`, `VersionedExecutionPolicy::new/validate`, `EXECUTION_POLICY_SCHEMA_VERSION`, typed validation errors, and validated snapshot accessors.

**Trusted-host boundary:** validation establishes internal policy consistency only. It does not authenticate policy authors, grant authority, measure hardware, select providers, or enforce network, paid-service, storage, residency, audit, or resource restrictions. Syntra Kernel is one trusted host implementation, not a SyntraLang dependency. Any other project integrating SyntraLang must provide its own trusted authorization and enforcement layer. A host unable to enforce a required restriction must not claim that it is enforced. A valid policy snapshot is not an authorization token or proof of real-world enforcement.

**Regression evidence:** five characterization tests reproduce the pre-fix gaps; 16 validation tests cover percentage boundaries/errors, contradictions, remote/network/paid independence, Hybrid behavior, permitted/preferred relationships and order, duplicates, empty fail-closed sets, zero-vs-unspecified limits, snapshot immutability, canonicalization, and schema version rejection.

**Maintainer-reported local verification:** both SYS-007 integration suites passed (5 + 16); `cargo check --all-targets` passed; Clippy with all targets/features and `-D warnings` passed; `cargo test --all-targets` **325 passed, 0 failed** (176 library and 149 integration); file-scoped rustfmt checks and `git diff --check` passed. The all-target test and Clippy runs were performed after the production Clippy correction at `d1b0657`. The subsequent `c293563` change only corrected a stale test-module comment. The full-repository `cargo fmt --all -- --check` gate was not run because of known inherited formatting differences in unrelated runtime/front-end files. No CI success, independent external security review, or production enforcement is claimed.

**Scope boundary:** SYS-007 closes the approved policy-structure validation and version-envelope gap. It does not implement a planner, provider selection, resource measurement, authorization, host effect enforcement, serialization/wire compatibility, or runtime retention quotas. Untrusted execution remains disabled.

## SYS-008 — Runtime lifetime quotas and audit reservations

**Status: VERIFIED LOCALLY — CLOSED FOR THE APPROVED LIFETIME-RETENTION CONTRACT (2026-12-04).** Implementation branch: `sys-008-runtime-retention`; documentation checkpoint: `10cc7bef726e4d943012a5f339997dd835aa2288`.

SYS-008 adds host-configurable finite lifetime quotas for invocation records, capability instances, capability transfer records, and audit events. It rejects work before mutating the affected registry, ledger, or audit log when a quota or required audit capacity is exhausted. Reservations ensure accepted invocations and active transfers retain enough audit capacity for their required lifecycle completion events. Consuming an actively transferred capability releases its unused transfer-terminal reservation and uses the reserved capacity for the consumption event.

No automatic pruning or eviction is performed: invocation records, consumed capability instances, completed transfer records, and historical audit events remain retained for the coordinator lifetime. Hosts own archival, persistence, and coordinator rotation. The runtime exposes immutable resource-limit and resource-usage snapshots. Zero capability-instance and transfer limits are valid deny-all settings; zero invocation and audit-event limits are rejected because an audited invocation lifecycle cannot occur.

**Maintainer-reported local verification at the SYS-008 documentation checkpoint:** 14 SYS-008 contract tests passed; `cargo check --all-targets`, Clippy with all targets/features and `-D warnings`, file-scoped rustfmt checks, and `git diff --check` passed; `cargo test --all-targets` passed **362 tests, 0 failed** (176 library + 186 integration).

**Boundary:** quotas count retained records, not exact bytes of memory. The audit log is in-memory; there is no durable archive, tamper-evident storage, automatic pruning, or archival API. Hosts must retain needed snapshots/identifiers and own persistence and coordinator lifecycle. Quotas do not authorize or enforce external hardware, provider, network, storage, or residency restrictions.

## SYS-009 — Repository governance and CI

**Status: VERIFIED — governance configuration and complete-range PR CI (2026-12-04).**

The repository owner created active ruleset `Protect main` (ID `28747414`) targeting the default branch. GitHub readback confirmed required pull requests, both exact CI status checks (`SyntraLang CI / Format, check, test, clippy (1.95.0)` and `SyntraLang CI / Format, check, test, clippy (stable)`), strict up-to-date enforcement, force-push and deletion protection, conversation resolution, zero required approvals, and no bypass actors.

The CI workflow runs on every branch push and pull requests targeting `main`. It tests Rust 1.95.0 and stable and runs changed-Rust-file rustfmt, `cargo check --all-targets`, `cargo test --all-targets`, and Clippy with warnings denied. The formatting step was strengthened to inspect the complete pull-request diff or complete pushed commit range, rather than only the final commit. The complete-range formatting workflow passed both Rust 1.95.0 and stable lanes on PR head `0dd634191ae4a4f8057c755bd26b96dccbbeaa55` in GitHub Actions run #471.

The previous exact governance head `592da82563c915b1a8231908c39e604084196e64` passed GitHub Actions push run #394 and pull-request run #395 in both toolchain lanes. The newer complete-range workflow also passed both toolchain lanes on exact PR head `0dd634191ae4a4f8057c755bd26b96dccbbeaa55` in run #471.

PR #9 was merged into `main` on 2026-12-04 as merge commit `ee247966796f33a3887111e06f15b1c703328d6c`. SYS-009 is integrated; SYS-010 is the current focused follow-up.

**Remaining limits:** inherited formatting differences remain outside the scoped changed-file gate; no complete-repository formatting pass, independent external security review, or production readiness is claimed.



## SYS-010 product architecture and supply-chain checkpoint

**Status:** IN PROGRESS on branch sys-010-supply-chain-and-product-architecture, based on main merge commit ee247966796f33a3887111e06f15b1c703328d6c.

The approved product direction is Rust-first and library-first, with Python bindings planned over the same Rust core and a first-party CLI planned as a separate library consumer. The current lexer demonstration was moved to examples/lexer_demo.rs and implicit binary discovery was disabled. This makes the package explicitly library-first; no Python package or supported CLI is claimed.

Supply-chain work adds immutable SHA pins for the GitHub Actions used by CI, weekly Dependabot updates for Cargo and GitHub Actions, CODEOWNERS for sensitive paths, a dependency policy in deny.toml, and a dedicated workflow for RustSec cargo-audit and cargo-deny checks. The PR template and governance documentation are being strengthened. Exact-head CI and supply-chain results remain required before this audit can close.

**Deferred by design:** a machine-readable SBOM will be generated and retained with the first supported distributable release. There is no supported CLI/release artifact yet. CODEOWNERS currently records the single maintainer but does not enforce review; required code-owner approval is deferred until independent maintainers/reviewers exist. The user's existing untracked Cargo.lock remains local and is not staged.

## Deterministic-gate unknown propagation tests — 2026-12-23

- Added public-pipeline cases proving that `Unknown` propagates through left- and right-side arithmetic operands, nested ordinary calls, and multi-argument deterministic gates; each composed case must reject with one `SYN2002` at the gate expression.
- Added a positive public-pipeline case for arithmetic composed solely from deterministic literals.
- Test-only change: no verifier behavior, syntax, public API, effect model, runtime behavior, or dependencies changed. Evidence-backed resolution, source-bound confidence, provenance authentication, and host authorization remain separate incomplete boundaries.
- Exact local verification (2026-12-23): `cargo test --offline --all-targets` **PASS (492 tests)**; `cargo clippy --offline --all-targets -- -D warnings` **PASS**; `cargo fmt --all -- --check` and `git diff --check` **PASS**. Offline dependency resolution generated a worktree-local `Cargo.lock`; the pre-existing main-checkout untracked lockfile remained byte-for-byte unchanged. Hosted checks for the follow-up branch remain pending until GitHub runs them.

## Evidence metadata non-laundering test — 2026-12-23

- Added a public-pipeline regression containing confidence, assumption, evidence, and source members while a goal gate consumes the same evidence-referenced identifier. The identifier must remain `Unknown` and the gate must fail with `SYN2002`.
- This asserts the existing syntax boundary only. It does not authenticate the evidence/source, attach confidence to a binding, establish provenance trust, calibrate confidence, or authorize host effects.
- Exact local verification (2026-12-23): `cargo test --offline --all-targets` **PASS (493 tests)**; `cargo clippy --offline --all-targets -- -D warnings` **PASS**; `cargo fmt --all -- --check` and `git diff --check` **PASS**. The pre-existing main-checkout untracked `Cargo.lock` SHA-256 remained unchanged; the generated worktree lockfile is not committed. Hosted checks for this follow-up branch remain pending.


## Resolution marker epistemic-state boundary — 2026-12-23

- `resolve` and `resolve_confidence` now preserve the combined inferred epistemic state of their arguments rather than unconditionally returning `Deterministic`. An unknown or sub-unit probabilistic input therefore remains non-deterministic through either syntax marker.
- `assert_confidence` is now included in the deterministic gate set. Unknown or absent arguments produce `SYN2002`; it no longer acts as a state-promotion marker. Deterministic literal inputs remain accepted.
- Public conformance covers unknown identifier propagation through both resolution markers, unknown/missing assert-confidence inputs, all existing deterministic gate spellings with missing arguments, and positive deterministic literal cases. Existing positive fixtures were narrowed to deterministic literal inputs rather than relying on implicit marker-based promotion.
- Exact local verification (2026-12-23): full `cargo test --offline --all-targets` **PASS**; `cargo clippy --offline --all-targets -- -D warnings` **PASS**; `cargo fmt --all -- --check` and `git diff --check` **PASS**. The pre-existing main-checkout `Cargo.lock` SHA-256 remained unchanged; the generated worktree lockfile is not committed.
- This is still not evidence-backed resolution: no evidence/source authenticity, calibration, confidence binding, provenance trust, or host authorization is inferred. Hosted checks remain pending until this follow-up is pushed.


## Probabilistic confidence remains non-deterministic — 2026-12-23

- Tightened `verify_deterministic_gate`: every `ConfidenceState::Probabilistic` value is rejected, including confidence `1.0`. An asserted probability of one is not a trusted evidence-verification receipt.
- `infer_expression` now preserves any confidence attached to a binding as `Probabilistic`, including `Some(1.0)`, rather than mapping that scalar to `Deterministic`.
- The internal gate regression now covers unknown, confidence `0.95`, confidence `1.0`, and deterministic acceptance.
- The first source-bound claim parser/AST slice was merged in PR #57 (`ab7916832d22630e2ce07d5f7aec22ddd98e7df2`), with scoped reference validation, exact provenance, and semantic retention. **At the PR #57 checkpoint (2026-12-23), cycle detection was not yet implemented.** PR #61 later added opt-in `ClaimReferenceGraphV1`; TypeRef runtime proof, external evidence authentication, a host resolution receipt, deterministic admission, and effect/dispatch integration remain separate work; see docs/SOURCE_BOUND_CONFIDENCE_CONTRACT.md and docs/CLAIM_REFERENCE_CYCLE_POLICY.md.
- Exact local verification (2026-12-23): full `cargo test --offline --all-targets` **PASS (493 tests)**; `cargo clippy --offline --all-targets -- -D warnings` **PASS**; `cargo fmt --all -- --check` and `git diff --check` **PASS**; pre-existing main-checkout `Cargo.lock` SHA-256 unchanged. Hosted checks for the follow-up branch remain pending until GitHub completes them.


## Source-bound uncertainty claim parser checkpoint — 2026-12-23

**Historical status at the PR #57 merge (2026-12-23): MERGED; the original exact-head SyntraLang CI, Rust CodeQL, Supply Chain, and Fuzz checks all passed. At that checkpoint, claim-reference cycle detection, TypeRef runtime proof, external evidence authentication, and host resolution receipts remained unimplemented. PR #61 subsequently implemented opt-in GraphV1 cycle detection; the other trust-boundary items remain open.**

The branch adds a claim declaration inside an existing intent uncertainty block. Claims retain an exact identifier span, declaration span, recursive declared-type syntax, member spans, compilation-context-scoped AST provenance, and semantic-IR records. Confidence is numeric-token-only, finite, within [0, 1], and at most once per claim. Evidence entries are identifier-only; references resolve after all claims in one intent are collected, allowing forward references but rejecting unknown/cross-intent references. Claim identities cannot collide with intent-local let bindings.

Ten tests in tests/source_bound_claims.rs cover parsing and exact spans, generic TypeRef retention, forward references, unknown and cross-intent references, duplicate names/confidence, confidence bounds, local-binding collisions (including block-local lets nested in goal priority and governance constraint expressions), expression rejection, semantic/provenance retention, and the fact that confidence/source labels do not create a trust receipt. Intent-local collision collection walks intent-owned blocks plus expression-bearing goal priority/condition/target, governance constraint, and uncertainty confidence/evidence members, recursively collecting nested block bindings. The synchronized implementation and reviewer-fix checkpoint passed the Rust 1.95 full offline all-target suite, formatting, and strict all-target Clippy locally.

**Limitations at this 2026-12-23 source-bound parser checkpoint:** TypeRef was retained source syntax, not type-registry resolution or proof of runtime-value type. Evidence references did not validate external artifacts or authenticate sources. PR #61 later added opt-in cycle detection; source labels remain untrusted metadata. No host receipt, deterministic admission, runtime state transition, effect, dispatch, or trust promotion is implemented. The public AST/semantic additions are source-breaking for some pre-1.0 downstream consumers; the migration surface is documented.

This is a parser/AST and scoped-metadata milestone only, not completion of source-bound trust or semantic soundness. Untrusted execution remains disabled.


## Bounded claim-reference cycle policy — historical design checkpoint (2026-12-23; superseded by PR #61)

- Added `docs/CLAIM_REFERENCE_CYCLE_POLICY.md` as a proposed design-only follow-up to merged PR #57.
- The proposal bounds each intent graph to 1,024 claim declarations and 4,096 evidence-reference occurrences, then uses an iterative SCC algorithm with deterministic source-span diagnostics. These are proposed contract limits, not implemented guarantees.
- At that historical documentation checkpoint, no verifier implementation was present. PR #61 later added opt-in structural cycle validation; TypeRef registry, external evidence authentication, host receipts, trust promotion, and effect/dispatch integration remain outside scope.
- Historical status on 2026-12-23: PROPOSED / DESIGN ONLY. This state was superseded by the opt-in implementation merged in PR #61.

## Claim Reference Graph V1 — merged implementation checkpoint (2026-12-29)

**Status: VERIFIED ON `main` — PR #61 merged as `ecc5e7b3abbba8b7ee8c975bf6b78382f8f60db8`.**

- Added non-exhaustive public `SemanticVerificationProfile` with stable audit IDs `baseline-v1` and `claim-reference-graph-v1`.
- Existing convenience APIs (`SemanticVerifier::new`, `compile_source`, and `compile_cognitive_ir`) explicitly retain `BaselineV1`; `ClaimReferenceGraphV1` is host-selected opt-in.
- GraphV1 uses iterative intent-local SCC validation and rejects self-reference and multi-claim cycles with deterministic exact-span diagnostics.
- Per-intent limits: 1,024 claim declarations, 4,096 evidence-reference occurrences, and 1 MiB measured graph workspace. Accounting includes graph vectors, component/member buffers, diagnostic messages, temporary diagnostic storage, and destination diagnostics-vector capacity growth. Allocator metadata and pre-existing AST/source buffers are excluded.
- Tests cover profile compatibility and stable IDs, forward references, unknown/duplicate/cross-intent cases, self/multi-node cycles, acyclic tails, deterministic diagnostics, exact/one-over limits, oversized identifiers, and 512 disconnected cycles.
- Exact PR-head verification passed stable and Rust 1.95 formatting, check, all tests, strict Clippy, Supply Chain, bounded front-end fuzz smoke, and CodeQL Rust/Actions. Post-merge CI, Supply Chain, Fuzz, and CodeQL push workflows also passed.

**Scope limits:** GraphV1 is structural validation only. It does not prove claim truth, authenticate evidence, promote confidence/epistemic state, establish runtime TypeRef proof, issue grants, or enable effects/network/provider execution. The default remains `BaselineV1`.

**Remaining adoption gates:** broader supported/downstream workload census and independent semantic review. No source grammar or language edition change was made.
