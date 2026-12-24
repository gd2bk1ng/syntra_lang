# Cognitive Integrity Architecture
**Status:** Design specification — proposed architecture, grounded in the current SyntraLang implementation
**Scope:** Provenance, epistemic integrity, capability/effect authority, intent/governance, execution-mode boundaries, and controlled adaptation
**Implementation policy:** This document defines contracts and acceptance criteria. It does not claim that proposed runtime behavior is implemented.
## 1. Purpose
SyntraLang is intended to make cognitive computation inspectable and governable without coupling the language to a particular model provider, inference engine, or execution backend.
The central architectural objective is **cognitive integrity**: preserving the distinction between what a system intends, what it observes or knows, how it derives conclusions, what authority it possesses, what action it requests, what effect occurs, and what governance permits.
The architecture therefore treats the following as separate semantic objects and trust boundaries:
1. intent and goals;
2. observations, knowledge, evidence, and uncertainty;
3. inference and derived claims;
4. proposed actions;
5. capabilities and authority;
6. declared and actual effects;
7. governance, approval, and policy decisions;
8. provenance and audit history.
A future implementation must preserve these distinctions across the full pipeline rather than collapsing them into comments, labels, or opaque runtime metadata.
## 2. Current implementation boundary
The current pipeline is:
```
Source
  -> Lexer
  -> Parser
  -> Raw AST
  -> structural invariant validation
  -> ValidatedProgram
  -> SemanticVerifier
  -> VerifiedProgram
  -> SemanticProgram
  -> CognitiveIrProgram
```
The repository currently provides foundational support for:
- source spans and source-aware diagnostics;
- intent, goal, effect, uncertainty, and governance syntax;
- structural AST validation;
- proof-state separation between validated and verified programs;
- epistemic bindings and confidence-state primitives;
- semantic normalization;
- provider-neutral Cognitive IR;
- effect/capability verification in bounded areas;
- a separate runtime invocation coordinator;
- a separate runtime capability ledger with affine ownership and lifecycle controls.
The runtime capability ledger is an authority foundation, not a complete sandbox. Static verification is not runtime authorization, and language syntax cannot by itself establish that a host operation is safe.
The following are **not currently established by this document**:
- durable identity across process restarts;
- persistent provenance storage;
- complete evidence graphs;
- general uncertainty propagation;
- complete intent-to-action governance enforcement;
- complete effect-to-capability enforcement;
- trusted host isolation;
- complete untrusted execution isolation;
- model inference;
- persistent cognitive memory;
- adaptive planning;
- autonomous self-modification.
Those items require separate implementation and verification stages.
## 3. Cognitive integrity model
The intended semantic flow is:
```
Observation
    |
    v
Evidence / provenance
    |
    v
Claim or knowledge state
    |
    v
Inference
    |
    v
Policy / governance decision
    |
    v
Proposed action
    |
    v
Capability + effect authorization
    |
    v
Authorized execution
    |
    v
Observed effect + audit record
```
This is a conceptual model, not a claim that every node exists in the current compiler.
The important invariant is that later stages must not silently manufacture information or authority that earlier stages did not establish.
For example:
- confidence is not evidence;
- an observation is not automatically a verified fact;
- an intent is not an authorization;
- a declared effect is not a granted capability;
- a capability is not proof that a particular action is policy-approved;
- a proposed action is not an executed effect;
- a successful execution is not proof that the original reasoning was correct.
## 4. Provenance architecture
### 4.1 Provenance as lineage
Provenance should eventually be represented as structured lineage rather than as arbitrary strings attached to values.
A conceptual provenance record contains:
- a stable claim/observation/action identifier;
- source or origin identity;
- source location where applicable;
- acquisition or observation time;
- trust classification;
- references to supporting evidence;
- derivation relationship;
- transformation history;
- uncertainty state;
- policy decisions affecting admissibility;
- authorization and execution records where applicable.
A conceptual graph is:
```
Evidence A ----+
               |
Evidence B ----+--> Inference I --> Claim C --> Policy P --> Action A
               |                         |
Evidence C ----+                         +--> uncertainty / provenance
```
The graph must preserve relationships rather than merely copying the final text of a conclusion.
### 4.2 Provenance preservation
Future compiler stages should define explicit rules for provenance preservation during:
- parsing;
- semantic normalization;
- inference/derivation;
- Cognitive IR lowering;
- runtime planning;
- execution;
- persistence;
- replay and audit.
A transformation that discards provenance must be explicit and justified. It must not happen accidentally because a value was lowered to a simpler runtime representation.
### 4.3 Provenance integrity
Provenance metadata must not become a trust oracle merely because it is present.
The architecture must distinguish:
- **asserted provenance:** supplied by an input or caller;
- **verified provenance:** checked against a trusted source or mechanism;
- **derived provenance:** produced by a verified transformation;
- **unknown provenance:** unavailable or unverifiable.
A model-generated statement such as "source=trusted" is not equivalent to a host-verified source identity.
## 5. Epistemic integrity
The existing epistemic layer provides a foundation for representing epistemic state and confidence. The next architectural step is to connect those states to evidence and derivation without conflating them with semantic types or runtime authority.
### 5.1 Evidence-backed claims
A future evidence contract should allow a verifier or runtime policy to ask:
- What supports this claim?
- Which evidence is direct versus derived?
- Is the evidence available and valid for this scope?
- What assumptions were introduced?
- What uncertainty remains?
- Has the evidence been transformed or invalidated?
- Which policy admits this claim for the requested operation?
A numeric confidence value alone must never satisfy an evidence-required policy.
### 5.2 Uncertainty propagation
Future semantic rules should define how uncertainty moves through operations.
At minimum, the design must distinguish:
- deterministic results;
- observed but incomplete information;
- assumptions;
- probabilistic or model-derived conclusions;
- unresolved alternatives.
A deterministic policy decision must not silently treat an exploratory or uncertain result as an established fact.

**Current first-layer verifier behavior (2026-12-23):** direct unknown goal condition/target values and unknown arguments to `deterministic_gate`, `control_gate`, `assert`, and `assert_confidence` are rejected with `SYN2002`; deterministic literal inputs remain admissible, and every probabilistic state—including an asserted confidence of `1.0`—is rejected by the same gate contract. This is a narrow static-verifier rule, not a complete probabilistic type system. The current source grammar does not bind an intent-level confidence scalar to a particular local value. The `resolve` and `resolve_confidence` operations now preserve the argument's inferred epistemic state; wrapping an unknown or sub-unit probabilistic value cannot promote it to deterministic. `assert_confidence` is a deterministic gate alias and rejects unknown or missing input with `SYN2002`. These are still static state checks only: they do not independently verify evidence quality, bind aggregate confidence to a source value, authenticate source provenance, calibrate confidence, or authorize host effects. Evidence-backed admission remains open.
## 6. Capability, effect, and authority
SyntraLang already distinguishes static capability/effect concepts from the production runtime capability ledger.
The intended long-term authority chain is:
```
Language declaration
      |
      v
Static verification
      |
      v
Runtime capability ownership
      |
      v
Effect authorization
      |
      v
Trusted host / Kernel policy
      |
      v
Actual host operation
```
Each layer answers a different question.
| Layer | Question |
|---|---|
| Syntax | What does the program request or declare? |
| Semantic verifier | Is the request structurally/semantically admissible? |
| Runtime ledger | Does this execution possess the required authority instance? |
| Effect policy | Is this capability permitted for this effect? |
| Trusted host / Kernel | Is the real-world operation allowed and safely executed? |
No layer should be treated as a substitute for the others.
### 6.1 Capability non-forgeability
The runtime capability ledger already uses unique identity, ownership, affine consumption, transfer ancestry, lifecycle validation, and host-provisioning authority.
Future work must preserve the principle that authority is obtained through trusted issuance and controlled transfer, not by constructing a syntactic value that looks like a capability.
The language cannot make a capability non-forgeable if the trusted host supplies equivalent authority through an unrestricted side channel.
### 6.2 Effect-to-capability compatibility
A future verifier/runtime contract should establish a machine-checkable relationship between:
```
requested effect
      <-> required capability class
      <-> possessed capability instance
      <-> governing policy
```
Static compatibility should be checked before runtime execution. Runtime ownership and lifecycle must then be checked at the actual execution boundary.
## 7. Intent and governance
Intent, goal, observation, reasoning, proposed action, authorization, and actual effect must remain distinguishable.
A useful future lifecycle is:
```
Intent
  -> Goal
  -> Observation / Evidence
  -> Reasoning
  -> Proposed Action
  -> Governance Decision
  -> Authorization
  -> Execution
  -> Effect
  -> Audit
```
### 7.1 Approval is an event, not a label
A future approval representation should carry enough information to establish:
- who or what authorized the action;
- what scope was authorized;
- which action/effect was covered;
- when authorization occurred;
- expiry or revocation where required;
- relevant policy version;
- provenance of the approval event.
A field containing `approved = true` must never be sufficient to establish authority.
### 7.2 Human approval boundary
Human approval belongs at the governance boundary and must not be confused with model confidence or model-generated intent.
The trusted runtime must enforce the approval contract. A language construct can describe the requirement, but syntax alone cannot force a human to approve an operation.
## 8. Deterministic and exploratory computation
SyntraLang should eventually make the distinction between deterministic and exploratory computation explicit.
### Deterministic regions
Examples include:
- structural validation;
- semantic verification;
- capability identity validation;
- policy evaluation;
- resource accounting;
- deterministic arithmetic where applicable.
These regions should have reproducible semantics and strict acceptance criteria.
### Exploratory regions
Examples include:
- hypothesis generation;
- probabilistic inference;
- search;
- simulation;
- model-generated candidate plans;
- uncertain world-model reasoning.
Exploratory output may be useful without being authoritative.
### Admission boundary
An exploratory result entering a deterministic decision should carry explicit epistemic/provenance state and satisfy the policy required by the receiving operation.
The architecture must prevent an implicit type conversion such as:
```
uncertain result -> trusted fact
```
without a defined verification/admission step.
## 9. Controlled adaptation
Future self-modification or adaptive behavior must be governed as a lifecycle, not exposed as an unrestricted mutation primitive.
The intended conceptual sequence is:
```
Propose
  -> Justify
  -> Verify
  -> Authorize
  -> Apply
  -> Evaluate
  -> Retain / Roll back
```
Adaptation must declare:
- what is permitted to change;
- why the change is proposed;
- what evidence supports it;
- what authority is required;
- what invariants must remain true;
- how the result is evaluated;
- how rollback is performed.
Self-modification must never implicitly grant additional capability, bypass governance, or rewrite its own authorization rules.
## 10. Threat model
The architecture assumes that cognitive systems can produce incorrect, misleading, stale, adversarial, or deliberately deceptive outputs.
Relevant threat classes include:
1. **Provenance forgery** — fabricated source identity or evidence metadata.
2. **Confidence laundering** — presenting a high confidence value as evidence.
3. **Authority confusion** — treating intent, capability declarations, or model output as authorization.
4. **Capability forgery** — constructing or replaying authority identifiers outside the trusted issuance path.
5. **Cross-context authority reuse** — using a capability, invocation, or approval from another runtime context.
6. **Stale authorization** — applying an old approval or policy decision after relevant state changed.
7. **Provenance loss** — dropping evidence or derivation links during compilation/lowering.
8. **Uncertainty collapse** — silently converting uncertain output into deterministic state.
9. **Governance bypass** — invoking a host effect through an alternate interface that skips policy.
10. **Adaptation escalation** — using an authorized change mechanism to acquire broader authority.
11. **Audit forgery** — allowing the subject of an action to rewrite the authoritative record of that action.
12. **Confused-deputy behavior** — causing a trusted host or Kernel component to exercise authority on behalf of an untrusted requester beyond the requester's policy scope.
The language verifier can address only a subset of these threats. Runtime and trusted-host controls are mandatory for threats involving actual authority, secrets, external effects, or isolation.
## 11. Trust boundaries
The following boundaries should remain explicit:
```
Untrusted source / agent
          |
          v
Parser + structural validation
          |
          v
Semantic verification
          |
          v
Cognitive IR
          |
          v
Trusted Kernel/runtime boundary
          |
          +--> capability authority
          +--> policy / governance
          +--> memory
          +--> provider adapters
          +--> host effects
```
The language layer must not assume that the downstream runtime is trustworthy merely because source verification succeeded.
Conversely, the trusted runtime must not treat model output or source declarations as authoritative credentials.
## 12. Acceptance criteria for future implementation
A future cognitive-integrity feature should not be considered complete merely because syntax and positive examples exist.
At minimum, the implementation stage should provide:
### Contract
- explicit semantic contract;
- defined trust boundary;
- defined failure behavior;
- compatibility/versioning expectations.
### Positive behavior
- representative valid programs;
- end-to-end propagation through the intended pipeline;
- observable audit/provenance behavior where applicable.
### Negative behavior
- forged identifiers rejected;
- stale state rejected;
- wrong-owner/wrong-context operations rejected;
- unauthorized effects rejected;
- missing evidence rejected where policy requires evidence;
- uncertainty-to-certainty promotion rejected unless explicitly justified.
### Atomicity
Where mutable authority is involved:
- preflight before mutation;
- version or state validation;
- no partial mutation on rejection;
- deterministic failure behavior;
- structural invariant validation after successful transitions.
### Adversarial verification
- deterministic state-model tests where state machines are involved;
- generated rejection sequences for authority boundaries;
- independent reference models where practical;
- replay of stale and cross-context objects;
- explicit tests for provenance loss and policy bypass.
### Runtime verification
Where host effects are involved:
- trusted-host integration tests;
- isolation review;
- policy enforcement tests;
- credential/secret boundary tests;
- failure and recovery behavior.
## 13. Engineering order
The recommended implementation order is:
1. **Provenance architecture** — define identifiers, lineage edges, trust classes, preservation rules, and audit boundaries.
2. **Evidence and epistemic propagation** — connect evidence to claims and define uncertainty transitions.
3. **Effect-to-capability contracts** — connect static effect declarations to runtime authority requirements.
4. **Intent-to-action governance** — define proposal, approval, authorization, and execution semantics.
5. **Deterministic/exploratory boundaries** — define admission rules for uncertain results.
6. **Controlled adaptation** — implement gated change with verification, authorization, evaluation, and rollback.
This ordering deliberately builds on existing SyntraLang foundations rather than introducing a parallel cognitive runtime inside the language crate.
## 14. Non-goals
This architecture does not propose:
- replacing foundation models;
- embedding a model provider into SyntraLang;
- making the language itself a sandbox;
- treating static verification as proof of host safety;
- implementing persistent memory in the compiler;
- implementing hardware telemetry in the compiler;
- granting autonomous agents unrestricted host authority;
- making confidence values equivalent to truth;
- making governance a cosmetic annotation system.
## 15. Definition of done for this document
This document is complete as a design checkpoint when:
- current implementation and proposed architecture are clearly separated;
- provenance, epistemics, authority, governance, execution modes, and adaptation are connected by explicit contracts;
- trusted-host responsibilities are identified;
- threats and non-goals are documented;
- future implementation has measurable acceptance criteria.
Implementation of these contracts requires separate reviewed stages and must not be inferred from the existence of this document.