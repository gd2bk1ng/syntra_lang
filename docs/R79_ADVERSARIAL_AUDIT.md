# R79 Adversarial Runtime Audit

**Status:** Audit complete by source inspection; regression-hardening changes committed, awaiting local verification.  
**Branch:** `r79-adversarial-ledger-identity`  
**Reviewed shared checkpoint:** `d33b5eac03b0486675d49407e2553331b5a1557c`  
**Local-only formatting checkpoint reported by the developer:** `6c8d73d` (formatting-only relative to the shared checkpoint).

## Scope

This read-only audit examined:

- `src/engine/runtime.rs`
- `src/engine/capability_runtime.rs`
- `src/engine/identity.rs`
- `src/engine/mod.rs`
- `src/lib.rs`
- `tests/runtime_host_provisioning.rs`

No source changes, test execution, staging, push, merge, or changes to `main` were performed during the audit.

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

### 3. Failure atomicity — preflight/commit design confirmed by inspection

The transfer, consume, return, and abandonment paths validate before their first mutation. Staged termination plans capture ledger versions and transfer snapshots. Coordinator termination additionally validates registry versions and snapshots before committing capability-ledger changes and then changing invocation lifecycle state.

Existing tests already cover:
- multi-entry transfer preflight, including rejection of a later invalid entry without mutating an earlier valid entry;
- rejection of consumption under a non-executing authority;
- stale capability termination plans;
- stale abandonment plans at coordinator level;
- forged registry and transfer snapshots;
- rejected lifecycle operations preserving versions and relevant state.

The audit identified opportunities to make this evidence more comprehensive, not a demonstrated runtime mutation defect. The follow-up regression changes now:
- compare existing capability-instance and transfer records for prepared, committed, foreign-invocation, and wrong-manager provisioning rejection paths;
- snapshot complete instance and transfer maps plus the return-sequence cursor around stale return-plan rejection;
- add the equivalent stale abandonment-plan ledger regression with complete map/cursor preservation;
- add a valid-but-non-owning executing invocation consumption rejection test with complete map/version preservation.

The existing multi-entry transfer test already proves that rejection of a later invalid request leaves earlier capabilities available and creates no transfer records, so it was retained rather than duplicated.

## Trust-boundary constraint

`HostProvisionManager` has private fields, no public constructor, and is bound to the registry and ledger created with it. The manager is returned alongside a newly created coordinator as an explicit trusted-host handoff.

Rust visibility cannot protect agents from a trusted host that passes them the coordinator or manager. The future Syntra Kernel must retain these authority-bearing objects within the trusted host boundary and expose narrower policy-controlled interfaces to agents. This is an architectural integration requirement, not a defect that can be solved solely by changing Rust visibility.

## Regression-hardening changes

1. Host-provisioning rejection paths now assert unchanged versions and unchanged pre-existing capability-instance and transfer records.
2. The existing multi-capability transfer atomicity regression remains in place; it already verifies no partial capability mutation and no transfer creation.
3. A non-owner consumption regression verifies the error, version, complete instance map, and complete transfer map remain unchanged.
4. Stale return-plan rejection now compares complete instance and transfer maps and the return-sequence cursor.
5. A stale abandonment-plan ledger regression performs the same complete-state checks and confirms the active transfer remains active.

## Verification status

The developer reported the following latest local verification before this audit: `cargo fmt --all -- --check`, `git diff --check`, `cargo check --all-targets`, `cargo clippy --all-targets --all-features -- -D warnings`, and `cargo test --all-targets` all passed, with 210 tests passing and no failures.

Those results predate the regression-hardening changes described above. The hardening changes are committed on the feature branch but remain **UNVERIFIED** until the developer runs formatting, targeted tests, and the full validation suite locally. This audit and implementation session did not execute Rust commands.

## Change-control boundary

All work remains on `r79-adversarial-ledger-identity`. Do not modify `main`, merge, or push without separate authorization. Preserve the developer's untracked `Cargo.lock` and existing formatting stash.
