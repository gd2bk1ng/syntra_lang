//! Public AST invariant conformance for provenance-index and aggregate failures.

use syntra_lang::{
    AstInvariantKind, Block, Declaration, Expression, Function, Program, Span, Statement, UnaryOp,
    validate_program_invariants,
};

#[test]
fn sl_con_ast_001_public_validator_rejects_duplicate_expression_lookup_keys() {
    let source = "fn f() { return !x; }";
    let expression_start = source.find("!x").expect("expression source");
    let expression_span = Span::with_pos(
        expression_start,
        expression_start + 2,
        1,
        expression_start + 1,
    );
    let statement_start = source.find("return").expect("return source");
    let statement_end = source.find(';').expect("statement terminator") + 1;
    let block_start = source.find('{').expect("block start");

    let function = Function {
        name: &source[3..4],
        params: vec![],
        return_type: None,
        body: Block {
            statements: vec![Statement::Return {
                value: Expression::Unary {
                    operator: UnaryOp::Not,
                    operand: Box::new(Expression::Identifier(
                        &source[expression_start + 1..expression_start + 2],
                        expression_span,
                    )),
                    span: expression_span,
                },
                span: Span::with_pos(statement_start, statement_end, 1, statement_start + 1),
            }],
            span: Span::with_pos(block_start, source.len(), 1, block_start + 1),
        },
        span: Span::with_pos(0, source.len(), 1, 1),
        grad: false,
    };
    let program = Program {
        declarations: vec![Declaration::Function(function)],
        span: Span::with_pos(0, source.len(), 1, 1),
    };

    let report = validate_program_invariants(program, source)
        .expect_err("duplicate same-kind/same-span provenance keys must fail closed");

    assert_eq!(report.errors.len(), 1);
    assert_eq!(
        report.errors[0].kind,
        AstInvariantKind::DuplicateProvenanceLookupKey
    );
    assert_eq!(report.errors[0].span, expression_span);
}

#[test]
fn sl_con_ast_001_public_validator_aggregates_independent_structural_errors() {
    let source = "fn f() {}";
    let function = Function {
        name: &source[3..4],
        params: vec![],
        return_type: None,
        body: Block {
            statements: vec![],
            span: Span::with_pos(7, 9, 1, 8),
        },
        span: Span::with_pos(0, source.len(), 1, 1),
        grad: false,
    };
    let program = Program {
        declarations: vec![Declaration::Function(function)],
        span: Span::new(20, 10),
    };

    let report = validate_program_invariants(program, source)
        .expect_err("the malformed root span must prevent validated state");

    assert_eq!(
        report
            .errors
            .iter()
            .map(|error| error.kind)
            .collect::<Vec<_>>(),
        vec![
            AstInvariantKind::InvalidSpanBounds,
            AstInvariantKind::ContainmentViolation,
        ]
    );
    assert!(report.errors.iter().all(|error| {
        error.span.start <= error.span.end || error.kind == AstInvariantKind::InvalidSpanBounds
    }));
}
