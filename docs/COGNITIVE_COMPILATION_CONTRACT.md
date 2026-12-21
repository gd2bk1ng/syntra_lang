# SyntraLang Cognitive Compilation Contract

Status: **Implemented foundation**

The current SyntraLang implementation now has an explicit proof-state and semantic
boundary:

`source -> lexer -> parser -> Raw AST -> structural validation -> ValidatedProgram
-> semantic verification -> VerifiedProgram -> SemanticProgram -> CognitiveIrProgram`

## Proof-state rules

- Raw ASTs may be inspected by parser and structural-validation code.
- Semantic verification consumes only `ValidatedProgram`.
- `VerifiedProgram` can only be produced by successful semantic verification.
- The semantic model consumes only `VerifiedProgram`.
- Cognitive IR consumes the normalized semantic model.
- No public API in this slice allows callers to manufacture a validated or
  verified program directly.

## Semantic model

The first normalized semantic model represents the cognitive constructs that the
current parser actually supports:

- intents;
- goals;
- effects;
- uncertainty;
- governance;
- callable declarations.

It deliberately does not invent parser syntax for concepts that are not yet
implemented.

## Cognitive IR

The first Cognitive IR contract is execution-neutral.

It can express:

- model capabilities rather than provider names;
- deterministic/cache/memory/local/large-local/hybrid/remote mechanisms;
- resource budgets;
- network and privacy constraints;
- paid-service policy;
- audit requirements;
- reliability requirements.

The default policy is local-first, network-disabled, and paid-service-disabled.

This is a language-level contract, not an inference engine. Syntra Kernel remains
responsible for live hardware telemetry, adaptive strategy selection, provider
adapters, local model execution, caching, memory infrastructure, and runtime
orchestration.

The integrating application must validate the versioned policy snapshot before
using it, then independently authenticate the caller, select a compatible
provider, authorize each operation, and enforce actual host effects. In the
current implementation, intent governance/effect metadata is not automatically
translated into the execution policy. See the [Trusted-Host Integration
Contract](TRUSTED_HOST_INTEGRATION_CONTRACT.md) for the exact boundary and
required evidence.

## Fanless-device alignment

SyntraLang does not hard-code a specific CPU or model. It expresses resource
constraints that the Kernel can later evaluate against actual fanless-device
telemetry.

This preserves the repository boundary:

- **SyntraLang:** declares cognitive requirements and constraints.
- **Syntra Kernel:** decides how those requirements are executed.
- **SMAL/providers:** provide model capabilities when the Kernel selects inference.
- **Foundation models:** remain replaceable intelligence providers.

## What remains intentionally outside this slice

This foundation does not claim to implement:

- model inference;
- provider adapters;
- persistent memory;
- world-model execution;
- planning execution;
- simulation;
- multi-agent runtime;
- hardware telemetry;
- learned strategy ranking;
- autonomous self-modification.

Those are runtime/infrastructure concerns and must be implemented against this
contract rather than duplicated inside the language verifier.
