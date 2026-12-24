# Claim Reference Cycle Policy

**Status: PROPOSED / DESIGN ONLY — NOT IMPLEMENTED.**
**Date:** 2026-12-23
**Parent:** `main` at `ab7916832d22630e2ce07d5f7aec22ddd98e7df2` (merged source-bound claim slice, PR #57).
**Scope:** bounded semantic validation of claim-to-claim evidence references within one intent's uncertainty namespace.

## 1. Purpose and current boundary

The current source form permits identifier-only claim evidence references. The verifier collects all claim names within an intent before checking references, so forward references are allowed while unknown and cross-intent references are rejected. It does not yet detect reference cycles.

This policy closes that gap before any graph evaluation or recursive evidence traversal is introduced. It adds no runtime resolution semantics. A successful acyclic graph check means only that the declarative reference structure is finite and non-cyclic; it does not authenticate a source, validate evidence truth, prove a declared TypeRef, bind confidence to a runtime value, or promote epistemic state.

The graph is constructed independently for each intent. No edge may cross intent boundaries.

## 2. Graph model

- Each distinct, structurally valid claim declaration in one intent is a vertex.
- Each `ClaimMember::Evidence` identifier creates a directed edge from the declaring claim to the referenced claim.
- The edge retains the exact evidence-member source span. The target must already pass the existing same-intent name-resolution rule.
- Forward references remain valid. Source order does not determine whether a reference is valid.
- Self-reference is a cycle. Any strongly connected component containing more than one vertex is also a cycle.
- Every cyclic component is invalid, including an otherwise unused or low-confidence claim. There is no dead-claim exemption.
- Duplicate claim declarations and unknown references retain their existing diagnostics. They must not be silently normalized into a valid graph.

A graph edge is a syntactic reference occurrence. Repeated references count separately toward the edge budget even if they point to the same target.

## 3. Explicit resource bounds

The first implementation should introduce and document these per-intent limits:

| Bound | Proposed maximum | Counting rule |
|---|---:|---|
| Claim declarations | 1,024 | Every declaration occurrence, including duplicates |
| Evidence-reference occurrences | 4,096 | Every evidence member, including repeated and unresolved identifiers |

The limits are proposed contract values, not existing implementation guarantees. They must be represented by named constants and covered at the exact boundary and one-over-boundary. They may be changed only through a reviewed contract update with resource and compatibility rationale.

Count declarations and evidence-member occurrences in a first pass before allocating adjacency structures or running cycle detection. If either limit is exceeded, emit one deterministic resource-limit diagnostic at the first excess declaration/reference in source order and skip cycle analysis for that intent. Do not truncate the graph, silently ignore edges, or return a partially verified semantic model.

These caps bound the graph to at most 1,024 vertices and 4,096 edge occurrences per intent. The algorithm must remain linear in the bounded graph size and must not use recursive traversal.

## 4. Cycle-detection algorithm

Use an iterative strongly connected component algorithm, preferably iterative Kosaraju:

1. Assign each claim a stable vertex index in source declaration order.
2. Build forward and reverse adjacency lists in claim/member source order. Retain each edge's source span and target index.
3. Run the first depth-first pass with an explicit stack containing the vertex and next-adjacency index; record finish order without recursion.
4. Run the reverse-graph pass with an explicit stack in reverse finish order.
5. A component is cyclic when it contains multiple vertices, or when its sole vertex has a self-edge.
6. Emit one cycle diagnostic per cyclic component. Pick the earliest intra-component evidence-member span in source order as the primary diagnostic span. List component claim names in stable declaration order in the diagnostic message.

The implementation must not report downstream acyclic vertices merely because they are reachable from a cycle. Strongly connected components distinguish the actual cyclic component from its descendants. Traversal and diagnostic order must be deterministic across runs and independent of hash-map iteration order.

If a different algorithm is selected, it must preserve the same iterative, bounded, linear-time, exact-span, stable-diagnostic properties and include a short design rationale.

## 5. Diagnostic and failure behavior

Diagnostic code allocation is deferred to implementation after checking the repository's diagnostic registry. The cycle diagnostic must:

- identify the intent-local claim-reference cycle;
- point to an exact evidence-member span that participates in the cyclic component;
- name the claims in that component in deterministic source order;
- avoid claiming that the evidence is false, unauthenticated, or trusted—the finding is structural only.

A graph-limit diagnostic must identify whether the claim-declaration or evidence-reference budget was exceeded and point to the first excess declaration/member.

Any cycle or graph-limit diagnostic makes semantic verification fail closed for the affected program. No verified semantic object may be produced from that invalid graph. Existing unknown-reference and duplicate-name diagnostics remain independently available; invalid input must not be repaired by dropping references.

## 6. Required conformance tests

The implementation PR must add tests for:

- a self-reference;
- a two-claim cycle;
- a longer cycle;
- multiple disconnected cyclic components (one stable diagnostic per component);
- a cycle with an acyclic downstream tail (tail claims are not reported as cyclic);
- an acyclic forward-reference chain;
- an acyclic graph with multiple roots and shared targets;
- cycles in one intent not affecting a separate intent;
- deterministic diagnostic code, message, source span, and ordering across repeated runs;
- exactly 1,024 claim declarations accepted for graph analysis and 1,025 rejected before graph allocation/traversal;
- exactly 4,096 evidence-reference occurrences accepted for graph analysis and 4,097 rejected before graph allocation/traversal;
- invalid unknown references and duplicate claims not being silently dropped or reclassified as a clean graph;
- bounded behavior on a dense but permitted graph and on over-limit adversarial input.

The tests must assert that cycle checking does not alter claim confidence, TypeRef metadata, source labels, provenance, or epistemic state. In particular, a cycle-free graph must not make a claim deterministic or trusted.

## 7. Implementation order and non-goals

Implement the bounded graph validator as a semantic-verification pass after the existing intent-local identity/reference collection and before producing verified semantic output. Keep it independent from runtime value evaluation.

This policy does **not** authorize:
- recursive or general-purpose graph evaluation;
- a TypeRef registry or runtime-value type proof;
- external evidence retrieval, authentication, signatures, freshness, or truth validation;
- host-owned resolution receipts;
- deterministic admission, capability grants, approval, dispatch, or effects;
- provider/network access or persistence.

Those remain separate milestones in `SOURCE_BOUND_CONFIDENCE_CONTRACT.md`. The language remains fail-closed: source-authored confidence, including 1.0, evidence identifiers, and source labels never establish trust or authorize execution.

## 8. Exit criteria

This policy is complete only after the constants, iterative algorithm, exact-span diagnostics, all boundary/adversarial tests, language-reference/grammar updates, and independent semantic review are merged together. Until then, cycle detection remains **NOT IMPLEMENTED**, and consumers must not assume claim references are acyclic.
