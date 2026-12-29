# Source-Bound Confidence Contract

**Status: SOURCE-BOUND CLAIM FOUNDATION MERGED (PR #57); OPT-IN GRAPH VALIDATION IMPLEMENTED (PR #61); HOST-AUTHENTICATED RESOLUTION NOT IMPLEMENTED.** Parser/AST/structural validation, same-intent name resolution, provenance, semantic retention, and bounded intent-local cycle validation under `ClaimReferenceGraphV1` are implemented. Existing convenience APIs remain on `BaselineV1`; external evidence authentication and host receipts remain unimplemented.
**Date:** 2026-12-23
**Scope:** SyntraLang Stage 3 source-bound claim syntax and semantic soundness. The first implementation slice changes grammar, public AST, provenance, and semantic representation; it does not change trusted host/runtime admission or authorize effects.

## Problem

The current `uncertainty` block stores one intent-wide confidence scalar, assumptions, evidence expressions, and source labels as independent collections. A confidence scalar has no value identity. It therefore cannot safely refine an arbitrary identifier, and an evidence expression or source label does not authenticate the value it names.

The verifier must not infer that a value is known, resolved, deterministic, or authorized merely because the program contains confidence/evidence/source metadata. `resolve` and `resolve_confidence` preserve their argument's epistemic state; `assert_confidence` is a deterministic gate, not a resolution operation.

A further invariant is now enforced in the verifier: **all probabilistic values remain probabilistic, including an asserted confidence of `1.0`.** A program-authored number is not an authenticated host verification result.

## Implemented declarative source form (merged PR #57)

```syntra
intent mission {
    uncertainty {
        claim sensor_signal: Boolean {
            confidence 0.95
            evidence sensor_reading
            source "sensor-a"
        }
    }

    goal deploy {
        condition sensor_signal
    }
}
```

This form is accepted by the parser on `main` after PR #57 merged. Claim names and member values are retained with exact source spans and compilation-context-scoped provenance. Evidence references are identifier-only and resolve within the same intent, including forward references. The declared TypeRef is syntax metadata only; a source label is not authentication, and confidence does not change trust.

## Implemented first-slice semantics and remaining requirements

1. **Explicit identity — implemented.** Claim names are unique within one intent, permit forward references among claims in that intent, reject unknown/cross-intent references, and cannot collide with intent-local let bindings.
2. **Bound confidence — implemented syntactically.** A claim may contain at most one numeric-token confidence in [0, 1]; non-literals and out-of-range values are rejected. Missing confidence remains distinct from explicit 0.0. This slice retains the numeric value as metadata; it does not bind confidence to a runtime value or change trust.
3. **Evidence association — partially implemented.** Claim evidence entries are identifier-only, non-executable references with exact spans and provenance. Resolution is limited to named claims in the same intent. `ClaimReferenceGraphV1` adds bounded intent-local SCC validation and rejects self-reference and multi-claim cycles when explicitly selected; existing convenience APIs retain `BaselineV1` compatibility and do not reject cycles by default. External artifacts and evidence authenticity/truth are not implemented. See `CLAIM_REFERENCE_CYCLE_POLICY.md`.
4. **Source association — implemented as metadata only.** Source labels are declarative string values. They are not signatures, origin proof, attestations, or authorization.
5. **Conservative state — not yet mapped to runtime state.** The semantic claim stores optional confidence metadata. No claim-specific Unknown/Uncertain state machine or runtime-value binding is provided by this slice. In particular, confidence 1.0 is not deterministic proof.
6. **No source-level promotion — existing verifier boundary preserved.** resolve and resolve_confidence preserve argument state; assert_confidence and deterministic gates reject Unknown and all Probabilistic states. Claims do not provide a promotion path.
7. **Host-owned resolution — not implemented.** A future deterministic admission design requires a separately authenticated receipt bound to exact claim identity/digest, evidence digest set, verifier/policy version, trust domain, validity interval, and replay-prevention value. No receipt is issued or verified here.
8. **Provenance and isolation — partially implemented.** Claim and member spans plus AST provenance are retained. References are intent-scoped. Cross-compilation semantic identity mapping and host receipt mapping remain future work.
9. **Failure atomicity — parser/verifier slice only.** Invalid claim declarations are rejected before a verified semantic model is produced. No claim-specific runtime, audit, or effect transition exists to mutate; type mismatch and invalid host receipts are not evaluated here.

## Backward compatibility

The existing intent-wide `confidence` member remains legacy unbound metadata until a versioned migration is approved. It must not be copied to local bindings or used to satisfy a deterministic gate. Existing `assumption`, `evidence`, and `source` members also remain descriptive metadata and must not be reinterpreted as attached to a value by positional coincidence.

The claim form is present in the implemented grammar snapshot and public AST on `main` after PR #57 merged. This is source-breaking for some downstream Rust consumers: UncertaintyMember gains Claim, AstArtifactKind gains Claim and ClaimMember, and SemanticUncertainty gains a public claims field. New public Claim, ClaimMember, SemanticClaim, and SemanticTypeRef types are exported. SyntraLang is pre-1.0 (0.1.0); external exhaustive matches and struct literals must be updated. The PR documents this migration surface and does not claim source compatibility.

The separate host type-registry boundary is specified in [HOST_TYPE_REGISTRY_CONTRACT.md](HOST_TYPE_REGISTRY_CONTRACT.md). Its status is design-only; this source-bound contract does not claim an implemented type registry or receipt.

## Remaining conformance and host-resolution matrix

- claim identity: duplicate, forward reference, scope isolation, cross-intent reference, local-name collision, nested shadow attempt;
- type contract: supported scalar types, unknown/unsupported types, condition type mismatch, target use, unsupported evidence expression;
- confidence: missing, duplicate, non-literal, below zero, zero, interior probability, one, above one, integer/float boundary;
- metadata: no evidence, multiple evidence references, missing/empty source, multiple sources, source text never creates trusted provenance;
- gate behavior: unknown and probabilistic values at `0`, `0.95`, and `1.0` rejected; deterministic literals accepted; resolution markers never promote;
- host receipt: wrong claim digest, altered evidence set, wrong policy version, wrong trust domain, expired receipt, replayed receipt, missing receipt, and valid receipt; all rejected cases preserve state and audit snapshots;
- provenance: exact source spans and context identity retained through AST, semantic representation, Cognitive IR, and any host receipt mapping.

## Remaining implementation sequence

1. **Completed:** implement and test the bounded claim-reference cycle policy under explicit `ClaimReferenceGraphV1` selection (PR #61). `BaselineV1` remains the compatibility default; no recursive evidence evaluation was introduced.
2. **Design contract defined; implementation pending:** `HOST_TYPE_REGISTRY_CONTRACT.md` defines adopter-owned canonical registry identity, host value-conformance validation, the separate type/evidence trust dimensions, and future authenticated receipt requirements. A public conformance test proves that declared TypeRef metadata and confidence 1.0 do not certify an identifier. No registry lookup or runtime type proof is implemented by SyntraLang.
3. Define external evidence identity, retrieval, validation, and integrity rules. Source labels alone must never establish origin or truth.
4. Define a separate host-owned receipt interface and threat model; bind it to claim identity/digest, validated evidence digests, policy/verifier version, trust domain, validity interval, and replay-prevention value.
5. Require independent review of receipt creation, verification, expiry, replay prevention, durable audit, and failure atomicity before any resolved state can affect effects or dispatch.
6. Only then integrate with runtime policy/authorization. Keep untrusted execution disabled until host enforcement and adversarial review are complete.

## Explicit non-goals

This proposal does not authenticate sensors or sources, verify evidence truth, calibrate probability, establish provenance trust, grant capabilities, approve actions, or authorize network/filesystem/process effects. A passing language test suite is not proof of host enforcement or SOC 2 compliance.
