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
