# SyntraLang Wiki

Welcome to the SyntraLang developer wiki.

**SyntraLang is a pre-alpha, open-source Rust language foundation** exploring how programs can represent intent, goals, uncertainty, effects, capabilities, and governance as inspectable structures.

It is designed to cooperate with existing and future AI providers. SyntraLang does not replace foundation models, require paid APIs, or force developers to abandon their preferred providers.

> The current project includes language, validation, semantic-model, provider-neutral IR, and runtime authority foundations. It is not yet a complete compiler, interpreter, or production execution environment.

**Latest merged baseline:** SYS-009 integration is on main at `ee247966796f33a3887111e06f15b1c703328d6c`. SYS-001–SYS-008 have bounded local verification records; SYS-009 provides protected-main governance and dual-toolchain CI. SYS-010 product-architecture and supply-chain work is in progress on a focused branch and is not yet verified. The project remains pre-alpha; trusted-host enforcement, full-repository rustfmt cleanup, and independent security review are not claimed.

## Product direction

SyntraLang is Rust-first and library-first. Rust applications consume the canonical crate; planned Python bindings and the planned syntralang CLI must reuse that same Rust implementation. The current lexer demo is an example, not a shipped executable. Syntra Kernel is optional; other hosts provide their own enforcement. See [Product and Integration Strategy](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/PRODUCT_AND_INTEGRATION_STRATEGY.md).

## Start here

- [Getting Started](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/GETTING_STARTED.md)
- [Language Reference](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/LANGUAGE_REFERENCE.md)
- [Architecture](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/ARCHITECTURE.md)
- [Product and Integration Strategy](https://github.com/gd2bk1ng/syntra_lang/blob/main/docs/PRODUCT_AND_INTEGRATION_STRATEGY.md)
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

## Open-source and ecosystem direction

SyntraLang is intended to stand on its own as an open-source language foundation. Developers do not need Syntra Kernel, Syntra OS, a hosted Syntra service, or a paid model API to adopt the core. Kernel is one optional trusted host; OS and Kernel remain part of the wider Cognitive Cooperation research direction.

The first commercial hypothesis is an AI agent reliability and governance toolkit built around the open foundation. Developer integration, conformance, reproducible benchmarks, and external validation come before hosted products or regulated-industry claims. See [Commercial and Ecosystem Strategy](../docs/COMMERCIAL_STRATEGY.md).