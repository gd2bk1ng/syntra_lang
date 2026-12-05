# Agent Governance Reference Integration

## Purpose

This deterministic Rust example demonstrates how an integrating application can
connect SyntraLang's existing verified language pipeline, declarative execution
policy, host-controlled capability provisioning, and runtime audit observations.

It is a reference integration, not an autonomous agent, interpreter, model
adapter, security certification, or production host.

## Requirements

- Rust 1.95 or newer (the crate's declared MSRV).
- The SyntraLang repository.
- No external model, provider account, network service, paid API, or Syntra
  Kernel installation is required to run the example.

## Run

From the repository root:

```bash
cargo run --example agent_governance
cargo test --test agent_governance_contract
```

The example compiles a small intent program, validates its default execution
policy, rejects a deliberately contradictory local-only/network-enabled policy,
binds the verified program's provenance to a fresh runtime coordinator,
provisions a capability using the matching host authority, returns the
invocation, and validates the retained audit observations.

The test suite additionally checks that a foreign host provisioning authority
is rejected without changing the target coordinator's capability-ledger
version or audit log.

## What the demonstration establishes

- The canonical `compile_source` pipeline accepts the valid fixture.
- Verified source can be lowered to provider-neutral Cognitive IR.
- The current execution-policy validator rejects the demonstrated
  local-only/network contradiction.
- The runtime can bind one Cognitive IR provenance root before invocation
  activity begins.
- Capability provisioning requires the host manager created for that exact
  runtime coordinator.
- The runtime retains typed lifecycle/capability audit observations that can
  be checked against the program binding and retained runtime state.
- The demonstrated rejected foreign-authority operation is failure-atomic for
  the capability-ledger version and audit log observed by this test.

## What it does not establish

- **No agent executes.** The invocation lifecycle is driven directly by this
  example; there is no general-purpose interpreter or model loop.
- **No external effect occurs.** The `ReadFile` capability is a runtime
  capability record only. The example does not open, read, or modify a file.
- **Policy validation is not enforcement.** A validated policy is a
  structurally consistent declarative snapshot. A trusted host must separately
  enforce provider, network, storage, data-residency, privacy, and resource
  restrictions at the actual boundaries.
- **Capability provisioning is not host authentication.** The manager is an
  unforgeable in-process authority token tied to one coordinator. This sample
  does not establish a process boundary, operating-system isolation, or
  authenticated remote host.
- **Audit is observational and in-memory.** The current log is not durable,
  tamper-evident, signed, or an independently authenticated record. Its events
  do not prove that an external-world effect occurred.
- **No production or compliance claim is made.** This example is not evidence
  of HIPAA/PHIPA compliance, certification, production readiness, or complete
  security.

## Reproducibility and verification

The example is intentionally small and deterministic. It uses no randomness,
network calls, model inference, or timing-sensitive assertions. The contract
tests assert exact audit-event order and compare observable state before and
after a rejected authority operation.

For a local verification checkpoint, run:

```bash
rustfmt --edition 2024 --check examples/agent_governance.rs tests/agent_governance_contract.rs
CARGO_BUILD_JOBS=2 cargo check --all-targets
CARGO_BUILD_JOBS=2 cargo test --all-targets
CARGO_BUILD_JOBS=2 cargo clippy --all-targets --all-features -- -D warnings
git diff --check
```

These commands are a proposed verification sequence, not a claim that the
checks have already passed. Record the exact commit, Rust/Cargo versions,
commands, test counts, and results after running them locally.

## Intended next steps

After this reference integration passes the local gate, review whether the
scenario is representative enough for independent developer evaluation. Only
then define a benchmark workload and baseline. Keep any future host effects,
provider adapters, telemetry/export, and durable evidence contracts separate
and explicitly scoped.
