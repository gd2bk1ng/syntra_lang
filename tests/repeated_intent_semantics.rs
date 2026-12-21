//! Public-pipeline tests for intent-wide repeated cognitive-block semantics.

use syntra_lang::{PipelineError, SemanticProgram, compile_source};

fn semantic_diagnostics<'src>(source: &'src str) -> Vec<syntra_lang::Diagnostic<'src>> {
    match compile_source(source).expect_err("source should be rejected semantically") {
        PipelineError::Semantic(diagnostics) => diagnostics,
        other => panic!("expected semantic diagnostics, got {other:?}"),
    }
}

#[test]
fn repeated_blocks_accumulate_in_source_order_and_preserve_member_provenance() {
    let source = concat!(
        "intent release {\n",
        "  goal prepare { description \"prepare\" priority 1 }\n",
        "  effects { Network }\n",
        "  uncertainty { confidence 0.8 assumption \"staging\" evidence 1 source \"telemetry-a\" }\n",
        "  governance { requires operator approval reviewer }\n",
        "  goal deploy { description \"deploy\" priority 2 }\n",
        "  effects { IO }\n",
        "  uncertainty { assumption \"canary\" evidence 2 source \"telemetry-b\" }\n",
        "  governance { requires security policy \"release-policy\" constraint risk >= 0.2 }\n",
        "  governance { constraint risk <= 0.8 }\n",
        "}\n",
    );
    let verified = compile_source(source).expect("consistent repeated blocks should verify");
    let semantic = SemanticProgram::from_verified(&verified);
    let intent = &semantic.intents()[0];

    assert_eq!(
        intent
            .goals
            .iter()
            .map(|goal| goal.name)
            .collect::<Vec<_>>(),
        vec!["prepare", "deploy"]
    );
    assert_eq!(
        intent
            .effects
            .iter()
            .map(|effect| effect.name)
            .collect::<Vec<_>>(),
        vec!["Network", "IO"]
    );

    let uncertainty = &intent.uncertainty;
    assert_eq!(uncertainty.confidence.as_ref().unwrap().source, "0.8");
    assert_eq!(
        uncertainty
            .assumptions
            .iter()
            .map(|item| item.value)
            .collect::<Vec<_>>(),
        vec!["staging", "canary"]
    );
    assert_eq!(
        uncertainty
            .evidence
            .iter()
            .map(|item| item.source)
            .collect::<Vec<_>>(),
        vec!["1", "2"]
    );
    assert_eq!(
        uncertainty
            .sources
            .iter()
            .map(|item| item.value)
            .collect::<Vec<_>>(),
        vec!["telemetry-a", "telemetry-b"]
    );
    assert!(uncertainty.provenance.is_some());

    let governance = &intent.governance;
    assert_eq!(
        governance
            .requires
            .iter()
            .map(|item| item.value)
            .collect::<Vec<_>>(),
        vec!["operator", "security"]
    );
    assert_eq!(
        governance
            .approvals
            .iter()
            .map(|item| item.value)
            .collect::<Vec<_>>(),
        vec!["reviewer"]
    );
    assert_eq!(
        governance
            .policies
            .iter()
            .map(|item| item.value)
            .collect::<Vec<_>>(),
        vec!["release-policy"]
    );
    assert_eq!(
        governance
            .constraints
            .iter()
            .map(|item| item.source)
            .collect::<Vec<_>>(),
        vec!["risk >= 0.2", "risk <= 0.8"]
    );
    assert!(governance.provenance.is_some());

    let context = verified.validated_program().provenance().context();
    assert!(uncertainty.assumptions.iter().all(|item| {
        item.provenance.node().origin().context() == context
            && item.provenance.node().origin().span() == item.span
    }));
    assert!(uncertainty.evidence.iter().all(|item| {
        item.provenance.node().origin().context() == context
            && item.provenance.node().origin().span() == item.span
    }));
    assert!(governance.requires.iter().all(|item| {
        item.provenance.node().origin().context() == context
            && item.provenance.node().origin().span() == item.span
    }));
    assert!(governance.constraints.iter().all(|item| {
        item.provenance.node().origin().context() == context
            && item.provenance.node().origin().span() == item.span
    }));
}

#[test]
fn repeated_confidence_within_or_across_uncertainty_blocks_is_rejected() {
    for source in [
        "intent release { uncertainty { confidence 0.6 confidence 0.7 } }",
        "intent release { uncertainty { confidence 0.6 } uncertainty { confidence 0.7 } }",
    ] {
        let diagnostics = semantic_diagnostics(source);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "SYN2004")
        );
    }
}

#[test]
fn duplicate_goal_identifiers_across_blocks_are_rejected() {
    let diagnostics = semantic_diagnostics("intent release { goal deploy {} goal deploy {} }");
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2203")
    );
}

#[test]
fn duplicate_singleton_goal_members_are_rejected() {
    let diagnostics = semantic_diagnostics(
        "intent release { goal deploy { description \"first\" description \"second\" } }",
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2204")
    );
}

#[test]
fn numeric_governance_constraints_are_intersected_across_blocks() {
    let diagnostics = semantic_diagnostics(
        "intent release { governance { constraint risk > 0.8 } governance { constraint risk <= 0.8 } }",
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2201")
    );
}

#[test]
fn repeated_effect_names_are_rejected_across_effects_blocks() {
    let diagnostics =
        semantic_diagnostics("intent release { effects { Network } effects { IO, Network } }");
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2101")
    );
}

#[test]
fn empty_repeated_uncertainty_and_governance_blocks_are_neutral() {
    let verified = compile_source(
        "intent release { uncertainty {} uncertainty {} governance {} governance {} }",
    )
    .expect("empty repeated metadata blocks should remain valid");
    let semantic = SemanticProgram::from_verified(&verified);
    let intent = &semantic.intents()[0];

    assert!(intent.uncertainty.provenance.is_some());
    assert!(intent.uncertainty.confidence.is_none());
    assert!(intent.uncertainty.assumptions.is_empty());
    assert!(intent.uncertainty.evidence.is_empty());
    assert!(intent.uncertainty.sources.is_empty());
    assert!(intent.governance.provenance.is_some());
    assert!(intent.governance.requires.is_empty());
    assert!(intent.governance.approvals.is_empty());
    assert!(intent.governance.policies.is_empty());
    assert!(intent.governance.constraints.is_empty());
}

#[test]
fn goal_identifiers_are_scoped_to_each_intent() {
    compile_source("intent first { goal deploy {} } intent second { goal deploy {} }")
        .expect("different intents may use the same goal identifier");
}

#[test]
fn every_goal_member_kind_is_a_singleton() {
    for source in [
        "intent release { goal deploy { description \"first\" description \"second\" } }",
        "intent release { goal deploy { priority 1 priority 2 } }",
        "intent release { goal deploy { condition true condition false } }",
        "intent release { goal deploy { target 1 target 2 } }",
    ] {
        let diagnostics = semantic_diagnostics(source);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "SYN2204")
        );
    }
}

#[test]
fn equal_governance_bounds_intersect_across_blocks() {
    compile_source(
        "intent release { governance { constraint risk >= 0.8 } governance { constraint risk <= 0.8 } }",
    )
    .expect("inclusive equal endpoints should retain a non-empty intersection");
}
