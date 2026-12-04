use syntra_lang::{
    validate_program_invariants, AstInvariantKind, Declaration, Expression, Lexer, Literal,
    Parser, Program, SemanticVerifier, Statement, UnaryOp, MAX_AST_NESTING_DEPTH,
};

const EXCESSIVE_DEPTH: usize = MAX_AST_NESTING_DEPTH + 16;

fn parse_result(source: &str) -> Result<Program<'_>, syntra_lang::ParseError<'_>> {
    let tokens = Lexer::new(source).tokenize().expect("test source lexes");
    let mut parser = Parser::new(&tokens);
    parser.parse_program()
}

fn add_unary_depth(program: &mut Program<'_>, depth: usize) {
    let Declaration::Function(function) = &mut program.declarations[0] else {
        panic!("expected function declaration");
    };
    let Statement::Return { value, .. } = &mut function.body.statements[0] else {
        panic!("expected return statement");
    };
    let span = match value {
        Expression::Identifier(_, span)
        | Expression::Literal(_, span)
        | Expression::Call { span, .. }
        | Expression::Unary { span, .. }
        | Expression::Binary { span, .. }
        | Expression::Symbolic { span, .. }
        | Expression::SelfModify { span, .. } => *span,
        Expression::Block(block) => block.span,
    };
    let mut nested = Expression::Literal(Literal::Integer(1), span);
    for _ in 0..depth {
        nested = Expression::Unary {
            operator: UnaryOp::Not,
            operand: Box::new(nested),
            span,
        };
    }
    *value = nested;
}

#[test]
fn parser_accepts_the_documented_unary_nesting_boundary() {
    let unary_depth = MAX_AST_NESTING_DEPTH - 2; // function body + return expression
    let source = format!("fn f() {{ return {}1; }}", "!".repeat(unary_depth));
    assert!(parse_result(&source).is_ok());
}

#[test]
fn parser_rejects_unary_nesting_one_level_over_the_boundary() {
    let unary_depth = MAX_AST_NESTING_DEPTH - 1;
    let source = format!("fn f() {{ return {}1; }}", "!".repeat(unary_depth));
    assert!(matches!(
        parse_result(&source),
        Err(syntra_lang::ParseError::NestingLimitExceeded { .. })
    ));
}

#[test]
fn parser_rejects_excessive_unary_expression_nesting() {
    let source = format!("fn f() {{ return {}1; }}", "!".repeat(EXCESSIVE_DEPTH));
    assert!(parse_result(&source).is_err());
}

#[test]
fn parser_rejects_excessive_generic_type_nesting() {
    let source = format!(
        "fn f(value: {}Leaf{}) {{ return value; }}",
        "Vec<".repeat(EXCESSIVE_DEPTH),
        ">".repeat(EXCESSIVE_DEPTH)
    );
    assert!(parse_result(&source).is_err());
}

#[test]
fn parser_rejects_excessive_nested_block_expressions() {
    let source = format!(
        "fn f() {{ return {}1;{} }}",
        "{ ".repeat(EXCESSIVE_DEPTH),
        " };".repeat(EXCESSIVE_DEPTH)
    );
    assert!(parse_result(&source).is_err());
}

#[test]
fn parser_rejects_excessive_nested_call_arguments() {
    let source = format!(
        "fn f() {{ return {}1{}; }}",
        "f(".repeat(EXCESSIVE_DEPTH),
        ")".repeat(EXCESSIVE_DEPTH)
    );
    assert!(parse_result(&source).is_err());
}

#[test]
fn parser_rejects_excessive_nested_self_modify_patches() {
    let source = format!(
        "fn f() {{ return {}1{}; }}",
        "modify(target, ".repeat(EXCESSIVE_DEPTH),
        ")".repeat(EXCESSIVE_DEPTH)
    );
    assert!(parse_result(&source).is_err());
}

#[test]
fn parser_rejects_deep_left_associative_binary_ast_after_iterative_preflight() {
    let operands = std::iter::repeat("1")
        .take(MAX_AST_NESTING_DEPTH + 4)
        .collect::<Vec<_>>()
        .join(" + ");
    let source = format!("fn f() {{ return {operands}; }}");
    assert!(matches!(
        parse_result(&source),
        Err(syntra_lang::ParseError::NestingLimitExceeded { .. })
    ));
}

#[test]
fn parser_rejects_mixed_nesting_before_recursive_descent_overflows() {
    let call_depth = MAX_AST_NESTING_DEPTH / 2;
    let unary_depth = MAX_AST_NESTING_DEPTH / 2;
    let source = format!(
        "fn f() {{ return {}{}1{}; }}",
        "f(".repeat(call_depth),
        "!".repeat(unary_depth),
        ")".repeat(call_depth)
    );
    assert!(parse_result(&source).is_err());
}

#[test]
fn recovering_parser_reports_excessive_nesting() {
    let source = format!(
        "fn f() {{ return {}1; }} fn g() {{ return 1; }}",
        "!".repeat(EXCESSIVE_DEPTH)
    );
    let tokens = Lexer::new(&source).tokenize().expect("test source lexes");
    let mut parser = Parser::new(&tokens);
    let report = parser.parse_program_recovering();
    assert!(
        report.errors.iter().any(|error| matches!(
            error,
            syntra_lang::ParseError::NestingLimitExceeded { .. }
        )),
        "recovery parsing must report the shared nesting limit"
    );
}

#[test]
fn structural_validation_rejects_excessively_deep_caller_constructed_ast() {
    let source = "fn f() { return 1; }";
    let mut program = parse_result(source).expect("shallow baseline parses");
    add_unary_depth(&mut program, MAX_AST_NESTING_DEPTH);
    let result = validate_program_invariants(program, source);
    let report = result.expect_err(
        "structural validation must reject an over-depth caller-built AST before recursive validation",
    );
    assert_eq!(report.errors[0].kind, AstInvariantKind::ExcessiveNesting);
}

#[test]
#[allow(deprecated)]
fn legacy_raw_ast_verifier_rejects_excessive_nesting_before_traversal() {
    let source = "fn f() { return 1; }";
    let mut program = parse_result(source).expect("shallow baseline parses");
    add_unary_depth(&mut program, MAX_AST_NESTING_DEPTH);
    let report = SemanticVerifier::new(source).verify_program(&program);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN1003"),
        "legacy raw-AST verification must reject excessive nesting"
    );
}
