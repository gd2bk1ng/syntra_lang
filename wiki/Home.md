# SyntraLang Wiki

Welcome to the SyntraLang developer wiki.

**SyntraLang is a pre-alpha, open-source Rust language foundation** exploring how programs can represent intent, goals, uncertainty, effects, capabilities, and governance as inspectable structures.

It is designed to cooperate with existing and future AI providers. SyntraLang does not replace foundation models, require paid APIs, or force developers to abandon their preferred providers.

> The current project includes language, validation, semantic-model, provider-neutral IR, and runtime authority foundations. It is not yet a complete compiler, interpreter, or production execution environment.

**Latest verified development checkpoint:** SYS-006 implementation `0600e8b271c4a8954bedd4fccc92b448feab9f3a`, formatting checkpoint `8210bc432b076ad104f3f7226ba62531c54be59c` on `sys-006-proof-state-boundary` (2026-12-04). SYS-006 seals the public semantic/Cognitive IR proof-state fields behind immutable accessors and canonical construction paths. The maintainer reports 327 all-target tests passing (176 library and 151 integration), four compile-fail doctests and focused API/pipeline tests passing, all-target check and Clippy passing, and file-scoped rustfmt plus `git diff --check` passing. Full-repository rustfmt and independent security review remain unverified; broader logging/telemetry/crash-report privacy is not claimed.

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
