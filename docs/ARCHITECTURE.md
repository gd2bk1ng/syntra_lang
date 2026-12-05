# SyntraLang Architecture

Status: **integrated foundational architecture — pre-alpha; source checkpoint verified**

Historical integration baseline: `de131804545a373378e0f8fab829bd0a65815efb` passed formatting, check, all-target tests (200 passed), and Clippy on the maintainer's 8 GB fanless Linux rig using rustc/cargo 1.99.1; GitHub Actions run #350 passed on that exact commit. Subsequent runtime and policy audits SYS-001 through SYS-008 are recorded in [Implementation Status](IMPLEMENTATION_STATUS.md) and [System Audit](SYSTEM_AUDIT.md). At the SYS-008 documentation checkpoint `10cc7bef726e4d943012a5f339997dd835aa2288`, the maintainer reported 362 all-target tests passing, plus all-target check, Clippy with warnings denied, scoped rustfmt, and `git diff --check`. SYS-009 integrated Rust 1.95/stable CI and the active Protect main ruleset. SYS-010 supply-chain and product-architecture work merged through PR #10; SEC-02 CodeQL SAST merged through PR #12 (merge commit `77ff133675e05e4072b0be144c4203e18521ae56`). Exact-head CodeQL analyses for Rust and GitHub Actions passed, and the maintainer reported no findings in the Code Scanning view. No production-readiness or security certification is implied.

## Purpose and separation

SyntraLang is the language and semantic-contract layer of the Syntra ecosystem. It describes intent, cognitive requirements, and execution constraints without owning foundation-model inference or provider infrastructure.

The repository is independently useful. It must not require a developer to replace an existing model provider, adopt a paid API, or use Syntra Kernel. Kernel integration is an optional downstream consumer of stable language and IR contracts.

## Independent product and wider research ecosystem

SyntraLang is an independently adoptable language and semantic-contract product. A developer or organization must be able to use the Rust library and supported contracts without adopting Syntra Kernel, Syntra OS, a hosted Syntra service, or a paid model provider. Kernel is one optional trusted host; adopters supply their own trusted authorization and enforcement environment.

Syntra Kernel, Syntra OS, and the broader Cognitive Cooperation vision remain part of the long-term research ecosystem. Their responsibilities remain downstream and separately versioned. This repository must not absorb provider adapters, persistent memory, adaptive planning, operating-system integration, hardware telemetry, or host effects merely to create a larger product story. See [Commercial and Ecosystem Strategy](COMMERCIAL_STRATEGY.md).

## Product interfaces

The canonical Rust library is the primary product interface. Other Rust projects may import it as a dependency. Planned Python bindings must call the same Rust implementation rather than reproduce language semantics. A first-party syntralang CLI is also planned as a separate consumer of the library; it is not yet implemented or shipped. See [Product and Integration Strategy](PRODUCT_AND_INTEGRATION_STRATEGY.md) for the approved surface boundaries, packaging order, and lockfile decision.

The current lexer demonstration is kept under examples/lexer_demo.rs. The package disables implicit binary discovery; a future supported CLI must be declared as an explicit Cargo binary target and reviewed as a distinct product surface.

## Canonical source pipeline

~~~text
UTF-8 source
  -> Lexer
  -> borrowed Tokens + source Spans
  -> Parser
  -> Raw AST
  -> validate_program_invariants
  -> ValidatedProgram
  -> SemanticVerifier
  -> VerifiedProgram
  -> SemanticProgram
  -> CognitiveIrProgram
~~~

Public entry points in pipeline.rs:

- validate_source(source) returns a structurally validated program.
- compile_source(source) returns VerifiedProgram only after structural validation and semantic verification.
- compile_cognitive_ir(source) lowers the verified semantic representation into provider-neutral Cognitive IR.

Proof-state wrappers encode stage progression. Prefer the canonical pipeline rather than treating an arbitrary raw AST as verified input.

## Module responsibilities

| Module | Responsibility |
|---|---|
| lexer, tokens | Unicode-aware scanning, token values, borrowed lexemes, source spans |
| ast | Borrowed syntax tree structures |
| parser | Recursive-descent syntax parsing and conservative recovery |
| diagnostics | Source-aware parse and semantic diagnostics |
| invariants | Structural AST and source-provenance validation |
| validated | Structural proof-state wrapper |
| verify | Bounded static semantic verification and verified proof-state |
| epistemic | Epistemic bindings and confidence-state primitives |
| semantic | Normalized semantic model derived from verified programs |
| cognitive_ir | Provider-neutral execution requirements and resource/privacy policy |
| engine::identity | Strongly typed capability-kind and owner identities |
| engine::runtime | Registry-qualified invocation lifecycle coordinator |
| engine::capability_runtime | Separate runtime capability-instance ledger and staged transfer/termination logic |

## Runtime authority boundary

The runtime engine is separate from the semantic verifier. The verifier capability ledger answers a static semantic question about declarations and admissibility. The runtime capability ledger represents unique capability instances, owners, and lifecycle state. These ledgers are deliberately distinct.

The runtime foundation includes registry-qualified invocation identities; invocation states Prepared -> Committed -> Executing -> Returned or Abandoned; parent/child lifecycle constraints and descendant-first termination; unique capability-instance and transfer identities; affine capability states Available -> InTransit -> Consumed; staged transfer and termination with preflight/version checks; and a separate abandonment path that does not allocate return chronology.

Capability provisioning is a separate host authority boundary. `RuntimeCoordinator::new_with_host_provision_manager()` creates a coordinator together with a non-cloneable `HostProvisionManager` bound to both that coordinator's `RegistryId` and `LedgerId`. Public `grant_capability` requires that manager; a manager from another coordinator is rejected before ledger mutation. `RuntimeCoordinator::new()` does not provide a provisioning token. The host must keep the manager inside its trusted boundary and must not delegate it to an untrusted agent.

These are foundational authority mechanisms, not a complete program execution environment or a claim of production security. They require the full local test suite and adversarial review before being relied on for host effects. Possession of the manager is provisioning authority, not proof that the host operation itself is safe or policy-approved.

## Cognitive IR and provider neutrality

Cognitive IR represents requirements, not inference implementation. It models model capabilities (text generation, structured output, reasoning, vision, audio, tool calling, long context), execution mechanisms (deterministic, cache, memory, local models, hybrid, remote models), CPU/memory/latency/energy/cost budgets, network/local/paid/audit constraints, and minimum reliability requirements.

The default policy is local-first, network-disabled, and paid-service-disabled. The IR does not call a model, select a provider, discover hardware, or execute a plan.

Execution policy is validated through `ExecutionPolicy::validate()` or a `VersionedExecutionPolicy` envelope (current schema v1). Validation checks percentage bounds, local/network contradictions, remote-mechanism requirements, duplicate set entries, and preference membership. It returns an immutable owned snapshot; permitted mechanisms and capabilities are canonicalized, while preference order is retained. `None` means unspecified (host defaults still apply), while `Some(0)` is an explicit zero cap. Unknown schema versions fail closed.

This validation is structural, not an authorization boundary. A trusted integrating host must independently enforce resource, provider, network, paid-service, storage, data-residency, and audit requirements. Syntra Kernel is one such host, not a required dependency; other SyntraLang integrations must supply their own trusted enforcement layer. A valid policy does not prove that enforcement occurred.


## Repository boundary

- **SyntraLang:** syntax, structural validation, semantic verification, normalized semantic representation, Cognitive IR, language-level contracts.
- **Syntra Kernel:** persistent cognitive runtime, memory, planning, simulation, orchestration, resource telemetry, adaptive strategy selection, lifecycle integration.
- **SMAL:** provider adapters, capability discovery, routing, streaming, structured output, tool calling, multimodal integration, failover, and provider-specific feature preservation.
- **External intelligence providers:** cloud and local models remain replaceable. Syntra coordinates their use; it does not replace their underlying intelligence.

Do not add provider SDKs, mandatory inference dependencies, memory engines, hardware telemetry, or adaptive planner implementations to this language crate.

## Fanless and constrained hardware

The language can declare resource budgets, including CPU, memory, latency, energy, and cost. The Kernel must evaluate these declarations against measured device conditions. SyntraLang must not pretend static budgets are hardware telemetry.

A task may use deterministic computation, cached results, memory retrieval, local inference, hybrid execution, or remote inference when policy allows. An LLM is not mandatory for every task.

## Trust and security boundaries

- Source syntax does not authenticate a person or authorize an operation.
- A parsed approval label is not an approval credential.
- Static verification is not a sandbox.
- Capability ownership and transfer must remain explicit and fail closed.
- Model providers must not receive unrestricted internal state or credentials.
- Sensitive host effects require runtime enforcement and explicit policy/approval.
- Authority transitions need written invariants, atomicity analysis, and adversarial tests.

## Commercial and adoption boundary

The language core remains open source. Potential paid products may provide developer tooling, hosted policy/evidence management, enterprise administration, integration, deployment assistance, and support. These are future proposals; they do not change the library's technical authority boundaries or make a hosted service mandatory. Developer integration, conformance testing, reproducibility, and modest-hardware efficiency are product requirements. Do not claim production readiness, compliance, or comparative superiority without evidence.

## Engineering rule

Changes crossing module or trust boundaries require an explicit contract, positive and adversarial tests, documentation, and verification evidence. Preserve existing implementations and make the smallest sound change.
