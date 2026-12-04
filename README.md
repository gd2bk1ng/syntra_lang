# SyntraLang

<p align="center"><strong>Make intent inspectable.</strong><br>An independent, intent-oriented language foundation for cognitive systems.</p>

<p align="center">
<a href="https://github.com/gd2bk1ng/syntra_lang/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/gd2bk1ng/syntra_lang/actions/workflows/ci.yml/badge.svg?branch=main"></a>
<img alt="Rust edition" src="https://img.shields.io/badge/Rust-2024-orange?logo=rust">
<img alt="Status" src="https://img.shields.io/badge/status-pre--alpha-yellow">
</p>

SyntraLang is an open-source Rust language project exploring how software can represent **intent, goals, knowledge, uncertainty, effects, capabilities, and governance** as inspectable structures alongside ordinary computation.

It is designed to remain independently useful and cooperate with the wider Syntra ecosystem. SyntraLang does **not** replace foundation models or require developers to abandon the AI providers and tools they already use. Its language and intermediate representation express cognitive requirements independently of the model, provider, or execution backend selected later by Syntra Kernel.

> **Status: pre-alpha.** The repository contains language, verification, semantic-model, Cognitive IR, and runtime-authority foundations. It is not yet a complete general-purpose language, compiler, interpreter, or production execution environment. APIs and syntax may change. Do not use it as a security boundary or to execute untrusted programs.

## What SyntraLang is building

- **Intent and goals:** what a program or cognitive workflow is trying to accomplish.
- **Knowledge and uncertainty:** what is known, assumed, observed, or unresolved.
- **Effects and capabilities:** what operations may affect and what authority execution requires.
- **Governance:** policy, approval requirements, constraints, and audit expectations.
- **Verification:** staged checks that reject malformed or semantically inadmissible programs.
- **Cognitive IR:** a provider-neutral contract describing model capabilities, execution mechanisms, and resource/privacy constraints.

The long-term design is model-agnostic. OpenAI, Anthropic, Gemini, local models, Ollama, llama.cpp, OpenAI-compatible services, and future providers are possible integrations at the infrastructure layer—not dependencies of the language or its application logic.

## Current implementation

The latest verified implementation checkpoints include SYS-007 policy validation and SYS-008 runtime-retention quotas. On `sys-008-runtime-retention`, the maintainer reported **362 tests passed, 0 failed** (176 library + 186 integration), plus `cargo check --all-targets`, Clippy with all targets/features and `-D warnings`, scoped rustfmt checks, and `git diff --check` at the SYS-008 documentation checkpoint `10cc7bef726e4d943012a5f339997dd835aa2288`. SYS-009 adds branch-wide CI, a Rust 1.95 MSRV, and repository governance. The exact governance head `592da82563c915b1a8231908c39e604084196e64` passed GitHub Actions run #394 (push) and #395 (pull request) on both Rust 1.95.0 and stable. The latest complete-range formatting-gate correction passed both required toolchain lanes on exact PR head `0dd634191ae4a4f8057c755bd26b96dccbbeaa55` in GitHub Actions run #471. The repository remains pre-alpha; CI and bounded audit results do not establish production readiness, trusted-host enforcement, or independent security review.

| Area | Status | Meaning |
|---|---|---|
| Lexer and tokens | Implemented foundation | Unicode identifiers, literals, operators, comments, borrowed lexemes, spans, malformed-input diagnostics |
| Parser and AST | Partial foundation | Functions, rules, intents, goals, effects, uncertainty, governance, blocks, bounded expressions/statements |
| Parser recovery and diagnostics | Implemented foundation | Fail-fast/recovering parsing; terminal rendering escapes control characters, uses display-width-aware caret alignment, and avoids copying identifier/string token payloads into unexpected-token messages |
| Structural validation | Implemented foundation | AST invariant validation and ValidatedProgram proof-state |
| Semantic verification | Partial foundation | Callable/type/return-flow, epistemic, selected effect/capability, and governance checks |
| Canonical source pipeline | Implemented foundation | validate_source, compile_source, compile_cognitive_ir |
| Semantic model | Implemented foundation | Normalized view derived from verified intents, goals, effects, uncertainty, governance, and callables |
| Cognitive IR | Implemented contract | Provider-neutral capabilities, execution mechanisms, resource budgets, network/cost/audit constraints, versioned structural policy validation and immutable validated snapshots; trusted-host enforcement remains downstream |
| Invocation runtime | Implemented foundation | Registry-qualified invocation identities and staged lifecycle coordination |
| Capability runtime | Implemented foundation | Separate runtime ledger for unique affine capability instances, ownership, transfer, return, and abandonment |
| Model inference/provider adapters | Not implemented here | Syntra Kernel / SMAL responsibility |
| Persistent memory, adaptive planning, hardware telemetry | Not implemented here | Kernel responsibilities |
| Complete compiler backend/interpreter/CLI/LSP | Not implemented | Future engineering stages |

See [Implementation Status](docs/IMPLEMENTATION_STATUS.md) for the detailed boundary and verification record.

## Quick start

Requirements: Rust 1.95 or newer, Cargo, and Git (Rust 2024 edition). Formatting is intentionally file-scoped while inherited repository formatting debt is tracked separately; see [Contributing](CONTRIBUTING.md).

~~~bash
git clone https://github.com/gd2bk1ng/syntra_lang.git
cd syntra_lang
cargo check --all-targets
cargo test --all-targets
cargo clippy --all-targets --all-features -- -D warnings
~~~

### Compile source through the canonical verification pipeline

~~~rust
use syntra_lang::compile_source;

fn main() {
    let source = "fn answer() -> Int { return 42; }";
    let verified = compile_source(source)
        .expect("source should pass the current pipeline");
    assert!(verified.report().is_success());
}
~~~

The pipeline is:

~~~text
Source -> Lexer -> Parser -> Raw AST
       -> structural invariant validation
       -> ValidatedProgram
       -> semantic verification
       -> VerifiedProgram
       -> SemanticProgram
       -> CognitiveIrProgram
~~~

Public entry points:
- `validate_source(source)`: lex, parse, and structurally validate.
- `compile_source(source)`: validate and semantically verify.
- `compile_cognitive_ir(source)`: lower verified source into provider-neutral Cognitive IR.

Successful verification is not an authorization grant and does not execute a program.

## Provider-neutral by design

SyntraLang describes **what a cognitive task requires**, not which vendor must provide the intelligence. Cognitive IR models capabilities (text generation, structured output, reasoning, vision, audio, tool calling, long context), execution mechanisms (deterministic, cache, memory, local, hybrid, remote), resource budgets, and execution constraints.

The current default policy is local-first, network-disabled, and paid-service-disabled. This is a language-level contract: it does not itself run local models, discover providers, read hardware telemetry, or perform adaptive routing. Those responsibilities belong to Syntra Kernel and SMAL.

Existing model providers remain useful and replaceable. **Syntra extends intelligence through cooperation, not replacement.**

## Fanless and resource-constrained devices

The IR includes CPU, memory, latency, energy, and cost budgets. These allow a future Kernel planner to evaluate work against actual device constraints, including fanless systems. SyntraLang does not assume every task needs an LLM: deterministic computation, cached results, memory retrieval, local inference, hybrid execution, and remote inference remain distinct strategies for the Kernel to select. The selection engine and hardware measurement are not implemented in this crate.

## Repository boundaries

- **SyntraLang:** syntax, AST, validation, semantic verification, normalized semantic model, provider-neutral Cognitive IR, language/runtime contracts.
- **Syntra Kernel:** cognitive runtime, model abstraction/provider adapters, memory, planning, simulation, resource telemetry, adaptive execution, orchestration.
- **External providers and tools:** replaceable capabilities that developers remain free to choose.

Kernel integration should use explicit, versioned contracts rather than provider SDKs or duplicate runtime infrastructure inside the language crate.

## Documentation

Start with the [documentation index](docs/README.md): [Getting Started](docs/GETTING_STARTED.md) · [Language Reference](docs/LANGUAGE_REFERENCE.md) · [Architecture](docs/ARCHITECTURE.md) · [Implementation Status](docs/IMPLEMENTATION_STATUS.md) · [Cognitive Compilation Contract](docs/COGNITIVE_COMPILATION_CONTRACT.md) · [Language Contract](docs/SYNTRALANG_LANGUAGE_CONTRACT.md) · [Roadmap](docs/ROADMAP.md) · [FAQ](docs/FAQ.md).

Current engineering review: [System Audit](docs/SYSTEM_AUDIT.md) · [R79 Adversarial Runtime Audit](docs/R79_ADVERSARIAL_AUDIT.md).

Additional references: [Lexical Contract Matrix](docs/LEXICAL_CONTRACT_MATRIX.md), [Borrowed Token and AST Architecture](docs/BORROWED_TOKEN_ARCHITECTURE.md), [Cognitive Syntax](docs/COGNITIVE_SYNTAX_STAGING.md), [Parser Architecture](docs/PARSER_COGNITIVE_PRIMITIVES_SPEC.md), [Grammar snapshot](syntra_grammar.ebnf), [Contributing](CONTRIBUTING.md), [Security](SECURITY.md), [Support](SUPPORT.md), [Changelog](CHANGELOG.md).

## Engineering principles

1. Correctness and explicit invariants before feature count.
2. Parsing syntax must never grant runtime authority.
3. Structural validation, semantic verification, and execution remain separate.
4. Preserve source provenance, ownership, and capability boundaries.
5. Keep provider selection and inference out of the language core.
6. Support local-first/offline operation without mandatory paid APIs.
7. Treat CPU, memory, latency, energy, and cost as real constraints.
8. Distinguish implemented, partial, experimental, planned, and verified behavior.
9. Prefer incremental, tested changes over broad rewrites.

## Status and contribution

SyntraLang is pre-alpha and not yet suitable for production or security-critical use. The canonical development branch is `main`; use focused branches and reviewed pull requests. Read [Contributing](CONTRIBUTING.md) before making changes.

- [Source](https://github.com/gd2bk1ng/syntra_lang) · [Issues](https://github.com/gd2bk1ng/syntra_lang/issues) · [Pull requests](https://github.com/gd2bk1ng/syntra_lang/pulls) · [Actions](https://github.com/gd2bk1ng/syntra_lang/actions) · [Releases](https://github.com/gd2bk1ng/syntra_lang/releases) · [Wiki source pages](wiki/Home.md)

## Historical continuity

SyntraLang evolved from earlier Astra language experiments. Historical material is retained for research and recovery; the active identity, contracts, and development direction are SyntraLang.

## License

Cargo metadata declares `MIT OR Apache-2.0`, and both `LICENSE-MIT.txt` and `LICENSE-APACHE.txt` are present. The release and contribution licensing policy still requires an explicit maintainer decision; see [Implementation Status](docs/IMPLEMENTATION_STATUS.md) and [Roadmap](docs/ROADMAP.md).
