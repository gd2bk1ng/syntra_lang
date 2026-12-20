//! Public pipeline conformance for structural and semantic proof-state boundaries.

use syntra_lang::{PipelineError, compile_cognitive_ir, compile_source, validate_source};

#[test]
fn sl_con_proof_001_public_validation_precedes_semantic_verification() {
    let source = "fn compute() -> Int { return true; }";
    let validated = validate_source(source)
        .expect("structurally valid source should produce a ValidatedProgram");

    assert_eq!(validated.source(), source);
    assert_eq!(validated.program().declarations.len(), 1);

    let error = compile_source(source)
        .expect_err("semantically invalid source must not produce a VerifiedProgram");
    let PipelineError::Semantic(diagnostics) = error else {
        panic!("expected semantic-stage rejection");
    };
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2501"),
        "expected a return-type mismatch diagnostic"
    );
}

#[test]
fn sl_con_proof_001_public_cognitive_ir_pipeline_rejects_semantic_failure() {
    let source = "fn compute() -> Int { return true; }";
    let error = compile_cognitive_ir(source)
        .expect_err("semantically invalid source must not lower into Cognitive IR");

    let PipelineError::Semantic(diagnostics) = error else {
        panic!("expected semantic-stage rejection before IR lowering");
    };
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2501"),
        "expected a return-type mismatch diagnostic"
    );
}

#[test]
fn sl_con_proof_001_public_pipeline_preserves_semantic_error_source_span() {
    let source = "fn calculate() -> Integer { return \"wrong\"; }";
    let error = compile_source(source)
        .expect_err("the return value type must not satisfy the declared Integer type");

    let PipelineError::Semantic(diagnostics) = error else {
        panic!("expected semantic-stage rejection");
    };
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2501")
        .expect("the return type mismatch must be diagnosed");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("\"wrong\"")
    );
    assert_eq!(diagnostic.source, source);
    assert!(std::ptr::eq(diagnostic.source.as_ptr(), source.as_ptr()));
    assert!(diagnostic.span.start < diagnostic.span.end);
    assert!(diagnostic.span.end <= source.len());
}
