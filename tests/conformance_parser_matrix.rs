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
fn sl_con_parse_002_public_parser_rejects_reserved_lexical_tokens() {
    let cases = [
        ("fn bracket_open() { return [1]; }", "expression", "["),
        ("fn bracket_close() { return 1]; }", ";", "]"),
        ("fn pipe_operator() { return left | right; }", ";", "|"),
        ("fn fat_arrow() { return left => right; }", ";", "=>"),
        (
            "fn standalone_underscore() { return _; }",
            "expression",
            "_",
        ),
        (
            "fn annotation_statement() { ::trace(); }",
            "expression",
            "::",
        ),
    ];

    for (source, expected, rejected_lexeme) in cases {
        let tokens = Lexer::new(source)
            .tokenize()
            .expect("reserved spelling should remain lexically recognized");
        let error = Parser::new(&tokens)
            .parse_program()
            .expect_err("reserved lexical tokens must not imply parser support");
        let ParseError::UnexpectedToken {
            expected: actual_expected,
            span,
            ..
        } = error
        else {
            panic!("expected an unexpected-token diagnostic for {rejected_lexeme}");
        };

        assert_eq!(actual_expected, expected, "source: {source}");
        assert_eq!(
            source.get(span.start..span.end),
            Some(rejected_lexeme),
            "source: {source}"
        );
    }
}

#[test]
fn sl_con_parse_001_public_parser_rejects_empty_or_trailing_generic_arguments() {
    for source in [
        "fn empty_parameter(value: Vec<>) {}",
        "fn empty_nested_return() -> Map<String, Vec<>> {}",
        "fn trailing_generic(value: Vec<Int,>) {}",
    ] {
        let tokens = Lexer::new(source).tokenize().expect("source should lex");
        let error = Parser::new(&tokens)
            .parse_program()
            .expect_err("generic argument lists must be non-empty and have no trailing comma");
        let ParseError::UnexpectedToken { expected, span, .. } = error else {
            panic!("expected an unexpected-token error");
        };
        assert_eq!(expected, "type identifier");
        assert_eq!(source.get(span.start..span.end), Some(">"));
    }
}

#[test]
fn sl_con_parse_001_public_parser_preserves_operator_precedence_and_associativity() {
    let program = parse("fn precedence() { return a || b && c == d < e + f * g; }");
    let Declaration::Function(function) = &program.declarations[0] else {
        panic!("expected function");
    };
    let Statement::Return { value, .. } = &function.body.statements[0] else {
        panic!("expected return");
    };
    let Expression::Binary {
        left,
        operator: BinaryOp::Or,
        right,
        ..
    } = value
    else {
        panic!("logical OR should have the lowest binary precedence");
    };
    assert!(matches!(**left, Expression::Identifier("a", _)));
    let Expression::Binary {
        left,
        operator: BinaryOp::And,
        right,
        ..
    } = &**right
    else {
        panic!("logical AND should bind more tightly than OR");
    };
    assert!(matches!(**left, Expression::Identifier("b", _)));
    let Expression::Binary {
        left,
        operator: BinaryOp::Equal,
        right,
        ..
    } = &**right
    else {
        panic!("equality should bind more tightly than logical AND");
    };
    assert!(matches!(**left, Expression::Identifier("c", _)));
    let Expression::Binary {
        left,
        operator: BinaryOp::Less,
        right,
        ..
    } = &**right
    else {
        panic!("comparison should bind more tightly than equality");
    };
    assert!(matches!(**left, Expression::Identifier("d", _)));
    let Expression::Binary {
        left,
        operator: BinaryOp::Add,
        right,
        ..
    } = &**right
    else {
        panic!("addition should bind more tightly than comparison");
    };
    assert!(matches!(**left, Expression::Identifier("e", _)));
    let Expression::Binary {
        left,
        operator: BinaryOp::Multiply,
        right,
        ..
    } = &**right
    else {
        panic!("multiplication should bind more tightly than addition");
    };
    assert!(matches!(**left, Expression::Identifier("f", _)));
    assert!(matches!(**right, Expression::Identifier("g", _)));

    let program = parse("fn associativity() { return a - b - c; }");
    let Declaration::Function(function) = &program.declarations[0] else {
        panic!("expected function");
    };
    let Statement::Return { value, .. } = &function.body.statements[0] else {
        panic!("expected return");
    };
    let Expression::Binary {
        left,
        operator: BinaryOp::Subtract,
        right,
        ..
    } = value
    else {
        panic!("expected outer subtraction");
    };
    assert!(matches!(**right, Expression::Identifier("c", _)));
    assert!(matches!(
        **left,
        Expression::Binary {
            operator: BinaryOp::Subtract,
            ..
        }
    ));
}
