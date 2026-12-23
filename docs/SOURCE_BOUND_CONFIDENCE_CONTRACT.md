# Source-Bound Confidence Contract

**Status: PROPOSED — design checkpoint only; not implemented.**
**Date:** 2026-12-23
**Scope:** SyntraLang Stage 3 semantic soundness; no grammar, AST, public API, or runtime change is made by this document.

## Problem

The current `uncertainty` block stores one intent-wide confidence scalar, assumptions, evidence expressions, and source labels as independent collections. A confidence scalar has no value identity. It therefore cannot safely refine an arbitrary identifier, and an evidence expression or source label does not authenticate the value it names.

The verifier must not infer that a value is known, resolved, deterministic, or authorized merely because the program contains confidence/evidence/source metadata. `resolve` and `resolve_confidence` preserve their argument's epistemic state; `assert_confidence` is a deterministic gate, not a resolution operation.

A further invariant is now enforced in the verifier: **all probabilistic values remain probabilistic, including an asserted confidence of `1.0`.** A program-authored number is not an authenticated host verification result.

## Proposed source form (illustrative only)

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

This example is a proposed shape, not supported syntax today. It illustrates a named, typed claim whose confidence, evidence references, and source labels are attached to the same claim rather than accumulated at intent scope.

## Required semantics

1. **Explicit identity.** A claim has a name and declared semantic type. Claim names are unique within one intent and cannot silently collide with another claim. The verifier must define and test their interaction with local bindings and shadowing before implementation.
2. **Bound confidence.** A confidence literal belongs to exactly one claim. It is validated in `[0, 1]`; duplicate or non-literal confidence is rejected. Missing confidence remains distinct from explicit `0.0`. Confidence never changes trust by itself.
3. **Evidence association.** One or more evidence references are children of the claim. They are declarative references, not calls to execute. The first source-level version should reject executable/effectful evidence expressions and preserve exact AST provenance for every reference.
4. **Source association.** Source labels are descriptive metadata attached to the same claim. A string label is not a signature, origin proof, attestation, or authorization.
5. **Conservative state.** A claim without a confidence value is `Unknown`/`Uncertain` according to the final type-state mapping. A claim with any declared confidence is `Probabilistic { confidence }`, including `1.0`. Neither state is deterministic.
6. **No source-level promotion.** `resolve` and `resolve_confidence` preserve state. `assert_confidence` and all deterministic gates reject `Unknown` and every `Probabilistic` state. No source statement may self-assert `Known` or `Resolved`.
7. **Host-owned resolution.** Deterministic admission of a claim requires a separately authenticated host resolution receipt bound to the exact claim identity/digest, evidence digest set, verifier/policy version, trust domain, validity interval, and replay-prevention value. The receipt must not be constructible or forgeable by untrusted source text. Receipt verification and audit belong to a trusted host/runtime boundary, not the parser or a metadata string.
8. **Provenance and isolation.** Claim records retain compilation-context-scoped AST provenance. Claim identities from different compilation contexts cannot be substituted. Cross-intent access and lexical shadowing rules are explicit and tested.
9. **Failure atomicity.** Duplicate names, invalid confidence, invalid evidence references, type mismatch, and invalid trust receipts fail without mutating verifier state, runtime state, or audit state.

## Backward compatibility

The existing intent-wide `confidence` member remains legacy unbound metadata until a versioned migration is approved. It must not be copied to local bindings or used to satisfy a deterministic gate. Existing `assumption`, `evidence`, and `source` members also remain descriptive metadata and must not be reinterpreted as attached to a value by positional coincidence.

The proposed `claim` form is additive only after grammar subset/versioning policy is agreed. Adding an AST enum variant and semantic claim collection is a public API change and must be handled deliberately; it must not be hidden as a test-only public interface.

## Required conformance matrix before implementation is considered complete

- claim identity: duplicate, forward reference, scope isolation, cross-intent reference, local-name collision, nested shadow attempt;
- type contract: supported scalar types, unknown/unsupported types, condition type mismatch, target use, unsupported evidence expression;
- confidence: missing, duplicate, non-literal, below zero, zero, interior probability, one, above one, integer/float boundary;
- metadata: no evidence, multiple evidence references, missing/empty source, multiple sources, source text never creates trusted provenance;
- gate behavior: unknown and probabilistic values at `0`, `0.95`, and `1.0` rejected; deterministic literals accepted; resolution markers never promote;
- host receipt: wrong claim digest, altered evidence set, wrong policy version, wrong trust domain, expired receipt, replayed receipt, missing receipt, and valid receipt; all rejected cases preserve state and audit snapshots;
- provenance: exact source spans and context identity retained through AST, semantic representation, Cognitive IR, and any host receipt mapping.

## Implementation sequence

1. Freeze the contract and grammar shape; decide whether claims live in `uncertainty` or a separate declaration section.
2. Define AST and semantic claim types plus provenance mapping; do not yet add host receipts.
3. Implement public-pipeline parsing/validation/conformance for identity, type, confidence, metadata, and fail-closed gate behavior.
4. Define a separate host-owned receipt interface and threat model; require independent review before any resolved state can affect effects or dispatch.
5. Only then integrate with runtime policy/authorization. Keep untrusted execution disabled until host enforcement and adversarial review are complete.

## Explicit non-goals

This proposal does not authenticate sensors or sources, verify evidence truth, calibrate probability, establish provenance trust, grant capabilities, approve actions, or authorize network/filesystem/process effects. A passing language test suite is not proof of host enforcement or SOC 2 compliance.
