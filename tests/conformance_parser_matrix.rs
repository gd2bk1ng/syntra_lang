//! Public parser conformance for implemented statements, expressions, and operators.

use syntra_lang::{
    BinaryOp, Declaration, Expression, Lexer, ParseError, Parser, Statement, UnaryOp,
};

fn parse(source: &str) -> syntra_lang::Program<'_> {
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    Parser::new(&tokens)
        .parse_program()
        .expect("source should parse")
}

fn collect_binary_operators(expression: &Expression<'_>, output: &mut Vec<BinaryOp>) {
    if let Expression::Binary {
        left,
        operator,
        right,
        ..
    } = expression
    {
        output.push(*operator);
        collect_binary_operators(left, output);
        collect_binary_operators(right, output);
    }
}

#[test]
fn sl_con_parse_001_public_parser_covers_implemented_statement_and_expression_forms() {
    let source = concat!(
        "@grad fn grammar(\n",
        "  value: Pair<Int<64>, Float<1.5>>,\n",
        "  enabled: Bool\n",
        ") -> Option<String> {\n",
        "  let declared;\n",
        "  let negated = -value;\n",
        "  let inverted = !enabled;\n",
        "  backtrack { let candidate = symbolic(candidate); }\n",
        "  consume(modify(target, symbolic(replacement)));\n",
        "  return choose({ let inside = true; return inside; });\n",
        "}\n",
    );
    let program = parse(source);
    assert_eq!(program.declarations.len(), 1);

    let Declaration::Function(function) = &program.declarations[0] else {
        panic!("expected function declaration");
    };
    assert!(function.grad);
    assert_eq!(function.name, "grammar");
    assert_eq!(function.params.len(), 2);
    assert_eq!(function.params[0].ty.name, "Pair");
    assert_eq!(function.params[0].ty.arguments[0].name, "Int");
    assert_eq!(function.params[0].ty.arguments[0].arguments[0].name, "64");
    assert_eq!(function.params[0].ty.arguments[1].arguments[0].name, "1.5");
    assert_eq!(function.return_type.as_ref().unwrap().name, "Option");
    assert_eq!(
        function.return_type.as_ref().unwrap().arguments[0].name,
        "String"
    );

    assert_eq!(function.body.statements.len(), 6);
    assert!(matches!(
        &function.body.statements[0],
        Statement::Let {
            name: "declared",
            value: None,
            ..
        }
    ));

    let Statement::Let {
        value: Some(Expression::Unary {
            operator, operand, ..
        }),
        ..
    } = &function.body.statements[1]
    else {
        panic!("expected initialized let with unary negation");
    };
    assert_eq!(*operator, UnaryOp::Negate);
    assert!(matches!(**operand, Expression::Identifier("value", _)));

    let Statement::Let {
        value: Some(Expression::Unary {
            operator, operand, ..
        }),
        ..
    } = &function.body.statements[2]
    else {
        panic!("expected initialized let with logical negation");
    };
    assert_eq!(*operator, UnaryOp::Not);
    assert!(matches!(**operand, Expression::Identifier("enabled", _)));

    let Statement::Backtrack { body, .. } = &function.body.statements[3] else {
        panic!("expected backtrack statement");
    };
    assert!(matches!(
        &body.statements[0],
        Statement::Let {
            value: Some(Expression::Symbolic {
                identifier: "candidate",
                ..
            }),
            ..
        }
    ));

    let Statement::Expression { expression, span } = &function.body.statements[4] else {
        panic!("expected expression statement");
    };
    assert_eq!(
        source.get(span.start..span.end),
        Some("consume(modify(target, symbolic(replacement)));")
    );
    let Expression::Call {
        callee, arguments, ..
    } = expression
    else {
        panic!("expected outer call");
    };
    assert!(matches!(**callee, Expression::Identifier("consume", _)));
    assert_eq!(arguments.len(), 1);
    let Expression::SelfModify { target, patch, .. } = &arguments[0] else {
        panic!("expected self-modification expression");
    };
    assert_eq!(*target, "target");
    assert!(matches!(
        **patch,
        Expression::Symbolic {
            identifier: "replacement",
            ..
        }
    ));

    let Statement::Return { value, .. } = &function.body.statements[5] else {
        panic!("expected return statement");
    };
    let Expression::Call { arguments, .. } = value else {
        panic!("expected return call");
    };
    assert_eq!(arguments.len(), 1);
    let Expression::Block(block) = &arguments[0] else {
        panic!("expected block expression");
    };
    assert_eq!(block.statements.len(), 2);
    assert!(matches!(block.statements[0], Statement::Let { .. }));
    assert!(matches!(block.statements[1], Statement::Return { .. }));
}

#[test]
fn sl_con_parse_001_public_parser_covers_every_binary_operator_variant() {
    let source =
        "fn operators() { return a || b && c == d != e < f <= g > h >= i + j - k * l / m; }";
    let program = parse(source);
    let Declaration::Function(function) = &program.declarations[0] else {
        panic!("expected function");
    };
    let Statement::Return { value, .. } = &function.body.statements[0] else {
        panic!("expected return");
    };

    let mut operators = Vec::new();
    collect_binary_operators(value, &mut operators);
    assert_eq!(
        operators.len(),
        12,
        "every binary operator should appear once"
    );

    for expected in [
        BinaryOp::Add,
        BinaryOp::Subtract,
        BinaryOp::Multiply,
        BinaryOp::Divide,
        BinaryOp::Equal,
        BinaryOp::NotEqual,
        BinaryOp::Less,
        BinaryOp::LessEqual,
        BinaryOp::Greater,
        BinaryOp::GreaterEqual,
        BinaryOp::And,
        BinaryOp::Or,
    ] {
        assert!(operators.contains(&expected), "missing {expected:?}");
    }
}

#[test]
fn sl_con_parse_001_public_parser_rejects_unimplemented_annotation_statement() {
    let source = "fn annotated() { ::trace(); }";
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("annotation tokens lex");
    let error = Parser::new(&tokens)
        .parse_program()
        .expect_err("annotation statement syntax is not implemented");

    assert!(matches!(
        error,
        ParseError::UnexpectedToken {
            expected: "expression",
            ..
        }
    ));
}
