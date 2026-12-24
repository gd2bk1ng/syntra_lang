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

The proposed `claim-reference-graph-v1` profile uses these unconditional per-intent ceilings:

| Bound | Proposed maximum | Counting rule |
|---|---:|---|
| Claim declarations | 1,024 | Every declaration occurrence, including duplicates |
| Evidence-reference occurrences | 4,096 | Every evidence member, including repeated and unresolved identifiers |

### Resource rationale

These are conservative design ceilings for one intent-local semantic graph, not limits on the number of intents or the size of a source file.

- The vertex ceiling permits a single intent with up to 1,024 named claims. That is intentionally far beyond the small claim sets expected for an ordinary declarative intent while still preventing one intent from behaving like an unbounded graph database.
- The edge ceiling permits four evidence-reference occurrences per claim on average at the maximum vertex count, with sharing and higher fan-in supported. Repeated references count separately because each still consumes parse/validation and source-span bookkeeping.
- The combined graph contains at most 5,120 vertices plus edge occurrences. Iterative Kosaraju performs a constant number of visits over those bounded structures; the algorithm therefore has a small, deterministic upper bound on graph work and does not depend on recursion depth.

For a compact 64-bit implementation, the existing `Span` has four `usize` fields (32 bytes). One forward edge record containing a target index and its source span is therefore about 40 bytes; a reverse adjacency entry can be an 8-byte edge index. At 4,096 references, those edge arrays are about 192 KiB. Two per-vertex vector headers for 1,024 claims are about 48 KiB, with finish-order, explicit DFS-stack, component, and index arrays adding only tens of KiB. This puts the planned graph workspace around 280 KiB before allocator overhead; the 1 MiB ceiling leaves more than 3× headroom. This is a representation estimate, not a measured allocation result. The implementation must instrument peak graph-workspace allocation on the supported 64-bit targets and demonstrate it remains at or below 1 MiB; the estimate must be revised if the actual representation differs.
- The implementation must keep graph-specific auxiliary memory within a documented 1 MiB per intent, excluding the already-existing AST/source buffers. It must use integer vertex/edge indices and retain source spans without cloning claim names or source text. If the chosen span/adjacency representation cannot meet that budget at the proposed ceilings, the limits must be reduced or the representation changed before implementation is accepted.

The repository does not yet provide production workload telemetry proving that every existing claim-heavy source fits these ceilings. They are therefore a resource-budget proposal, not an empirically validated workload claim. Before implementation is merged, run the current conformance corpus and representative project fixtures, record their maximum per-intent vertex/edge counts, and add dense-graph/memory-bound tests. If any supported fixture exceeds the proposed ceilings, revise the limits before coding rather than silently making that fixture invalid.

### Current in-repository conformance baseline (not production telemetry)

An audit of the current dedicated source-bound claim fixtures on `main` found 12 raw-source fixtures in `tests/source_bound_claims.rs`. The largest single intent in those fixtures contains **2 claim declarations and 1 evidence-reference occurrence**. The current source-pipeline fuzz seed `fuzz/seeds/source_pipeline/cognitive-blocks.syntra` contains no named claim declarations. This confirms the proposed ceilings are far above the small claim examples presently checked into the repository, but it does **not** establish fit for downstream user programs or future claim-heavy workloads. The fixtures are conformance tests, not a representative production corpus. The implementation gate therefore still requires a separate scan of all supported project examples/fixtures and any maintainer-approved representative projects, with maximum per-intent counts recorded before activation.

### Compatibility and version policy

The ceilings are **not retroactive** to the already-merged source-bound syntax slice. Applying them changes semantic-verifier acceptance for a claim graph that was previously accepted syntactically.

### Proposed public profile-selection contract

The current implementation has no semantic-profile selector: `SemanticVerifier::new(source)` constructs the existing verifier behavior. The implementation PR must therefore add an explicit API selection mechanism before any graph ceiling or cycle diagnostic becomes active.

Proposed API shape (names may be adjusted only with equivalent compatibility guarantees):

```rust
pub enum SemanticVerificationProfile {
    Current,
    ClaimReferenceGraphV1,
}

impl<'src> SemanticVerifier<'src> {
    pub fn new(source: &'src str) -> Self; // remains Current
    pub fn with_profile(
        source: &'src str,
        profile: SemanticVerificationProfile,
    ) -> Self;
}
```

- `SemanticVerifier::new(source)` remains behaviorally equivalent to the PR #57 verifier. It continues the existing structural/name/same-intent reference checks and does not newly reject cycles or apply the proposed graph ceilings.
- `SemanticVerifier::with_profile(source, SemanticVerificationProfile::ClaimReferenceGraphV1)` explicitly opts a caller into the new graph contract. Only this profile performs cycle rejection and enforces the 1,024 / 4,096 ceilings.
- The selected profile must be retained in the verification result/report or an equivalent immutable build record so two hosts cannot silently claim equivalent verification while using different acceptance rules.
- The profile selector is an API/configuration choice made by the compiling host; this policy does not invent a source directive or change the grammar. A project must explicitly select and record the profile as a compatibility migration.
- The broader language/API/IR versioning policy is not yet established in the repository. Before implementation is merged, maintainers must either ratify this named verifier-profile API as the compatibility boundary or complete the broader versioned-language policy and map this profile to it. Do not treat Rust's `edition = "2024"` as a SyntraLang semantic edition.

- The limits are normative and non-configurable within `claim-reference-graph-v1`; compiler flags, host memory, or machine class must not change whether the same source passes this profile.
- The already-merged source-bound claim profile from PR #57 is unchanged: it continues same-intent reference/name validation, but it does not claim acyclicity. `claim-reference-graph-v1` must be an explicit verifier conformance-profile/edition selection and must not silently become the default for existing projects.
- A project opts into `claim-reference-graph-v1` as a versioned compatibility change. Within that profile the caps are unconditional; no local configuration setting can expand them. An input over either cap receives a deterministic diagnostic and no verified graph result under that profile.
- The implementation PR must identify the repository's actual profile/edition mechanism and record the migration/selection path before it activates this policy. If there is no existing mechanism, adding one is a prerequisite; do not invent an undocumented source directive or silently bump the whole language edition.
- The implementation PR must introduce an explicit semantic-verification profile/version boundary (or a language minor-edition bump if that is the repository's chosen compatibility mechanism) before applying the limits. It must not silently change the acceptance behavior of the existing profile.
- Under `claim-reference-graph-v1`, an over-limit intent receives the specified deterministic resource-limit diagnostic and produces no verified semantic object. No edge or claim may be dropped to fit the budget.
- A future increase or decrease to either ceiling requires a reviewed profile/compatibility update, updated conformance boundaries, and resource rationale. A local configuration override cannot expand the normative maximum.

The limits are proposed contract values, not existing implementation guarantees. They must be represented by named constants and covered at the exact boundary and one-over-boundary.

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
