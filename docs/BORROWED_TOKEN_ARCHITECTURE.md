# SyntraLang Borrowed Token and AST Architecture

Status: **borrowed token and AST foundations implemented; allocation-free pipeline not claimed**

## Purpose

SyntraLang keeps source text as the owner of spelling and provenance. Tokens and AST source fields borrow from the original input where practical.

~~~text
&'src str -> Lexer<'src> -> Vec<Token<'src>>
                         -> Parser<'tokens, 'src> -> Program<'src>
~~~

## Token contract

A token carries its kind, source span, and exact borrowed source lexeme. Identifiers and raw string contents borrow from the source. Numeric tokens carry parsed scalar values while retaining the original spelling through the lexeme.

## Parser and AST lifetimes

The parser uses separate token-slice and source lifetimes. AST names, raw string contents, and other source-bearing fields borrow from the source. AST collections use Vec and therefore allocate.

## What zero-copy means here

The guarantee is zero-copy source lexemes and source-bearing AST fields where represented as borrowed slices. It does not mean no heap allocations, streaming parsing, allocation-free AST, or no_std.

## Invariants

1. A borrowed token cannot outlive its source.
2. Original lexemes remain available for diagnostics and tooling.
3. Spans refer to byte positions in the original source buffer.
4. Lexical classification does not encode cognitive semantics.
5. Parser and AST lifetimes remain tied to source provenance.
6. Any future owned conversion is explicit.
7. Performance claims require benchmarks and allocation measurements.

## Implemented parser boundary

The current parser recognizes top-level functions, rules, intents, and gradient-annotated functions; typed parameters and generic type references; blocks; let, return, backtrack, annotation, and expression statements; arithmetic, comparison, logical and call expressions; symbolic and self-modification expressions; and structured goal/effects/uncertainty/governance intent members.

The parser offers fail-fast and recovering modes. Recovery is conservative and does not imply arbitrary malformed input can be repaired.

## Future work

Benchmark tokenization and parsing; measure allocations; evaluate streaming interfaces; strengthen AST invariants and source mapping; evaluate a no_std boundary only after API/diagnostic contracts stabilize; add property-based and fuzz testing.
