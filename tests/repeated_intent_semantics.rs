//! Public-pipeline tests for intent-wide repeated cognitive-block semantics.

use syntra_lang::{
    AstArtifactKind, AstProvenanceIndex, AstProvenanceRecord, PipelineError, SemanticExpression,
    SemanticProgram, SemanticText, Span, compile_source,
};

fn semantic_diagnostics<'src>(source: &'src str) -> Vec<syntra_lang::Diagnostic<'src>> {
    match compile_source(source).expect_err("source should be rejected semantically") {
        PipelineError::Semantic(diagnostics) => diagnostics,
        other => panic!("expected semantic diagnostics, got {other:?}"),
    }
}

fn assert_diagnostic_span(source: &str, code: &str, expected: &str) {
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("expected diagnostic {code}, got {diagnostics:?}"));

    assert_eq!(diagnostic.source, source);
    assert_eq!(
        source.get(diagnostic.byte_range()),
        Some(expected),
        "unexpected primary span for {code}: {:?}",
        diagnostic.span
    );
}

fn assert_record_matches(
    source: &str,
    index: &AstProvenanceIndex,
    record: AstProvenanceRecord,
    expected_kind: AstArtifactKind,
    expected_span: Span,
) {
    assert_eq!(record.kind(), expected_kind);
    assert_eq!(record.node().origin().context(), index.context());
    assert_eq!(record.node().origin().span(), expected_span);
    assert_eq!(index.get(record.node().id()), Some(&record));
    assert!(source.get(expected_span.start..expected_span.end).is_some());
}

fn assert_expression_provenance(
    source: &str,
    index: &AstProvenanceIndex,
    expression: &SemanticExpression<'_>,
) {
    assert_record_matches(
        source,
        index,
        expression.provenance,
        AstArtifactKind::Expression,
        expression.span,
    );
    assert_eq!(
        source.get(expression.span.start..expression.span.end),
        Some(expression.source)
    );
}

fn assert_text_provenance(
    source: &str,
    index: &AstProvenanceIndex,
    value: &SemanticText<'_>,
    expected_kind: AstArtifactKind,
) {
    assert_record_matches(source, index, value.provenance, expected_kind, value.span);
}

#[test]
fn repeated_blocks_accumulate_in_source_order_and_preserve_member_provenance() {
    let source = concat!(
        "intent release {\n",
        "  goal prepare { description \"prepare\" priority 1 condition true target 10 }\n",
        "  effects { Network }\n",
        "  uncertainty { confidence 0.8 assumption \"staging\" evidence 1 source \"telemetry-a\" }\n",
        "  governance { requires operator approval reviewer }\n",
        "  goal deploy { description \"deploy\" priority 2 condition true target 20 }\n",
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

    let index = verified.validated_program().provenance();

    assert_record_matches(
        source,
        index,
        intent.provenance,
        AstArtifactKind::Intent,
        intent.span,
    );
    for effect in &intent.effects {
        assert_record_matches(
            source,
            index,
            effect.provenance,
            AstArtifactKind::EffectItem,
            effect.span,
        );
    }

    for goal in &intent.goals {
        assert_record_matches(
            source,
            index,
            goal.provenance,
            AstArtifactKind::Goal,
            goal.span,
        );
        if let Some(record) = goal.description_provenance {
            let span = record.node().origin().span();
            assert_record_matches(source, index, record, AstArtifactKind::GoalMember, span);
            assert!(
                source
                    .get(span.start..span.end)
                    .unwrap()
                    .starts_with("description ")
            );
        }
        for expression in [&goal.priority, &goal.condition, &goal.target]
            .into_iter()
            .flatten()
        {
            assert_expression_provenance(source, index, expression);
        }
    }

    let uncertainty_record = uncertainty.provenance.expect("uncertainty provenance");
    let uncertainty_span = uncertainty_record.node().origin().span();
    assert_record_matches(
        source,
        index,
        uncertainty_record,
        AstArtifactKind::Uncertainty,
        uncertainty_span,
    );
    assert!(
        source
            .get(uncertainty_span.start..uncertainty_span.end)
            .unwrap()
            .starts_with("uncertainty")
    );
    if let Some(expression) = &uncertainty.confidence {
        assert_expression_provenance(source, index, expression);
    }
    for expression in &uncertainty.evidence {
        assert_expression_provenance(source, index, expression);
    }
    for value in uncertainty.assumptions.iter().chain(&uncertainty.sources) {
        assert_text_provenance(source, index, value, AstArtifactKind::UncertaintyMember);
    }

    let governance_record = governance.provenance.expect("governance provenance");
    let governance_span = governance_record.node().origin().span();
    assert_record_matches(
        source,
        index,
        governance_record,
        AstArtifactKind::Governance,
        governance_span,
    );
    assert!(
        source
            .get(governance_span.start..governance_span.end)
            .unwrap()
            .starts_with("governance")
    );
    for value in governance
        .requires
        .iter()
        .chain(&governance.approvals)
        .chain(&governance.policies)
    {
        assert_text_provenance(source, index, value, AstArtifactKind::GovernanceMember);
    }
    for expression in &governance.constraints {
        assert_expression_provenance(source, index, expression);
    }
}

#[test]
fn repeated_confidence_within_or_across_uncertainty_blocks_is_rejected() {
    for source in [
        "intent release { uncertainty { confidence 0.6 confidence 0.7 } }",
        "intent release { uncertainty { confidence 0.6 } uncertainty { confidence 0.7 } }",
    ] {
        assert_diagnostic_span(source, "SYN2004", "confidence 0.7");
    }
}

#[test]
fn duplicate_goal_identifiers_across_blocks_are_rejected() {
    assert_diagnostic_span(
        "intent release { goal deploy {} goal deploy {} }",
        "SYN2203",
        "goal deploy {}",
    );
}

#[test]
fn duplicate_singleton_goal_members_are_rejected() {
    assert_diagnostic_span(
        "intent release { goal deploy { description \"first\" description \"second\" } }",
        "SYN2204",
        "description \"second\"",
    );
}

#[test]
fn numeric_governance_constraints_are_intersected_across_blocks() {
    assert_diagnostic_span(
        "intent release { governance { constraint risk > 0.8 } governance { constraint risk <= 0.8 } }",
        "SYN2201",
        "constraint risk <= 0.8",
    );
}

#[test]
fn repeated_effect_names_are_rejected_across_effects_blocks() {
    assert_diagnostic_span(
        "intent release { effects { Network } effects { IO, Network } }",
        "SYN2101",
        "Network",
    );
}

#[test]
fn governance_boundaries_intersect_across_blocks_with_strict_and_inclusive_endpoints() {
    let cases = [
        ("risk >= 0.8", "risk <= 0.8", false),
        ("risk > 0.8", "risk < 0.9", false),
        ("risk >= 0.8", "risk < 0.9", false),
        ("risk > 0.8", "risk <= 0.9", false),
        ("risk >= 0.2", "risk >= 0.8", false),
        ("risk <= 0.9", "risk <= 0.7", false),
        ("risk > 0.8", "risk <= 0.8", true),
        ("risk >= 0.8", "risk < 0.8", true),
        ("risk > 0.8", "risk < 0.8", true),
        ("risk > 0.9", "risk <= 0.8", true),
        ("risk >= 0.9", "risk < 0.9", true),
    ];

    for (lower, upper, contradictory) in cases {
        let source = format!(
            "intent release {{ governance {{ constraint {lower} }} governance {{ constraint {upper} }} }}"
        );
        if contradictory {
            let expected_span = format!("constraint {upper}");
            assert_diagnostic_span(&source, "SYN2201", &expected_span);
        } else {
            compile_source(&source).unwrap_or_else(|error| {
                panic!(
                    "non-empty governance intersection rejected for {lower} and {upper}: {error:?}"
                )
            });
        }
    }

    compile_source(
        "intent release { governance { constraint risk > 0.9 } governance { constraint latency < 0.2 } }",
    )
    .expect("constraints on independent identifiers must not intersect");
}

#[test]
fn repeated_governance_text_values_are_retained_in_source_order() {
    let source = concat!(
        "intent release {",
        " governance { requires operator approval reviewer policy \"release\" }",
        " governance { requires operator approval reviewer policy \"release\" }",
        " }",
    );
    let verified = compile_source(source).expect("repeated descriptive values are additive");
    let semantic = SemanticProgram::from_verified(&verified);
    let intent = &semantic.intents()[0];

    assert_eq!(
        intent
            .governance
            .requires
            .iter()
            .map(|item| item.value)
            .collect::<Vec<_>>(),
        vec!["operator", "operator"]
    );
    assert_eq!(
        intent
            .governance
            .approvals
            .iter()
            .map(|item| item.value)
            .collect::<Vec<_>>(),
        vec!["reviewer", "reviewer"]
    );
    assert_eq!(
        intent
            .governance
            .policies
            .iter()
            .map(|item| item.value)
            .collect::<Vec<_>>(),
        vec!["release", "release"]
    );

    let index = verified.validated_program().provenance();
    for value in intent
        .governance
        .requires
        .iter()
        .chain(&intent.governance.approvals)
        .chain(&intent.governance.policies)
    {
        assert_text_provenance(source, index, value, AstArtifactKind::GovernanceMember);
    }
}

#[test]
fn empty_repeated_uncertainty_and_governance_blocks_are_neutral() {
    let source = "intent release { uncertainty {} uncertainty {} governance {} governance {} }";
    let verified =
        compile_source(source).expect("empty repeated metadata blocks should remain valid");
    let semantic = SemanticProgram::from_verified(&verified);
    let intent = &semantic.intents()[0];

    let uncertainty_span = intent
        .uncertainty
        .provenance
        .expect("first empty uncertainty block has aggregate provenance")
        .node()
        .origin()
        .span();
    assert_eq!(
        source.get(uncertainty_span.start..uncertainty_span.end),
        Some("uncertainty {}")
    );
    assert!(intent.uncertainty.confidence.is_none());
    assert!(intent.uncertainty.assumptions.is_empty());
    assert!(intent.uncertainty.evidence.is_empty());
    assert!(intent.uncertainty.sources.is_empty());
    let governance_span = intent
        .governance
        .provenance
        .expect("first empty governance block has aggregate provenance")
        .node()
        .origin()
        .span();
    assert_eq!(
        source.get(governance_span.start..governance_span.end),
        Some("governance {}")
    );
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
    for (source, expected) in [
        (
            "intent release { goal deploy { description \"first\" description \"second\" } }",
            "description \"second\"",
        ),
        (
            "intent release { goal deploy { priority 1 priority 2 } }",
            "priority 2",
        ),
        (
            "intent release { goal deploy { condition true condition false } }",
            "condition false",
        ),
        (
            "intent release { goal deploy { target 1 target 2 } }",
            "target 2",
        ),
    ] {
        assert_diagnostic_span(source, "SYN2204", expected);
    }
}

#[test]
fn equal_governance_bounds_intersect_across_blocks() {
    compile_source(
        "intent release { governance { constraint risk >= 0.8 } governance { constraint risk <= 0.8 } }",
    )
    .expect("inclusive equal endpoints should retain a non-empty intersection");
}

#[test]
fn confidence_validation_applies_to_later_uncertainty_blocks() {
    for (source, expected) in [
        (
            "intent release { uncertainty { assumption \"known\" } uncertainty { confidence 1.1 } }",
            "confidence 1.1",
        ),
        (
            "intent release { uncertainty {} uncertainty { confidence score } }",
            "confidence score",
        ),
    ] {
        assert_diagnostic_span(source, "SYN2001", expected);
    }
}

#[test]
fn numeric_equality_constraints_intersect_across_blocks() {
    for source in [
        "intent release { governance { constraint risk == 0.8 } }",
        "intent release { governance { constraint risk == 0.8 } governance { constraint risk >= 0.8 } governance { constraint risk <= 0.8 } }",
        "intent release { governance { constraint risk >= 0.7 } governance { constraint risk == 0.8 } governance { constraint risk <= 0.9 } }",
    ] {
        compile_source(source).unwrap_or_else(|error| {
            panic!("non-empty equality intersection rejected: {source}: {error:?}")
        });
    }

    for (source, expected) in [
        (
            "intent release { governance { constraint risk == 0.8 } governance { constraint risk > 0.8 } }",
            "constraint risk > 0.8",
        ),
        (
            "intent release { governance { constraint risk == 0.8 } governance { constraint risk < 0.8 } }",
            "constraint risk < 0.8",
        ),
        (
            "intent release { governance { constraint risk == 0.8 } governance { constraint risk == 0.9 } }",
            "constraint risk == 0.9",
        ),
        (
            "intent release { governance { constraint risk >= 0.9 } governance { constraint risk == 0.8 } }",
            "constraint risk == 0.8",
        ),
        (
            "intent release { governance { constraint risk <= 0.7 } governance { constraint risk == 0.8 } }",
            "constraint risk == 0.8",
        ),
    ] {
        assert_diagnostic_span(source, "SYN2201", expected);
    }
}

#[test]
fn reversed_numeric_operands_participate_in_governance_intersections() {
    compile_source(
        "intent release { governance { constraint 0.8 <= risk } governance { constraint risk <= 0.8 } }",
    )
    .expect("0.8 <= risk must normalize to risk >= 0.8");

    compile_source(
        "intent release { governance { constraint 0.8 >= risk } governance { constraint risk >= 0.8 } }",
    )
    .expect("0.8 >= risk must normalize to risk <= 0.8");

    for (source, expected) in [
        (
            "intent release { governance { constraint 0.8 < risk } governance { constraint risk <= 0.8 } }",
            "constraint risk <= 0.8",
        ),
        (
            "intent release { governance { constraint 0.8 > risk } governance { constraint risk >= 0.8 } }",
            "constraint risk >= 0.8",
        ),
        (
            "intent release { governance { constraint 0.8 == risk } governance { constraint risk > 0.8 } }",
            "constraint risk > 0.8",
        ),
    ] {
        assert_diagnostic_span(source, "SYN2201", expected);
    }
}

#[test]
fn numeric_constraint_intersections_are_independent_of_source_order() {
    let valid = ["risk >= 0.7", "0.8 <= risk", "risk <= 0.9"];
    let permutations = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];

    for order in permutations {
        let source = format!(
            "intent release {{ governance {{ constraint {} }} governance {{ constraint {} }} governance {{ constraint {} }} }}",
            valid[order[0]], valid[order[1]], valid[order[2]]
        );
        compile_source(&source)
            .unwrap_or_else(|error| panic!("valid constraints rejected for {order:?}: {error:?}"));
    }

    for order in [[0, 1], [1, 0]] {
        let invalid = ["risk <= 0.8", "0.8 < risk"];
        let source = format!(
            "intent release {{ governance {{ constraint {} }} governance {{ constraint {} }} }}",
            invalid[order[0]], invalid[order[1]]
        );
        let diagnostics = semantic_diagnostics(&source);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "SYN2201"),
            "contradictory constraints accepted for {order:?}: {diagnostics:?}"
        );
    }
}

#[test]
fn signed_numeric_literals_participate_in_governance_and_confidence_validation() {
    compile_source(
        "intent release { governance { constraint risk >= -0.8 } governance { constraint risk <= -0.8 } }",
    )
    .expect("negative literal bounds should preserve an inclusive point interval");

    let source = "intent release { governance { constraint -0.8 < risk } governance { constraint risk <= -0.8 } }";
    assert_diagnostic_span(source, "SYN2201", "constraint risk <= -0.8");

    let source = "intent release { uncertainty { confidence -0.1 } }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2001")
        .expect("negative confidence must be rejected as out of range");
    assert!(diagnostic.message.contains("-0.1"));

    let source = "intent release { uncertainty { confidence 9007199254740993 } }";
    let diagnostics = semantic_diagnostics(source);
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2001")
        .expect("large integer confidence must be rejected as out of range");
    assert!(diagnostic.message.contains("9007199254740993"));
}

#[test]
fn adjacent_large_integer_governance_bounds_remain_distinct() {
    for (source, expected) in [
        (
            "intent release { governance { constraint risk >= 9007199254740993 } governance { constraint risk <= 9007199254740992 } }",
            "constraint risk <= 9007199254740992",
        ),
        (
            "intent release { governance { constraint risk >= -9007199254740992 } governance { constraint risk <= -9007199254740993 } }",
            "constraint risk <= -9007199254740993",
        ),
    ] {
        assert_diagnostic_span(source, "SYN2201", expected);
    }

    compile_source(
        "intent release { governance { constraint risk >= 9007199254740992 } governance { constraint risk <= 9007199254740993 } }",
    )
    .expect("adjacent large integers form a valid non-empty interval");

    compile_source(
        "intent release { governance { constraint risk >= -9223372036854775808 } governance { constraint risk <= -9223372036854775808 } }",
    )
    .expect("the minimum signed integer remains exactly representable");

    compile_source(
        "intent release { governance { constraint risk >= 9223372036854775807 } governance { constraint risk <= 9223372036854775807 } }",
    )
    .expect("the maximum signed integer remains exactly representable");
}

#[test]
fn mixed_integer_float_governance_bounds_compare_without_integer_rounding() {
    compile_source(
        "intent release { governance { constraint risk >= 9007199254740992 } governance { constraint risk <= 9007199254740992.0 } }",
    )
    .expect("equal integer and float bounds remain equal");

    compile_source(
        "intent release { governance { constraint risk >= 1 } governance { constraint risk <= 1.0 } }",
    )
    .expect("small equal integer and float bounds remain equal");

    for (source, expected) in [
        (
            "intent release { governance { constraint risk >= 9007199254740993 } governance { constraint risk <= 9007199254740992.0 } }",
            "constraint risk <= 9007199254740992.0",
        ),
        (
            "intent release { governance { constraint risk >= 2 } governance { constraint risk <= 1.5 } }",
            "constraint risk <= 1.5",
        ),
    ] {
        assert_diagnostic_span(source, "SYN2201", expected);
    }
}

#[test]
fn repeated_uncertainty_values_are_retained_with_duplicates_and_provenance() {
    let source = concat!(
        "intent release {",
        " uncertainty { assumption \"shared\" evidence 7 source \"upstream\" }",
        " uncertainty { assumption \"shared\" evidence 7 source \"upstream\" }",
        " }",
    );
    let verified = compile_source(source).expect("repeated descriptive values are additive");
    let semantic = SemanticProgram::from_verified(&verified);
    let intent = &semantic.intents()[0];

    assert_eq!(
        intent
            .uncertainty
            .assumptions
            .iter()
            .map(|item| item.value)
            .collect::<Vec<_>>(),
        vec!["shared", "shared"]
    );
    assert_eq!(
        intent
            .uncertainty
            .evidence
            .iter()
            .map(|item| item.source)
            .collect::<Vec<_>>(),
        vec!["7", "7"]
    );
    assert_eq!(
        intent
            .uncertainty
            .sources
            .iter()
            .map(|item| item.value)
            .collect::<Vec<_>>(),
        vec!["upstream", "upstream"]
    );

    let index = verified.validated_program().provenance();
    for value in intent
        .uncertainty
        .assumptions
        .iter()
        .chain(&intent.uncertainty.sources)
    {
        assert_text_provenance(source, index, value, AstArtifactKind::UncertaintyMember);
    }
    for expression in &intent.uncertainty.evidence {
        assert_expression_provenance(source, index, expression);
    }
}

#[test]
fn semantic_aggregation_preserves_source_order_for_every_block_kind_order() {
    let block_groups: [&[&str]; 4] = [
        &[
            "goal prepare { description \"prepare\" }",
            "goal deploy { description \"deploy\" }",
        ],
        &["effects { Network }", "effects { IO }"],
        &[
            "uncertainty { assumption \"first\" }",
            "uncertainty { assumption \"second\" }",
        ],
        &[
            "governance { requires operator }",
            "governance { requires security }",
        ],
    ];

    for first in 0..4 {
        for second in 0..4 {
            for third in 0..4 {
                for fourth in 0..4 {
                    let order = [first, second, third, fourth];
                    let mut seen = [false; 4];
                    if order
                        .iter()
                        .any(|&kind| std::mem::replace(&mut seen[kind], true))
                    {
                        continue;
                    }

                    let mut source = String::from("intent release { ");
                    for kind in order {
                        for block in block_groups[kind] {
                            source.push_str(block);
                            source.push(' ');
                        }
                    }
                    source.push('}');

                    let verified = compile_source(&source).unwrap_or_else(|error| {
                        panic!("block-kind order {order:?} rejected: {error:?}")
                    });
                    let semantic = SemanticProgram::from_verified(&verified);
                    let intent = &semantic.intents()[0];

                    assert_eq!(
                        intent
                            .goals
                            .iter()
                            .map(|goal| goal.name)
                            .collect::<Vec<_>>(),
                        vec!["prepare", "deploy"],
                        "goal order changed for {order:?}"
                    );
                    assert_eq!(
                        intent
                            .effects
                            .iter()
                            .map(|effect| effect.name)
                            .collect::<Vec<_>>(),
                        vec!["Network", "IO"],
                        "effect order changed for {order:?}"
                    );
                    assert_eq!(
                        intent
                            .uncertainty
                            .assumptions
                            .iter()
                            .map(|item| item.value)
                            .collect::<Vec<_>>(),
                        vec!["first", "second"],
                        "uncertainty order changed for {order:?}"
                    );
                    assert_eq!(
                        intent
                            .governance
                            .requires
                            .iter()
                            .map(|item| item.value)
                            .collect::<Vec<_>>(),
                        vec!["operator", "security"],
                        "governance order changed for {order:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn goal_and_effect_identifiers_are_scoped_to_each_intent() {
    compile_source(
        "intent first { goal deploy {} effects { Network } } intent second { goal deploy {} effects { Network } }",
    )
    .expect("different intents may use the same goal and effect identifiers");
}

#[test]
fn empty_descriptive_metadata_is_rejected_with_exact_span_across_blocks() {
    for (source, expected) in [
        (
            "intent release { goal deploy { description \"  \" } }",
            "description \"  \"",
        ),
        (
            "intent release { uncertainty {} uncertainty { assumption \" \" } }",
            "assumption \" \"",
        ),
        (
            "intent release { uncertainty {} uncertainty { source \"  \" } }",
            "source \"  \"",
        ),
        (
            "intent release { governance {} governance { policy \"  \" } }",
            "policy \"  \"",
        ),
    ] {
        assert_diagnostic_span(source, "SYN2202", expected);
    }
}

#[test]
fn requires_and_approval_reject_string_literals_at_the_parse_boundary() {
    for source in [
        "intent release { governance { requires \" \" } }",
        "intent release { governance { approval \" \" } }",
    ] {
        match compile_source(source).expect_err("requires/approval accept identifiers only") {
            PipelineError::Parse { diagnostic, .. } => {
                assert_eq!(diagnostic.code, "SYN1002");
                assert_eq!(diagnostic.source, source);
                assert_eq!(source.get(diagnostic.byte_range()), Some("\" \""));
            }
            other => panic!("expected a parser rejection, got {other:?}"),
        }
    }
}
