# Claim Reference Cycle Policy

**Status: IMPLEMENTED ON MAIN — OPT-IN ONLY (PR #61; merge `ecc5e7b3abbba8b7ee8c975bf6b78382f8f60db8`).**
**Compatibility:** existing convenience APIs select `BaselineV1`; cycle rejection is active only when a host explicitly selects `ClaimReferenceGraphV1`.
**Date:** 2026-12-23
**Parent:** `main` at `ab7916832d22630e2ce07d5f7aec22ddd98e7df2` (merged source-bound claim slice, PR #57).
**Scope:** bounded semantic validation of claim-to-claim evidence references within one intent's uncertainty namespace.

## 1. Purpose and current boundary

The source form permits identifier-only claim evidence references. Both profiles collect claim names per intent, so forward references remain valid while unknown and cross-intent references are rejected. `BaselineV1` preserves pre-GraphV1 cycle acceptance for compatibility. `ClaimReferenceGraphV1` adds bounded intent-local SCC validation and rejects self-reference and multi-claim cycles.

The opt-in GraphV1 implementation closes that structural gap without introducing graph evaluation or recursive evidence traversal. It adds no runtime resolution semantics. A successful acyclic graph check means only that the declarative reference structure is finite and non-cyclic; it does not authenticate a source, validate evidence truth, prove a declared TypeRef, bind confidence to a runtime value, or promote epistemic state.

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

The implemented `ClaimReferenceGraphV1` profile enforces these unconditional per-intent ceilings:

| Bound | Maximum in `ClaimReferenceGraphV1` | Counting rule |
|---|---:|---|
| Claim declarations | 1,024 | Every declaration occurrence, including duplicates |
| Evidence-reference occurrences | 4,096 | Every evidence member, including repeated and unresolved identifiers |
| Measured graph workspace | 1 MiB | Graph-owned vector and diagnostic storage for one intent; allocator metadata and pre-existing AST/source buffers are excluded |

### Resource rationale

These are conservative design ceilings for one intent-local semantic graph, not limits on the number of intents or the size of a source file.

- The vertex ceiling permits a single intent with up to 1,024 named claims. That is intentionally far beyond the small claim sets expected for an ordinary declarative intent while still preventing one intent from behaving like an unbounded graph database.
- The edge ceiling permits four evidence-reference occurrences per claim on average at the maximum vertex count, with sharing and higher fan-in supported. Repeated references count separately because each still consumes parse/validation and source-span bookkeeping.
- The combined graph contains at most 5,120 vertices plus edge occurrences. Iterative Kosaraju performs a constant number of visits over those bounded structures; the algorithm therefore has a small, deterministic upper bound on graph work and does not depend on recursion depth.

For a compact 64-bit implementation, the existing `Span` has four `usize` fields (32 bytes). One forward edge record containing a target index and its source span is therefore about 40 bytes; a reverse adjacency entry can be an 8-byte edge index. At 4,096 references, those edge arrays are about 192 KiB. Two per-vertex vector headers for 1,024 claims are about 48 KiB, with finish-order, explicit DFS-stack, component, and index arrays adding only tens of KiB. This puts the planned graph workspace around 280 KiB before allocator overhead; the 1 MiB ceiling leaves more than 3× headroom. This representation estimate is design context, not the acceptance evidence. The implementation measures graph-owned vector and diagnostic storage per intent and rejects a GraphV1 run whose measured workspace exceeds 1 MiB. Measurement includes actual vector capacities and final diagnostic-message buffers; allocator metadata and pre-existing AST/source buffers are excluded.
- The implementation must keep graph-specific auxiliary memory within a documented 1 MiB per intent, excluding the already-existing AST/source buffers. It must use integer vertex/edge indices and retain source spans without cloning claim names or source text. If the chosen span/adjacency representation cannot meet that budget at the proposed ceilings, the limits must be reduced or the representation changed before implementation is accepted.

The repository does not provide production workload telemetry proving that every downstream claim-heavy source fits these ceilings. PR #61's implementation gates and in-repository adversarial tests passed, but that does not establish fit for all user programs. Before recommending GraphV1 as a general downstream default, scan all supported examples/fixtures and maintainer-approved representative projects, record maximum per-intent vertex/edge counts, and revise the limits rather than silently invalidating supported fixtures.

### In-repository conformance baseline (not production telemetry; source census predates PR #61)

An audit of the current dedicated source-bound claim fixtures on `main` found 12 raw-source fixtures in `tests/source_bound_claims.rs`. The largest single intent in those fixtures contains **2 claim declarations and 1 evidence-reference occurrence**. The current source-pipeline fuzz seed `fuzz/seeds/source_pipeline/cognitive-blocks.syntra` contains no named claim declarations. This confirms the proposed ceilings are far above the small claim examples presently checked into the repository, but it does **not** establish fit for downstream user programs or future claim-heavy workloads. The fixtures are conformance tests, not a representative production corpus. The implementation gate therefore still requires a separate scan of all supported project examples/fixtures and any maintainer-approved representative projects, with maximum per-intent counts recorded before activation.

### Compatibility and version policy

The ceilings are **not retroactive** to the already-merged source-bound syntax slice. Applying them changes semantic-verifier acceptance for a claim graph that was previously accepted syntactically.

### Implemented public profile-selection contract

The public enum is `SemanticVerificationProfile` and is marked `#[non_exhaustive]` so future profiles can be added without forcing downstream exhaustive-match updates. Each variant exposes a stable `as_str()` identifier for audit records.

- `BaselineV1` has stable identifier `baseline-v1` and preserves the pre-GraphV1 semantic acceptance behavior.
- `ClaimReferenceGraphV1` has stable identifier `claim-reference-graph-v1`; it adds bounded, intent-local SCC validation and rejects self-reference and multi-claim cycles.
- `SemanticVerifier::new(source)`, `compile_source(source)`, and `compile_cognitive_ir(source)` explicitly default to `BaselineV1`.
- `SemanticVerifier::with_profile(source, profile)`, `compile_source_with_profile(source, profile)`, and `compile_cognitive_ir_with_profile(source, profile)` let the host explicitly select the profile.
- The selected profile is retained in the verified/semantic program result so downstream compilation can record the acceptance contract used.
- Profile versioning is narrowly about semantic-verifier acceptance. It is independent of language grammar/edition, compiler crate version, public API version, and semantic IR schema. No source directive or language edition change was made.
- GraphV1 limits are normative and non-configurable; machine class, host memory, and compiler flags must not change whether identical source passes the profile.

The profile selector is a host API/configuration choice. It does not alter source syntax or silently change default acceptance behavior.

## 4. Implemented validation algorithm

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

The implementation uses `SYN2210` for a detected cycle and `SYN2209` for graph/resource-limit rejection. Cycle diagnostics:

- identify the intent-local claim-reference cycle;
- point to an exact evidence-member span that participates in the cyclic component;
- name the claims in that component in deterministic source order;
- avoid claiming that the evidence is false, unauthenticated, or trusted—the finding is structural only.

A graph-limit diagnostic must identify whether the claim-declaration or evidence-reference budget was exceeded and point to the first excess declaration/member.

Any cycle or graph-limit diagnostic makes semantic verification fail closed for the affected program. No verified semantic object may be produced from that invalid graph. Existing unknown-reference and duplicate-name diagnostics remain independently available; invalid input must not be repaired by dropping references.

## 6. Implemented and passing test coverage

PR #61 added tests for:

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

The implementation slice is merged and its exact-head stable/Rust 1.95 CI, strict Clippy, Supply Chain, bounded fuzz smoke, and CodeQL Rust/Actions checks passed. `BaselineV1` intentionally does not reject cycles; consumers requiring acyclic claim references must explicitly select `ClaimReferenceGraphV1`. Broader downstream workload scans and an independent semantic review remain open before recommending GraphV1 as a general default.
