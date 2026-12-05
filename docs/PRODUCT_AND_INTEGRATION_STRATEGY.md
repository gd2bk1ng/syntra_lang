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
