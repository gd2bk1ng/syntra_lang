//! Public-API conformance cases for the source and lexer contract.
//!
//! These tests exercise the exported lexer surface rather than private lexer
//! implementation helpers. They are a partial implementation of SL-CON-SRC-001.

use syntra_lang::{LexError, Lexer};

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
