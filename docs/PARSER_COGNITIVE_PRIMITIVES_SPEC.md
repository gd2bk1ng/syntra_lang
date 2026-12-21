# SyntraLang Parser Architecture for Cognitive Primitives

Status: **initial recursive-descent parser implemented; full grammar and semantic coverage remain incomplete**

## Responsibility

The parser converts the lexer's token stream into a borrowed AST. It is responsible for grammatical structure and source spans. It does not establish semantic safety, authorization, capability ownership, or execution behavior.

~~~text
source -> lexer -> borrowed tokens -> parser -> borrowed AST
       -> structural validation -> semantic verification
~~~

## Lexical vocabulary

The lexer intentionally emits words such as fn, intent, goal, effects, uncertainty, and governance as identifiers. The parser recognizes their grammatical roles. Do not add dedicated lexer keywords without an explicit contract review.

## Implemented top-level forms

- fn function declarations;
- @grad fn annotated gradient-function declarations;
- rule declarations;
- intent declarations.

Functions and rules support named parameters with type references, optional return type references, and blocks.

## Cognitive intent forms

Intent members include generic identifier/string and identifier/block members, plus structured goal (description, priority, condition, target), effects, uncertainty (confidence, assumption, evidence, source), and governance (requires, approval, policy, constraint).

These structures are syntax nodes, not complete semantic models. Repeated-block semantic aggregation and intent-wide validation are specified in [Repeated Cognitive-Block Semantics](REPEATED_COGNITIVE_BLOCK_SEMANTICS.md); parser acceptance alone does not imply semantic acceptance.

## Statements and expressions

The implemented AST includes let bindings, return statements, backtrack blocks, annotations, expression statements, identifiers, scalar literals, calls, unary and binary expressions, blocks, symbolic expressions, and self-modification expressions.

See [Language Reference](LANGUAGE_REFERENCE.md) and the [implemented grammar snapshot](../syntra_grammar.ebnf). Exploratory constructs not represented in the AST are not implemented merely because they appeared in an earlier proposal.

## Error handling

- parse_program() is fail-fast and returns the first parse error.
- parse_program_recovering() returns a partial program and collected parse errors.
- Recovery synchronizes conservatively and guarantees progress, not reconstruction of intended syntax.
- DiagnosticEngine maps parser errors to source-aware diagnostics with stable codes and byte spans.

## Acceptance criteria for future parser work

Grammar fixtures for valid/invalid forms; precise byte-span and line/column assertions; deterministic behavior; no-progress and malformed-nesting tests; borrowed-lifetime tests; AST invariant validation; property/fuzz tests; documented compatibility decisions.

## Future candidates

Imports/modules, match/pattern syntax, lambdas, richer type syntax, function effect clauses, and additional cognitive primitives are not part of the current implemented grammar. They require design, AST representation, tests, and semantic contracts before being advertised as supported.
