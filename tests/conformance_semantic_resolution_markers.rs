//! Public-pipeline conformance for explicit resolution and confidence markers.

use syntra_lang::{PipelineError, compile_source};

fn semantic_diagnostics<'src>(source: &'src str) -> Vec<syntra_lang::Diagnostic<'src>> {
    match compile_source(source) {
        Err(PipelineError::Semantic(diagnostics)) => diagnostics,
        Err(error) => panic!("expected semantic-stage diagnostics, got {error:?}"),
        Ok(_) => panic!("expected fail-closed deterministic admission"),
    }
}

#[test]
fn resolution_markers_do_not_promote_unknown_identifiers_to_deterministic() {
    let source = concat!(
        "intent mission {\n",
        "  goal resolve_unknown { condition resolve(unresolved_a) }\n",
        "  goal resolve_confidence_unknown { condition resolve_confidence(unresolved_b) }\n",
        "  goal assert_confidence_unknown { condition assert_confidence(unresolved_c) }\n",
        "}\n",
    );
    let diagnostics = semantic_diagnostics(source);
    let gate_errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "SYN2002")
        .collect();
    let expected = [
        "condition resolve(unresolved_a)",
        "condition resolve_confidence(unresolved_b)",
        "assert_confidence(unresolved_c)",
    ];

    assert_eq!(gate_errors.len(), expected.len(), "{diagnostics:?}");
    for (diagnostic, expression) in gate_errors.iter().zip(expected) {
        assert_eq!(
            source.get(diagnostic.span.start..diagnostic.span.end),
            Some(expression),
            "diagnostic must identify the exact unresolved marker expression"
        );
        assert!(diagnostic.message.contains("unknown epistemic state"));
    }
}

#[test]
fn deterministic_gate_aliases_reject_missing_arguments() {
    let source = concat!(
        "intent mission {\n",
        "  goal deterministic_missing { condition deterministic_gate() }\n",
        "  goal control_missing { condition control_gate() }\n",
        "  goal assert_missing { condition assert() }\n",
        "  goal confidence_missing { condition assert_confidence() }\n",
        "}\n",
    );
    let diagnostics = semantic_diagnostics(source);
    let gate_errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "SYN2002")
        .collect();
    assert_eq!(gate_errors.len(), 4, "{diagnostics:?}");
}

#[test]
fn resolution_markers_preserve_deterministic_literal_state() {
    let source = concat!(
        "intent mission {\n",
        "  goal resolve_literal { condition resolve(true) }\n",
        "  goal resolve_confidence_literal { condition resolve_confidence(true) }\n",
        "  goal assert_confidence_literal { condition assert_confidence(true) }\n",
        "}\n",
    );
    let verified = compile_source(source)
        .expect("deterministic literals remain admissible through marker and gate syntax");
    assert!(verified.report().is_success());
}
