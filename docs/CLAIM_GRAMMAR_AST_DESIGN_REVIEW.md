# Source-Bound Claim Grammar and AST Design Review

**Status:** PROPOSED / DESIGN ONLY — grammar and AST are unchanged.
**Date:** 2026-12-23
**Parent:** `SOURCE_BOUND_CONFIDENCE_CONTRACT.md`

## Review outcome

Keep named claims nested in the existing `uncertainty` block for the first additive language revision. This is the smallest syntactic extension of the current grammar and preserves the current intent-level placement of uncertainty metadata. This is a design recommendation only; no syntax is accepted by the current parser.

The current EBNF permits only `confidence`, `assumption`, `evidence`, and `source` members inside `UncertaintyBlock`. The borrowed AST represents this as `Uncertainty { members: Vec<UncertaintyMember>, span }`; the parser dispatches those four member names in `parse_uncertainty`. Existing AST nodes carry source spans. These are the compatibility points a future implementation must preserve.

## Proposed grammar delta (illustrative)

```ebnf
UncertaintyBlock    ::= "uncertainty" "{" { UncertaintyMember } "}"
UncertaintyMember   ::= LegacyUncertaintyMember | ClaimDecl
LegacyUncertaintyMember
                    ::= ("confidence" Expression
                       | "assumption" StringLiteral
                       | "evidence" Expression
                       | "source" StringLiteral) [ ";" ]
ClaimDecl           ::= "claim" Identifier ":" TypeExpression
                        "{" { ClaimMember } "}" [ ";" ]
ClaimMember         ::= ("confidence" NumericLiteral
                       | "evidence" Identifier
                       | "source" StringLiteral) [ ";" ]
```

The exact `TypeExpression` subset and evidence reference grammar remain open. The initial implementation should prefer a narrow, explicitly enumerated type grammar and identifier-only evidence references over arbitrary expressions. A future grammar revision must define whether a claim may have zero or many evidence/source members and how duplicates are diagnosed.

## AST mapping proposal

Do not encode claim fields as parallel vectors. Use one claim node so identity, type, confidence, evidence, source labels, and source provenance remain structurally bound.

```rust
pub struct Claim<'a> {
    pub name: &'a str,
    pub declared_type: ClaimType<'a>,
    pub members: Vec<ClaimMember<'a>>,
    pub span: Span,
}

pub enum ClaimMember<'a> {
    Confidence { value: NumericLiteral, span: Span },
    Evidence { name: &'a str, span: Span },
    Source { value: &'a str, span: Span },
}
```

This is conceptual pseudocode, not compilable API. `ClaimType` and `NumericLiteral` must reuse or deliberately extend existing syntax types after inspecting their ownership and public API contracts. Each member retains its own span; claim-level span covers the complete declaration. If downstream semantic IR needs stable identity, derive it from compilation-context identity plus the exact source/declaration identity; do not treat the spelling of a claim name as globally unique.

## Name resolution and type-checking decisions required

1. Claim names are unique within an intent's uncertainty namespace. Duplicate declarations fail deterministically.
2. Resolve claim references only after the complete intent declaration has been collected, allowing an explicit forward-reference policy. The recommended first version allows forward references among claims but not cross-intent references.
3. Claim names do not shadow local bindings, parameters, or declarations. Any collision is a diagnostic, not precedence by declaration order.
4. Claim evidence references are identifiers resolved in the documented claim/evidence namespace; no calls, property access, indexing, or effectful expressions in v1.
5. `ClaimType` is a semantic declaration, not proof that a runtime value has that type. Runtime evidence must be checked by the host boundary before any trusted resolution.
6. Confidence literals are parsed as numeric literals only, range-checked in `[0,1]`, and retained as probabilistic metadata for every value including `1.0`.
7. Legacy intent-wide confidence/assumption/evidence/source members retain their current AST representation and semantics. They are never positionally attached to claims.

## Parser and verifier conformance plan

| Area | Required cases | Expected result |
|---|---|---|
| Grammar | valid claim, missing type, missing body, unknown member, malformed separator | precise parse result/error span |
| Identity | duplicate name, local binding collision, forward reference, missing evidence ref, cross-intent ref | deterministic resolution or fail-closed diagnostic |
| Type | supported type, unsupported type, goal condition mismatch, evidence type mismatch | explicit type check; no implicit coercion |
| Confidence | absent, duplicate, negative, zero, interior value, one, greater than one, non-literal expression | absent stays unknown; valid values stay probabilistic; invalid rejected |
| Provenance | claim span, member spans, nested source location, multi-byte source text | exact original-source spans retained |
| Compatibility | legacy metadata alone, legacy plus claims, old source fixtures | unchanged legacy parse/AST semantics |
| Security | source label spoof, evidence expression with call/effect, claim name from another intent | no trust promotion or effect execution |
| Atomicity | any semantic failure after partial claim collection | no verifier/runtime/audit state mutation |

## Recommended implementation sequence

1. Accept/reject the grammar shape and settle the exact type/evidence subsets.
2. Add AST types privately or through a deliberate public API versioning decision; do not expose test-only public constructors.
3. Add parser unit tests and golden AST/span fixtures before semantic behavior.
4. Add name-resolution and type-checking tests on the public compile/verify pipeline.
5. Add semantic claim representation and verify legacy metadata remains unbound.
6. Keep host-authenticated resolution receipts as a separate future design. No parser or source syntax may mint a trusted receipt or transition a claim to deterministic/known.
7. Only after independent host/runtime review consider any use of claims in effects or dispatch; untrusted execution remains disabled meanwhile.

## API and migration risk

`IntentValue` and `UncertaintyMember` are public AST enums/structs in the current source tree. Adding variants can be a source-breaking change for exhaustive downstream matches. Before implementation, decide whether the project guarantees AST semver stability, whether a versioned AST facade is needed, and how the parser's borrowed source lifetimes are maintained. Do not silently add a new public enum variant in a patch release.

## Explicit non-goals

This proposal does not authenticate evidence, prove source origin, calibrate probabilities, issue trust receipts, resolve uncertainty, grant capabilities, authorize effects, or implement a host trust service. Parser acceptance is not semantic trust, and semantic typing is not authorization.

**Current outcome:** nested named claims are the recommended minimal grammar direction, subject to explicit review of type subset, evidence namespace, forward references, and public AST compatibility. No grammar, parser, AST, verifier, runtime, or effect behavior has changed.
