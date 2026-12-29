# SyntraLang Trusted-Host Integration Contract

**Status:** Design contract for independent application integrators; no trusted-host implementation or enforcement evidence is claimed.
**Scope:** The boundary between the SyntraLang library, an adopter-selected model provider, and the adopter's trusted host.

## 1. Governing principle

SyntraLang compiles and verifies language input and produces a provider-neutral description of cognitive requirements. It does not select or invoke a model provider, authenticate a user, approve an operation, execute an operating-system effect, or prove that a host enforces policy.

The integrating application owns the trusted host. That host is responsible for identity, approval, provider selection, resource enforcement, effect authorization, durable audit, and every external side effect. Syntra Kernel may implement this role, but it is optional and is not a dependency of SyntraLang.

The trust boundary is:

```text
untrusted source / model output
            |
            v
SyntraLang front end and verifier
            |
            v
verified semantic model + declarative Cognitive IR
            |
            v
adopter's trusted host <---- authenticated user / policy authority
       |       |
       |       +---------- provider adapter (local or remote)
       |
       +----------------- audited effect adapters
            |
            v
filesystem / process / network / storage / external services
```

Only the trusted host may turn a requested capability or provider response into an external effect. Model output, source declarations, parsed approval labels, and runtime-local identifiers are untrusted inputs to that decision.

## 2. Responsibility allocation

| Concern | SyntraLang responsibility | Trusted-host responsibility |
|---|---|---|
| Source and syntax | Lex, parse, preserve spans, reject malformed input. | Select source origin, caller, and admission policy. |
| Semantic validity | Produce `VerifiedProgram` only after implemented structural and semantic checks. | Decide whether this program is permitted in the current tenant, user, session, or deployment. |
| Goals, effects, uncertainty, governance | Preserve and expose normalized declarative metadata. | Interpret supported declarations under application policy; reject unknown or unsupported requirements. |
| Execution policy | Provide a typed, versioned, locally validated policy representation. | Select effective limits and enforce them against actual processes, providers, storage, and network boundaries. |
| Model provider | Remain provider-neutral; expose model capability and execution-mechanism vocabulary. | Select, configure, isolate, monitor, and pay for any provider. |
| Identity and approval | No identity provider or approval authority is implied by source text. | Authenticate principals; bind approval to an exact action, target, policy, and expiry; prevent replay. |
| Host effects | Provide runtime/capability bookkeeping primitives, not OS sandboxing. | Gate every filesystem, process, network, provider, storage, and other external operation. |
| Audit | Expose in-memory runtime lifecycle/audit records. | Persist, protect, authorize, export, retain, and recover durable evidence. |

## 3. Current library behavior integrators must account for

### 3.1 Compilation is not execution

- `compile_source` lexes, parses, structurally validates, and semantically verifies source. It returns a `VerifiedProgram` or diagnostics.
- `compile_cognitive_ir` lowers verified source into a provider-neutral `CognitiveIrProgram`.
- Neither function invokes a model, opens a network connection, performs an effect, creates a host credential, or authorizes execution.
- `SemanticProgram` preserves intent, goal, effect, uncertainty, governance, and callable information. These values are semantic metadata, not host credentials.

### 3.2 Intent metadata is not automatically an enforcement policy

The current `compile_cognitive_ir` path attaches `ExecutionPolicy::default()`. It does not translate intent `effects`, `governance`, `approval`, or `constraint` members into host permissions or into `ExecutionPolicy` fields.

Consequently:

- `effects { Network }` does not enable networking or authorize a request.
- `governance { approval reviewer }` does not authenticate a reviewer or record an approval.
- A governance constraint remains verified semantic metadata; it is not automatically installed as a firewall, quota, or resource limit.
- The host must explicitly map supported semantic requirements to its own authenticated, enforceable policy. Unknown requirements must be rejected or handled by an explicitly documented safe policy, never silently widened.

### 3.3 Validate and snapshot execution policy before host use

`CognitiveIrProgram.execution` is public mutable configuration. It is not itself a validated proof-state or an authorization token. A caller may change it after compilation.

Before using that configuration, the host should create and validate the versioned immutable snapshot:

```rust
use syntra_lang::{
    EXECUTION_POLICY_SCHEMA_VERSION,
    VersionedExecutionPolicy,
    compile_cognitive_ir,
};

fn checked_policy(source: &str) -> Result<(), String> {
    let ir = compile_cognitive_ir(source).map_err(|error| format!("{error:?}"))?;
    let envelope = VersionedExecutionPolicy::new(
        EXECUTION_POLICY_SCHEMA_VERSION,
        ir.execution.clone(),
    );
    let validated = envelope
        .validate()
        .map_err(|errors| format!("invalid execution policy: {errors:?}"))?;

    // The host consumes this immutable snapshot, not the mutable `ir.execution`.
    let effective_policy = validated.policy().policy();
    assert!(effective_policy.constraints.local_only);
    assert!(!effective_policy.constraints.allow_network);
    assert!(!effective_policy.constraints.allow_paid_services);
    Ok(())
}
```

Policy validation rejects unsupported schema versions and internally contradictory or malformed policy values. The validated snapshot is immutable through its public API. It is not signed, authenticated, bound to a user/session, a capability token, or proof of external enforcement. The schema version is a typed in-process contract; it is not yet a permanent serialized wire format.

The host should bind the validated snapshot to the exact program revision, provenance/context, caller, session, and approval record in its own protected execution record. It must not accept a policy snapshot from one program or principal and reuse it for another without an explicit authorization decision.

### 3.4 Provider neutrality

SyntraLang has no model-provider adapter interface and no mandatory inference dependency. The host chooses an adapter that satisfies the validated requirements and its own deployment rules. A provider's self-reported `local`, `offline`, `paid`, or `network-disabled` metadata is not sufficient evidence; enforcement must be observed at the process and network boundary.

A provider response is untrusted content. It may propose an operation, but it cannot directly invoke a host effect or create authority. Every tool/effect request returns to the trusted host for authorization and policy enforcement.

### 3.5 Declared claim types are not host type proofs

A source claim may declare a type name and generic arguments. SyntraLang preserves that `TypeRef` syntax and provenance, but does not resolve it through an adopter registry or inspect a runtime value. A claim declaration such as `reading: SensorReading<Metric>` does not prove that an external value exists, is well-formed, came from a trusted source, or is authorized for use.

The adopter owns canonical type identity, registry revision/authentication, bounded value validation, schema compatibility rules, and any host-internal proof result. Unknown names, ambiguous aliases, unsupported generic arguments, revoked schemas, malformed values, and resource-limit failures must fail closed when type-dependent use is required. Type conformance and evidence authenticity remain separate; neither alone authorizes an effect. See [HOST_TYPE_REGISTRY_CONTRACT.md](HOST_TYPE_REGISTRY_CONTRACT.md) for the design contract. No type registry or receipt implementation is currently claimed.

### 3.6 Runtime and audit limitations

The current runtime coordinator and capability ledger provide bounded lifecycle, ownership, and in-memory audit bookkeeping. They do not sandbox the process, authenticate the host, restrict OS permissions, mediate arbitrary syscalls, or create durable/tamper-evident audit storage. A coordinator capability identifier is not an OS credential. An in-memory event is not proof that an external effect occurred.

## 4. Required trusted-host bootstrap sequence

1. **Establish the trust root.** Start under a known service identity and protected configuration. Load authenticated policy and key material from a controlled source. Do not derive authority from source text, model output, or caller-supplied identity strings.
2. **Admit and compile input.** Authenticate the caller and establish input size/resource limits before parsing. Run `compile_source` or `compile_cognitive_ir`. Reject diagnostics; do not execute partially parsed or semantically invalid input.
3. **Validate policy.** Construct a `VersionedExecutionPolicy` using the supported schema version. Validate it and retain the immutable snapshot. Reject unknown schema versions and contradictory fields. Apply host-owned policy ceilings; the program cannot widen them.
4. **Resolve requirements.** Map declared semantic requirements to known model capabilities and mechanisms. Reject unsupported or ambiguous requirements. Choose a provider only within host policy. Do not infer a provider from a model's free-form response.
5. **Authorize the exact operation.** Authenticate user/service identity and evaluate authorization for the specific program, provider, operation, target, and session. Bind approvals to that exact scope and expiry. Reject replayed, expired, missing, or cross-principal approvals.
6. **Issue scoped authority.** Create short-lived, least-privilege host capabilities for the required operations only. Bind them to the intended principal, invocation, resource, and policy revision. Avoid ambient filesystem, process, network, or provider credentials.
7. **Gate every effect.** Route all external effects through trusted adapters/reference monitors. Check capability ownership, approval, policy, target, and remaining budget immediately before the effect. Close bypass paths and avoid direct provider/tool execution from untrusted model output.
8. **Enforce real boundaries.** Apply OS/container permissions, filesystem roots, process allowlists, egress controls, storage/residency controls, provider billing restrictions, and measured resource limits. A boolean field or configuration file alone is not enforcement.
9. **Record durable evidence.** Persist authorization decisions and effect outcomes in a protected audit system when required. Record enough metadata to reconstruct who authorized what, under which policy/program version, and what was independently observed. Minimize or redact prompts, customer content, secrets, and personal data.
10. **Fail closed and recover safely.** Missing identity, invalid approval, unsupported policy, unavailable enforcement, exhausted resource budgets, audit failure when audit is required, or adapter uncertainty must block the protected effect. Define cleanup, retry/idempotency, and incident handling without silently replaying an operation.

## 5. Default policy interpretation

The current `ExecutionPolicy::default()` is local-first and conservative:

- `local_only = true`;
- `allow_network = false`;
- `allow_paid_services = false`;
- `require_audit_trail = true`;
- preferred mechanisms are deterministic, cache, memory, and local model;
- the default cost cap is explicitly zero policy units (`max_cost_units = Some(0)`); this is not a dollar amount unless an adopter defines the unit. Other resource limits are unspecified unless set.

These values express a requested policy. They do not prove that a provider, subprocess, plugin, or host cannot use a network or incur a charge. To claim offline operation, the host must prevent and independently observe egress across all relevant processes and adapters. Unspecified CPU, memory, latency, and energy limits require host-owned safe defaults; `None` is not a zero limit.

## 6. Minimum host conformance evidence

For every supported deployment, retain reproducible positive, negative, bypass, and failure-mode tests at the actual enforcement boundary.

| Area | Minimum evidence |
|---|---|
| Provider/network/paid access | Allowed/denied provider selection; offline egress observation; alternate-client and subprocess bypass attempts; paid-service/billing denial; enforcement-service failure. |
| Data protection | Storage location, retention/deletion, telemetry, redaction, cross-boundary transfer, and unapproved-path tests. |
| Resource budgets | Measured CPU, memory, latency, energy, and cost limits; boundary and over-limit behavior; safe degradation. |
| Identity/approval/capabilities | Missing, forged, expired, revoked, replayed, wrong-user, and wrong-session approval; least-privilege checks. |
| Durable audit | Persistence, integrity, access control, retention, export, recovery, alteration/deletion detection, and storage-failure behavior. |
| External effects | Independent observation of filesystem, process, network, provider, and storage effects; denied and failure cases. |

A unit test of a policy mapper, a provider's self-description, a UI screenshot, a successful library call, or an in-memory runtime event is not sufficient evidence of host enforcement. Record exact source revisions, host build, configuration, test harness, observed outputs, reviewer, and evidence references. Never put credentials or customer payloads in public evidence.

## 7. Assurance and release boundary

This document defines design responsibilities and an integration sequence. It does not certify an implementation, prove an adopter's controls, or claim SOC 2, ISO/IEC 27001, privacy-law, or security compliance. Independent review of runtime authority, OS isolation, provider bypasses, and actual host effects remains required before enabling untrusted program execution. That execution remains disabled in SyntraLang.

The library must remain useful without Syntra Kernel, Syntra OS, a hosted Syntra account, a particular provider, or a paid model API. Provider-specific adapters and host enforcement belong in the integrating application or a separately governed runtime layer.
