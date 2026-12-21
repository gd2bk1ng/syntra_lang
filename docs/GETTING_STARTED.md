# Getting Started with SyntraLang

SyntraLang is a pre-alpha Rust library and language foundation. This guide builds the crate and uses its current source-to-verification API. It does not install a standalone compiler or interpreter.

## Prerequisites

- Git.
- Rust 1.95 or newer, Cargo, and Git (Rust 2024 edition).
- Cargo, rustfmt, and Clippy.

Install Rust using [rustup](https://www.rust-lang.org/tools/install).

## Clone

~~~bash
git clone https://github.com/gd2bk1ng/syntra_lang.git
cd syntra_lang
~~~

The public canonical branch is main. For an experimental pull request, check out the branch named in that PR.

## Build and verify

~~~bash
# Formatting is file-scoped while inherited repository formatting debt is tracked separately; see CONTRIBUTING.md.
cargo check --all-targets
cargo test --all-targets
cargo clippy --all-targets --all-features -- -D warnings
~~~

Record the commit SHA and exact command output when reporting results. A local pass applies to that checkout and toolchain; it is not evidence that another branch or commit passed.

## Compile and verify source

~~~rust
use syntra_lang::compile_source;

fn main() {
    let source = "fn answer() -> Int { return 42; }";
    let verified = compile_source(source)
        .expect("source should pass the current pipeline");
    assert!(verified.report().is_success());
}
~~~

The canonical pipeline performs lexing, parsing, AST invariant validation, and semantic verification. It returns a verified proof-state only when those stages succeed.

## Lower to Cognitive IR

~~~rust
use syntra_lang::compile_cognitive_ir;

fn main() {
    let source = r#"
        intent release {
            goal deploy {
                description "ship the verified change"
            }
        }
    "#;
    let ir = compile_cognitive_ir(source)
        .expect("source should lower to Cognitive IR");
    assert!(ir.execution.constraints.local_only);
    assert!(!ir.execution.constraints.allow_network);
}
~~~

Cognitive IR is a provider-neutral execution contract. This call does not run a model, contact a provider, execute a plan, or create a runtime capability.

## Explore the code

- src/lexer.rs, src/tokens.rs: lexical boundary and source spans.
- src/ast.rs, src/parser.rs: syntax and parser.
- src/invariants.rs, src/validated.rs: structural proof-state.
- src/verify.rs: semantic verification.
- src/semantic.rs: normalized semantic representation.
- src/cognitive_ir.rs: provider-neutral execution requirements.
- src/pipeline.rs: canonical source APIs.
- src/engine/runtime.rs: invocation lifecycle.
- src/engine/capability_runtime.rs: runtime capability ownership and transfer.

## Independent integration boundary

SyntraLang is designed to be consumed as an independent Rust library. You do not need Syntra Kernel, Syntra OS, a hosted Syntra account, or a paid model API to compile and use the language-core APIs shown here. You may connect the library to an existing application and model provider of your choice.

The library's verification and Cognitive IR APIs do not authorize or enforce real-world actions. Any application that performs host effects must provide a trusted authorization and enforcement boundary of its own. Syntra Kernel is one optional implementation, not a dependency. See [Product and Integration Strategy](PRODUCT_AND_INTEGRATION_STRATEGY.md) and [Commercial and Ecosystem Strategy](COMMERCIAL_STRATEGY.md). The integration responsibilities and safe bootstrap sequence are specified in the [Trusted-Host Integration Contract](TRUSTED_HOST_INTEGRATION_CONTRACT.md).

Run `cargo run --example validate_host_policy` to compile source and validate the current versioned policy snapshot without invoking a provider or performing an effect.

## Important limitations

There is no complete compiler backend, interpreter, CLI, LSP, package manager, foundation-model adapter, persistent memory engine, adaptive execution planner, or hardware telemetry implementation in this crate. Runtime authority foundations are not a substitute for a production security review. See [Implementation Status](IMPLEMENTATION_STATUS.md).
