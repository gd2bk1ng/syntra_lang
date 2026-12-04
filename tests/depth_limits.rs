use syntra_lang::{
    validate_program_invariants, Declaration, Expression, Lexer, Literal, Parser, Span, Statement,
    UnaryOp,
};

const EXCESSIVE_DEPTH: usize = 256;

fn parse_result(source: &str) -> Result<syntra_lang::Program<'_>, syntra_lang::ParseError<'_>> {
    let tokens = Lexer::new(source).tokenize().expect("test source lexes");
    let mut parser = Parser::new(&tokens);
    parser.parse_program()
}

#[test]
fn parser_rejects_excessive_unary_expression_nesting() {
    let source = format!(
        "fn f() {{ return {}1; }}",
        "!".repeat(EXCESSIVE_DEPTH)
    );

    assert!(
        parse_result(&source).is_err(),
        "excessive unary nesting must produce a parse error"
    );
}

#[test]
fn parser_rejects_excessive_generic_type_nesting() {
    let source = format!(
        "fn f(value: {}Leaf{}) {{ return value; }}",
        "Vec<".repeat(EXCESSIVE_DEPTH),
        ">".repeat(EXCESSIVE_DEPTH)
    );

    assert!(
        parse_result(&source).is_err(),
        "excessive generic type nesting must produce a parse error"
    );
}

#[test]
fn parser_rejects_excessive_nested_block_expressions() {
    let source = format!(
        "fn f() {{ return {}1;{}; }}",
        "{ ".repeat(EXCESSIVE_DEPTH),
        " };".repeat(EXCESSIVE_DEPTH)
    );

    assert!(
        parse_result(&source).is_err(),
        "excessive block nesting must produce a parse error"
    );
}

#[test]
fn parser_rejects_excessive_nested_call_arguments() {
    let source = format!(
        "fn f() {{ return {}1{}; }}",
        "f(".repeat(EXCESSIVE_DEPTH),
        ")".repeat(EXCESSIVE_DEPTH)
    );

    assert!(
        parse_result(&source).is_err(),
        "excessive call nesting must produce a parse error"
    );
}

#[test]
fn parser_rejects_excessive_nested_self_modify_patches() {
    let source = format!(
        "fn f() {{ return {}1{}; }}",
        "modify(target, ".repeat(EXCESSIVE_DEPTH),
        ")".repeat(EXCESSIVE_DEPTH)
    );

    assert!(
        parse_result(&source).is_err(),
        "excessive self-modify patch nesting must produce a parse error"
    );
}

#[test]
fn structural_validation_rejects_excessively_deep_caller_constructed_ast() {
    let source = "fn f() { return 1; }";
    let mut program = parse_result(source).expect("shallow baseline parses");
    let Declaration::Function(function) = &mut program.declarations[0] else {
        panic!("expected function declaration");
    };
    let Statement::Return { value, .. } = &mut function.body.statements[0] else {
        panic!("expected return statement");
    };

    let span = match value {
        Expression::Literal(_, span) => *span,
        _ => panic!("expected baseline literal"),
    };

    let mut nested = Expression::Literal(Literal::Integer(1), span);
    for _ in 0..EXCESSIVE_DEPTH {
        nested = Expression::Unary {
            operator: UnaryOp::Not,
            operand: Box::new(nested),
            span,
        };
    }
    *value = nested;

    let result = validate_program_invariants(program, source);
    assert!(
        result.is_err(),
        "structural validation must reject an over-depth AST even when callers construct it directly"
    );
}

#[test]
fn test_depth_boundary_is_not_confused_with_empty_source_spans() {
    // Keep a small, valid source/AST case as a control for the caller-built
    // AST regression above.
    let source = "fn f() { return 1; }";
    let program = parse_result(source).expect("control source parses");
    assert!(validate_program_invariants(program, source).is_ok());

    let _ = Span::new(0, 0);
}
