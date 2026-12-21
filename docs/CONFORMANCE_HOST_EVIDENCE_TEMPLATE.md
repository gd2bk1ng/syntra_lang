# SyntraLang Adopter Host Conformance Evidence

**Status:** Blank adopter-owned template, revision 0. It is not completed evidence, an attestation, or a certification.
**Scope:** L5 trusted-host integration (SL-HOST-001 through SL-HOST-006).

> Library tests do not prove that an adopter's host enforces policy. Complete this record only from tests and independent observations at the actual host boundary. Mark missing evidence NOT TESTED.

## 1. Assessment identity

| Field | Adopter entry |
|---|---|
| Product / host version / source revision | _ |
| SyntraLang revision | _ |
| OS, kernel, runtime, Rust target | _ |
| Provider or local adapter / version | _ |
| Deployment profile (online / offline / disconnected) | _ |
| Test harness revision / date | _ |
| Assessor / independent reviewer | _ |
| Evidence owner / threat-model revision | _ |

Never include credentials, private keys, tokens, customer content, personal data, or sensitive traces. Reference access-controlled artifacts by non-secret ID.

## 2. Architecture and trust boundary

Describe the tested implementation, not the intended design.

| Question | Adopter entry |
|---|---|
| Which component receives ValidatedExecutionPolicy? | _ |
| Which component makes the enforcement decision? | _ |
| Where is policy translated into host controls? | _ |
| Which trusted component performs external effects? | _ |
| What paths can bypass enforcement? | _ |
| How are identity, configuration, and approval authenticated? | _ |
| What happens if enforcement or evidence services fail? | _ |

Attach a data-flow diagram. Distinguish policy validation in SyntraLang from actual host enforcement.

## 3. Status definitions

- PASS: test ran on the named host build, expected result was independently observed, and evidence is retained.
- FAIL: test ran and expected result was not achieved.
- BLOCKED: test could not be completed; include blocker and owner.
- NOT TESTED: no evidence was collected.
- NOT APPLICABLE: include a scope rationale and reviewer approval.

A configuration value, command invocation, screenshot, or in-memory event alone is not proof of an external control.

## 4. Host enforcement matrix

Each applicable claim needs allowed and denied tests, a failure-mode result, and retained evidence.

| Case | Claim | Concrete enforcement point | Positive test / observation | Negative or bypass test / observation | Failure mode | Evidence ID / status |
|---|---|---|---|---|---|---|
| SL-HOST-001 | Provider, network, paid-service restrictions | _ | _ | _ | _ | _ |
| SL-HOST-002 | Data residency, storage, privacy, redaction | _ | _ | _ | _ | _ |
| SL-HOST-003 | CPU, memory, latency, energy, cost budgets | _ | _ | _ | _ | _ |
| SL-HOST-004 | Host identity, approval, capability ownership / revocation | _ | _ | _ | _ | _ |
| SL-HOST-005 | Audit persistence, integrity, access, export, recovery | _ | _ | _ | _ | _ |
| SL-HOST-006 | Actual file, process, network, provider effects | _ | _ | _ | _ | _ |

### SL-HOST-001 — provider and network

Identify firewall, network namespace, proxy, provider adapter, billing gateway, etc. Test allowed and denied destinations, offline/zero-egress behavior, alternate-client bypass, paid-service-disabled behavior, and enforcement-service failure. Include independent network observations. A local-only or allow_network=false setting is not proof.

### SL-HOST-002 — data residency and privacy

Record data classes, processing/storage locations, retention/deletion, telemetry, redaction, and third-party or cross-border transfers. Test approved and unapproved paths, diagnostics, telemetry, deletion, and storage-service failure.

### SL-HOST-003 — measured resource budgets

| Resource | Limit / units | Measurement source / window | Enforcement action | Boundary / over-limit test | Evidence ID / status |
|---|---|---|---|---|---|
| CPU | _ | _ | _ | _ | _ |
| Memory | _ | _ | _ | _ | _ |
| Latency | _ | _ | _ | _ | _ |
| Energy | _ | _ | _ | _ | _ |
| Cost | _ | _ | _ | _ | _ |

A declared limit is not a measurement. Record measurement error and safe degradation.

### SL-HOST-004 — identity, approval, capabilities

Test valid approval, missing/invalid approval, expired/revoked capabilities, cross-user/session use, replay/forged metadata, and identity-service failure. A SyntraLang capability ID, provenance ID, or coordinator-local owner value is not a host credential.

### SL-HOST-005 — durable audit

Record storage, schema, clock/order, integrity protection, key management, access, archival/export, rotation, recovery, and failure behavior. Test accepted/rejected operations, storage-full/unavailable, alteration/deletion/reordering, restore, and unauthorized access. SyntraLang runtime audit is in-memory and observational, not durable or tamper-evident.

### SL-HOST-006 — observed external effects

| Effect | Trusted adapter / boundary | Independent observation source | Allowed test | Denied / failure test | Evidence ID / status |
|---|---|---|---|---|---|
| Filesystem | _ | _ | _ | _ | _ |
| Process / command | _ | _ | _ | _ | _ |
| Network | _ | _ | _ | _ | _ |
| Provider / remote service | _ | _ | _ | _ | _ |

A model assertion, requested action, accepted capability, or in-memory event is not proof that an effect occurred.

## 5. Evidence register

| Evidence ID | Case | Test / artifact | Host build / configuration | Date | Result | Controlled storage reference / integrity metadata |
|---|---|---|---|---|---|---|
| _ | _ | _ | _ | _ | _ | _ |

Prefer sanitized logs, machine-readable results, configuration hashes, independent observations, and reviewer notes. Avoid unnecessary user/customer payloads.

## 6. Deviations and residual risks

| Case | Deviation / risk | Compensating control | Owner | Due date | Approval / status |
|---|---|---|---|---|---|
| _ | _ | _ | _ | _ | _ |

List untested bypasses, assumptions, unsupported platforms, measurement limits, failures, and evidence gaps.

## 7. Independent reproduction

Record exact host/SyntraLang revisions, configuration, tool versions, bounded commands, expected outcomes, independent observation method, cleanup, and reproduction steps for failures.

**Independent reproduction:** NOT TESTED / PASS / FAIL / BLOCKED
**Reviewer / date / evidence IDs:** _

## 8. Conclusion

| Item | Adopter conclusion |
|---|---|
| Applicable host cases passing | _ |
| Failed / blocked / untested cases | _ |
| Platforms / configurations covered | _ |
| Exclusions / assumptions | _ |
| Accepted residual risks / owner | _ |
| Next review date | _ |

Any conclusion applies only to the named host build, configuration, tests, and evidence. It is not a general certification, does not transfer to another adopter, and does not establish SOC 2, ISO/IEC 27001, privacy-law, or other compliance.
