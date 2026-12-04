# R79 Adversarial Runtime Audit

**Status:** Runtime authority regression hardening through R-A31, plus linked SYS-001–SYS-005 front-end findings; maintainer-reported local verification passed at the checkpoints recorded below. Independent external review remains open. The full formatting gate was not run in the latest verification cycle; inherited R-A28-era formatting differences remain a separate limitation.  
**Branch:** `r79-adversarial-ledger-identity`  
**Latest linked front-end checkpoint:** SYS-005 diagnostic implementation `c8028bdfbafd87a2c8d7c1d1fcf5fc2eb47b3a62`, formatting checkpoint `7c327ca3b94d9a338ac159b4e69aa04231c52207`. The runtime-ledger audit history remains on its separately identified R79 checkpoints.  
**Audit scope:** runtime identity, capability ownership, lifecycle transitions, failure atomicity, and trusted-host provisioning.

## Scope

The audit examined:

- `src/engine/runtime.rs`
- `src/engine/capability_runtime.rs`
- `src/engine/identity.rs`
- `src/engine/mod.rs`
- `src/lib.rs`
- `tests/runtime_host_provisioning.rs`

The review was read-only during its inspection phase. Follow-up regression-hardening changes were then made on this feature branch, tested locally, committed, and pushed. No changes to `main` were made.

## Findings

### 1. Identity isolation — no blocking defect found

- Invocation identities are qualified by `RegistryId`.
- Capability-instance and transfer identities are qualified by `LedgerId`.
- Coordinator operations resolve invocation ownership and lifecycle state from the coordinator's registry rather than trusting caller-provided owner identities.
- Cross-ledger capability and transfer identities fail closed at lookup.
- Registry and ledger identity allocation use checked atomic allocation and report exhaustion rather than wrapping.

**Persistence limitation:** registry and ledger identities are process-local. They are not durable identifiers across process restarts. Any future persistent runtime must define durable identity and recovery semantics explicitly rather than treating these counters as persistent identity.

### 2. Capability ownership and ancestry — no blocking defect found

Reviewed paths enforce downward-only transfer through the invocation tree, current-owner checks for onward transfer and consumption, affine consumption, active-transfer ancestry, and descendant-first termination. Return and abandonment restore ownership through the appropriate parent transfer. Abandonment does not allocate or write `returned_at` chronology.

The structural validator cross-checks instance ownership/state against transfer records, parent links, transfer states, and return-sequence uniqueness and continuity.

### 3. Failure atomicity — preflight/commit design and regression evidence

The transfer, consume, return, and abandonment paths validate before their first mutation. Staged termination plans capture ledger versions and transfer snapshots. Coordinator termination additionally validates registry versions and snapshots before committing capability-ledger changes and then changing invocation lifecycle state.

The regression suite covers:

- multi-entry transfer preflight, including rejection of a later invalid entry without mutating an earlier valid entry;
- rejection of consumption under a non-owning executing authority;
- stale capability termination plans;
- stale abandonment plans at coordinator level;
- forged registry and transfer snapshots;
- rejected lifecycle operations preserving versions and relevant state;
- host-provisioning rejection for prepared, committed, foreign-invocation, and wrong-manager cases, including unchanged pre-existing instance and transfer records;
- stale return-plan rejection preserving complete instance and transfer maps and the return-sequence cursor;
- stale abandonment-plan rejection preserving complete instance and transfer maps and the return-sequence cursor.

The existing multi-entry transfer test already proves that rejection of a later invalid request leaves earlier capabilities available and creates no transfer records; it was retained rather than duplicated.

### 4. Trusted-host boundary

`HostProvisionManager` has private fields, no public constructor, and is bound to the registry and ledger created with it. The manager is returned alongside a newly created coordinator as an explicit trusted-host handoff.

Rust visibility cannot protect agents from a trusted host that passes them the coordinator or manager. The future Syntra Kernel must retain these authority-bearing objects within the trusted host boundary and expose narrower policy-controlled interfaces to agents. This is an architectural integration requirement, not a defect that can be solved solely by changing Rust visibility.

## Verification record

The maintainer reported successful local execution of the following gates on the source/test tree committed as `80dab22`, then metadata-amended to `479a366` without changing the committed source or test content:

- `cargo fmt --all -- --check` — PASS
- `git diff --check` — PASS
- `cargo test --test runtime_host_provisioning` — PASS (3 passed, 0 failed)
- `cargo check --all-targets` — PASS
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS
- `cargo test --all-targets` — PASS (**212 passed, 0 failed**)

The reported 212-test total comprised 91 library tests and 121 integration tests. The complete test output was reported by the maintainer in the working session. The final commit amend changed author/committer metadata only; it did not alter the four-file source/test change.

**Verification scope:** these results establish local validation of this R79 source/test checkpoint. They do not establish an independent security review, production readiness, a complete sandbox, durable identity, or permission to execute untrusted programs. GitHub combined commit status had no reported status entries when checked after the push; no CI success is claimed here.

## Generated state-machine and failure-atomicity coverage

The feature branch now includes three deterministic, dependency-free generated regression tests:

- Invocation lifecycle: eight fixed seeds with 256 operations per seed, compared against an independent test-only reference model.
- Capability ownership: eight fixed seeds exercising nested ownership, onward transfer, consumption, return, and abandonment against an independent test-only ownership model.
- Rejected-operation atomicity: eight fixed seeds with 64 operations per seed (512 rejected-operation attempts). Six rejection classes cover non-owner transfer, duplicate batch entries, non-owner consumption, a later invalid destination after an earlier valid batch entry, same-invocation transfer, and an unknown source invocation. Each rejection compares a complete snapshot of ledger version, allocation counters, return-sequence cursor, capability instances, and transfer records, then validates ledger structure.

These are deterministic generated state/sequence tests, not exhaustive model checking or a formal proof. The reference models are test-only and introduce no production APIs or dependencies.

## Latest local verification

At feature-branch commit `f1c430e2022b24b641cb221db58644dd7feb62c0`, the maintainer reported:

- `cargo fmt --all -- --check` — PASS
- `cargo test --lib engine::capability_runtime::tests` — PASS (29 passed, 0 failed) at the immediately preceding source/test commit; the subsequent commit changed formatting only.
- `cargo test --all-targets` — PASS (**213 passed, 0 failed**: 95 library tests and 118 integration tests).
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS.

The working tree was reported clean except for the maintainer's untracked `Cargo.lock`, which remains outside the published branch. No CI success or independent external security review is claimed.

## Remaining work

1. Independently review the state models, generated transition sequences, and runtime authority implementation; deterministic generated tests do not replace independent adversarial review.
2. Keep untrusted program execution disabled until runtime authority, isolation, and host-effect boundaries have been independently reviewed.
3. Define durable identity and recovery only as part of a separately designed persistent-runtime stage.

## Change-control boundary

All work remains on `r79-adversarial-ledger-identity`. Do not modify `main`, merge, or publish a release without separate authorization. Preserve the maintainer's untracked local `Cargo.lock`; it is not part of the published branch checkpoint.


## R-A17 — Transfer-start lifecycle-state binding

**Status: VERIFIED LOCALLY** — checkpoint `6ed228f8b7e9b1e557e8a88cdf6a8fbe646721df` (2026-12-02).

R-A17 strengthens the state-backed audit validator so `CapabilityTransferStarted` is only compatible with a retained transfer in `CapabilityTransferState::Active`. The transfer-start event continues to bind the transfer to its capability, source invocation, and endpoint owners; it now also binds the event to the transfer's active lifecycle state.

### Adversarial coverage

`state_backed_audit_validation_rejects_non_active_transfer_start` creates a valid root/child transfer, returns the child so the transfer becomes `Returned`, then fabricates a `CapabilityTransferStarted` event referencing that retained transfer. Validation rejects it with `TransferStateMismatch { expected: Active, actual: Returned }` and leaves the audit log, registry version, and capability-ledger version unchanged.

This closes the concrete R-A17 audit gap without changing runtime authority or capability-transfer lifecycle semantics.

### Local verification

- `cargo test engine::runtime::tests --lib` — **58 passed, 0 failed**
- `cargo fmt --all -- --check` — **PASS** after the rustfmt-only correction
- `git diff --check` — **PASS**
- `cargo check --all-targets` — **PASS**
- `cargo test --all-targets` — **275 passed, 0 failed** (149 library, 123 integration, 0 binary tests)
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**
- branch synchronized at `6ed228f8b7e9b1e557e8a88cdf6a8fbe646721df`; only local untracked `Cargo.lock` remains

R-A17 is local verification only. It does not establish CI success, independent security review, cryptographic integrity, host authentication, persistence, external-effect proof, or production readiness.


## R-A18 — Parent transfer lifecycle-state binding

**Status: VERIFIED LOCALLY** — checkpoint `ffc898d7b6e3c5430d3975f733560808d6b7c1fc` (2026-12-02).

R-A18 closes a state-backed audit validation gap for `CapabilityTransferStarted`. The validator previously required the referenced transfer itself to be `Active`, but if that transfer had a `parent_transfer`, it did not require the retained parent transfer to also be `Active`. R-A18 now resolves the parent and requires its lifecycle state to be `CapabilityTransferState::Active`.

### Adversarial coverage

`state_backed_audit_validation_rejects_active_child_transfer_with_terminal_parent` creates root, child, and grandchild invocation relationships and nested capability transfers. It deliberately changes the retained parent transfer to `Returned` through a private test-only ledger seam, then fabricates a `CapabilityTransferStarted` event for the still-active child transfer. Validation rejects the event with `TransferStateMismatch { expected: Active, actual: Returned }`. The test also verifies that the audit log, registry version, and capability-ledger version remain unchanged.

The test-only seam is `#[cfg(test)] pub(super)` and is absent from non-test builds. It exists specifically to exercise an internally inconsistent retained ledger state that legitimate runtime lifecycle operations cannot produce; it does not weaken the production capability-ledger API.

### Local verification

- `cargo test engine::runtime::tests --lib` — **59 passed, 0 failed**
- `cargo fmt --all -- --check` — **PASS**
- `git diff --check` — **PASS**
- `cargo check --all-targets` — **PASS**
- `cargo test --all-targets` — **275 passed, 0 failed** (150 library, 125 integration, 0 binary)
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**
- branch synchronized at `ffc898d7b6e3c5430d3975f733560808d6b7c1fc`; only the intentionally preserved untracked local `Cargo.lock` remains

The full test/check gates passed before the final behavior-preserving Clippy correction; the final formatting, diff, and Clippy gates passed afterward. R-A18 is local verification only and does not establish CI success, independent security review, cryptographic integrity, host authentication, persistence, external-effect proof, or production readiness.


## R-A19 — Parent transfer return chronology binding

**Status: VERIFIED LOCALLY** — checkpoint `b215442d6ebe3fc0c77a7e47b9896491394cc661` (2026-12-02).

R-A19 closes a state-backed audit-validation relationship gap for `CapabilityTransferReturned`. The validator already required the referenced transfer to be `Returned`; it now additionally validates the retained parent transfer relationship when a parent exists. If the parent is also `Returned`, the child transfer must have a strictly earlier `returned_at` sequence. Missing chronology fails closed with `TransferStateMismatch`; incompatible ordering returns `ChildReturnedAfterParent`.

### Adversarial coverage

`state_backed_audit_validation_rejects_child_return_after_parent` creates root, child, and grandchild invocation relationships with nested capability transfers. It performs legitimate descendant-first returns, then uses the private test-only ledger seam to set the retained child transfer's return sequence after its returned parent. A fabricated child `CapabilityTransferReturned` event is rejected with `ChildReturnedAfterParent { child, child_returned_at: 3, parent, parent_returned_at: 2 }`. The test also verifies that the audit log, registry version, and capability-ledger version remain unchanged.

This is an audit-consistency check, not a replacement for the capability ledger's structural validation and not an authorization, provenance-authentication, host-trust, persistence, cryptographic-integrity, or external-effect-proof mechanism.

### Local verification

- `cargo test engine::runtime::tests --lib` — **60 passed, 0 failed**
- `cargo fmt --all -- --check` — the reported rustfmt layout difference was corrected in the final formatting-only checkpoint
- `git diff --check` — **PASS**
- `cargo check --all-targets` — **PASS**
- `cargo test --all-targets` — **276 passed, 0 failed** (151 library, 125 integration, 0 binary)
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**
- final formatting-only checkpoint: `b215442d6ebe3fc0c77a7e47b9896491394cc661`

The full behavior/test/check gates ran before the final formatting-only commit; no behavior changed in that final checkpoint. No CI success, independent security review, cryptographic integrity, host authentication, persistence, external-effect proof, or production-readiness certification is claimed.


## R-A20 — Terminal child transfer parent-state binding

R-A20 strengthens state-backed audit validation for terminal child transfer events. A `CapabilityTransferReturned` or `CapabilityTransferAbandoned` event is rejected when its retained parent transfer is `Consumed`, using `InvalidTerminalParentState { child, parent, event, actual }`. This checks a cross-transfer lifecycle relationship at the coordinator audit boundary without changing normal runtime transitions.

### Adversarial coverage

`state_backed_audit_validation_rejects_terminal_transfer_with_consumed_parent` tests returned and abandoned terminal events independently. Each scenario constructs a valid nested invocation/transfer chain, performs the corresponding legitimate child termination, corrupts the retained parent transfer to `Consumed` through the private test-only seam, and validates a fabricated terminal event. Both scenarios assert the exact rejection and verify no changes to the audit log, registry version, or capability-ledger version. The seam is `#[cfg(test)] pub(super)` and absent from non-test builds.

### Local verification

- `cargo test engine::runtime::tests --lib` — **61 passed, 0 failed**
- `cargo fmt --all -- --check` — **PASS**
- `git diff --check` — **PASS**
- `cargo check --all-targets` — **PASS**
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**
- `cargo test --all-targets` — **275 passed, 0 failed** (152 library, 123 integration, 0 binary)
- source checkpoint: `0f52fbea2c77c1deafbc45912e19b1b3cdf284e2`

R-A20 is local verification only. It does not establish CI success, independent security review, cryptographic integrity, host authentication, persistence, external-effect proof, or production readiness.

## R-A21 — Parent transfer identity and owner continuity

R-A21 hardens state-backed audit validation for events referencing a transfer with a parent. Validation now checks all three parent/child identity relationships independently: matching capability identity, parent destination invocation equal to child source invocation, and parent destination owner equal to child source owner. It also validates the parent's invocation-owner bindings. A mismatch returns `TransferAncestryMismatch { child, parent }`.

### Adversarial coverage

`state_backed_audit_validation_rejects_parent_transfer_identity_mismatch` creates a nested transfer plus a separate transfer for an unrelated capability, rewrites the child's parent reference using a private test-only seam, and validates a fabricated `CapabilityTransferStarted` event. It asserts the specific ancestry mismatch error and verifies no mutation to audit history, registry version, or capability-ledger version. The seam is `#[cfg(test)] pub(super)` and is not available in production builds.

### Local verification

- `cargo test engine::runtime::tests --lib` — **62 passed, 0 failed**
- `cargo fmt --all -- --check` — **PASS**
- `git diff --check` — **PASS**
- `cargo check --all-targets` — **PASS**
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**
- `cargo test --all-targets` — **276 passed, 0 failed** (153 library, 123 integration, 0 binary)
- final source checkpoint: `3f6b2e1f9b9b7e9a93bcb4a879a0d0df496933f6`

The full-suite run and formatting/diff checks were performed on the final formatting-only checkpoint. Check and Clippy passed on the behavior-identical source immediately before that formatting-only commit. This is local verification only; no CI success, independent security review, cryptographic integrity, host authentication, persistence, external-effect proof, or production-readiness certification is claimed.

## R-A22 — Consumed-transfer parent identity and owner continuity

R-A22 extends the read-only coordinator audit checks to the `CapabilityConsumed` path when the event references a consumed in-transit transfer. In addition to validating the consumed transfer's capability, destination invocation, lifecycle state, and endpoint owner bindings, validation now resolves and checks its parent transfer when present. The parent must carry the same capability; its destination invocation and owner must match the child's source invocation and owner; and its own invocation-owner bindings must be valid. Missing parents fail closed, while identity/continuity mismatches return `TransferAncestryMismatch { child, parent }`.

### Adversarial coverage

`state_backed_audit_validation_rejects_consumed_transfer_parent_identity_mismatch` constructs a root → child → grandchild invocation chain. It transfers ReadFile through the child, creates an unrelated WriteFile transfer to the child, transfers ReadFile onward, and consumes it in the grandchild. The test then redirects the consumed child's retained parent pointer to the unrelated WriteFile transfer through a private test-only seam. State-backed validation rejects the fabricated `CapabilityConsumed` event with `TransferAncestryMismatch` and verifies audit history, registry version, and capability-ledger version are unchanged. The seam is excluded from non-test builds.

### Local verification

- `cargo test engine::runtime::tests --lib` — **63 passed, 0 failed**
- `cargo fmt --all -- --check` — **PASS**
- `git diff --check` — **PASS**
- `cargo check --all-targets` — **PASS**
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**
- `cargo test --all-targets` — **276 passed, 0 failed** (154 library, 122 integration, 0 binary)
- source checkpoint: `f28d1de44061da4ff8bc9112a5d121a8ea3132f8`

This is local verification only. R-A22 does not establish CI success, independent security review, authorization, provenance authenticity, host authentication, cryptographic integrity, persistence, external-effect proof, or production readiness.


## R-A23 — Consumed child transfer with terminal parent state

**Status: VERIFIED LOCALLY** — final formatting checkpoint `6db66d7dc5a644ffb56b4bf4b3cdaba1cb5504a5` (2026-12-02).

### Finding

The R-A20/R-A22 checks covered terminal-parent relationships at the coordinator audit boundary, but the ledger's own `validate_structure()` path did not reject a `Consumed` child transfer whose retained parent had already become `Returned` or `Abandoned`. Such a retained state conflicts with descendant-first semantics: a child transfer cannot remain consumed beneath a parent transfer that has terminated by return or abandonment.

### Correction

In the `CapabilityTransferState::Consumed` structural-validation branch, when a parent transfer exists, the validator now resolves it and rejects parent states `Returned` and `Abandoned` with `InvalidTerminationAncestry(child_transfer)`. Missing parent references continue to fail closed with the same ancestry error. Parent states `Active` and `Consumed` remain allowed. This is a read-only structural check; it does not change normal runtime transitions or capability authority.

### Adversarial coverage

`consumed_child_transfer_rejects_terminal_parent_state` independently tests both `Returned` and `Abandoned` parent states. Each case builds a root → child → grandchild transfer chain, consumes the child transfer, corrupts the retained parent state through the private test-only seam, and asserts `InvalidTerminationAncestry`. It also confirms the ledger version and transfer states remain unchanged. The seam is excluded from non-test builds.

### Local verification

- focused regression test — **1 passed, 0 failed**;
- `cargo test engine::capability_runtime::tests --lib` — **30 passed, 0 failed**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **278 passed, 0 failed** (156 library, 123 integration, 0 binary);
- `git diff --check` — **PASS**.

The behavior gates passed before the final formatting-only correction. The maintainer pulled checkpoint `6db66d7` and confirmed `cargo fmt --all -- --check` and `git diff --check` passed afterward. The branch was synchronized with origin; only the intentionally preserved untracked `Cargo.lock` remained. No CI success or independent security review is claimed.

R-A23 closes this bounded ledger structural-validation gap only. It does not establish authorization, provenance authenticity, host authentication, cryptographic integrity, durable persistence, external-effect proof, or production readiness.


## R-A24 — Transfer invocation-ancestry validation

**Status: VERIFIED LOCALLY** — implementation checkpoint `c2c9ae491b968b89712ab7a4677df6963c6be92e`; formatting-only checkpoint `86a196356d179a733ce527d6227601e46b8b72bd` (2026-12-02).

### Finding

The retained transfer audit validator checked that source and destination owner IDs matched their invocation records, but did not independently re-check that the source invocation remained an ancestor of the destination. A structurally valid retained registry could therefore be corrupted by reparenting the destination invocation to an unrelated executing root while preserving the endpoint owner bindings. The normal transfer-creation path already rejects non-ancestor endpoints; the gap was in subsequent audit validation of retained state.

### Correction

A new `validate_transfer_invocation_ancestry(&CapabilityTransferRecord)` check uses the invocation registry's `is_ancestor_or_self(source, destination)` relationship. It is applied to `CapabilityTransferStarted`, `CapabilityTransferReturned`, `CapabilityTransferAbandoned`, and `CapabilityConsumed` events that reference a transfer. Invalid ancestry returns `RuntimeAuditError::InvocationAncestryMismatch { source, destination }`. The check is read-only and does not alter transfer creation or lifecycle semantics.

### Adversarial coverage

The regression creates two executing roots, creates a child under the first, and performs a legitimate capability transfer from the first root to that child. It then reparents the retained child record to the unrelated root through a private test-only seam, leaving the registry structurally valid. The captured transfer-start event is rejected with the exact `InvocationAncestryMismatch` error. The test snapshots and verifies no mutation to audit history, registry version, or capability-ledger version. The seam is `#[cfg(test)]` and absent from non-test builds.

### Local verification

- focused invocation-ancestry regression — **1 passed, 0 failed**;
- `cargo test engine::runtime::tests --lib` — **65 passed, 0 failed**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **280 passed, 0 failed** (157 library, 123 integration, 0 binary);
- `git diff --check` — **PASS**;
- after pulling formatting-only checkpoint `86a1963`, `cargo fmt --all -- --check` and `git diff --check` — **PASS**.

The branch was synchronized with origin; only the intentionally preserved untracked local `Cargo.lock` remained. R-A24 is local verification only. It does not establish CI success, independent security review, authorization, provenance authenticity, host authentication, cryptographic integrity, persistence, external-effect proof, or production readiness.


## R-A25 — Complete retained parent-transfer ancestry validation

**Status: VERIFIED LOCALLY** — feature-branch source checkpoint `43d338385ec3befcd0915ec8a719246404784c21` (2026-12-02).

### Finding

R-A24 checked invocation ancestry for the transfer directly referenced by an audit event. Its parent-transfer checks validated immediate identity and owner continuity, but did not validate invocation ancestry for every ancestor transfer in the chain.

Consider a valid chain:

```text
Invocation tree:  A → B → C
Transfers:        T1 A→B; T2 B→C; T2.parent_transfer = T1
```

If retained invocation B is reparented beneath an unrelated executing root U, T1's A→B ancestry becomes invalid while T2's direct B→C ancestry remains valid. Before R-A25, validation of an event for T2 could therefore accept the descendant transfer without discovering the invalid ancestry of T1. This is a retained-state audit-consistency gap, not evidence that public APIs permit arbitrary invocation reparenting.

### Correction

`validate_transfer_invocation_ancestry` now walks the complete `parent_transfer` chain iteratively. At each link it:

1. rejects repeated transfer IDs to prevent cycles;
2. validates source and destination invocation-owner bindings;
3. verifies source-to-destination invocation ancestry;
4. resolves the parent and checks capability identity, invocation continuity, and owner continuity.

Unknown parent references fail closed. The expanded check remains read-only and is used for transfer-start, transfer-return, transfer-abandonment, and consumed-transfer events that reference a transfer.

### Adversarial coverage

`state_backed_audit_validation_rejects_invalid_ancestor_transfer_invocation_ancestry` constructs roots A and U, child B under A, and grandchild C under B, then creates T1 A→B and T2 B→C. It reparents B under U using the private test-only seam. The test confirms T2's direct ancestry remains valid while the ancestor transfer T1's ancestry is invalid. State-backed validation rejects the T2 event with `InvocationAncestryMismatch { source: A, destination: B }`. Audit history, registry version, and capability-ledger version are verified unchanged. The test seam is excluded from non-test builds.

### Local verification

On feature-branch checkpoint `43d338385ec3befcd0915ec8a719246404784c21`, the maintainer reported:

- `cargo fmt --all -- --check` — **PASS**;
- focused R-A25 regression — **1 passed, 0 failed**;
- `cargo test engine::runtime::tests --lib` — **66 passed, 0 failed**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **281 passed, 0 failed** (158 library, 123 integration, 0 binary);
- `git diff --check` — **PASS**.

The branch was synchronized with origin; only the intentionally preserved untracked local `Cargo.lock` remained. This is local verification only, not CI success or independent security review.

R-A25 does not establish authorization, provenance authenticity, host authentication, cryptographic integrity, durable persistence, external-effect proof, or production readiness.


## R-A26 — Terminal state in an ancestor transfer during transfer start

**Status: VERIFIED LOCALLY** — production fix checkpoint `9c1f050f86b2d5625b7c42394b3718fa82b57117` (2026-12-02).

### Finding

R-A25 made coordinator audit validation traverse the complete retained parent-transfer chain and validate identity, ownership, and invocation ancestry at every link. A remaining lifecycle-state gap existed for `CapabilityTransferStarted`: validation checked the referenced transfer and its direct parent, but a higher ancestor could be `Returned` or `Abandoned` while the direct parent and referenced transfer remained `Active`.

This was a retained-state audit-consistency gap. It did not demonstrate that legitimate public runtime operations could produce the corrupted state.

### Regression

`state_backed_audit_validation_rejects_terminal_ancestor_transfer_state` constructs a root → child → grandchild → great-grandchild invocation chain and three nested transfers (T1, T2, T3). It captures the `CapabilityTransferStarted` event for T3, then changes T1 to `Returned` through the private test-only ledger seam while T2 and T3 remain `Active`.

Before the fix, validation incorrectly accepted the event. The regression failed with `Ok(())` instead of the expected `InvalidTerminalParentState`, reproducing the finding. It also snapshots audit history, registry version, and ledger version to verify validation does not mutate them.

### Correction

The ancestry validator now receives the event kind. During validation of `CapabilityTransferStarted`, every ancestor above the direct parent must be `Active`; otherwise it returns `InvalidTerminalParentState` with the referenced child transfer, terminal ancestor transfer, event kind, and actual state. The direct parent continues through the existing event-specific state validation. The production change is confined to `src/engine/runtime.rs` and does not change normal transfer lifecycle transitions.

### Local verification

On production checkpoint `9c1f050f86b2d5625b7c42394b3718fa82b57117`, the maintainer reported:

- focused R-A26 regression — **1 passed, 0 failed**;
- `cargo test engine::runtime::tests --lib` — **67 passed, 0 failed**;
- `cargo fmt --all -- --check` — **PASS**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **282 passed, 0 failed** (159 library, 123 integration, 0 binary);
- `git diff --check` — **PASS**.

The branch was synchronized with origin. The only tracked local modification afterward was the rustfmt-only formatting of the regression test; the intentionally preserved untracked `Cargo.lock` was left untouched. This records local verification only, not CI success or independent security review.

R-A26 does not establish authorization, provenance authenticity, host authentication, cryptographic integrity, durable persistence, proof of external effects, or production readiness.


## R-A27 — Complete invocation-registry structural preflight

**Status: VERIFIED LOCALLY** — production checkpoint `30ce76ddfa6740dd7ec5e7baf5400529d5272d3c` (2026-12-02).

### Finding

The registry's complete structural validator detects malformed parent graphs, but the ancestry predicate can return as soon as it reaches the requested ancestor. If that ancestor's own parent link is missing or cyclic, the predicate may report the requested relationship without examining the malformed remainder of the graph. Before R-A27, neither state-backed audit validation nor `transfer_batch()` independently preflighted the complete registry structure at its boundary.

### Reproduction

Two regressions used a private test-only seam to corrupt a root invocation's parent reference to a missing invocation:

1. Audit validation accepted a transfer event even though `registry.validate_structure()` failed.
2. `transfer_batch()` successfully created a transfer against the malformed registry.

Both tests snapshot audit history and registry/ledger versions; the transfer test also checks capability availability. These failures reproduce a retained-state consistency gap, not a public API for arbitrary ancestry mutation.

### Correction

- `validate_audit_event_state()` now calls `registry.validate_structure()` before validating retained audit-event state and maps failure to `RuntimeAuditError::InvalidInvocationRegistryStructure`.
- `transfer_batch()` now calls the same structural preflight before transfer ancestry checks and maps failure to `CapabilityRuntimeError::RegistryInvariantViolation`.

The change is limited to the two runtime boundaries and the explicit audit error variant. Rejection occurs before state mutation.

### Local verification

- R-A27a audit-validation regression — **1 passed, 0 failed**;
- R-A27b transfer-batch regression — **1 passed, 0 failed**;
- runtime unit tests — **69 passed, 0 failed**;
- `cargo fmt --all -- --check` — **PASS**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **282 passed, 0 failed** (161 library, 121 integration, 0 binary);
- `git diff --check` — **PASS**.

The maintainer reported these checks on the synchronized feature branch at the production checkpoint. The working tree retained a pre-existing rustfmt-only change to `src/engine/runtime.rs` and the intentionally preserved untracked `Cargo.lock`.

R-A27 is a bounded retained-state structural-consistency check. It does not establish authorization beyond existing runtime contracts, host authentication, provenance authenticity, cryptographic integrity, durable persistence, external-effect proof, CI success, independent security review, or production readiness.


## R-A28 — Capability grant and consume require invocation-registry structural preflight

**Status: VERIFIED LOCALLY** — production fix checkpoint `492c3194444b2fe0609ce88efc7aabacaefcd985` (2026-12-02).

### Finding

R-A27 preflighted the complete invocation registry before state-backed audit validation and capability transfer batches. The adversarial boundary review found two further coordinator mutation paths that depended on invocation records without independently validating the complete retained parent graph: `grant_capability()` and `consume_capability()`.

A malformed root parent link could therefore remain undetected while a capability grant or consumption proceeded. This was reproduced through private test-only retained-state corruption; it is not evidence that public APIs expose arbitrary invocation-parent mutation.

### Reproduction

Two tests were added and run before the production correction:

- `grant_capability_rejects_malformed_invocation_registry_without_mutation` corrupts the executing root's parent reference to a missing invocation. The unfixed grant unexpectedly returned a new `CapabilityInstanceId`.
- `consume_capability_rejects_malformed_invocation_registry_without_mutation` grants a capability while the registry is valid, corrupts the root parent reference, then attempts consumption. The unfixed operation unexpectedly returned success.

Both tests snapshot audit history and registry/ledger versions. The grant case also checks capability-instance count; the consume case checks that the capability remains Available. The pre-fix failures confirmed the finding.

### Correction

Both coordinator methods now perform `self.registry.validate_structure()` before proceeding:

- `grant_capability()` preflights before host-provisioning validation and capability grant;
- `consume_capability()` preflights before registry-owner snapshots, transfer resolution, and ledger consumption.

A structural failure maps to `CapabilityRuntimeError::RegistryInvariantViolation`. The production change is confined to `src/engine/runtime.rs` and occurs before mutation.

Production fix: `492c3194444b2fe0609ce88efc7aabacaefcd985`.

### Local verification

The maintainer synchronized the feature branch and reported:

- grant regression — **1 passed, 0 failed**;
- consume regression — **1 passed, 0 failed**;
- runtime unit tests — **71 passed, 0 failed**;
- `cargo check --all-targets` — **PASS**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **283 passed, 0 failed** (163 library, 120 integration, 0 binary);
- after restoring and formatting the preserved local changes, `cargo fmt --all -- --check` — **PASS**;
- `git diff --check` — **PASS**.

The behavior gates were run before the final formatting-only reconciliation; formatting and whitespace gates passed afterward. This is local verification only, not CI success or independent security review.

R-A28 closes this bounded retained-registry consistency gap at capability grant and consume boundaries. It does not establish host authentication, authorization beyond existing runtime contracts, provenance authenticity, cryptographic integrity, durable persistence, external-effect proof, CI success, independent security review, or production readiness.


## R-A29 — Consumed-transfer ancestor lifecycle validation

**Status: VERIFIED LOCALLY; compatibility refined by R-A30.**

The initial R-A29 correction required consumed-transfer parents and higher ancestors to be `Active`. It correctly rejected terminal `Returned` and `Abandoned` ancestry but was too strict for `Consumed`: normal descendant-first invocation termination can consume an ancestor transfer after the descendant's historical `CapabilityConsumed` event. The R-A29 test that expected every `Consumed` parent to be invalid was therefore removed in R-A30. Private test-only state mutation was used to exercise malformed retained-state cases; this is not evidence that public callers can mutate transfer state arbitrarily.

## R-A30 — Historical consumed events after ancestor termination

**Status: VERIFIED LOCALLY on targeted runtime gates** — final checkpoint `9bd5ec438a08059146cdd5b75b0708de1cf73a19`.

### Finding

A legitimate `CapabilityConsumed` event was rejected after ordinary descendant-first invocation termination changed its ancestor transfer to `Consumed`. State-backed validation must distinguish this valid historical state from terminal `Returned` and `Abandoned` ancestry.

### Final behavior

- `CapabilityTransferStarted` continues to require `Active` non-direct ancestors.
- `CapabilityConsumed` accepts `Active` or `Consumed` direct parents and higher ancestors.
- `Returned` and `Abandoned` direct parents and higher ancestors remain rejected.
- Identity, ledger, owner-binding, capability, and invocation-ancestry validation remain unchanged.

This validates compatibility with retained state; it does not prove exact event chronology or causality.

### Regression and verification record

The final regression set covers a legitimate consumed event after ancestor termination, plus rejection of both `Returned` and `Abandoned` direct parents and higher ancestors. The maintainer reported all three focused tests passing, `cargo test --lib engine::runtime::tests` at **73 passed, 0 failed**, Clippy with `-D warnings` passing, and `git diff --check` passing. Commit `9bd5ec4` changes formatting only after the behavior verification. The full `cargo fmt --check` still reports inherited R-A28-era differences outside the R-A30 tests. That R-A30 checkpoint predates the later SYS-001/SYS-003 all-target runs; this historical statement is scoped to R-A30 only and does not describe the latest branch verification.

## Current control boundary

The branch remains `r79-adversarial-ledger-identity`; `main` has not been changed. Keep untrusted execution disabled. Independent external review, durable identity/recovery design, trusted-host bootstrap and audited host-effect adapter contracts remain open.


## R-A31 — Sequential child-transfer reuse under an active parent

**Status: VERIFIED LOCALLY — production fix and full test/check/Clippy gates passed at `9f3018ee2d4f07d2990c3aa6a80c694b31736453` (2026-12-04).**

### Suspected invariant gap

A capability can be transferred from an invocation to a descendant, returned or abandoned by that descendant, and then transferred again by the still-executing source invocation. `RuntimeCoordinator::transfer_batch()` and `CapabilityLedger::transfer_batch()` do not prohibit a second sequential child transfer under the same still-active parent transfer; duplicate detection applies only within one batch.

However, `CapabilityLedger::validate_structure()` validates each historical `Returned` or `Abandoned` child against the *current* capability instance state. When its parent transfer is still `Active`, it requires the instance to be exactly `InTransit { transfer: parent_id }`. A subsequent legitimate child transfer changes the instance to `InTransit { transfer: newer_child_id }`, so the earlier terminal child record appears to invalidate the ledger. The transfer path's post-mutation `debug_assert!(validate_structure().is_ok())` is therefore expected to fail in debug builds; later ledger operations are expected to reject the retained state in release builds.

Relevant source: `src/engine/capability_runtime.rs` — `transfer_batch()` and `validate_structure()` branches for `Returned` and `Abandoned` transfers; `src/engine/runtime.rs` — coordinator transfer boundary. The initial source review found no dedicated regression; the two R-A31 regressions were subsequently added and reproduced the defect.

### Required reproduction

Two test-only regressions were added and run locally:
1. `sequential_child_transfer_after_return_preserves_ledger_structure`;
2. `sequential_child_transfer_after_abandonment_preserves_ledger_structure`.

Both failed at the post-mutation debug assertion in `CapabilityLedger::transfer_batch()`, confirming the defect. The maintainer approved sequential reuse for both Returned and Abandoned children under an Active parent.

The production fix changes the Returned/Abandoned historical-record checks: when their parent remains Active, the current capability state must still descend from that parent, but it need not remain directly attached to that parent. The current in-transit leaf must be an Active transfer for the same capability with matching destination ownership; a consumed instance must have a consumed descendant under that parent. Historical terminal siblings remain independently valid.

The fix is committed on R79 and was verified locally. The maintainer reported both targeted regressions passing, all 75 runtime tests passing, all 30 capability-runtime tests passing, `cargo check --all-targets`, Clippy with all targets/features and `-D warnings`, and `cargo test --all-targets` (167 library tests plus every integration-test group; zero failures). `git diff --check` passed and the branch was synchronized with origin; only the intentionally preserved untracked local `Cargo.lock` remained. The full `cargo fmt --check` gate was not run in this verification cycle; the previously documented inherited R-A28 formatting differences remain a separate formatting limitation. No untrusted execution is enabled. This is maintainer-reported local verification, not CI success or independent security review.


## SYS-001 — Bounded recursive front-end processing

**Status: VERIFIED LOCALLY** — implementation and regression checkpoint `86238a9e837f0114415c2e8e087bb6502c3fc26a` (2026-12-04).

### Finding and risk

The initial source audit found unbounded recursive processing across parsing, AST structural validation, source-provenance validation/indexing, and semantic verification. A test-only reproduction caused a stack-overflow abort, confirming that sufficiently deep input could terminate the process rather than return a controlled error.

### Implemented boundary

- One shared `MAX_AST_NESTING_DEPTH = 64` contract is used across parser and AST preflight boundaries.
- Recursive-descent parsing tracks nesting and returns a deterministic parse diagnostic rather than continuing beyond the budget. Unary prefixes are parsed iteratively.
- Both ordinary and recovering parser entry points report excessive nesting.
- A shared iterative, heap-backed AST traversal preflights recursive type, block, and expression syntax before recursive structural/source-provenance validation and provenance indexing.
- The legacy public raw-AST `SemanticVerifier::verify_program(&Program)` path independently performs the same preflight before recursive semantic verification.
- Excessive nesting produces stable diagnostic code `SYN1003`; it is rejected rather than truncated or silently accepted.

### Regression coverage

The `tests/depth_limits.rs` suite contains 14 tests covering:

- the accepted 64-level boundary and rejection immediately above it;
- excessive unary expressions, generic types, nested blocks, call arguments, self-modification patches, and mixed nesting;
- deep left-associative binary AST construction;
- both parser entry points, including recovery mode;
- caller-constructed expression, type, and block ASTs;
- the legacy raw-AST semantic-verifier entry point.

### Local verification

The maintainer reported on the synchronized branch at `86238a9`:

- `cargo test --test depth_limits` — **14 passed, 0 failed**;
- `cargo clippy --all-targets --all-features -- -D warnings` — **PASS**;
- `cargo test --all-targets` — **305 passed, 0 failed** (168 library tests and 137 integration tests across all integration targets);
- `cargo check --all-targets` — **PASS** on the immediately preceding implementation/test checkpoint, before the final two test-only caller-AST cases were added;
- no failure or process abort in the final reported run.

The full `cargo fmt --all -- --check` gate was not rerun; inherited R-A28-era formatting differences in `src/engine/runtime.rs` remain a separate known limitation. No CI success or independent external security review is claimed. This closes the reproduced SYS-001 nesting risk within the documented syntax/AST processing boundary; it is not a general proof against all resource exhaustion or a claim that untrusted execution is safe. 
## SYS-002 — Numeric separator and signed integer boundary correction

**Status: VERIFIED LOCALLY — production checkpoint `dad90df97d6d1140cd6186fe57d29f51745d9b1e` (2026-12-04).**

The lexer now accepts numeric separators only between ASCII digits. Integer token payloads preserve checked `u64` magnitudes so the parser can represent `i64::MIN` after exactly one unary minus. Positive overflow, negative overflow, and double negation of the minimum magnitude are rejected. The public `TokenKind::IntLiteral` payload changed from `i64` to `u64`; AST/semantic integer values remain `i64`.

Test-only regressions reproduced acceptance of `1._2` and failure to parse `-9223372036854775808`. The maintainer subsequently reported lexer contract **9 passed**, parser hardening **15 passed** at the SYS-002 checkpoint, all-target check and Clippy passing. The latest SYS-003 checkpoint below provides a fresh all-target verification record.

## SYS-003 — Numeric outer type names rejected

**Status: VERIFIED LOCALLY — source, test, and grammar checkpoint `75b183503a48027d1a98c352eb808e3cab0fd093` (2026-12-04).**

The parser now requires an identifier for an outer type name while retaining numeric generic arguments. The grammar distinguishes `TypeRef` from `GenericArgument`, where generic arguments may be nested type references, integer literals, or float literals. The AST representation and public API were unchanged.

Three test-only regressions first reproduced numeric parameter/return type acceptance, including acceptance through `compile_source`. The production checkpoint adds an explicit numeric generic-argument preservation test. Maintainer-reported local results:
- `cargo test --test parser_hardening`: **19 passed, 0 failed**.
- `cargo check --all-targets`: **PASS**.
- `cargo clippy --all-targets --all-features -- -D warnings`: **PASS**.
- `cargo test --all-targets`: **316 passed, 0 failed** (168 library, 148 integration).
- `git diff --check`: **PASS**.

The full rustfmt check was not run in this cycle; inherited R-A28-era formatting differences remain documented. No CI success or independent external security review is claimed.

## SYS-004 — Source-coordinate integrity

**Status: VERIFIED LOCALLY — CLOSED FOR THE REVIEWED LEXER/PARSER/AST-INVARIANT PATHS** — production checkpoint `1e7795c09fbf0b71ed88605edf3ffb5d6e41e9c2` (2026-12-04).

The lexer now records the origin coordinates of an invalid escape before advancing, so multiline strings report the escape sequence's actual line and column. Parser-generated parameter, type-reference, statement, symbolic-expression, and self-modification spans use originating token coordinates rather than hard-coded `(1, 1)` values. AST invariant validation recomputes one-based line and Unicode-character column coordinates from source byte offsets and rejects inconsistent caller-built spans with `SourcePositionMismatch`. The public `Span` representation is unchanged.

Three regressions reproduced the prior behavior and now pass: exact multiline invalid-escape position, parser-generated multiline/nested span coordinates (including a full `validate_program_invariants` pass), and rejection of a caller-mutated AST span whose line/column disagrees with its byte offsets.

Maintainer-reported verification on the synchronized branch at `1e7795c`:
- Focused SYS-004 regressions: **1 passed each**.
- `cargo test --test parser_hardening`: **20 passed, 0 failed**.
- `cargo test --test invariant_hardening`: **12 passed, 0 failed**.
- `cargo check --all-targets`: **PASS**.
- `cargo clippy --all-targets --all-features -- -D warnings`: **PASS**.
- `cargo test --all-targets`: **319 passed, 0 failed** (169 library and 150 integration tests).
- `git diff --check`: **PASS**.

The full formatting check was not run; inherited R-A28-era formatting differences remain a separate limitation. No CI success or independent external security review is claimed. This closes only the reviewed source-coordinate paths; terminal control escaping and display-width-aware caret alignment remain open under SYS-005.

## SYS-005 — Terminal diagnostic safety and payload minimization

**Status: VERIFIED LOCALLY — CLOSED FOR THE REVIEWED DIAGNOSTIC PATHS (2026-12-04).** This is a linked front-end/system finding, not a runtime-ledger finding. Diagnostic implementation checkpoint `c8028bdfbafd87a2c8d7c1d1fcf5fc2eb47b3a62`; formatting checkpoint `7c327ca3b94d9a338ac159b4e69aa04231c52207` on `sys-005-diagnostic-regressions`.

The renderer now escapes terminal controls visibly, expands tabs to eight-column stops, and calculates caret/highlight alignment using terminal display width, including wide Unicode and combining marks. Unexpected-token messages use stable token-category labels instead of embedding identifier or string-literal values. Source bytes and byte spans remain unchanged.

Regression coverage: 14 diagnostic unit tests, including C0/C1 controls, message sanitization, source-payload exclusion, tabs, wide/combining Unicode, empty highlights, and malformed span boundaries.

Maintainer-reported local verification on branch `sys-005-diagnostic-regressions`, formatting checkpoint `7c327ca3b94d9a338ac159b4e69aa04231c52207` (diagnostic implementation `c8028bdfbafd87a2c8d7c1d1fcf5fc2eb47b3a62`): 14 diagnostic tests passed; `cargo check --all-targets` passed; Clippy with all targets/features and `-D warnings` passed; `cargo test --all-targets` **306 passed, 0 failed** (176 library and 130 integration); `rustfmt --edition 2024 --check src/diagnostics.rs` passed; and `git diff --check` passed. The full-repository rustfmt gate was not run; inherited R-A28-era differences in `src/engine/runtime.rs` remain a separate limitation. These are maintainer-reported local results, not CI success or independent security review.

**Limitations:** `Diagnostic::source_line()` remains a raw source accessor and is not safe to print directly. This audit does not claim global telemetry, crash-report, or logging redaction; those paths were not introduced or comprehensively audited here. The full-repository rustfmt gate remains unverified due inherited formatting differences in `src/engine/runtime.rs`. No CI or independent external security review is claimed.
