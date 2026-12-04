# SyntraLang Wiki

Welcome to the SyntraLang developer wiki.

**SyntraLang is a pre-alpha, open-source Rust language foundation** exploring how programs can represent intent, goals, uncertainty, effects, capabilities, and governance as inspectable structures.

It is designed to cooperate with existing and future AI providers. SyntraLang does not replace foundation models, require paid APIs, or force developers to abandon their preferred providers.

> The current project includes language, validation, semantic-model, provider-neutral IR, and runtime authority foundations. It is not yet a complete compiler, interpreter, or production execution environment.

**Latest verified development checkpoint:** SYS-007 on `sys-007-ir-policy-contract`, implementation checkpoint `d1b0657a0fead9d4e54b75a1a83017536d9ae3b1` (2026-12-04). Cognitive IR execution policies now have typed structural validation, schema-v1 envelopes, immutable validated snapshots, canonical set-valued lists, and explicit zero-versus-unspecified limit semantics. Maintainer-reported local verification: SYS-007 characterization (5) and policy-validation (16) tests; all-target check; Clippy with warnings denied; all-target suite (**325 passed, 0 failed**: 176 library and 149 integration); file-scoped rustfmt and `git diff --check`. Trusted-host authorization and real-world enforcement remain downstream. Full-repository rustfmt, CI success, and independent security review remain unverified.

## Start here

- [Getting Started](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/GETTING_STARTED.md)
- [Language Reference](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/LANGUAGE_REFERENCE.md)
- [Architecture](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/ARCHITECTURE.md)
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
