# SyntraLang Documentation

This directory is the maintained technical documentation set. Source code and tests define implemented behavior; design contracts describe intended direction and must not be read as proof that every planned feature exists.

## Start here

1. [Getting Started](GETTING_STARTED.md)
2. [Language Reference](LANGUAGE_REFERENCE.md)
3. [Architecture](ARCHITECTURE.md)
4. [Implementation Status](IMPLEMENTATION_STATUS.md)
5. [Roadmap](ROADMAP.md)
6. [Commercial and Ecosystem Strategy](COMMERCIAL_STRATEGY.md)
7. [FAQ](FAQ.md)

## Product, adoption, and ecosystem strategy

- [Product and Integration Strategy](PRODUCT_AND_INTEGRATION_STRATEGY.md) — canonical Rust library, planned bindings/CLI, host/provider boundaries, and developer adoption contracts.
- [Commercial and Ecosystem Strategy](COMMERCIAL_STRATEGY.md) — open-source commitment, customer problem hypotheses, potential offerings, benchmarks, staged validation, funding safeguards, and long-term Cognitive Cooperation vision.

## Compilation, host integration, and semantic contracts

- [Trusted-Host Integration Contract](TRUSTED_HOST_INTEGRATION_CONTRACT.md) — ownership, policy validation, provider selection, authority boundaries, effect gates, and adopter-owned evidence.
- [`validate_host_policy.rs`](../examples/validate_host_policy.rs) — compile source and validate the versioned policy snapshot; deliberately performs no provider or host effect.
- [Cognitive Compilation Contract](COGNITIVE_COMPILATION_CONTRACT.md)
- [SyntraLang Language Contract](SYNTRALANG_LANGUAGE_CONTRACT.md)
- [Cognitive Integrity Architecture](COGNITIVE_INTEGRITY_ARCHITECTURE.md)
- [Provenance Architecture](PROVENANCE_ARCHITECTURE.md)
- [Implemented grammar snapshot](../syntra_grammar.ebnf)

## Language and parser internals

- [Lexical Contract Matrix](LEXICAL_CONTRACT_MATRIX.md) — token, span, and diagnostic-facing lexical guarantees.
- [Borrowed Token and AST Architecture](BORROWED_TOKEN_ARCHITECTURE.md)
- [Cognitive Syntax](COGNITIVE_SYNTAX_STAGING.md)
- [Parser Architecture for Cognitive Primitives](PARSER_COGNITIVE_PRIMITIVES_SPEC.md)

## Audit and engineering status

- [System Audit](SYSTEM_AUDIT.md) — current source-level findings, repository governance, and recommended engineering order; SYS-001–SYS-006 are closed for their explicitly reviewed scopes, with broader system risks still open.
- [R79 Adversarial Runtime Audit](R79_ADVERSARIAL_AUDIT.md) — runtime authority regression history through R-A31 and linked SYS-001–SYS-005 front-end findings.

## Wiki source pages

- [Wiki Home](../wiki/Home.md)
- [Developer Guide](../wiki/Developer-Guide.md)

These pages are version-controlled wiki source. Publishing them to GitHub's separate Wiki service is a separate operation.

## Community and project operations

- [Contributing](../CONTRIBUTING.md)
- [Security Policy](../SECURITY.md)
- [Support](../SUPPORT.md)
- [Changelog](../CHANGELOG.md)
- [Social Media Kit](SOCIAL_MEDIA_KIT.md)
- [Citation metadata](../CITATION.cff)

## Documentation policy

Every behavior claim must be traceable to implementation, tests, or a clearly labelled design decision. Distinguish implemented foundation, partial/experimental, planned, verified, and unverified. Update relevant documentation in the same change as public API, grammar, or behavior changes.

## Claim-reference verification

- [Claim Reference Cycle Policy](CLAIM_REFERENCE_CYCLE_POLICY.md) — implemented opt-in GraphV1 contract, resource ceilings, diagnostics, compatibility boundary, and remaining adoption gates.
- [Claim Reference Graph V1 Implementation Plan](CLAIM_REFERENCE_GRAPH_V1_IMPLEMENTATION_PLAN.md) — implementation/API details, bounded-memory accounting, tests, and merge/verification record.
