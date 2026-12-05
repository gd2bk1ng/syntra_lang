# SyntraLang Wiki

Welcome to the SyntraLang developer wiki.

**SyntraLang is a pre-alpha, open-source Rust language foundation** exploring how programs can represent intent, goals, uncertainty, effects, capabilities, and governance as inspectable structures.

It is designed to cooperate with existing and future AI providers. SyntraLang does not replace foundation models, require paid APIs, or force developers to abandon their preferred providers.

> The current project includes language, validation, semantic-model, provider-neutral IR, and runtime authority foundations. It is not yet a complete compiler, interpreter, or production execution environment.

**Latest verified implementation milestone:** SYS-008 runtime-retention quotas on branch `sys-008-runtime-retention`, documentation checkpoint `10cc7bef726e4d943012a5f339997dd835aa2288`. The maintainer reported **362 all-target tests passed, 0 failed** (176 library + 186 integration), plus all-target check, Clippy with warnings denied, scoped rustfmt, and `git diff --check`. SYS-009 repository governance has an active `Protect main` ruleset (ID 28747414) and Rust 1.95/stable CI. The complete-range formatting-gate correction passed both Rust 1.95.0 and stable lanes on PR head `0dd634191ae4a4f8057c755bd26b96dccbbeaa55` in GitHub Actions run #471. Trusted-host authorization and real-world enforcement remain downstream; full-repository rustfmt and independent security review are not claimed.

## Product direction

SyntraLang is Rust-first and library-first. Rust applications consume the canonical crate; planned Python bindings and the planned syntralang CLI must reuse that same Rust implementation. The current lexer demo is an example, not a shipped executable. Syntra Kernel is optional; other hosts provide their own enforcement. See [Product and Integration Strategy](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/PRODUCT_AND_INTEGRATION_STRATEGY.md).

## Start here

- [Getting Started](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/GETTING_STARTED.md)
- [Language Reference](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/LANGUAGE_REFERENCE.md)
- [Architecture](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/ARCHITECTURE.md)\n- [Product and Integration Strategy](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/PRODUCT_AND_INTEGRATION_STRATEGY.md)
- [Implementation Status](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/IMPLEMENTATION_STATUS.md)
- [Cognitive Compilation Contract](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/COGNITIVE_COMPILATION_CONTRACT.md)
- [Roadmap](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/ROADMAP.md)
- [FAQ](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/FAQ.md)
- [Developer Guide](Developer-Guide)

## Architecture at a glance

~~~text
SyntraLang source
  -> lexer / parser
  -> structural validation
  -> semantic verification
  -> normalized semantic model
  -> provider-neutral Cognitive IR
  -> downstream Syntra Kernel / host runtime
       -> model abstraction / providers
       -> memory / planning / simulation
       -> resource and policy enforcement
~~~

The language describes requirements. The Kernel and provider abstraction layers decide how to satisfy them.

## Core principles

- Syntax records intent; it does not grant authority.
- Structural validation, semantic verification, and execution are separate.
- Existing foundation models remain usable and replaceable.
- Local-first and offline-compatible operation are first-class design goals.
- No paid API is a mandatory dependency.
- Resource constraints matter, especially on fanless devices.
- Documentation distinguishes implemented behavior from future design.

## Source repository

https://github.com/gd2bk1ng/syntra_lang

The repository docs directory is the maintained technical source of truth. This page is version-controlled at wiki/Home.md for synchronization with GitHub Wiki.
