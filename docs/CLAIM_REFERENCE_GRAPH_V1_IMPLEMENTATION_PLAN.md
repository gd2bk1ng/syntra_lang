# Claim Reference Graph v1 Implementation Plan and Workload Census

**Status:** Design/implementation gate; cycle detection remains NOT IMPLEMENTED  
**Baseline:** \`main\` at \`46c5b16636bb24dd60ca4f1f8cebbbca5d8cf57a\` (PR #58 docs-only policy merge)  
**Policy:** \`docs/CLAIM_REFERENCE_CYCLE_POLICY.md\`  
**Compatibility rule:** Existing default verification remains unchanged. The graph contract is opt-in.

## 1. Current verified behavior

The verifier collects claim names per intent before checking claim evidence references. Forward references within one intent are accepted. Unknown and cross-intent references are rejected. Duplicate declarations and local-binding shadowing are rejected. The verifier currently does **not** detect self-reference or multi-claim cycles, and does not enforce the proposed graph limits.

The source-bound claim IR retains the declared type, confidence, source labels, evidence identifiers, and source provenance. Those values remain declarative metadata; graph acyclicity must not promote epistemic state, prove a TypeRef, authenticate evidence, or authorize execution.

## 2. In-repository source census

The following checked-in source examples were inspected at the baseline commit:

| Source | Observed claim declarations |
|---|---:|
| \`fuzz/seeds/source_pipeline/cognitive-blocks.syntra\` | 0 |
| \`fuzz/seeds/source_pipeline/malformed-recovery.syntra\` | 0 |
| \`fuzz/seeds/source_pipeline/unicode-and-escapes.syntra\` | 0 |
| \`fuzz/seeds/source_pipeline/valid-function.syntra\` | 0 |
| \`tests/simple.astra\` | 0 |
| \`tests/source_bound_claims.rs\` dedicated raw-source corpus | 12 raw-source fixtures; maximum 2 claims and 1 evidence reference in one intent |

The dedicated fixture count and maximum are from the existing merged policy audit. This census is deliberately not described as a complete scan of every source string embedded in every test module. It is not production telemetry. No downstream consumer source corpus or representative user workload has been supplied to this repository baseline.

**Workload gate:** Before the profile is made generally available or recommended to downstream projects, scan the supported examples/test corpus and maintainer-approved representative downstream projects. Record maximum per-intent vertices and edge occurrences, plus any compatibility impact. Any fixture exceeding the proposed ceilings requires a policy revision before activation.

## 3. Proposed compatibility/API boundary

Add a public \`SemanticVerificationProfile\` enum:

- \`BaselineV1\`: the exact pre-GraphV1 semantic acceptance behavior. It preserves the existing verifier's accept/reject decisions for claim-reference cycles: cycles remain accepted when all other semantic checks pass.
- \`ClaimReferenceGraphV1\`: the same baseline semantic checks plus opt-in graph validation with the 1,024 declaration and 4,096 evidence-occurrence limits; self-reference and multi-claim cycles are rejected.

Compatibility requirements:

- \`SemanticVerifier::new(source)\` defaults explicitly to \`BaselineV1\`.
- Add \`SemanticVerifier::with_profile(source, profile)\`; no default acceptance change.
- Add \`compile_source_with_profile(source, profile)\` and \`compile_cognitive_ir_with_profile(source, profile)\`; existing convenience APIs default to \`BaselineV1\`.
- Retain the selected profile in \`VerifiedProgram\` and \`SemanticProgram\`, with read-only getters, so downstream compilation can record the exact semantic acceptance profile used.
- Mark the public enum `#[non_exhaustive]` so future profile variants do not force downstream exhaustive-match changes.
- Provide a stable `as_str()` identifier for each profile (`baseline-v1`, `claim-reference-graph-v1`) so audit records do not depend on Rust debug formatting.
- Treat profile names as versioned semantic-verifier acceptance contracts. Changes that alter acceptance under an existing profile require an explicit compatibility decision and a new profile version where necessary; do not silently redefine a named profile.
- This profile version is independent of the SyntraLang source grammar/edition, compiler package version, public API version, and semantic IR schema version. Do not add a source directive, change grammar, or reinterpret Cargo's Rust edition as SyntraLang's semantic version.
- Keep \`ClaimReferenceGraphV1\` limits normative and non-configurable.

**Maintainer design decision:** The repository adopts \`SemanticVerificationProfile\` as the narrow, versioned semantic-verifier acceptance boundary for this feature. \`BaselineV1\` preserves the pre-GraphV1 acceptance behavior and remains the default for existing convenience APIs; \`ClaimReferenceGraphV1\` is explicit opt-in. The profile version is independent of source grammar/edition, compiler package version, public API version, and semantic IR schema version. This does not resolve or replace the broader language/API/IR versioning policy, and it does not claim to version the whole language.

## 4. Proposed graph validation

For each intent, independently:
1. First count all claim declaration occurrences and evidence-reference occurrences in source order, including duplicate and unresolved entries. Stop at the first excess item before allocating graph adjacency.
2. If duplicate claim names or unresolved references exist, preserve existing diagnostics and skip cycle analysis for that ambiguous intent.
3. Assign vertices in declaration order. Resolve identifier references within the current intent only.
4. Use an iterative strongly connected component algorithm (iterative Kosaraju) with explicit stacks; no recursive DFS and no claim-value evaluation.
5. A self-edge or a multi-vertex strongly connected component is cyclic. Do not report acyclic descendants.
6. For each cyclic component, choose the earliest internal evidence-member span as the primary span and list claim names in declaration order. Sort component diagnostics by source position.
7. Any cycle or graph-limit diagnostic prevents a verified result under \`ClaimReferenceGraphV1\`. No partial graph or dropped edge may be accepted.

The implementation should use fixed-index adjacency structures and source-borrowed identifiers; graph indexes, adjacency lists, and traversal state must not clone claim names or source buffers. Final cycle-diagnostic messages may copy the names needed for deterministic diagnostics, but those message buffers, diagnostic records, and actual growth in the verifier's destination diagnostics vector are graph-specific auxiliary storage and must be included in the 1 MiB ceiling before unbounded diagnostic allocation. Reserve the required destination slots before constructing messages, include the actual capacity increase (with one slot reserved for a bounded resource-limit diagnostic), and measure actual message/temporary-vector capacities in the graph builder. The memory accounting must document whether allocator metadata is excluded and must conservatively account for all graph-owned vector buffers and per-component diagnostic storage.

## 5. Required tests

- BaselineV1 preserves pre-GraphV1 acceptance for self-reference and multi-claim cycles.
- Opt-in profile rejects self-reference, two-node and longer cycles.
- Multiple disconnected cycles produce deterministic one-per-component diagnostics.
- Acyclic downstream tail vertices are not named as cyclic.
- Forward acyclic references and shared targets are accepted.
- Separate intents have separate graph namespaces.
- Duplicate and unknown references retain their existing diagnostics and do not become a clean graph.
- Exact 1,024 / 1,025 declaration and 4,096 / 4,097 edge boundaries.
- Dense graph remains bounded and deterministic.
- Graph workspace accounting remains at or below 1 MiB on supported targets.
- Verified result and semantic IR retain the selected profile.
- Profile validation does not alter confidence, TypeRef metadata, sources, provenance, or epistemic state.

## 6. Non-goals

This pass is structural graph validation only. It does not evaluate claim expressions, retrieve evidence, prove TypeRefs, authenticate sources, verify signatures or freshness, issue resolution receipts, promote epistemic state, create grants, or enable effects/network/provider execution.

## 7. Merge/activation gates

Keep the implementation in draft until:
- the profile/API compatibility boundary is explicitly ratified;
- workload inventory covers all supported project fixtures and representative downstream inputs;
- measured graph workspace meets the 1 MiB ceiling;
- exact boundary/adversarial tests pass on supported toolchains;
- independent semantic review finds no unresolved material issue.

Until the implementation and workload gates pass, \`compile_source\` and \`SemanticVerifier::new\` continue to default to \`BaselineV1\`; consumers must not assume claim references are acyclic unless they explicitly select \`ClaimReferenceGraphV1\`.
