# SyntraLang Wiki

Welcome to the SyntraLang developer wiki.

**SyntraLang is a pre-alpha, open-source Rust language foundation** exploring how programs can represent intent, goals, uncertainty, effects, capabilities, and governance as inspectable structures.

It is designed to cooperate with existing and future AI providers. SyntraLang does not replace foundation models, require paid APIs, or force developers to abandon their preferred providers.

> The current project includes language, validation, semantic-model, provider-neutral IR, and runtime authority foundations. It is not yet a complete compiler, interpreter, or production execution environment.

**Latest verified development checkpoint:** SYS-005 diagnostic implementation `c8028bdfbafd87a2c8d7c1d1fcf5fc2eb47b3a62`, formatting checkpoint `7c327ca3b94d9a338ac159b4e69aa04231c52207` on `sys-005-diagnostic-regressions` (2026-12-04). SYS-005 terminal rendering and unexpected-token payload reduction are locally verified for the reviewed paths. The maintainer reports 326 all-target tests passing (176 library and 150 integration), 14 diagnostic tests passing, all-target check and Clippy passing, and file-scoped rustfmt plus `git diff --check` passing. Full-repository rustfmt and independent security review remain unverified. Broader logging/telemetry/crash-report privacy is not claimed.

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
