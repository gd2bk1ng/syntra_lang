# SyntraLang Lexical Contract Matrix

Status: **implemented lexical foundation; pre-alpha contract**

## Token architecture

The lexer recognizes lexical structure, not cognitive meaning. Words such as fn, intent, rule, goal, effects, uncertainty, and governance are emitted as identifiers; the parser assigns grammatical roles. This keyword-light boundary keeps the token model stable as language concepts evolve.

## Current lexical behavior

| Area | Contract |
|---|---|
| Identifiers | Unicode XID start/continue; underscore accepted initially |
| Boolean literals | true and false |
| Integers | Decimal signed i64 values; lexer tokens retain checked u64 magnitudes so unary minus can represent i64::MIN; parser rejects positive and negative overflow |
| Floats | Finite decimal f64 values; exponent notation is not part of the current contract |
| Numeric separators | Underscores only in supported between-digit positions |
| Strings | Double-quoted; raw contents are borrowed; supported escapes are validated, not decoded into an owned runtime string |
| Comments | // line comments and /* ... */ block comments |
| Spans | Byte offsets plus line/column coordinates |
| Unknown characters | Hard lexical errors; input is not silently skipped |
| EOF | Explicit EOF token |

Representative valid forms: 42, 1_000, 1.0, .5, "hello\\nworld", 東京.

Representative invalid forms: 1., 1__2, 1_.2, 1._2, unterminated strings/comments, unsupported escapes, and unsupported characters.

## Source ownership

Token<'src> retains source lexemes as borrowed slices. Numeric tokens also carry parsed scalar values. Lexer::tokenize() returns Vec<Token<'src>>, so token contents are zero-copy but the collection allocates.

This is not a zero-allocation lexer, zero-allocation parser, or no_std implementation.

## Historical reconciliation

Earlier Astra prototypes used dedicated keyword-like token variants and broader or inconsistent numeric/string rules. SyntraLang keeps lexical words as identifiers and places keyword recognition in the parser. Resolved mismatches should have regression tests at the lexical boundary.

## Regression policy

Every lexical contract change should include valid-input fixtures, malformed-input fixtures, exact span assertions where relevant, parser conformance tests when syntax is affected, and semantic tests when meaning is affected. Implementation and tests are authoritative.
