# Trusted-Host Type Registry and Type-Proof Boundary

**Status:** Design contract only. No host type registry, external type resolver, runtime-value type proof, or authenticated type receipt is implemented by SyntraLang.

**Parent design:** `SOURCE_BOUND_CONFIDENCE_CONTRACT.md` and `TRUSTED_HOST_INTEGRATION_CONTRACT.md`.

## 1. Purpose and trust boundary

SyntraLang preserves a claim's declared `TypeRef` as source syntax and provenance. It does not currently resolve that name against an authoritative type registry, inspect a runtime value, validate an evidence artifact, or establish that the value conforms to the declared type.

The following statements are deliberately different:

1. **Declared type metadata:** the source text declares `reading: SensorReading<Metric>`.
2. **Registry identity:** an adopter-controlled registry defines what the canonical `SensorReading<Metric>` schema means at a particular registry revision.
3. **Value conformance:** a trusted host validator checks specific, bounded bytes or a runtime value against that exact schema.
4. **Evidence authenticity:** a trusted host separately establishes where the value came from and whether the evidence is admissible for the claim.
5. **Claim resolution:** a trusted host evaluates its policy and may issue an authenticated, replay-resistant receipt bound to the exact claim, value, schema, evidence, and invocation.

A successful parser/verifier result establishes only the implemented SyntraLang source and structural/semantic constraints. It does not establish any of items 2–5.

## 2. Ownership and non-goals

The integrating application owns the registry, schema distribution, validators, trust roots, evidence retrieval, authenticated receipt creation, expiry, revocation, replay store, and durable audit. SyntraLang remains provider-neutral and does not gain implicit network access or a mandatory schema-registry dependency.

This contract does not define or enable:
- a public `VerifiedTypeRef`, `Trusted<T>`, or equivalent source-created authority type;
- automatic promotion of an unknown or probabilistic value to deterministic;
- automatic type-name lookup, network retrieval, schema installation, or plugin execution;
- trust inferred from a source label, confidence value (including `1.0`), AAGUID, provider name, or model output;
- capability issuance, action approval, dispatch, or external effects;
- a serialized SyntraLang wire format or backwards-incompatible grammar change.

## 3. Canonical registry requirements

A conforming adopter registry should be immutable for one verification/invocation decision and have a stable, authenticated revision identity.

Each registry entry should include:

| Field | Requirement |
|---|---|
| Canonical type ID | Globally unambiguous, namespaced identifier; aliases must be explicit and versioned. |
| Schema version | Immutable version or digest. Mutable aliases must never silently change a previously admitted type. |
| Type parameters | Explicit arity, parameter constraints, variance/assignability rules, and canonical argument resolution. |
| Representation | Bounded encoding/decoding rules and permitted value forms. |
| Validator | Named, versioned implementation and independently reviewed dependencies. |
| Resource budget | Maximum input size, nesting depth, collection cardinality, CPU/time, and memory consumption. |
| Trust metadata | Registry publisher, signing identity, trust domain, validity/revocation state, and authenticated registry digest. |

Names such as `SensorReading` in source are not canonical registry IDs by themselves. The host maps source names through an explicit, policy-selected namespace and registry revision. There is no fallback to reflection, ambient imports, string-based class loading, or arbitrary plugin resolution.

Unknown names, unsupported generic arguments, ambiguous aliases, revoked schemas, unsupported schema versions, malformed values, and exhausted validation budgets fail closed when the host requires a type proof. The host may preserve them as uninterpreted metadata only where no type-dependent decision is made.

## 4. Validation and proof separation

The host type-checking boundary must operate on a specific value and a specific schema revision. It must not merely validate the source spelling.

At minimum, the host should:
1. authenticate and pin the registry revision before processing the invocation;
2. map the exact source `TypeRef` and argument tree to one canonical registry entry;
3. validate the concrete value representation using a bounded, version-pinned validator;
4. record the exact value digest and canonical schema digest;
5. return a host-internal result that is scoped to the current invocation, policy, and trust domain;
6. fail closed if the validator, registry, key service, clock, or durable replay store is unavailable when required.

Type conformance is not evidence authenticity. A perfectly valid `SensorReading` object can still be fabricated, stale, misattributed, or produced by an untrusted device. Evidence provenance/authenticity therefore requires a separate validation path and separate digest set.

Likewise, evidence authenticity is not a blanket claim that every field or derived value has the declared type. The host must bind the validated type to the exact evidence/value digest that was checked.

## 5. Future authenticated receipt requirements

No receipt format or implementation is currently provided. Before a receipt can participate in deterministic admission, a future host-owned receipt should bind at least:

- exact source/program digest and compilation-context identity;
- claim name, exact claim declaration digest, and provenance reference;
- canonical registry digest, canonical type ID, schema version, and generic argument identities;
- exact validated value digest and its representation/encoding version;
- exact evidence digest set and evidence-validation result identifiers;
- validator implementation/version and verification policy version;
- host identity, tenant/principal, invocation/session, and trust domain;
- issued-at and expiry times from a trusted host clock;
- unique nonce or monotonic replay-prevention value;
- an authenticated signature/MAC over the canonical receipt.

Verification must validate the receipt authenticator and trust chain, compare every bound field with the active program/invocation, enforce expiry and revocation, and atomically consume the replay-prevention value before any state transition. Missing, altered, cross-program, cross-principal, cross-session, stale, expired, revoked, or replayed receipts are rejected without changing epistemic state, audit snapshots, capabilities, or effects.

A receipt proving type conformance must not be treated as proof of evidence origin. A receipt proving evidence origin must not be treated as authorization to act. The host must make those decisions separately under its own policy.

## 6. Epistemic and effect boundary

A declared `TypeRef`, registry lookup, schema-valid value, or type-conformance receipt alone does not resolve a claim. A host-owned resolution decision would additionally require the separately specified evidence validation and claim-resolution policy. Even a valid resolution receipt must not independently grant capabilities or authorize effects.

The default SyntraLang behavior remains unchanged:
- `resolve` and `resolve_confidence` do not promote unknown or probabilistic values;
- deterministic gates reject unknown and probabilistic states;
- claim confidence, including `1.0`, remains descriptive metadata;
- source labels and evidence identifiers do not establish origin or truth;
- untrusted execution remains disabled until host enforcement and independent adversarial review are complete.

## 7. Required host conformance

Before a host relies on a registry or type proof, test at the actual host boundary:

| Case | Required result |
|---|---|
| Known canonical type and valid value | Accept only under the pinned registry/schema/validator revision. |
| Unknown type or ambiguous alias | Reject type-dependent use; no network auto-fetch or permissive fallback. |
| Wrong generic arity or argument type | Reject with the exact source/value context recorded. |
| Malformed, oversized, deeply nested, or adversarial value | Reject within bounded resource usage. |
| Revoked or expired schema/validator | Reject. |
| Value matches schema but evidence origin is untrusted | Type may be valid; evidence remains untrusted and claim unresolved. |
| Authentic evidence with schema mismatch | Reject type-dependent use. |
| Receipt bound to another program, claim, registry, value, principal, or invocation | Reject. |
| Altered, expired, revoked, or replayed receipt | Reject atomically; preserve state and audit. |
| Registry, validator, key service, clock, or replay-store failure | Fail closed where proof is required. |
| Valid type receipt but no separate effect approval | No capability, dispatch, or external effect. |

Retain exact source and host revisions, registry digest, schema/validator versions, test vectors, independent observations, negative/bypass results, resource measurements, and reviewer identity. Never place secrets or customer payloads in public evidence.

## 8. Implementation sequence

1. **Current:** retain TypeRef spelling, generic arguments, exact spans, and provenance as syntax metadata only.
2. **Design in this document:** define canonical registry identity, adopter ownership, type-conformance boundaries, and receipt requirements.
3. Implement a library-neutral host adapter contract only after the receipt threat model and canonical serialization/versioning are independently reviewed.
4. Build an adopter-side reference implementation with a local, pinned registry and bounded validators; keep network retrieval outside SyntraLang core.
5. Add adversarial, replay, expiry, registry-rotation, schema-rollback, and failure-atomicity tests.
6. Integrate the type receipt with the separate evidence-authentication and claim-resolution receipt design.
7. Require independent review before any receipt can influence deterministic admission, capability creation, dispatch, or effects.

**Current implementation status:** steps 1–2 are documented; steps 3–7 are not implemented. This document is a design contract, not evidence that a host enforces it.
