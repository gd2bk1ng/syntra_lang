# SyntraLang Language Reference

Status: **implemented pre-alpha syntax subset plus canonical pipeline API**

This guide documents syntax and high-level library entry points present in the integration source. It is not a stable 1.0 specification. The parser and tests remain authoritative; see [the grammar snapshot](../syntra_grammar.ebnf).

## Source and token model

Source is UTF-8. Tokens retain borrowed source lexemes and byte spans with one-based line and Unicode-character column positions. Invalid escape spans identify the escape sequence itself, including in multiline strings. Parser-generated spans preserve their originating token coordinates, and structural validation independently checks line/column metadata against byte offsets. Words such as fn, intent, and goal are generally lexed as identifiers; the parser assigns grammatical roles. Token and AST collections allocate.

## Top-level declarations

~~~syntra
fn add(left: Int<64>, right: Int<64>) -> Int<64> {
    return left + right;
}

rule within_limit(value: Float<64>) -> Bool {
    return value <= 1.0;
}

@grad fn objective(x: Float<64>) -> Float<64> {
    return x * x;
}
~~~

Parameters have names and type references. Return types are optional. An outer type name must be an identifier. Generic arguments may be nested type references or numeric literals, so forms such as `Int<64>`, `Float<1.5>`, and `Map<String, Vec<Int<64>>>` are accepted by the parser. Numeric literals are not valid outer type names (for example, `value: 123` and `-> 1.5` are parse errors). Generic type-reference syntax is parsed, but this does not imply a complete type system. The gradient marker is parsed; automatic differentiation is not implemented.

## Intent and cognitive blocks

~~~syntra
intent deployment {
    motive "ship a verified change"
    goal release {
        description "publish the release"
        priority 10
        condition tests_passed
        target deploy()
    }
    effects { Network, IO }
    uncertainty {
        confidence 0.8
        assumption "staging reflects production"
        evidence check_staging()
        source "deployment telemetry"
    }
    governance {
        requires operator
        approval reviewer
        policy "release-policy"
        constraint risk <= 0.2
    }
}
~~~

Intent members include generic identifier/string and identifier/block forms, plus structured goal, effects, uncertainty, and governance blocks. These are syntax and semantic-model structures. A parsed approval label does not authenticate approval, and an effect name does not grant OS permission. Repeated-block aggregation, uniqueness, and contradiction rules are defined in [Repeated Cognitive-Block Semantics](REPEATED_COGNITIVE_BLOCK_SEMANTICS.md).

### Named uncertainty claims (pre-alpha)

The parser accepts named claims inside an existing uncertainty block:

~~~syntra
intent mission {
    uncertainty {
        claim completion: Outcome<Evidence> {
            confidence 1.0;
            evidence foundation;
            source "operator supplied label";
        }
        claim foundation: Boolean {
            confidence 0.75
            source "synthetic source label"
        }
    }
}
~~~

A claim has an identifier, a declared TypeRef, and optional confidence, evidence-reference, and source-label members. Claim names are unique within the intent and may not collide with an intent-local let binding. Evidence references are identifiers resolved only against claims in the same intent; forward references are permitted, while unknown and cross-intent references are rejected. Confidence must be one numeric token in the inclusive range 0–1 and may appear at most once per claim.

**This is declarative metadata, not a trust or type proof.** A successful compile confirms only the documented syntax and verification stages selected by the host. Existing convenience APIs select `BaselineV1`, which preserves the pre-GraphV1 acceptance behavior for claim-reference cycles. Hosts may explicitly select `ClaimReferenceGraphV1` through the profile-aware compile APIs to reject self-reference and multi-claim cycles within each intent under the documented resource bounds. This graph check is structural only: external evidence validation, authenticated host-resolution receipts, deterministic admission, and claim use in effects or dispatch are not implemented. See [Claim Reference Cycle Policy](CLAIM_REFERENCE_CYCLE_POLICY.md).

## Statements and expressions

The current parser accepts let bindings, return statements, backtrack blocks, and expression statements. Expressions include identifiers and scalar literals, calls, unary operations, arithmetic/comparison/equality/logical binary operators, block expressions, symbolic(name), and modify(target, patch).

Statement-level annotations are not supported by the source parser. The AST contains a reserved Statement::Annotation variant, but the parser has no production that constructs it from source. The @grad prefix is a separate, supported top-level function-declaration modifier; it is not a general annotation syntax. The :: token is lexically recognized, but a form such as ::trace() is rejected by the parser. This boundary is covered by sl_con_parse_002_public_parser_rejects_reserved_lexical_tokens in tests/conformance_parser_matrix.rs and is also explicit in the grammar snapshot ../syntra_grammar.ebnf.

The existence of a modify node does not authorize code modification.

### Operator precedence and associativity

From lowest to highest precedence, binary operators are `||`, `&&`, `==` and
`!=`, `<` / `<=` / `>` / `>=`, `+` / `-`, and `*` / `/`. Binary operators at
each level associate left-to-right. Prefix `-` and `!` bind more tightly than
binary operators; postfix calls bind more tightly than prefix operators.

Generic type argument lists must contain at least one argument and do not allow
a trailing comma. Numeric generic arguments are currently represented in the
AST as `TypeRef` names containing the original numeric lexeme; this does not
establish type-system semantics.

## Diagnostics and terminal rendering

Diagnostic byte spans continue to refer to the original UTF-8 source. The terminal renderer visibly escapes control characters, expands tabs at eight-column stops, and aligns carets/highlights using terminal display width, including wide and combining Unicode characters. Unexpected-token messages use token-category labels rather than copying identifier or string-literal contents. This is a rendering safeguard, not a guarantee that every diagnostic consumer or future logging/telemetry path is privacy-safe. The raw `Diagnostic::source_line()` accessor returns original source text and must not be sent directly to a terminal.

## Lexical rules

- Unicode XID identifiers, with underscore accepted initially.
- Decimal integer and finite decimal float literals.
- .5 and 1.0 are valid examples; 1. is invalid.
- Numeric separators are valid only between ASCII digits; `1._2`, `1_.2`, and `1__2` are invalid.
- Outer type names must be identifiers; numeric literals are allowed only as generic arguments.
- Double-quoted strings validate supported escapes while preserving raw contents.
- // line comments and /* ... */ block comments.
- Unknown characters and malformed literals produce errors.

## Canonical library API

~~~rust
use syntra_lang::{compile_cognitive_ir, compile_source, validate_source};

let source = "fn answer() -> Int { return 42; }";
let structurally_valid = validate_source(source)?;
let verified = compile_source(source)?;
let cognitive_ir = compile_cognitive_ir(source)?;
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

- validate_source stops after structural validation.
- compile_source also performs semantic verification and returns VerifiedProgram.
- compile_cognitive_ir lowers the verified semantic model into provider-neutral IR.

These APIs do not execute source or select a model provider.

## Semantic and Cognitive IR proof-state API

The normalized semantic model and Cognitive IR preserve a read-only proof-state boundary:

~~~rust
use syntra_lang::{compile_cognitive_ir, compile_source, SemanticProgram};

let source = "fn answer() -> Int { return 42; }";
let verified = compile_source(source)?;
let semantic = SemanticProgram::from_verified(&verified);
let provenance = semantic.provenance();
let callables = semantic.callables();
let intents = semantic.intents();

let ir = compile_cognitive_ir(source)?;
let ir_provenance = ir.provenance();
let ir_semantic = ir.semantic();
~~~

Use `SemanticProgram::from_verified` as the public semantic construction path and `CognitiveIrProgram::from_semantic` as the lowering path. The fields `SemanticProgram.provenance`, `.callables`, and `.intents`, plus `CognitiveIrProgram.provenance` and `.semantic`, are private. Their accessors return immutable references or slices. `CognitiveIrProgram.execution` remains publicly configurable because it represents declarative execution policy rather than proof-bearing semantic contents.

**Downstream Rust API migration (intentional breaking change):** replace direct field reads such as `program.intents` with `program.intents()`; similarly use `program.provenance()`, `program.callables()`, `ir.semantic()`, and `ir.provenance()`. Code that constructed these structs directly or replaced those fields must migrate to the canonical verified-source pipeline. This API boundary does not prove semantic soundness, authenticate provenance, authorize runtime execution, or enforce the declarative policy.

## Cognitive IR contract

The IR can describe model capabilities (text generation, structured output, reasoning, vision, audio, tool calling, long context), execution mechanisms (deterministic, cache, memory, local model, large local model, hybrid, remote model), resource budgets (CPU, memory, latency, energy, cost), and constraints (local-only, network, paid services, audit trail).

Defaults are local-first, network-disabled, paid-service-disabled, and audit-required. These are declarative constraints for downstream execution, not runtime enforcement by this crate.

## Validating and versioning Cognitive IR execution policy

Execution policy is mutable declarative configuration on `CognitiveIrProgram.execution`. Validate it before handing it to a trusted host:

~~~rust
use syntra_lang::{
    ExecutionMechanism, ExecutionPolicy, EXECUTION_POLICY_SCHEMA_VERSION,
    VersionedExecutionPolicy,
};

let mut policy = ExecutionPolicy::default();
policy.resources.max_cpu_percent = Some(80);
policy.mechanisms = vec![ExecutionMechanism::Deterministic];
policy.model.preferred_mechanisms = vec![ExecutionMechanism::Deterministic];

let validated = policy.validate()?;
let envelope = VersionedExecutionPolicy::new(
    EXECUTION_POLICY_SCHEMA_VERSION,
    policy,
);
let versioned_snapshot = envelope.validate()?;
# let _ = (validated, versioned_snapshot);
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

The current schema version is 1. Unknown versions are rejected. A successful validation returns an owned snapshot; later mutation of the original policy cannot change that snapshot. Set-valued permitted mechanisms and model capabilities are canonicalized in the snapshot, while preferred mechanism order is preserved. Duplicate set entries and preferences outside the permitted set are rejected.

Percentage values for CPU, memory, and minimum reliability must be 0–100 inclusive. For resource limits, `None` means the policy does not specify a limit; it does **not** grant unlimited permission, and the host's own defaults and limits still apply. `Some(0)` is an explicit zero cap. A zero minimum-reliability threshold is simply a trivially satisfied threshold.

An empty permitted-mechanism set is valid and permits no execution mechanism. `local_only = true` together with `allow_network = true` is contradictory. A `RemoteModel` mechanism requires network permission and is incompatible with local-only. Network permission does not grant paid-service permission. `Hybrid` is a strategy, not implicit network authorization; the host must inspect and enforce constraints on every concrete component.

**Trust boundary:** validation proves internal policy consistency only. It does not authorize execution or enforce hardware, provider, network, paid-service, storage, data-residency, or audit requirements. Syntra Kernel is one possible trusted host, not a dependency of SyntraLang. Any other integration must provide its own trusted authorization and enforcement layer. A valid snapshot is not an authorization token or proof of enforcement. This API does not define a permanent serialization or wire format.

## Not implemented as complete language features

Do not assume support for imports/modules, match/pattern matching, lambdas, a complete type system, function-level effect contracts, macros, a standard library, compiler backend, interpreter, or production host execution. Square brackets, a standalone underscore token, the single pipe, the fat arrow (=>), and the double-colon annotation separator are lexically recognized/reserved but have no parser productions; their recognition by the lexer does not make them valid syntax. Check [Implementation Status](IMPLEMENTATION_STATUS.md) before relying on any feature.
