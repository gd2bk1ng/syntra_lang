//! Public-API conformance cases for numeric lexical boundaries.

use syntra_lang::{LexError, Lexer, Parser, TokenKind};

#[test]
fn sl_con_src_002_public_api_preserves_supported_numeric_forms_and_raw_lexemes() {
    let source = "0 001_002 1.0 .5 1.2_3 18446744073709551615";
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("documented integer and decimal forms should lex");

    assert_eq!(tokens.len(), 7);
    assert_eq!(tokens[0].kind, TokenKind::IntLiteral(0));
    assert_eq!(tokens[0].lexeme, "0");

    assert_eq!(tokens[1].kind, TokenKind::IntLiteral(1002));
    assert_eq!(tokens[1].lexeme, "001_002");

    assert_eq!(tokens[2].kind, TokenKind::FloatLiteral(1.0));
    assert_eq!(tokens[2].lexeme, "1.0");

    let TokenKind::FloatLiteral(leading_dot) = tokens[3].kind else {
        panic!("expected a leading-dot float token");
    };
    assert!((leading_dot - 0.5).abs() < f64::EPSILON);
    assert_eq!(tokens[3].lexeme, ".5");

    let TokenKind::FloatLiteral(separated_fraction) = tokens[4].kind else {
        panic!("expected a separated-fraction float token");
    };
    assert!((separated_fraction - 1.23).abs() < f64::EPSILON);
    assert_eq!(tokens[4].lexeme, "1.2_3");

    assert_eq!(tokens[5].kind, TokenKind::IntLiteral(u64::MAX));
    assert_eq!(tokens[5].lexeme, "18446744073709551615");
    assert_eq!(tokens[6].kind, TokenKind::Eof);
}

#[test]
fn sl_con_src_002_public_api_reports_exact_invalid_number_spans() {
    for source in [
        "1.",
        "1_.2",
        "1._2",
        "1__2",
        "1.2.3",
        "18446744073709551616",
    ] {
        let error = Lexer::new(source)
            .tokenize()
            .expect_err("malformed or overflowing numeric forms must be rejected");

        let LexError::InvalidNumber { lexeme, span } = error else {
            panic!("expected an invalid-number error for {source:?}, got {error:?}");
        };

        assert_eq!(lexeme, source, "invalid lexeme for {source:?}");
        assert_eq!(
            (span.start, span.end, span.line, span.column),
            (0, source.len(), 1, 1),
            "invalid-number span for {source:?}"
        );
        assert_eq!(&source[span.start..span.end], source);
        assert!(std::ptr::eq(lexeme.as_ptr(), source.as_ptr()));
    }
}

#[test]
fn sl_con_src_002_public_parser_rejects_unsupported_exponent_notation() {
    let source = "fn f() { return 1e3; }";
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("the lexer should preserve the unsupported spelling as source tokens");

    assert!(
        tokens
            .iter()
            .any(|token| { matches!(token.kind, TokenKind::IntLiteral(1)) && token.lexeme == "1" })
    );
    assert!(tokens.iter().any(|token| {
        matches!(token.kind, TokenKind::Identifier("e3")) && token.lexeme == "e3"
    }));

    let mut parser = Parser::new(&tokens);
    assert!(
        parser.parse_program().is_err(),
        "exponent notation must not be accepted as a supported numeric expression"
    );
}
