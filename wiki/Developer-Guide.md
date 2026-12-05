# SyntraLang Developer Guide

## Clone and verify

~~~bash
git clone https://github.com/gd2bk1ng/syntra_lang.git
cd syntra_lang
# Formatting is file-scoped; see CONTRIBUTING.md for the required command.
cargo check --all-targets
cargo test --all-targets
cargo clippy --all-targets --all-features -- -D warnings
~~~

Use canonical main for public development. For experimental work, follow the relevant pull request branch and record the exact commit SHA.

SYS-009 is integrated on main at `ee247966796f33a3887111e06f15b1c703328d6c`. SYS-010 product-architecture and supply-chain remediation is in progress on a focused branch. Policy validation does not authorize or enforce host effects; Syntra Kernel is one possible trusted host, and other integrations must supply their own enforcement layer.

## Product interfaces

The Rust library is the canonical implementation. Rust applications may import it directly. Python bindings and a standalone CLI are planned, but neither is shipped; both must reuse the Rust core. The lexer demo is an example, not a supported binary. See the [Product and Integration Strategy](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/PRODUCT_AND_INTEGRATION_STRATEGY.md).

## Current code layers

- src/lexer.rs and src/tokens.rs: lexical scanning, borrowed lexemes, source spans.
- src/ast.rs and src/parser.rs: syntax tree and recursive-descent parser.
- src/invariants.rs and src/validated.rs: structural validation and ValidatedProgram.
- src/verify.rs: semantic checks and VerifiedProgram.
- src/semantic.rs: normalized semantic model derived from verified input.
- src/cognitive_ir.rs: provider-neutral execution requirements and constraints.
- src/pipeline.rs: canonical source-to-verified and source-to-IR APIs.
- src/engine/identity.rs: capability-kind and owner identity types.
- src/engine/runtime.rs: registry-qualified invocation lifecycle.
- src/engine/capability_runtime.rs: runtime capability-instance ledger and staged transfer/termination.

## Canonical pipeline

Use validate_source, compile_source, or compile_cognitive_ir from the crate root. Do not bypass proof-state boundaries in production-facing code.

## Semantic and Cognitive IR API migration

Use immutable accessors to inspect proof-bearing state:

~~~rust
let provenance = semantic.provenance();
let callables = semantic.callables();
let intents = semantic.intents();

let ir_provenance = ir.provenance();
let verified_semantic = ir.semantic();
~~~

Direct reads or writes of the former public fields are no longer supported. Construct semantic state through `SemanticProgram::from_verified` and lower through `CognitiveIrProgram::from_semantic` or the canonical `compile_cognitive_ir` pipeline. `ir.execution` remains configurable. This is an intentional downstream Rust API change; see the [Language Reference](../docs/LANGUAGE_REFERENCE.md).

## Repository responsibilities

SyntraLang owns language semantics and the provider-neutral IR contract. Syntra Kernel owns model adapters, inference routing, persistent memory, adaptive planning, hardware telemetry, and runtime orchestration. Do not add provider SDKs or duplicate Kernel subsystems to this crate.

## Contribution workflow

Create a focused branch from current main, state the invariant or behavior being changed, inspect existing implementation before editing, add positive/negative/adversarial tests, update documentation, and open a pull request. Do not rewrite shared history.

## Trust boundaries

- Parsed effects/governance do not grant authority.
- Static verification is not runtime authorization.
- Keep the verifier ledger independent from the runtime capability ledger.
- Runtime identity and capability minting must remain behind trusted engine boundaries.
- Sensitive host effects require explicit enforcement and audit.

## Verification discipline

Run formatting, check, tests, and Clippy. Record exact commit, toolchain, commands, and results. A command being started is not evidence of success; never claim green status without output from the exact commit.

## Integration and adoption principles

- Integrate the canonical Rust library rather than reimplementing language semantics.
- Keep provider selection and inference in the application or downstream infrastructure.
- Supply a trusted host for real authorization and enforcement; static verification is not enforcement.
- Do not require Syntra Kernel, Syntra OS, hosted accounts, network access, or paid model APIs.
- Keep examples reproducible and document exact supported contracts.
- Measure integration time, dependency footprint, resource use, and failure behavior before making comparative claims.

SyntraLang is an independently adoptable open-source foundation. The wider Syntra Kernel, Syntra OS, and Cognitive Cooperation research direction remains optional and separately versioned. See [Commercial and Ecosystem Strategy](../docs/COMMERCIAL_STRATEGY.md).