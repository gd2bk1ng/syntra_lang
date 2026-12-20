//! Public-pipeline conformance cases for source-aware parser diagnostics.

use syntra_lang::{DiagnosticSeverity, PipelineError, compile_source};

#[test]
fn sl_con_parse_002_public_pipeline_reports_exact_unexpected_token_diagnostic() {
    let source = "fn f() { return 1 + ; }";
    let error = compile_source(source)
        .expect_err("an expression missing its right operand must be rejected");

    let PipelineError::Parse { diagnostic, .. } = error else {
        panic!("expected a parse-stage pipeline error");
    };

    assert_eq!(diagnostic.severity, DiagnosticSeverity::Error);
    assert_eq!(diagnostic.code, "SYN1002");
    assert_eq!(diagnostic.span.line, 1);
    assert_eq!(diagnostic.span.column, 21);
    assert_eq!(&source[diagnostic.span.start..diagnostic.span.end], ";");
    assert_eq!(diagnostic.source, source);
    assert!(std::ptr::eq(diagnostic.source.as_ptr(), source.as_ptr()));
    assert!(diagnostic.render().contains("bytes 20..21"));
    assert!(diagnostic.render().contains("expected"));
}

#[test]
fn sl_con_parse_002_public_pipeline_reports_eof_with_a_bounded_context_span() {
    let source = "fn f() { return 1;";
    let error =
        compile_source(source).expect_err("a missing function closing brace must be rejected");

    let PipelineError::Parse { diagnostic, .. } = error else {
        panic!("expected a parse-stage pipeline error");
    };

    assert_eq!(diagnostic.code, "SYN1001");
    assert!(diagnostic.message.contains("unexpected end of input"));
    assert_eq!(diagnostic.source, source);
    assert!(diagnostic.span.start <= diagnostic.span.end);
    assert!(diagnostic.span.end <= source.len());
    assert!(source.is_char_boundary(diagnostic.span.start));
    assert!(source.is_char_boundary(diagnostic.span.end));
    assert!(diagnostic.render().contains("bytes"));
}

#[test]
fn sl_con_parse_002_public_pipeline_keeps_unicode_byte_spans_and_character_columns() {
    let source = "fn f() { let café = 1; return 1 + ; }";
    let error = compile_source(source)
        .expect_err("an expression missing its right operand must be rejected");

    let PipelineError::Parse { diagnostic, .. } = error else {
        panic!("expected a parse-stage pipeline error");
    };

    let prefix = &source[..diagnostic.span.start];
    let expected_column = prefix.chars().count() + 1;
    assert_eq!(diagnostic.code, "SYN1002");
    assert_eq!(diagnostic.span.line, 1);
    assert_eq!(diagnostic.span.column, expected_column);
    assert_eq!(&source[diagnostic.span.start..diagnostic.span.end], ";");
    assert!(source.is_char_boundary(diagnostic.span.start));
    assert!(source.is_char_boundary(diagnostic.span.end));
}
