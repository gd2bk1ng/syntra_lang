# SyntraLang FAQ

## Is SyntraLang a complete programming language?

No. It is a pre-alpha language foundation. It has a lexer, bounded parser/AST, diagnostics, structural validation, partial semantic verification, normalized semantic model, provider-neutral Cognitive IR contract, and runtime authority foundations. A complete compiler/backend and interpreter are not available.

## Does SyntraLang replace OpenAI, Anthropic, Gemini, local models, or other AI systems?

No. SyntraLang is designed to sit above existing and future intelligence providers. It describes cognitive requirements; Syntra Kernel/SMAL is responsible for selecting and coordinating provider capabilities. Developers retain model choice.

## Must developers pay for an AI API?

No. The language crate has no mandatory commercial inference dependency. Cognitive IR defaults to local-only, network-disabled, and paid-service-disabled. Actual local inference and provider adapters are Kernel/SMAL responsibilities and are not implemented by this crate.

## Does SyntraLang execute programs?

Not as a complete language runtime. The canonical pipeline lexes, parses, validates, semantically verifies, and can lower verified source into provider-neutral IR. It does not interpret or execute the program.

## What is the difference between validation and verification?

Structural validation checks AST/source invariants and produces ValidatedProgram. Semantic verification consumes that state and produces VerifiedProgram only when supported semantic checks pass. Neither stage grants host permissions or proves arbitrary program safety.

## Does governance approval syntax authorize an action?

No. It records source-level information. Authentication, approval provenance, authorization, and runtime policy enforcement are separate concerns.

## Does an effects declaration grant network access?

No. It declares an effect name; it does not grant operating-system permissions.

## Is the verifier capability ledger the same as the runtime ledger?

No. The verifier ledger is semantic bookkeeping. The runtime capability ledger tracks unique capability instances, owners, transfers, and irreversible states. They must remain decoupled.

## Does Cognitive IR choose a model provider?

No. It describes model capabilities and execution requirements without vendor names. Provider discovery, routing, failover, inference, and cost measurement belong to Syntra Kernel/SMAL.

## Does SyntraLang support fanless devices?

The IR can declare CPU, memory, latency, energy, and cost budgets. It does not measure device temperature or schedule work. Fanless-aware planning and telemetry belong to Syntra Kernel.

## Is the lexer/parser zero-allocation?

No. Source lexemes and source-bearing fields borrow from the input, but token, AST, and diagnostic collections allocate.

## Is the grammar stable or production-ready?

No. Syntax and APIs may change before 1.0. Do not use this pre-alpha project as a security boundary or to execute untrusted programs.

## How do I build and test it?

Follow [Getting Started](GETTING_STARTED.md) and run the Cargo checks. Check Actions for results tied to a specific commit.

## How does SyntraLang relate to Syntra Kernel?

SyntraLang is the independent language and semantic-contract repository. Syntra Kernel owns runtime orchestration, memory, planning, model abstraction, resource management, and adaptive execution. Integration is through explicit contracts, not duplicated subsystems.

## Why is there historical Astra material?

SyntraLang evolved from earlier Astra experiments. Historical source is retained for research and recovery; current SyntraLang contracts define the active project.

## Is SyntraLang open source if the project eventually makes money?

Yes. The strategic commitment is to keep the language core openly available and independently usable. Potential paid offerings would sit around it: developer tooling, hosted management, enterprise administration, deployment assistance, integration, and support. No paid product or service is currently promised or required to use the core.

## Do I need Syntra Kernel or Syntra OS to use SyntraLang?

No. SyntraLang is intended to stand on its own. Syntra Kernel is one optional trusted host; Syntra OS is a wider integrated cognitive operating-environment research direction. Other adopters can integrate SyntraLang with their own applications, models, and trusted host enforcement.

## What is the first commercial product?

The first hypothesis is an AI agent reliability and governance toolkit: integration/conformance tools, policy and execution evidence inspection, and later optional hosted or enterprise workflows. This is a proposal, not an implemented product or validated market demand. The project intends to prove value with independent developers and reproducible benchmarks first.

## Is SyntraLang HIPAA or PHIPA compliant?

No compliance claim is made. Language-level policies and audit foundations do not make a deployment compliant. Healthcare offerings, if pursued, would require jurisdiction-specific legal, privacy, security, vendor, contractual, and operational review. US HIPAA and Ontario PHIPA are distinct regimes.

## What is the Syntra Execution Record?

It is an exploratory proposal for a portable record that could distinguish intent, context provenance, policy evaluation, authorization, capability lifecycle, trusted-host enforcement, human approval, and observed outcome. It is not implemented. Any future format must address privacy, redaction, identity, integrity, retention, and verification semantics before being relied on.
