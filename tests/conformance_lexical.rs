//! Public-API conformance cases for the source and lexer contract.
//!
//! These tests exercise the exported lexer surface rather than private lexer
//! implementation helpers. They are a partial implementation of SL-CON-SRC-001.

use syntra_lang::{LexError, Lexer, TokenKind};

#[test]
fn sl_con_src_001_public_api_reports_unterminated_string_span() {
    let source = "\"unterminated";
    let error = Lexer::new(source)
        .tokenize()
        .expect_err("unterminated strings must be rejected by the public lexer");

    let LexError::UnterminatedString { span } = error else {
        panic!("expected an unterminated-string error, got {error:?}");
    };

    assert_eq!(
        (span.start, span.end, span.line, span.column),
        (0, source.len(), 1, 1)
    );
}

#[test]
fn sl_con_src_001_public_api_reports_unterminated_block_comment_span() {
    let source = "/* never closes";
    let error = Lexer::new(source)
        .tokenize()
        .expect_err("unterminated block comments must be rejected by the public lexer");

    let LexError::UnterminatedBlockComment { span } = error else {
        panic!("expected an unterminated-block-comment error, got {error:?}");
    };

    assert_eq!(
        (span.start, span.end, span.line, span.column),
        (0, source.len(), 1, 1)
    );
}

#[test]
fn sl_con_src_001_public_api_reports_invalid_escape_location() {
    let source = "\"first\nsecond\nbad\\q\"";
    let error = Lexer::new(source)
        .tokenize()
        .expect_err("unsupported string escapes must be rejected by the public lexer");

    let LexError::InvalidEscape { escape, span } = error else {
        panic!("expected an invalid-escape error, got {error:?}");
    };

    assert_eq!(escape, "\\q");
    assert_eq!((span.line, span.column), (3, 4));
    assert_eq!(&source[span.start..span.end], "\\q");
}

#[test]
fn sl_con_src_001_public_api_accepts_the_documented_escape_set() {
    let source = r#""line\nreturn\rnext\tzero\0slash\\quote\"forward\/""#;
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("each documented string escape must be accepted");

    let Some(TokenKind::StringLiteral { raw }) = tokens.first().map(|token| &token.kind) else {
        panic!("expected a string literal token");
    };

    assert_eq!(*raw, r#"line\nreturn\rnext\tzero\0slash\\quote\"forward\/"#);
    assert_eq!(tokens[0].lexeme, source);
}

#[test]
fn sl_con_src_001_public_api_reports_utf8_offsets_and_unicode_character_columns() {
    let source = "東京 e\u{301}\n終";
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("Unicode XID identifiers should be accepted");

    assert_eq!(tokens[0].kind, TokenKind::Identifier("東京"));
    assert_eq!(
        (
            tokens[0].span.start,
            tokens[0].span.end,
            tokens[0].span.line,
            tokens[0].span.column
        ),
        (0, 6, 1, 1)
    );

    assert_eq!(tokens[1].kind, TokenKind::Identifier("e\u{301}"));
    assert_eq!(
        (
            tokens[1].span.start,
            tokens[1].span.end,
            tokens[1].span.line,
            tokens[1].span.column
        ),
        (7, 10, 1, 4)
    );

    assert_eq!(tokens[2].kind, TokenKind::Identifier("終"));
    assert_eq!(
        (
            tokens[2].span.start,
            tokens[2].span.end,
            tokens[2].span.line,
            tokens[2].span.column
        ),
        (11, 14, 2, 1)
    );

    assert_eq!(
        (
            tokens[3].span.start,
            tokens[3].span.end,
            tokens[3].span.line,
            tokens[3].span.column
        ),
        (14, 14, 2, 2)
    );
}

#[test]
fn sl_con_src_001_public_api_reports_multibyte_unexpected_character_span() {
    let source = "東京 💡";
    let error = Lexer::new(source)
        .tokenize()
        .expect_err("unsupported characters must be rejected");

    let LexError::UnexpectedCharacter { ch, span } = error else {
        panic!("expected an unexpected-character error, got {error:?}");
    };

    assert_eq!(ch, '💡');
    assert_eq!(
        (span.start, span.end, span.line, span.column),
        (7, 11, 1, 4)
    );
    assert_eq!(&source[span.start..span.end], "💡");
}

#[test]
fn sl_con_src_001_public_api_skips_comments_without_merging_adjacent_identifiers() {
    let source = "alpha/* inline */beta // line\n東京";
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("closed comments should be skipped");

    assert_eq!(tokens.len(), 4);
    assert_eq!(tokens[0].kind, TokenKind::Identifier("alpha"));
    assert_eq!(tokens[0].lexeme, "alpha");
    assert_eq!(tokens[1].kind, TokenKind::Identifier("beta"));
    assert_eq!(tokens[1].lexeme, "beta");
    assert_eq!(
        (
            tokens[1].span.start,
            tokens[1].span.end,
            tokens[1].span.line,
            tokens[1].span.column
        ),
        (17, 21, 1, 18)
    );
    assert_eq!(tokens[2].kind, TokenKind::Identifier("東京"));
    assert_eq!(tokens[2].lexeme, "東京");
    assert_eq!(
        (
            tokens[2].span.start,
            tokens[2].span.end,
            tokens[2].span.line,
            tokens[2].span.column
        ),
        (30, 36, 2, 1)
    );
    assert_eq!(tokens[3].kind, TokenKind::Eof);
}
