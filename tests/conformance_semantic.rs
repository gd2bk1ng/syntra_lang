//! Public-pipeline conformance for supported semantic rules and unknown values.

use syntra_lang::{PipelineError, compile_source};

fn semantic_diagnostics<'src>(source: &'src str) -> Vec<syntra_lang::Diagnostic<'src>> {
    match compile_source(source) {
        Err(PipelineError::Semantic(diagnostics)) => diagnostics,
        Err(error) => panic!("expected semantic-stage diagnostics, got {error:?}"),
        Ok(_) => panic!("expected semantic-stage rejection"),
    }
}

#[test]
fn sl_con_sem_001_public_pipeline_accepts_declared_effect_and_epistemic_fixture() {
    let source = concat!(
        "intent mission {\n",
        "  effects { DispatchNetworkCommand }\n",
        "  uncertainty {\n",
        "    confidence 0.95\n",
        "    assumption \"telemetry is calibrated\"\n",
        "    evidence assess(threshold(0.8))\n",
        "    source \"telemetry\"\n",
        "  }\n",
        "  goal deploy {\n",
        "    description \"controlled deployment\"\n",
        "    condition assert_confidence(signal)\n",
        "    target dispatch_network_command(resolve(signal))\n",
        "  }\n",
        "}\n",
    );

    let verified = compile_source(source)
        .expect("declared effects and valid epistemic metadata should verify");
    assert_eq!(verified.source(), source);
    assert!(verified.report().is_success());
}

#[test]
fn sl_con_sem_002_public_pipeline_rejects_unknown_goal_gate_inputs() {
    let source = concat!(
        "intent mission {\n",
        "  goal condition_gate { condition unresolved_condition }\n",
        "  goal target_gate { target unresolved_target }\n",
        "}\n",
    );
    let diagnostics = semantic_diagnostics(source);
    let gate_errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "SYN2002")
        .collect();

    assert_eq!(
        gate_errors.len(),
        2,
        "unknown goal inputs must fail closed: {diagnostics:?}"
    );
    assert_eq!(
        source.get(gate_errors[0].span.start..gate_errors[0].span.end),
        Some("condition unresolved_condition")
    );
    assert_eq!(
        source.get(gate_errors[1].span.start..gate_errors[1].span.end),
        Some("target unresolved_target")
    );
    assert!(
        gate_errors
            .iter()
            .all(|diagnostic| { diagnostic.message.contains("unknown epistemic state") })
    );
}

#[test]
fn sl_con_sem_002_public_pipeline_rejects_unknown_deterministic_gate_call_arguments() {
    let gates = ["deterministic_gate", "control_gate", "assert"];
    let goals = gates
        .iter()
        .enumerate()
        .map(|(index, gate)| {
            format!("goal gate_{index} {{ condition {gate}(unresolved_{index}) }}")
        })
        .collect::<Vec<_>>()
        .join("\n  ");
    let source = format!("intent mission {{\n  {goals}\n}}");
    let diagnostics = semantic_diagnostics(&source);
    let gate_errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "SYN2002")
        .collect();

    assert_eq!(
        gate_errors.len(),
        gates.len(),
        "all deterministic gate spellings must reject unknown inputs: {diagnostics:?}"
    );
    for (index, diagnostic) in gate_errors.iter().enumerate() {
        assert_eq!(
            source.get(diagnostic.span.start..diagnostic.span.end),
            Some(format!("{}(unresolved_{index})", gates[index]).as_str())
        );
        assert!(diagnostic.message.contains("unknown epistemic state"));
    }
}

#[test]
fn sl_con_sem_002_public_pipeline_accepts_deterministic_gate_inputs() {
    let source = "intent mission { goal ready { condition control_gate(true) target deterministic_gate(1) } }";
    let verified =
        compile_source(source).expect("deterministic literal values may enter deterministic gates");
    assert!(verified.report().is_success());
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_effect_without_declaration() {
    let source = "fn unsafe_action() { dispatch_network_command(); }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2102")
        .expect("an undeclared effect must be diagnosed");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("dispatch_network_command()")
    );
    assert_eq!(diagnostic.source, source);
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_self_modification_without_capability() {
    let source = "fn mutate() { modify(target, patch); }";
    let diagnostics = semantic_diagnostics(source);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2103"),
        "self modification must require explicit capability"
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_out_of_range_confidence() {
    let source = "intent x { uncertainty { confidence 1.2 } }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2001")
        .expect("confidence outside [0, 1] must be rejected");

    assert!(diagnostic.message.contains("[0, 1]"));
    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("confidence 1.2")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_contradictory_governance_constraints() {
    let source = concat!(
        "intent release {\n",
        "  governance {\n",
        "    constraint risk >= 0.9\n",
        "    constraint risk <= 0.8\n",
        "  }\n",
        "}\n",
    );
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2201")
        .expect("contradictory governance bounds must be rejected");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("constraint risk <= 0.8")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_duplicate_local_binding() {
    let source = "fn sample() { let signal = 1; let signal = 2; }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2003")
        .expect("duplicate binding must be rejected");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("let signal = 2;")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_callable_arity_mismatch() {
    let source = concat!(
        "fn caller() { target(1); }\n",
        "fn target(value: Integer, enabled: Boolean) { }\n",
    );
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2402")
        .expect("missing callable argument must be rejected");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("target(1)")
    );
    assert!(diagnostic.message.contains("requires 2"));
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_callable_argument_type_mismatch() {
    let source = concat!(
        "fn caller() { target(\"wrong\"); }\n",
        "fn target(value: Integer) { }\n",
    );
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2403")
        .expect("incompatible callable argument must be rejected");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("\"wrong\"")
    );
}

#[test]
fn sl_con_sem_002_public_pipeline_preserves_unknown_operand_without_inventing_type() {
    let source = "fn sample() { return unresolved && 1; }";
    let verified = compile_source(source)
        .expect("an unresolved operand remains unknown rather than being assigned a type");

    assert_eq!(verified.source(), source);
    assert!(verified.report().is_success());
    assert!(
        !verified
            .report()
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2301"),
        "unknown operands must not create speculative type-mismatch diagnostics"
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_return_type_mismatch_with_expression_span() {
    let source = "fn sample() -> Integer { return \"wrong\"; }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2501")
        .expect("incompatible return expression must be rejected");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("\"wrong\"")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_callable_that_can_fall_through() {
    let source = "fn sample() -> Integer { let result = 1; }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2502")
        .expect("non-unit callable must not fall through without a return");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("{ let result = 1; }")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_duplicate_declared_effects() {
    let source = "intent release { effects { Network, Network } }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2101")
        .expect("an effect cannot be declared twice");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("Network")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_empty_goal_description() {
    let source = "intent release { goal deploy { description \"\" } }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2202")
        .expect("empty goal descriptions must be rejected");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("description \"\"")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_duplicate_callable_declarations() {
    let source = "fn duplicate() {} fn duplicate() {}";
    let diagnostics = semantic_diagnostics(source);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2401"),
        "duplicate callable names must be rejected"
    );
}

#[test]
fn sl_con_sem_002_public_pipeline_allows_shadowing_in_nested_backtrack_scope() {
    let source = "fn sample() { let signal = 1; backtrack { let signal = 2; } }";
    let verified =
        compile_source(source).expect("a nested lexical scope may shadow an outer local binding");

    assert_eq!(verified.source(), source);
    assert!(verified.report().is_success());
    assert!(
        !verified
            .report()
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2003"),
        "nested shadowing must not be diagnosed as a same-scope duplicate"
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_incompatible_arithmetic_operands() {
    let source = "fn sample() { let invalid = 1 + \"wrong\"; }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2301")
        .expect("arithmetic operators must reject nonnumeric operands");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("1 + \"wrong\"")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_incompatible_logical_operands() {
    let source = "fn sample() { let invalid = true && 1; }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2301")
        .expect("logical operators require boolean operands");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("true && 1")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_incompatible_unary_operand() {
    let source = "fn sample() { let invalid = !1; }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2301")
        .expect("logical negation requires a boolean operand");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("!1")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_empty_uncertainty_metadata() {
    let source = r#"
intent release {
    uncertainty {
        assumption ""
        source ""
    }
}
"#;
    let diagnostics = semantic_diagnostics(source)
        .into_iter()
        .filter(|diagnostic| diagnostic.code == "SYN2202")
        .collect::<Vec<_>>();

    assert_eq!(
        diagnostics.len(),
        2,
        "empty assumption and source values must be rejected"
    );
    for diagnostic in diagnostics {
        let span = source
            .get(diagnostic.span.start..diagnostic.span.end)
            .expect("diagnostic span must be a valid source slice");
        assert!(
            !span.is_empty(),
            "empty-value diagnostics need a source span"
        );
    }
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_non_literal_confidence() {
    let source = "intent release { uncertainty { confidence score } }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2001")
        .expect("confidence must be statically evaluable to a numeric literal");

    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("confidence score")
    );
}
