# SyntraLang Developer Guide

## Clone and verify

~~~bash
git clone https://github.com/gd2bk1ng/syntra_lang.git
cd syntra_lang
cargo fmt --all -- --check
cargo check --all-targets
cargo test --all-targets
cargo clippy --all-targets --all-features -- -D warnings
~~~

Use canonical main for public development. For experimental work, follow the relevant pull request branch and record the exact commit SHA.

The latest focused front-end checkpoint is SYS-005 on `sys-005-diagnostic-regressions`: diagnostic implementation `c8028bdfbafd87a2c8d7c1d1fcf5fc2eb47b3a62`, formatting checkpoint `7c327ca3b94d9a338ac159b4e69aa04231c52207`. Terminal diagnostics visibly escape control characters, expand tabs, and align caret/highlight positions by display width; unexpected-token messages avoid copying identifier and string-literal payloads. Maintainer-reported local verification: 14 diagnostic tests; `cargo check --all-targets`; Clippy with warnings denied; all-target suite (326 passed, 0 failed: 176 library and 150 integration); file-scoped rustfmt; and `git diff --check` all passed. Full-repository rustfmt and independent security review remain unverified. The raw `source_line()` accessor remains unsanitized; broader logging/telemetry/crash-report privacy is not claimed.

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
