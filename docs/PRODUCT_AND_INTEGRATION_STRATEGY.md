# Product and Integration Strategy

**Decision:** SyntraLang is a Rust-first language-core product with multiple interfaces. The Rust library is canonical; other interfaces must reuse the same implementation and preserve its semantics.

## Product surfaces

### 1. Rust library — primary interface

The library is the authoritative implementation of SyntraLang syntax, parsing, AST, structural validation, semantic verification, normalized semantic representation, Cognitive IR, and the language/runtime contracts that are implemented today.

Rust applications may consume the crate as a dependency. The public API remains pre-alpha and is not yet covered by a stable compatibility promise. Downstream applications own their application lockfiles and trusted-host enforcement.

### 2. Python bindings — planned integration surface

Python projects should eventually call the canonical Rust implementation through a narrow binding layer. The binding must not become a second parser, verifier, policy validator, or competing semantic implementation.

The binding design should follow a deliberate API/ownership review. PyO3 or another binding technology may be evaluated at that stage; no binding framework or Python package is committed by this decision. The Python surface must expose only supported contracts, map errors predictably, avoid hidden network access, and preserve host responsibility for authorization/enforcement.

### 3. Official CLI — planned first-party developer interface

A syntralang command should eventually provide useful standalone workflows such as parsing, structural validation, semantic verification, and inspection of supported IR output. The CLI is a consumer of the Rust library, not the location of language semantics.

A CLI must be an explicit Cargo binary target with its own reviewed input/output, exit-code, compatibility, and resource-limit contracts. It must not turn verification into authorization or silently execute untrusted programs.

The current lexer demonstration is an example (examples/lexer_demo.rs), not a shipped CLI or supported executable. Cargo.toml disables implicit binary discovery so a future executable must be declared deliberately.

### 4. Other language interfaces — evaluate when justified

A C ABI, WASM interface, or other binding may be considered when there is a concrete consumer and a reviewed ownership, error, versioning, and security contract. Do not build speculative wrappers or duplicate core logic.

## Canonical dependency and trust model

- Rust library is the source of truth.
- Python and future interfaces call into that same implementation.
- CLI uses the same public library API available to downstream Rust applications.
- Syntra Kernel is an optional trusted host implementation, not a SyntraLang dependency.
- Other hosts must supply their own trusted authorization and enforcement layer.
- Model/provider SDKs, inference, memory services, adaptive planning, telemetry, hardware access, and host effects remain downstream responsibilities.
- No interface requires a paid provider, network access, or Syntra OS.

## Packaging and lockfiles

The repository is currently a library package with examples and no supported binary target. A library package does not commit its own Cargo.lock; downstream applications resolve and commit their own lockfiles.

When the CLI becomes a supported distributable, evaluate a workspace split or explicit binary target and commit the application/workspace Cargo.lock appropriate to that executable. Do not commit a developer's local lockfile as a substitute for that product decision. The maintainer's pre-existing untracked Cargo.lock remains local and must not be staged or deleted by this work.

## Delivery order

1. Keep hardening and documenting the Rust core and its public boundaries.
2. Define stable-enough integration contracts and a conformance test suite.
3. Design Python bindings against those contracts.
4. Build the CLI as a separate consumer with explicit packaging and release policy.
5. Add further language interfaces only when real consumers justify them.

This is a product direction, not a claim that Python bindings, a production CLI, a stable API, or release packages already exist.

## Open-source and commercial product boundary

SyntraLang remains an open-source foundation. The commercial strategy is to sell operational value around the foundation rather than proprietary access to the language core.

Potential future offerings include developer integration/conformance tooling, hosted policy and evidence management, enterprise administration, private/on-premises deployment assistance, scoped integrations, training, and support. These are proposals, not currently available products, pricing, service commitments, or evidence of product-market fit. Basic SyntraLang adoption must not require a paid model provider, hosted Syntra service, Syntra Kernel, or Syntra OS.

The first commercial hypothesis is an AI agent reliability and governance toolkit. Validate demand with a reproducible end-to-end integration and external users before building a hosted platform.

See [Commercial and Ecosystem Strategy](COMMERCIAL_STRATEGY.md) for customer hypotheses, revenue models, benchmark requirements, funding principles, and staged validation.

## Developer adoption contract

Developer integration is a product requirement:
- Rust remains the canonical implementation.
- Python bindings must be a thin bridge to the same Rust core.
- The CLI remains a separate library consumer.
- Provider and host integrations are added only for concrete consumers.
- Examples must preserve the distinction between model output, language verification, policy evaluation, trusted-host authorization/enforcement, and observed outcome.
- No integration should silently introduce paid APIs, network access, or a dependency on Syntra Kernel/OS.

A future conformance suite should test supported contracts and failure behavior across independent hosts. It must not imply that passing language-level tests proves external host enforcement.

## Ecosystem continuity

SyntraLang must be independently useful. Syntra Kernel is an optional trusted host; Syntra OS is a potential integrated cognitive operating environment; both remain part of the larger Cognitive Cooperation research direction. Neither is a required dependency for customers adopting SyntraLang. Preserve repository boundaries and evolve shared contracts deliberately.
