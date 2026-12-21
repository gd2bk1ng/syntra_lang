# Repeated Cognitive-Block Semantics

**Status:** Normative contract for the currently implemented cognitive-intent grammar and verifier, revision 1.
**Scope:** Repeated `goal`, `effects`, `uncertainty`, and `governance` blocks within one `intent` declaration.

The parser preserves repeated blocks and their source order. Semantic verification and lowering must treat all blocks in an intent consistently; no later block may silently replace earlier semantic information.

## Normative rules

### Goals

- An intent may contain multiple `goal` blocks. They are retained as an ordered collection in source order.
- Goal identifiers are unique within one intent. A repeated identifier is rejected with `SYN2203`. The same identifier may be used in a different intent.
- Each goal has at most one `description`, `priority`, `condition`, and `target` member. Repeating any of these singleton members is rejected with `SYN2204`.
- An omitted member remains absent. Empty goal blocks remain syntactically and semantically valid; a present but whitespace-only description is rejected with `SYN2202`.

### Effects

- An intent may contain multiple `effects` blocks. Their entries are concatenated in source order.
- Effect names are intent-wide declarations. Repeating an effect name anywhere in the same intent is rejected with `SYN2101`.
- Effect declarations describe requested capability/effect classes. They do not grant operating-system permissions or authorize a host action.

### Uncertainty

- An intent may contain multiple `uncertainty` blocks. Their members contribute to one intent-wide uncertainty aggregate.
- `assumption`, `evidence`, and `source` entries are additive and retain source order across blocks.
- `confidence` is a singleton scalar for the entire intent, not one value per block. A second confidence member, whether in the same or a later block, is rejected with `SYN2004`.
- A present confidence value must remain statically evaluable as a numeric literal in the inclusive range `[0, 1]`; violations retain `SYN2001`.
- Empty uncertainty blocks contribute no values and are valid.

### Governance

- An intent may contain multiple `governance` blocks. Their members contribute to one intent-wide governance aggregate.
- `requires`, `approval`, and `policy` entries are additive, conjunctive declarations and retain source order. Repeated entries are retained; lowering does not silently deduplicate them. The grammar requires identifiers for `requires` and `approval`; string literals in those positions are rejected during parsing with `SYN1002`. `policy` values are string literals.
- Constraints are conjunctive across all governance blocks. For numeric comparisons (`>`, `>=`, `<`, `<=`, and `==`) between one identifier and one numeric literal (including unary-negated numeric literals), the verifier preserves integer precision when comparing integer bounds, compares mixed integer/float bounds without rounding the integer to a float, and normalizes either operand order (reversing the ordering operator when the operands are reversed) and intersects constraints on the same identifier: the strongest lower bound and strongest upper bound both apply. Equality is an inclusive lower and upper bound at the same value. Equal bounds combine inclusivity with logical AND. An empty interval is rejected with `SYN2201`.
- Empty governance blocks contribute no declarations and are valid. Empty present policy strings are rejected with `SYN2202`. Because `requires` and `approval` are identifier-valued in the grammar, their string-literal forms are rejected earlier with `SYN1002`; the verifier's defensive empty-value checks also protect directly constructed AST inputs.
- Governance text is descriptive policy metadata. An `approval` label is not authenticated approval, and these declarations do not prove trusted-host enforcement.

## Ordering, lowering, and provenance

- Ordered collections (`goals`, `effects`, uncertainty lists, and governance lists) preserve source order across repeated blocks.
- The normalized semantic model aggregates all retained uncertainty and governance members. Its optional aggregate-level provenance points to the first source block of that kind in source order, even when that first block is empty. Each retained text member or expression retains its own precise provenance record. Empty blocks add no semantic values.
- Verification is intent-wide for duplicate goal/effect declarations, confidence uniqueness, and numeric governance intersections. Splitting declarations into multiple blocks must not bypass these checks.
- Parsing alone does not imply semantic acceptance. `validate_source` establishes syntax and structural validity; `compile_source` additionally applies these semantic rules.

## Diagnostic summary

| Code | Meaning |
|---|---|
| `SYN2001` | Confidence is outside `[0, 1]` or is not a static numeric literal. |
| `SYN2004` | More than one confidence member appears in one intent. |
| `SYN2101` | An effect name is declared more than once in one intent. |
| `SYN2201` | Numeric governance constraints on the same identifier have an empty intersection. |
| `SYN2202` | A required descriptive value is empty (including goal descriptions, uncertainty text, and governance policy values); defensive checks also cover directly constructed AST inputs. |
| `SYN2203` | A goal identifier is repeated within one intent. |
| `SYN2204` | A singleton goal member (`description`, `priority`, `condition`, or `target`) is repeated. |

## Non-goals and trust boundary

This contract defines deterministic language-level aggregation and validation only. It does not authenticate users or approvals, execute goals, enforce effects, select model providers, restrict network access, enforce data residency, persist audit records, or establish resource limits. Those controls belong to a separately trusted integrating host and require independent evidence at the host boundary.
