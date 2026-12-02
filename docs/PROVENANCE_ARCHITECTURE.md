# Provenance Architecture

**Status:** P0, P1.1, P1.2, P2, P3, and P4.1–P4.5 locally verified. Runtime audit boundary R-A1–R-A18 locally verified. The latest R-A18 checkpoint is `ffc898d`; checkpoint chronology is recorded in `docs/IMPLEMENTATION_STATUS.md`.  
**Scope:** Source provenance, lineage, transformation boundaries, trust classification, and preservation through the compiler pipeline

## 1. Purpose

Provenance records where a cognitive artifact came from, what transformed it, and which
other artifacts support or constrain it. It is a lineage mechanism, not a truth oracle.

The first implementation goal is deliberately narrow: establish a stable, auditable
provenance contract that can be carried from source syntax into verified semantic
representations without introducing a runtime authority mechanism. Runtime audit
integration is a separate bounded stage that may reference provenance without making
provenance an authority mechanism.

This stage must not implement model inference, persistent audit storage, runtime policy,
or host-effect authorization.

## 2. Core distinction

Provenance answers:

> Where did this artifact originate, and how did it become this artifact?

Epistemic verification answers:

> Is this artifact admissible as knowledge or evidence for this operation?

Authority answers:

> Is this execution allowed to perform the requested operation?

These questions remain separate.

In particular:

- provenance is not evidence by itself;
- provenance is not proof of truth;
- confidence is not provenance;
- a source span is not a trusted identity;
- a declared approval is not an authorization credential;
- a capability identifier is not provenance.

## 3. Current foundation

The current compiler already has source-aware spans and borrowed source text:

`Span` records byte offsets plus line/column information, while AST values borrow
from the original source. Structural invariant validation already checks span bounds,
UTF-8 boundaries, containment, sibling ordering, and source provenance.

The current pipeline is:

```
Source
  -> Lexer
  -> Tokens + Spans
  -> Parser
  -> Raw AST
  -> Structural validation
  -> ValidatedProgram
  -> Semantic verification
  -> VerifiedProgram
  -> SemanticProgram
  -> CognitiveIrProgram
```

The existing span model is therefore the starting point, not a reason to introduce
a second source-location system.

## 4. Provenance model

The first implementation should distinguish four concepts.

### 4.1 Provenance identity

A provenance identity names a lineage-bearing artifact within a compilation context.

It must be:

- deterministic where deterministic derivation is possible;
- scoped to an explicit provenance context;
- non-authoritative by construction;
- unsuitable as a capability or authorization credential;
- stable enough for diagnostics, comparison, and audit references.

P0 now provides `ProvenanceContextId` and `ProvenanceId` as distinct typed identifiers.
Their numeric values are caller-assigned labels, not secrets or authority credentials.

### 4.2 Origin

An origin identifies the earliest known source of an artifact.

For compiler-owned artifacts, the minimum origin information is:

- source context identity;
- source span;
- source kind.

The source context identity must be explicit so that an offset such as `0..12` cannot
be mistaken for the same source location in another source buffer.

### 4.3 Lineage edge

A lineage edge records how one artifact relates to another.

The initial edge vocabulary should be small and semantically explicit:

| Edge | Meaning |
|---|---|
| `derived_from` | artifact was produced from another artifact |
| `supports` | artifact provides supporting material for another artifact |
| `transformed_from` | representation changed while preserving semantic lineage |
| `constrained_by` | artifact is subject to a policy/constraint artifact |
| `authorized_by` | artifact is associated with an authorization decision |

`authorized_by` is a governance relationship, not proof that authorization was valid.
Validity remains a separate verification/runtime concern.

### 4.4 Trust classification

Provenance must carry a trust classification rather than implicitly becoming trusted
because it exists.

P0 defines the four classification values. Public construction is currently limited
to `Asserted` and `Unknown`; `Verified` and `Derived` remain unavailable until trusted
compiler verification/transformation paths are integrated.

The conceptual states are:

- `Asserted` — supplied by an input boundary;
- `Verified` — checked by a trusted mechanism;
- `Derived` — produced by a verified transformation;
- `Unknown` — unavailable or not verifiable.

A future implementation may refine these states, but it must not collapse them into
a boolean such as `trusted: true`.

## 5. Provenance context

Every provenance identity must be interpreted within an explicit context.

The context prevents accidental identity reuse across:

- different source buffers;
- different compilation sessions;
- different programs;
- different runtime executions.

Compiler provenance and runtime authority identifiers remain separate namespaces.

A provenance identifier must never be accepted where a `CapabilityId`,
`CapabilityInstanceId`, `InvocationId`, or approval credential is required.

## 6. Pipeline preservation

The minimum preservation contract is:

```
Source
  |
  +-- origin + span
       |
       v
Raw AST
       |
       v
ValidatedProgram
       |
       v
VerifiedProgram
       |
       v
SemanticProgram
       |
       v
CognitiveIrProgram
```

Each lowering step must either:

1. preserve the relevant provenance reference; or
2. explicitly terminate it with a documented reason.

Silent provenance loss is a correctness defect.

P0 provides context-scoped identity, source-origin, trust, and directed-lineage
primitives. P1.1 attaches an immutable sidecar to `ValidatedProgram`, indexing the
program root and top-level declarations. P1.2 extends that same sidecar recursively
to every source-bearing AST node currently represented by the borrowed AST. P2
preserves those compiler-established records through `VerifiedProgram ->
SemanticProgram` for the currently represented semantic constructs. P3 carries the
semantic root record into `CognitiveIrProgram`; per-node IR propagation remains
deferred until a distinct IR node graph or transformation exists. P4.1/P4.2 add index-bound lineage endpoint validation and adversarial tests; P4.3
clarifies and tests public trust/origin construction boundaries; P4.4 tests semantic
lowering against exact AST provenance records and source slices. P4 is locally
verified, with the exact test/formatting checkpoint chronology recorded in
`docs/IMPLEMENTATION_STATUS.md`.

## 7. Source provenance

Source provenance must be anchored to the original source buffer.

For an AST node with span `S`, the invariant is:

```
source[S.start..S.end]
```

must remain the source slice from which the node was parsed, subject to the existing
UTF-8 and containment invariants.

Derived semantic nodes may refer to the AST/source provenance rather than owning
duplicated source text.

This preserves the current borrowed AST architecture.

## 8. Transformation provenance

Semantic normalization can change representation without changing lineage.

For example:

```
source text
   -> Intent AST node
   -> SemanticIntent
```

must retain enough provenance to answer:

- which source construct produced the semantic object;
- which source span established it;
- which transformation produced the normalized representation.

Cognitive IR lowering must preserve the same lineage boundary.

The provenance contract does not require every runtime object to retain the entire
source tree. It requires an auditable path back to the relevant origin or an explicit
statement that the path is unavailable.

## 9. Provenance graph invariants

The implementation should enforce at least these invariants.

### P-01: Context isolation

A provenance reference from context A cannot be resolved as an artifact in context B.

### P-02: Origin validity

An origin span must satisfy the same source bounds and UTF-8 rules already enforced
for AST spans.

### P-03: No fabricated verified status

An artifact cannot transition to `Verified` merely by copying or relabeling metadata.

### P-04: Transformation continuity

A verified compiler transformation must retain a lineage edge to its relevant input.

### P-05: Explicit loss

If a transformation intentionally discards provenance, the loss must be explicit and
observable to the receiving contract.

### P-06: Namespace separation

Provenance identifiers cannot substitute for runtime authority identifiers.

### P-07: No authority escalation

Adding provenance metadata must never grant a capability, approval, or host authority.

### P-08: Deterministic identity where required

Equivalent deterministic compiler transformations should not require arbitrary identity
generation merely to preserve lineage.

## 10. Adversarial requirements

The implementation stage must include negative tests for:

1. cross-context provenance reuse;
2. invalid source spans;
3. forged `Verified` provenance;
4. provenance dropped during semantic lowering;
5. provenance dropped during Cognitive IR lowering;
6. lineage pointing to an unrelated source node;
7. provenance identifier used as a capability identifier;
8. duplicate or ambiguous provenance identity within one context;
9. intentional provenance loss without an explicit loss record.

Where mutable state is introduced, rejection must occur before mutation and leave the
provenance structure unchanged.

## 11. Reference-model testing

If the first implementation introduces a provenance graph or registry with mutable
state, generated adversarial testing should follow the existing R79 pattern:

- deterministic seeds;
- independent test-only reference model;
- generated accepted and rejected operations;
- complete-state equality after rejected operations;
- explicit cross-context and stale-reference cases.

The reference model must remain test-only and must not become a production API.

## 12. Runtime boundary

This stage does not make provenance a runtime security mechanism.

A runtime audit record may reference the Cognitive IR program-root provenance through an explicit coordinator binding, but:

- provenance cannot authenticate a host;
- provenance cannot authorize a capability;
- provenance cannot prove that a host effect occurred;
- an audit record cannot be considered authoritative merely because it contains a
  provenance identifier.

Authoritative runtime events require the trusted Kernel/runtime boundary.

## 13. Proposed implementation sequence

### P0 — Contract and types — implemented and locally verified

The initial primitive layer is present in `src/provenance.rs` and exported from the
crate root. It currently provides:

- `ProvenanceContextId` and context-scoped `ProvenanceId`;
- `ProvenanceOrigin` anchored to the existing `Span` type;
- directed `LineageEdge` and the initial `LineageRelation` vocabulary;
- opaque `ProvenanceTrust` with public `Asserted` and `Unknown` construction and
  non-public `Verified` / `Derived` classifications;
- context mismatch rejection for node origins and lineage edges.

No parser grammar changes were made. The local maintainer verification at the P0
checkpoint passed formatting, compilation, all 221 tests, and Clippy with warnings
denied.

### P1 — AST/validated integration — P1.1 and P1.2 implemented and locally verified

`ValidatedProgram` owns an immutable `AstProvenanceIndex` sidecar. P1.1 established
the program root and top-level declaration records. P1.2 extends the same sidecar to
every source-bearing AST node currently represented by the borrowed AST, including
declarations, parameters, generic type references, intent members, goals, goal members,
effects, uncertainty, governance, blocks, statements, annotations, and expressions.
IDs are assigned in deterministic preorder within a fresh process-unique compiler
context; each origin reuses the existing AST span. The index is constructed only after
the existing structural and source-provenance checks succeed. Compiler-minted trust
remains `Asserted`, not `Verified`.

The context allocator uses a monotonic atomic counter solely to mint distinct
in-process identity labels; it carries no authority and is not a security credential.
The public numeric context constructor remains an explicit caller-assigned label.

P1.2 adds recursive-index integrity coverage proving contiguous context-scoped IDs,
deterministic preorder, nested-node coverage, and immutable record lookup. Semantic
and Cognitive IR propagation are not implemented by this checkpoint.

### P2 — Semantic preservation — implemented and locally verified

P2 carries provenance through `VerifiedProgram -> SemanticProgram`. The normalized
semantic program retains the validated AST provenance records for the program root,
callables, parameters and return types, intents, goals and goal members, effects,
uncertainty, governance, text members, and expressions. The implementation reuses the
immutable P1.2 sidecar rather than minting a second identity space.

Focused tests cover representative callable and cognitive constructs, provenance kinds,
source spans, and context ownership.

Local verification is **VERIFIED** on published checkpoint `f6aaf32`. The maintainer
reported the focused semantic provenance tests and repository gates passing, including
formatting, `cargo check --all-targets`, `cargo test --all-targets`, Clippy with warnings
denied, and `git diff --check`. The full suite reported **224 tests passed and 0 failed**.
The working tree retained only the untracked local `Cargo.lock`.

### P3 — Cognitive IR preservation — implemented and locally verified

P3 carries the semantic program-root `AstProvenanceRecord` into `CognitiveIrProgram`.
The IR field is an exact copy of the record already held by `SemanticProgram`; it
preserves the existing context, origin, identity, and trust classification without
minting a second identity space or upgrading trust.

Local verification is **VERIFIED** on published checkpoint `d239955`. The maintainer
reported the focused Cognitive IR tests (**3 passed**), formatting, `cargo check
--all-targets`, the full test suite (**224 passed, 0 failed**), Clippy with warnings
denied, and `git diff --check` passing. The Clippy-only correction at `d239955`
replaced an unnecessary clone of the `Copy` provenance record; no behavior changed.

The current Cognitive IR is a thin provider-neutral wrapper around `SemanticProgram`;
it does not yet define a separate per-node IR graph or perform semantic-node
transformation. Therefore adding duplicate provenance fields to individual semantic
constructs inside the wrapper would add redundant state without preserving any new
lineage. Per-node provenance propagation is deferred until a concrete IR node model
or transformation boundary exists. At that point, each derived IR node must define
its source relationship explicitly and must not imply that source provenance proves
execution, truth, or authority.

### P4 — Adversarial hardening

#### P4.1/P4.2 — Index-bound lineage validation

`AstProvenanceIndex::validate_edge` validates both endpoints of a `LineageEdge`
against the immutable index that is asked to resolve it. It rejects endpoint context
mismatches and same-context IDs that do not resolve to an indexed record. The
constructor `LineageEdge::new` remains a lightweight context-consistency check; it
does not claim that either endpoint exists. Validation is read-only and reports
whether the source or target endpoint is unknown.

Regression tests cover a valid same-index edge, fabricated source and target IDs,
a reference from another compilation, and index equality after a rejected check.
These changes do not authenticate caller-created numeric context labels and do not
turn provenance into a security credential. P4.1/P4.2 are locally verified; the
maintainer's checkpoint-specific gate report is recorded in
`docs/IMPLEMENTATION_STATUS.md`.

#### P4.3 — Trust and origin construction boundaries

Public callers can construct only `Asserted` or `Unknown` trust. The opaque
`ProvenanceTrust` representation has no public constructor for `Verified` or
`Derived`. `ProvenanceOrigin::new` accepts a caller-described context label and
span; `ProvenanceNode::new` checks only that the identity and origin context labels
match. Neither operation validates source bounds, authenticates a context label, or
establishes membership in a compiler-owned index.

A regression test deliberately constructs an out-of-range caller origin and confirms
that it remains descriptive metadata: it does not resolve in a compiler-created
`AstProvenanceIndex` and does not acquire a stronger trust level. Compiler-owned
records remain the authority for validated AST provenance membership.

#### P4.4 — Semantic lowering source-span mapping

`SemanticProgram::from_verified` carries records from the existing immutable AST
index by artifact kind and source span. It does not mint new provenance identities.
Semantic expressions retain their AST span and obtain their source slice through
checked `str::get`; the validated-program boundary is responsible for source-span
invariants before this lowering runs.

Regression coverage checks that lowered semantic records resolve by their original
IDs in the owning index, retain the expected artifact kinds and spans, and that
expression source slices equal the corresponding source ranges. The fixture-level
uniqueness assertion is supplemented by the P4.5 validated-index invariant below.

#### P4.5 — Lookup-key uniqueness and source-slice failure

The provenance index now checks for duplicate `(artifact kind, complete source span)`
keys before a `ValidatedProgram` is constructed. A duplicate is reported as a
structural invariant error (`DuplicateProvenanceLookupKey`), so semantic lowering's
kind/span lookup is unambiguous for every accepted validated program. The focused
unit test constructs a duplicate-key index fixture with distinct provenance IDs and
confirms the duplicate is detected.

Semantic expression lowering no longer replaces an invalid source slice with an
empty string. It explicitly fails on violation of the validated-source-span invariant.
This is a defensive invariant assertion, not a recoverable user-input path: malformed
spans should already have been rejected before semantic lowering.

P4.5 is locally verified; the exact checkpoint-specific test and repository-gate
report is recorded in `docs/IMPLEMENTATION_STATUS.md`.

Do not add transformation lineage edges until transformation ownership and relation
semantics are explicit. Runtime audit integration is tracked in the separate R-A
stages and does not change provenance's non-authoritative trust boundary.

R-A9's state-backed audit reference validator is implemented and locally verified
on 2026-12-02. The maintainer's feature-branch run passed formatting, all 262 tests,
all-target checking, Clippy with warnings denied, and `git diff --check`. This
validation remains observational: it checks retained runtime references and
relationships but does not authenticate provenance, prove external effects, or
establish host trust. The detailed checkpoint and test counts are recorded in
`docs/IMPLEMENTATION_STATUS.md`.

## 14. Explicit non-goals

This architecture does not yet define:

- persistent provenance databases;
- distributed provenance;
- cryptographic source attestation;
- model-generated evidence verification;
- truth scoring;
- general uncertainty propagation;
- durable runtime audit storage;
- host-effect authorization;
- capability issuance;
- autonomous adaptation.

Those require separate contracts and trust-boundary analysis.

## 15. Definition of done for the first implementation

The first implementation is complete only when:

- provenance types have explicit ownership and lifetime rules;
- source origins are anchored to existing `Span` invariants;
- context isolation is enforced;
- verified provenance cannot be forged through public construction;
- provenance survives the intended compiler lowering stages;
- intentional loss is explicit;
- provenance identifiers cannot cross into capability authority APIs;
- positive and negative tests cover the contract;
- generated adversarial tests are added where mutable state warrants them;
- `cargo fmt --all -- --check`, targeted tests, `cargo check --all-targets`,
  `cargo test --all-targets`, and clippy are run at the appropriate checkpoints;
- documentation states exactly what is implemented and what remains unverified.

## 16. Relationship to Cognitive Integrity Architecture

This document is the first concrete implementation contract under the broader
Cognitive Integrity Architecture.

The broader architecture defines the separation between provenance, epistemic state,
governance, capability authority, and execution. This document narrows that architecture
to the first implementable slice: provenance lineage and preservation.

No proposed provenance feature should be interpreted as implementing the later stages
of evidence propagation, intent-to-action governance, deterministic/exploratory
admission, or controlled adaptation.


## R-A10 — Coordinator-retained audit event validation

The runtime coordinator now exposes an additional read-only validation layer that composes R-A9 state-backed reference validation with exact event membership in the coordinator's retained audit log. This distinguishes a genuine retained event from a fabricated event that merely references existing invocation/capability records.

Exact membership is a consistency check against the current in-memory log, not a cryptographic or tamper-resistant integrity guarantee. It does not add persistence, stable event identifiers, host authentication, provenance authenticity, or external-effect proof. Local verification was completed on 2026-12-02: focused runtime tests (49) and audit tests (12), `cargo check --all-targets`, the full suite (262 passed: 139 library and 123 integration), Clippy with `-D warnings`, and `git diff --check` passed at the implementation checkpoint. After final formatting-only commit `877011e`, the maintainer confirmed `cargo fmt --all -- --check` passed and the branch was synchronized. The only untracked item was local `Cargo.lock`, preserved and not committed. This is local verification, not a cryptographic integrity guarantee, CI claim, or independent security review.


## R-A11 — Lifecycle audit event/state compatibility

The state-backed audit validator now rejects invocation lifecycle events that are impossible given the invocation's retained monotonic state. It still accepts valid historical prefix events after later transitions (for example, a retained `InvocationPrepared` event for an invocation that has since returned). Impossible pairs produce `InvocationStateMismatch` with the invocation, event kind, and actual state.

This is a read-only consistency check, not proof that an event was emitted; R-A10 exact retained-log membership remains the separate check for that property. Capability-event validation is unchanged where current ownership/state cannot reconstruct historical facts. **R-A11 is VERIFIED LOCALLY** at feature-branch checkpoint `b82cefddcf7fa2622389b93e815a6e0aac043185`. On 2026-12-02, the maintainer reported `cargo fmt --all -- --check`, 50 runtime tests, 12 audit tests, `cargo check --all-targets`, all 250 tests (140 library and 110 integration), Clippy with `-D warnings`, and `git diff --check` passing. The full test/check/Clippy/diff gates were run before the final formatting-only commit; formatting passed after that commit was pulled. The only untracked item was local `Cargo.lock`, preserved and not committed. This is local verification, not a CI claim or independent security review. No authority, provenance-authenticity, host-trust, persistence, or external-effect guarantee is added.


## R-A12 — Capability audit event/state compatibility

**Status: VERIFIED LOCALLY — feature-branch checkpoint `ff2587812391fb6b6a8e1bb67a9368269209450b` (2026-12-02).** The maintainer confirmed `cargo fmt --all -- --check` and `git diff --check` pass after the final formatting-only correction. Against the same R-A12 logic immediately before that correction, the maintainer reported 52 runtime tests and 12 audit tests passing, `cargo check --all-targets` passing, all 264 tests passing (142 library and 122 integration), and Clippy with `-D warnings` passing. The final correction changed only one brace indentation; the commit diff was inspected and contained no logic changes. The branch is synchronized; the only untracked item is local `Cargo.lock`, preserved and not committed. This is local verification, not CI success, independent security review, cryptographic integrity, or production-readiness certification.

The state-backed audit validator now checks capability-event invocation states against the coordinator's monotonic lifecycle. `CapabilityGranted`, `CapabilityTransferStarted`, and `CapabilityConsumed` require an invocation that has reached `Executing`; later `Returned` or `Abandoned` states remain compatible with these historical events. `CapabilityTransferReturned` requires `Returned`, and `CapabilityTransferAbandoned` requires `Abandoned`. This rejects impossible fabricated event/state pairs without rejecting valid historical prefixes.

A table-driven regression test covers all ten audit event kinds against all five invocation states. A coordinator-level adversarial test uses an existing capability reference to verify that fabricated grant events for `Prepared` and `Committed` invocations are rejected and that registry version, capability-ledger version, and retained audit history remain unchanged.

This remains a read-only consistency check. It does not prove exact event emission (R-A10 remains the separate retained-log membership check), authenticate provenance, establish host trust, prove external effects, or add persistence or tamper resistance. Local formatting, test, check, Clippy, and diff verification passed as recorded in the R-A12 checkpoint above.

## R-A13 — Capability grant origin binding

**Status: VERIFIED LOCALLY — feature-branch checkpoint `1cd7f6507ef4098548431f5fa0c860655006d90f` (2026-12-02).**

State-backed validation of `CapabilityGranted` checks that the event is associated with the capability's original grant owner rather than any executing invocation that happens to reference the same existing capability. When no transfer history exists, the retained capability owner identifies the original owner. Once transfers exist, the earliest transfer record for that capability retains the original source invocation and owner; this remains authoritative across returned transfers and later independent re-transfers. A mismatch returns `CapabilityGrantOwnerMismatch`.

The adversarial test covers both a capability with no transfer history and one transferred from its original owner to a child, returned, and transferred again to a second child. Original grant events remain valid; fabricated grant events attributed to the second child are rejected without changing registry version, ledger version, or retained audit history.

This is read-only consistency validation based on retained in-memory records. It does not add persistent provenance, host authentication, cryptographic integrity, external-effect proof, or capability authority.

### Local verification — 2026-12-02

The maintainer verified the implementation on the feature branch:
- `cargo fmt --all -- --check` — PASS.
- `cargo test engine::runtime::tests --lib` — **53 passed, 0 failed**.
- `cargo test --all-targets` — **265 passed, 0 failed** (143 library tests and 122 integration tests).
- `git diff --check` — PASS.
- Working tree synchronized with origin; only the untracked local `Cargo.lock` remained and was preserved.

The full suite includes the audit unit tests (12 passed). The earlier R-A13 implementation run also passed `cargo check --all-targets` and Clippy with warnings denied; the final changes after that run corrected test assertion placement and formatting only. No CI success or independent security review is claimed.

## R-A14 — Transfer endpoint owner binding

**Status: VERIFIED LOCALLY — feature-branch checkpoint `c29a4f8b6ed09181cc3fd7534c01446943968033` (2026-12-02).**

State-backed audit validation now cross-checks both invocation endpoints retained by every referenced capability transfer against the immutable owner identities in the coordinator registry. This applies to transfer-start, transfer-return, transfer-abandon, consumed-in-transit, and the earliest transfer used to reconstruct a capability's original grant owner. A mismatch returns `TransferOwnerMismatch` identifying the transfer and inconsistent invocation. Missing endpoint invocations are rejected as `UnknownInvocation`.

The capability ledger already validates internal transfer lineage and owner continuity, but it does not own the invocation registry and therefore cannot independently establish that each retained source/destination owner ID matches the corresponding registry invocation. R-A14 adds this cross-domain consistency check at the coordinator boundary without changing transfer authority, capability lifecycle, or ledger mutation behavior.

Adversarial tests deliberately corrupt a retained source owner and a retained destination owner, then verify that state-backed validation rejects the corresponding transfer events without changing audit history or registry/ledger versions. These tests exercise an internally inconsistent retained-state boundary; they do not imply that public callers can mutate these private records.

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

The full tests, check, and Clippy gates were run against the R-A14 implementation before the final formatting-only commits. The maintainer then pulled the formatting-only commits and confirmed formatting and diff checks passed. This is local verification, not CI success, independent security review, cryptographic integrity, host authentication, persistence, external-effect proof, or production-readiness certification.



## R-A15 — Consumed-in-transit audit reference completeness

**Status: VERIFIED LOCALLY — feature-branch checkpoint `8506c82542ad9ef5613059ee49cefad0fce6a63b` (2026-12-02).**

The state-backed audit validator rejects a `CapabilityConsumed` event that omits its transfer reference when retained ledger history shows that the named invocation was the destination of a consumed transfer for that capability. Direct consumption remains valid without a transfer reference, including the tested no-transfer-history case. The additive error is `MissingConsumedTransferReference { invocation, capability }`.

The check is read-only and uses retained transfer history; it does not alter event shape, capability authority, ledger state, or the separate exact-membership check in R-A10. The regression test consumes a capability while it is in transit, confirms the genuine event validates, then constructs an otherwise state-consistent event with the transfer omitted and verifies rejection without changes to audit history or registry/ledger versions.

Local test/check/Clippy gates passed on the implementation before the final formatting-only change: 56 runtime tests, 12 audit tests, 146 library tests and 123 integration tests (269 total), `cargo check --all-targets`, `cargo clippy --all-targets --all-features -- -D warnings`, and `git diff --check`. The initial format check identified one layout-only difference, corrected in `10f455f`; final `cargo fmt --all -- --check` confirmation remains pending. No CI or independent security-review success is claimed.


## R-A16 — Exact bound program-provenance identity

**Status: VERIFIED LOCALLY — feature-branch checkpoint `c20130d98dc932d1dacccadcc472ca5f4d9e0e16` (2026-12-02).**

A coordinator bound to a `CognitiveIrProgram` now requires audit events to carry the exact provenance root captured by that binding. Context equality alone is insufficient: a different provenance ID in the same context, or a missing provenance reference, returns `ProgramProvenanceMismatch { expected, actual }`. Both `RuntimeProgramBinding::validate_event` and coordinator state-backed validation enforce the exact root. Unbound coordinators retain the existing no-provenance behavior.

Regression tests cover same-context alternate identity and missing provenance. Coordinator-level rejection leaves the audit log and registry/ledger versions unchanged. This is an exact association check, not provenance authentication, semantic attribution proof, host trust, or external-effect proof.

Local verification on 2026-12-02:
- `cargo fmt --all -- --check` — PASS.
- `git diff --check` — PASS.
- `cargo test --all-targets` — **275 passed, 0 failed** (148 library tests and 123 integration tests).
- `cargo check --all-targets` — PASS.
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS.
- Branch synchronized with origin; only the preserved untracked local `Cargo.lock` remains.

No CI success, independent security review, cryptographic integrity, host authentication, persistence, external-effect proof, or production-readiness certification is claimed.


## R-A17 — Transfer-start lifecycle-state binding

R-A17 closes a state-backed audit validation gap for `CapabilityTransferStarted`. A transfer-start event is now required to reference a retained capability transfer whose lifecycle state is `Active`. The validator already checked the transfer's capability, source invocation, and cross-domain endpoint ownership; R-A17 adds the missing lifecycle-state constraint.

A fabricated start event that points at an existing transfer already in `Returned`, `Abandoned`, or `Consumed` state is rejected with `RuntimeAuditError::TransferStateMismatch`. The validation remains observational and read-only: rejected events do not mutate the audit log, invocation registry version, or capability-ledger version.

The regression coverage uses a real transfer that is returned before constructing the fabricated start event, thereby exercising the distinction between a valid historical transfer-start event and an impossible current-state pairing.

**Local verification:** **VERIFIED LOCALLY** on `6ed228f8b7e9b1e557e8a88cdf6a8fbe646721df` (2026-12-02). The maintainer reported 58 runtime tests passed, 149 library + 123 integration tests for the full suite (275 passed, 0 failed), `cargo check --all-targets` PASS, Clippy with warnings denied PASS, `cargo fmt --all -- --check` PASS after a rustfmt-only correction, and `git diff --check` PASS. The branch was synchronized with origin and only the intentionally preserved local `Cargo.lock` remained untracked.

R-A17 does not establish provenance authenticity, host authentication, cryptographic integrity, durable persistence, external-effect proof, or production readiness.


## R-A18 — Parent transfer lifecycle-state binding

R-A18 strengthens the state-backed audit boundary for `CapabilityTransferStarted`. The validator already required the referenced child transfer to be `Active`; R-A18 additionally requires an existing `parent_transfer`, when present, to be `CapabilityTransferState::Active`. A missing retained parent is rejected as `UnknownTransfer`, and a retained parent in `Returned`, `Abandoned`, or `Consumed` state is rejected with `TransferStateMismatch`.

The regression test deliberately constructs a nested transfer chain and corrupts the retained parent transfer to a terminal state through a private `#[cfg(test)] pub(super)` ledger seam. It then validates a fabricated child `CapabilityTransferStarted` event and asserts rejection without mutation of audit history, registry version, or capability-ledger version. The seam exists only to exercise an impossible-but-auditable retained-state corruption and is absent from non-test builds.

**Local verification:** **VERIFIED LOCALLY** on `ffc898d7b6e3c5430d3975f733560808d6b7c1fc` (2026-12-02). The maintainer reported 59 runtime tests passed; the full suite passed **275 tests, 0 failed** (150 library, 125 integration, 0 binary); `cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo clippy --all-targets --all-features -- -D warnings`, and `git diff --check` all passed. The full test/check gates ran before the final behavior-preserving Clippy correction; the final formatting, diff, and Clippy gates passed afterward. Only the intentionally preserved untracked local `Cargo.lock` remained.

R-A18 is an audit-consistency invariant, not an authorization rule, provenance-authentication mechanism, host-trust guarantee, cryptographic integrity mechanism, persistence guarantee, or proof of external effects.


## R-A19 checkpoint — parent transfer return chronology

**Published branch:** `r79-adversarial-ledger-identity`.

R-A19 adds an audit-boundary check for the parent/child chronology relationship of retained capability transfers. For a `CapabilityTransferReturned` event whose transfer has a returned parent, the child transfer's `returned_at` must be strictly earlier than the parent's. This mirrors the existing ledger structural ordering invariant at the read-only audit-validation boundary rather than relying solely on the ledger's structural validator.

The implementation returns `ChildReturnedAfterParent` for an incompatible ordering and fails closed with `TransferStateMismatch` when required return chronology is absent. The regression test uses a private `#[cfg(test)] pub(super)` seam to create an impossible retained-state ordering, then confirms the fabricated audit event is rejected without mutating audit history or registry/ledger versions.

**Checkpoint:** `b215442d6ebe3fc0c77a7e47b9896491394cc661` (2026-12-02). The final checkpoint is formatting-only after the R-A19 behavior and Clippy correction. The maintainer's R-A19 implementation gates reported 60 runtime tests, 151 library + 125 integration tests (276 total), `cargo check --all-targets`, Clippy with warnings denied, and `git diff --check` passing.


## R-A20 — Terminal child transfer parent-state binding

R-A20 extends the read-only state-backed audit relationship checks to terminal child transfer events. For `CapabilityTransferReturned` and `CapabilityTransferAbandoned`, if the referenced transfer has a parent and that parent is `CapabilityTransferState::Consumed`, validation rejects the event with `InvalidTerminalParentState`. The check is separate from the transfer's own terminal-state check and does not change capability ownership or lifecycle transitions.

The regression test covers both returned and abandoned events. It uses separate coordinators so each event's invocation lifecycle is valid, then deliberately corrupts the retained parent transfer to `Consumed` using the private `#[cfg(test)] pub(super)` seam. Both events are rejected without mutation of audit history, registry version, or capability-ledger version. The seam is not present in non-test builds.

**Local verification:** **VERIFIED LOCALLY** on source checkpoint `0f52fbea2c77c1deafbc45912e19b1b3cdf284e2` (2026-12-02). The maintainer reported 61 runtime tests passed; the full suite passed **275 tests, 0 failed** (152 library, 123 integration, 0 binary); `cargo fmt --all -- --check`, `git diff --check`, `cargo check --all-targets`, and `cargo clippy --all-targets --all-features -- -D warnings` passed. The local full-suite result is not a claim of CI success or independent security review.

R-A20 is an audit-consistency invariant only. It does not establish provenance authenticity, host authentication, cryptographic integrity, durable persistence, external-effect proof, or production readiness.

## R-A21 — Transfer ancestry identity at the audit boundary

R-A21 adds independent parent/child transfer identity checks to read-only, state-backed coordinator audit validation. When a retained transfer has a parent, the parent must carry the same capability, its destination invocation must be the child's source invocation, and its destination owner must be the child's source owner. The validator also verifies the parent's invocation-owner bindings. Inconsistent ancestry is rejected with `TransferAncestryMismatch { child, parent }`.

The regression test fabricates an unrelated parent reference through a private test-only ledger seam and confirms rejection without changing audit history, registry version, or capability-ledger version. The seam is excluded from non-test builds. This is an additional audit-boundary consistency check; the ledger's existing structural validation remains in place.

**Local verification:** **VERIFIED LOCALLY** on feature-branch source checkpoint `3f6b2e1f9b9b7e9a93bcb4a879a0d0df496933f6` (2026-12-02). The maintainer reported 62 runtime tests passed and the full suite passed **276 tests, 0 failed** (153 library, 123 integration, 0 binary). Formatting and diff checks passed on the final checkpoint. `cargo check --all-targets` and Clippy with warnings denied passed on the behavior-identical source immediately before the final formatting-only commit. The branch was synchronized with origin, with only the intentionally preserved untracked local `Cargo.lock`.

R-A21 does not establish provenance authenticity, authorization, host authentication, cryptographic integrity, durable persistence, external-effect proof, CI success, independent security review, or production readiness.

## R-A22 — Consumed-transfer ancestry consistency

For state-backed validation of a `CapabilityConsumed` event that references an in-transit transfer, the coordinator now validates the retained transfer's parent relationship as well as the consumed transfer's own identity, destination invocation, state, and endpoint ownership. If a parent exists, it must be retained, identify the same capability, terminate at the consumed transfer's source invocation and owner, and have valid invocation-owner bindings. A missing parent is rejected; a mismatched relationship returns `TransferAncestryMismatch { child, parent }`.

This is a read-only coordinator audit-boundary check. It complements ledger structural validation and the transfer lifecycle ancestry checks; it does not establish provenance authenticity, host trust, authorization, cryptographic integrity, durable persistence, or proof of external effects.

**Local verification:** **VERIFIED LOCALLY** on feature-branch source checkpoint `f28d1de44061da4ff8bc9112a5d121a8ea3132f8` (2026-12-02). The maintainer reported 63 runtime tests passed; the full suite passed **276 tests, 0 failed** (154 library, 122 integration, 0 binary); formatting, diff, all-target check, and Clippy with warnings denied all passed. The branch was synchronized with origin, with only the intentionally preserved untracked local `Cargo.lock`. This is not a claim of CI success or independent security review.


## R-A23 — Consumed-transfer parent lifecycle consistency

R-A23 extends the capability ledger's read-only structural validation to the parent lifecycle state of a consumed child transfer. If a `Consumed` transfer retains a parent, that parent may be `Active` or `Consumed`, but it must not be `Returned` or `Abandoned`. A consumed descendant beneath a returned or abandoned parent contradicts the runtime's descendant-first termination/consumption model. Invalid or missing ancestry is rejected with `InvalidTerminationAncestry`.

The regression test constructs a nested transfer chain, consumes the child transfer, then independently corrupts the parent to `Returned` and `Abandoned` using a private test-only seam. Both corrupted structures are rejected, and the test confirms no ledger-version or transfer-state mutation during validation. The seam is excluded from non-test builds.

**Local verification:** **VERIFIED LOCALLY** on final feature-branch checkpoint `6db66d7dc5a644ffb56b4bf4b3cdaba1cb5504a5` (2026-12-02). The behavior implementation passed the focused regression test, all 30 capability-runtime unit tests, `cargo check --all-targets`, Clippy with warnings denied, and the full suite (**278 passed, 0 failed**: 156 library, 123 integration, 0 binary). A subsequent formatting-only correction was pulled and verified with `cargo fmt --all -- --check` and `git diff --check`. This is local verification, not CI success or independent security review.

R-A23 is a ledger structural-consistency invariant. It does not establish provenance authenticity, authorization, host authentication, cryptographic integrity, durable persistence, external-effect proof, or production readiness.


## R-A24 — Invocation ancestry at the runtime audit boundary

R-A24 adds a read-only retained-state consistency check to coordinator audit validation. Matching source and destination owner bindings are not sufficient if the invocation registry's retained parent relationship no longer places the source invocation above the destination. The validator now requires source-to-destination invocation ancestry for transfer-start, transfer-return, transfer-abandonment, and consumed-transfer audit events that reference a transfer. A mismatch is rejected with `InvocationAncestryMismatch { source, destination }`.

The normal transfer-creation path already enforces this ancestry relationship. R-A24 validates it again when checking retained state; it does not claim that public callers can rewrite invocation ancestry. The regression constructs a legitimate root/child transfer, reparents the retained child to an unrelated executing root using a private test-only seam, and confirms rejection without mutation of audit history, registry version, or capability-ledger version. The test seam is excluded from non-test builds.

**Local verification:** **VERIFIED LOCALLY** on implementation checkpoint `c2c9ae491b968b89712ab7a4677df6963c6be92e`; formatting-only checkpoint `86a196356d179a733ce527d6227601e46b8b72bd` was subsequently pulled and verified. The maintainer reported the focused regression test and 65 runtime unit tests passing, `cargo check --all-targets`, Clippy with warnings denied, and the full suite (**280 passed, 0 failed**: 157 library, 123 integration, 0 binary). The final formatting and diff checks passed on `86a1963`; the branch was synchronized with origin and only the intentionally preserved untracked `Cargo.lock` remained.

This check is an invocation/transfer consistency invariant only. It does not establish provenance authenticity, authorization, host authentication, cryptographic integrity, durable persistence, external-effect proof, CI success, independent security review, or production readiness.


## R-A25 — Complete retained transfer ancestry

R-A25 extends the runtime audit boundary's invocation-ancestry check from the event's directly referenced transfer to its entire retained parent-transfer chain. For each transfer in the chain, validation checks source/destination invocation ancestry and endpoint owner bindings. Each parent link must preserve capability identity, parent-destination/child-source invocation continuity, and parent-destination/child-source owner continuity. A visited-ID set rejects cyclic retained transfer ancestry; missing parent references fail closed.

This closes a specific retained-state consistency gap left by checking only the descendant transfer's direct invocation relationship. A descendant transfer can be locally ancestry-valid while an earlier ancestor transfer is not. The regression constructs that condition by reparenting the intermediate invocation beneath an unrelated executing root through a private test-only seam. The descendant event is rejected with `InvocationAncestryMismatch`, and audit history plus registry/ledger versions remain unchanged.

The check is read-only and applies to transfer-start, transfer-return, transfer-abandonment, and consumed-transfer audit events that carry a transfer reference. It does not alter normal transfer creation or lifecycle behavior, and it does not imply that public callers can rewrite retained invocation ancestry.

**Local verification:** **VERIFIED LOCALLY** on feature-branch checkpoint `43d338385ec3befcd0915ec8a719246404784c21` (2026-12-02). The maintainer reported the focused R-A25 regression (1 passed), all 66 runtime unit tests, `cargo fmt --all -- --check`, `cargo check --all-targets`, Clippy with warnings denied, `cargo test --all-targets` (**281 passed, 0 failed**: 158 library and 123 integration tests), and `git diff --check` passing. The branch was synchronized with origin; only the intentionally preserved untracked local `Cargo.lock` remained.

This is a bounded runtime audit-consistency invariant. It does not establish provenance authenticity, authorization, host authentication, cryptographic integrity, durable persistence, external-effect proof, CI success, independent security review, or production readiness.


## R-A26 — Lifecycle consistency across the retained transfer ancestry

R-A26 closes a lifecycle-state gap in the read-only coordinator audit check for `CapabilityTransferStarted`. The R-A25 ancestry walk already traversed every retained parent transfer and checked capability identity, invocation continuity, owner continuity, endpoint owner bindings, and invocation ancestry. It did not, however, require ancestor transfers above the directly referenced transfer's parent to remain active.

The validator now receives the audit event kind. For a transfer-start event, each ancestor above the direct parent must be `CapabilityTransferState::Active`. A terminal ancestor is rejected with `InvalidTerminalParentState`. The direct parent continues to use its existing, more specific event-state validation. This added lifecycle requirement is deliberately scoped to transfer-start events; it does not change normal transfer creation or lifecycle behavior. The check is read-only.

The regression creates a four-level invocation chain with three nested transfers, captures a start event for the deepest transfer, and changes the oldest ancestor transfer to `Returned` through a private test-only seam while leaving the direct parent and referenced transfer active. Validation rejects the event and preserves audit history, registry version, and capability-ledger version. The seam is excluded from non-test builds.

**Local verification:** **VERIFIED LOCALLY** on feature-branch production checkpoint `9c1f050f86b2d5625b7c42394b3718fa82b57117` (2026-12-02). The maintainer reported the focused R-A26 regression (1 passed), all 67 runtime unit tests, `cargo fmt --all -- --check`, `cargo check --all-targets`, Clippy with warnings denied, and `git diff --check` passing. The full suite passed **282 tests, 0 failed** (159 library tests, 123 integration tests, 0 binary tests). The branch was synchronized with origin. A local rustfmt-only adjustment to the regression test and the intentionally preserved untracked `Cargo.lock` remained in the working tree.

R-A26 is a bounded audit-consistency invariant. It does not establish provenance authenticity, authorization, host authentication, cryptographic integrity, durable persistence, proof of external effects, CI success, independent security review, or production readiness.


## R-A27 — Invocation registry structural preflight

R-A27 adds complete invocation-registry structural validation at two runtime boundaries that depend on retained invocation ancestry. State-backed coordinator audit validation now rejects a malformed registry before validating event references, returning `InvalidInvocationRegistryStructure`. Capability `transfer_batch()` likewise validates the complete registry before ancestry checks or ledger mutation and maps failure to `RegistryInvariantViolation`.

The motivating edge case is that an ancestry query may reach its requested ancestor and return before examining that ancestor's own malformed parent link. R-A27 therefore does not change the ancestry predicate; it ensures the registry's complete parent graph is validated at the relevant boundaries first. Regression tests cover both the audit-validation and transfer-batch paths and verify rejection without mutation of audit history, registry/ledger versions, or capability availability.

**Local verification:** **VERIFIED LOCALLY** on feature-branch production checkpoint `30ce76ddfa6740dd7ec5e7baf5400529d5272d3c` (2026-12-02). The maintainer reported both focused regressions passing, 69 runtime unit tests passing, `cargo fmt --all -- --check`, `cargo check --all-targets`, Clippy with warnings denied, the full suite (**282 passed, 0 failed**: 161 library, 121 integration, 0 binary), and `git diff --check` passing. The branch was synchronized with origin; a pre-existing local rustfmt-only change and the intentionally preserved untracked `Cargo.lock` remained.

This is a bounded structural-consistency preflight, not a claim of host authentication, provenance authenticity, cryptographic integrity, persistence, external-effect proof, CI success, independent security review, or production readiness.


## R-A28 — Invocation-registry preflight for capability grant and consume

R-A28 extends the complete invocation-registry structural preflight to the two coordinator operations that mutate capability-ledger state through invocation ownership: `grant_capability()` and `consume_capability()`. Both now call `RuntimeInvocationRegistry::validate_structure()` before proceeding. A malformed retained invocation parent graph returns `CapabilityRuntimeError::RegistryInvariantViolation` before capability-ledger mutation.

The finding was reproduced with two private test-only regressions. The grant case corrupted the executing root's parent link to a missing invocation and observed that grant incorrectly succeeded. The consume case granted a capability while the registry was valid, corrupted the root's parent link, and observed that consumption incorrectly succeeded. The tests assert rejection without changes to audit history or registry/ledger versions; they also verify grant does not create an instance and consume leaves the capability Available. These tests model retained-state corruption and do not imply that public callers can rewrite invocation ancestry.

Production fix: `492c3194444b2fe0609ce88efc7aabacaefcd985` (2026-12-02), limited to `src/engine/runtime.rs`.

**Local verification:** **VERIFIED LOCALLY** on the synchronized feature branch. Both focused R-A28 regressions passed; the runtime unit suite passed **71/71**; `cargo check --all-targets` and Clippy with warnings denied passed; `cargo test --all-targets` passed **283 tests** (163 library, 120 integration, 0 binary). After applying the preserved rustfmt-only working-tree changes, `cargo fmt --all -- --check` and `git diff --check` passed. The behavior gates preceded the final formatting-only reconciliation. The local rustfmt-only changes and untracked `Cargo.lock` remain preserved.

R-A28 is a bounded retained-state consistency check. It does not establish authorization beyond existing runtime contracts, host authentication, provenance authenticity, cryptographic integrity, durable persistence, external-effect proof, CI success, independent security review, or production readiness.
