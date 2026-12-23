//! Public-pipeline regressions for unknown-state propagation into deterministic gates.

use syntra_lang::{PipelineError, compile_source};

fn semantic_diagnostics<'src>(source: &'src str) -> Vec<syntra_lang::Diagnostic<'src>> {
    match compile_source(source) {
        Err(PipelineError::Semantic(diagnostics)) => diagnostics,
        Err(error) => panic!("expected semantic-stage diagnostics, got {error:?}"),
        Ok(_) => panic!("expected unknown-state gate rejection"),
    }
}

#[test]
fn unknown_state_cannot_be_hidden_by_arithmetic_nested_calls_or_other_arguments() {
    let source = concat!(
        "intent mission {\n",
        "  goal unknown_left { condition control_gate(unresolved_left + 1) }\n",
        "  goal unknown_right { condition control_gate(1 + unresolved_right) }\n",
        "  goal nested_unknown { target deterministic_gate(identity(unresolved_nested)) }\n",
        "  goal multi_argument_unknown { condition assert(true, unresolved_argument) }\n",
        "}\n",
    );
    let diagnostics = semantic_diagnostics(source);
    let gate_errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "SYN2002")
        .collect();

    let expected = [
        "control_gate(unresolved_left + 1)",
        "control_gate(1 + unresolved_right)",
        "deterministic_gate(identity(unresolved_nested))",
        "assert(true, unresolved_argument)",
    ];
    assert_eq!(
        gate_errors.len(),
        expected.len(),
        "each composed unknown expression must produce one gate diagnostic: {diagnostics:?}"
    );
    let actual: Vec<_> = gate_errors
        .iter()
        .map(|diagnostic| {
            source
                .get(diagnostic.span.start..diagnostic.span.end)
                .expect("diagnostic span remains within the source")
        })
        .collect();
    for expression in expected {
        assert!(
            actual.contains(&expression),
            "missing diagnostic for {expression:?}; actual spans: {actual:?}"
        );
    }
    assert!(
        gate_errors
            .iter()
            .all(|diagnostic| { diagnostic.message.contains("unknown epistemic state") })
    );
}

#[test]
fn deterministic_composition_remains_admissible_at_deterministic_gates() {
    let source = concat!(
        "intent mission {\n",
        "  goal arithmetic { condition control_gate(1 + 2) }\n",
        "  goal multiplication { target deterministic_gate(2 * 3) }\n",
        "}\n",
    );
    let verified = compile_source(source)
        .expect("compositions of deterministic literals remain gate-admissible");
    assert!(verified.report().is_success());
}
