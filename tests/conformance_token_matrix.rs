//! Public lexer conformance for every token kind and longest-match operators.

use syntra_lang::{Lexer, TokenKind};

#[test]
fn sl_con_src_001_public_lexer_covers_every_token_kind_and_source_slice() {
    let source = concat!(
        "alpha _ true false 42 1.25 \"a\\nb\" ",
        "{ } ( ) [ ] , : ; | :: @ -> => = == != < <= > >= + - * / ! && ||",
    );
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("the complete documented token-kind matrix should lex");

    let expected = [
        (TokenKind::Identifier("alpha"), "alpha"),
        (TokenKind::Underscore, "_"),
        (TokenKind::BoolLiteral(true), "true"),
        (TokenKind::BoolLiteral(false), "false"),
        (TokenKind::IntLiteral(42), "42"),
        (TokenKind::FloatLiteral(1.25), "1.25"),
        (TokenKind::StringLiteral { raw: "a\\nb" }, "\"a\\nb\""),
        (TokenKind::LBrace, "{"),
        (TokenKind::RBrace, "}"),
        (TokenKind::LParen, "("),
        (TokenKind::RParen, ")"),
        (TokenKind::LBracket, "["),
        (TokenKind::RBracket, "]"),
        (TokenKind::Comma, ","),
        (TokenKind::Colon, ":"),
        (TokenKind::Semicolon, ";"),
        (TokenKind::Pipe, "|"),
        (TokenKind::DoubleColon, "::"),
        (TokenKind::At, "@"),
        (TokenKind::Arrow, "->"),
        (TokenKind::ArrowFat, "=>"),
        (TokenKind::Equal, "="),
        (TokenKind::EqualEqual, "=="),
        (TokenKind::NotEqual, "!="),
        (TokenKind::LessThan, "<"),
        (TokenKind::LessEqual, "<="),
        (TokenKind::GreaterThan, ">"),
        (TokenKind::GreaterEqual, ">="),
        (TokenKind::Plus, "+"),
        (TokenKind::Minus, "-"),
        (TokenKind::Star, "*"),
        (TokenKind::Slash, "/"),
        (TokenKind::Bang, "!"),
        (TokenKind::AndAnd, "&&"),
        (TokenKind::OrOr, "||"),
        (TokenKind::Eof, ""),
    ];

    assert_eq!(tokens.len(), expected.len());
    let mut cursor = 0;
    for (token, (expected_kind, expected_lexeme)) in tokens.iter().zip(expected) {
        while cursor < source.len() && source.as_bytes()[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        assert_eq!(token.kind, expected_kind, "token at byte {cursor}");
        assert_eq!(token.lexeme, expected_lexeme);
        assert_eq!(token.span.start, cursor);
        assert_eq!(token.span.end, cursor + expected_lexeme.len());
        assert_eq!(&source[token.span.start..token.span.end], expected_lexeme);
        assert_eq!(token.span.line, 1);
        assert_eq!(token.span.column, cursor + 1);
        cursor = token.span.end;
    }
    assert_eq!(cursor, source.len());
}

#[test]
fn sl_con_src_001_public_lexer_uses_longest_match_for_adjacent_operators() {
    let source = "a::b x->y x=>y a==b a!=b a<=b a>=b a&&b a||b";
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("adjacent operator spellings should lex");

    let expected = [
        (TokenKind::Identifier("a"), "a"),
        (TokenKind::DoubleColon, "::"),
        (TokenKind::Identifier("b"), "b"),
        (TokenKind::Identifier("x"), "x"),
        (TokenKind::Arrow, "->"),
        (TokenKind::Identifier("y"), "y"),
        (TokenKind::Identifier("x"), "x"),
        (TokenKind::ArrowFat, "=>"),
        (TokenKind::Identifier("y"), "y"),
        (TokenKind::Identifier("a"), "a"),
        (TokenKind::EqualEqual, "=="),
        (TokenKind::Identifier("b"), "b"),
        (TokenKind::Identifier("a"), "a"),
        (TokenKind::NotEqual, "!="),
        (TokenKind::Identifier("b"), "b"),
        (TokenKind::Identifier("a"), "a"),
        (TokenKind::LessEqual, "<="),
        (TokenKind::Identifier("b"), "b"),
        (TokenKind::Identifier("a"), "a"),
        (TokenKind::GreaterEqual, ">="),
        (TokenKind::Identifier("b"), "b"),
        (TokenKind::Identifier("a"), "a"),
        (TokenKind::AndAnd, "&&"),
        (TokenKind::Identifier("b"), "b"),
        (TokenKind::Identifier("a"), "a"),
        (TokenKind::OrOr, "||"),
        (TokenKind::Identifier("b"), "b"),
        (TokenKind::Eof, ""),
    ];

    assert_eq!(tokens.len(), expected.len());
    for (token, (kind, lexeme)) in tokens.iter().zip(expected) {
        assert_eq!(token.kind, kind);
        assert_eq!(token.lexeme, lexeme);
    }
}
