//! Public parser conformance for malformed grammar boundaries and recovery.

use syntra_lang::{Declaration, Lexer, ParseError, Parser};

#[test]
fn sl_con_parse_001_public_parser_accepts_trailing_parameter_comma() {
    let source = "fn f(value: Int,) {}";
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    let program = Parser::new(&tokens)
        .parse_program()
        .expect("the current parser accepts a trailing parameter comma");

    let Declaration::Function(function) = &program.declarations[0] else {
        panic!("expected function");
    };
    assert_eq!(function.params.len(), 1);
    assert_eq!(function.params[0].name, "value");
    assert_eq!(function.params[0].ty.name, "Int");
}

#[test]
fn sl_con_parse_002_public_parser_reports_expected_token_and_exact_span() {
    let cases = [
        ("fn f(value Int) {}", ":", "Int"),
        ("fn f() { let value = 1 }", ";", "}"),
        ("fn f() { return; }", "expression", ";"),
        ("fn f() { modify(target); }", ",", ")"),
    ];

    for (source, expected, offending_slice) in cases {
        let tokens = Lexer::new(source)
            .tokenize()
            .expect("malformed parser cases should remain lexically valid");
        let error = Parser::new(&tokens)
            .parse_program()
            .expect_err("malformed grammar boundary must be rejected");

        let ParseError::UnexpectedToken {
            expected: actual_expected,
            span,
            ..
        } = error
        else {
            panic!("expected unexpected-token error for {source:?}, got {error:?}");
        };

        assert_eq!(actual_expected, expected, "source: {source:?}");
        assert_eq!(
            source.get(span.start..span.end),
            Some(offending_slice),
            "source: {source:?}"
        );
        assert!(span.end <= source.len());
        assert!(source.is_char_boundary(span.start));
        assert!(source.is_char_boundary(span.end));
    }
}

#[test]
fn sl_con_parse_002_public_recovery_keeps_valid_declarations_after_malformed_ones() {
    let source = concat!(
        "fn broken_one() { let value = 1 }\n",
        "fn good_one() { return 1; }\n",
        "fn broken_two() { return; }\n",
        "fn good_two() { return 2; }\n",
    );
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    let report = Parser::new(&tokens).parse_program_recovering();

    assert_eq!(report.errors.len(), 2);
    assert_eq!(report.program.declarations.len(), 2);
    assert!(report.errors.iter().all(|error| match error {
        ParseError::UnexpectedEof { span, .. }
        | ParseError::UnexpectedToken { span, .. }
        | ParseError::NestingLimitExceeded { span, .. } => {
            span.start <= span.end
                && span.end <= source.len()
                && source.is_char_boundary(span.start)
                && source.is_char_boundary(span.end)
        }
    }));

    let Declaration::Function(first) = &report.program.declarations[0] else {
        panic!("expected first recovered function");
    };
    let Declaration::Function(second) = &report.program.declarations[1] else {
        panic!("expected second recovered function");
    };
    assert_eq!(first.name, "good_one");
    assert_eq!(second.name, "good_two");
    assert_eq!(
        &source[first.span.start..first.span.end],
        "fn good_one() { return 1; }"
    );
    assert_eq!(
        &source[second.span.start..second.span.end],
        "fn good_two() { return 2; }"
    );
}
