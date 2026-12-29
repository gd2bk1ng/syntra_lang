use syntra_lang::{
    PipelineError, SemanticProgram, SemanticVerificationProfile, compile_cognitive_ir_with_profile,
    compile_source, compile_source_with_profile,
};

#[test]
fn semantic_verification_profiles_have_stable_ids() {
    assert_eq!(
        SemanticVerificationProfile::BaselineV1.as_str(),
        "baseline-v1"
    );
    assert_eq!(
        SemanticVerificationProfile::ClaimReferenceGraphV1.as_str(),
        "claim-reference-graph-v1"
    );
}

fn source_for_claims(claims: &[(&str, Vec<&str>)]) -> String {
    let mut source = String::from("intent graph { uncertainty {\n");
    for (name, references) in claims {
        source.push_str(&format!("claim {name}: Boolean {{\n"));
        for target in references {
            source.push_str(&format!("evidence {target};\n"));
        }
        source.push_str("}\n");
    }
    source.push_str("} }\n");
    source
}

fn diagnostics(source: &str) -> Vec<syntra_lang::Diagnostic<'_>> {
    let error =
        compile_source_with_profile(source, SemanticVerificationProfile::ClaimReferenceGraphV1)
            .expect_err("invalid graph must not produce a verified program");
    match error {
        PipelineError::Semantic(diagnostics) => diagnostics,
        other => panic!("expected semantic diagnostics, got {other:?}"),
    }
}

#[test]
fn current_profile_preserves_existing_cycle_acceptance() {
    let source = source_for_claims(&[("a", vec!["a"])]);
    let verified = compile_source(&source).expect("BaselineV1 keeps existing acceptance behavior");

    assert_eq!(verified.profile(), SemanticVerificationProfile::BaselineV1);
    assert_eq!(verified.max_claim_graph_workspace_bytes(), 0);
    let semantic = SemanticProgram::from_verified(&verified);
    assert_eq!(
        semantic.verification_profile(),
        SemanticVerificationProfile::BaselineV1
    );
}

#[test]
fn graph_v1_rejects_self_reference_with_exact_reference_span() {
    let source = source_for_claims(&[("self_claim", vec!["self_claim"])]);
    let diagnostics = diagnostics(&source);
    let cycle = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2210")
        .expect("cycle diagnostic");

    assert_eq!(
        source.get(cycle.span.start..cycle.span.end),
        Some("evidence self_claim")
    );
    assert!(cycle.message.contains("self_claim"));
}

#[test]
fn graph_v1_rejects_two_node_and_longer_cycles() {
    for claims in [
        vec![("a", vec!["b"]), ("b", vec!["a"])],
        vec![
            ("a", vec!["b"]),
            ("b", vec!["c"]),
            ("c", vec!["d"]),
            ("d", vec!["a"]),
        ],
    ] {
        let source = source_for_claims(&claims);
        let diagnostics = diagnostics(&source);
        assert_eq!(
            diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.code == "SYN2210")
                .count(),
            1,
            "one strongly connected component must yield one diagnostic"
        );
    }
}

#[test]
fn graph_v1_reports_disconnected_cycles_once_in_deterministic_order() {
    let source = source_for_claims(&[
        ("a", vec!["b"]),
        ("b", vec!["a"]),
        ("c", vec!["c"]),
        ("d", vec!["a"]),
    ]);
    let diagnostics = diagnostics(&source);
    let cycles: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "SYN2210")
        .collect();

    assert_eq!(cycles.len(), 2);
    assert!(cycles[0].message.ends_with(": a, b"));
    assert!(cycles[1].message.ends_with(": c"));
    assert!(cycles[0].span.start < cycles[1].span.start);
}

#[test]
fn graph_v1_does_not_report_acyclic_tail_reaching_a_cycle() {
    let source = source_for_claims(&[("a", vec!["b"]), ("b", vec!["a"]), ("tail", vec!["a"])]);
    let diagnostics = diagnostics(&source);
    let cycles: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "SYN2210")
        .collect();

    assert_eq!(cycles.len(), 1);
    assert!(cycles[0].message.contains("a, b"));
    assert!(!cycles[0].message.contains("tail"));
}

#[test]
fn graph_v1_accepts_forward_chains_and_shared_targets() {
    let source = source_for_claims(&[
        ("root", vec!["middle", "shared"]),
        ("middle", vec!["leaf"]),
        ("shared", vec!["leaf"]),
        ("leaf", vec![]),
    ]);
    let verified =
        compile_source_with_profile(&source, SemanticVerificationProfile::ClaimReferenceGraphV1)
            .expect("acyclic forward references and shared targets are valid");

    assert_eq!(
        verified.profile(),
        SemanticVerificationProfile::ClaimReferenceGraphV1
    );
    assert!(verified.max_claim_graph_workspace_bytes() > 0);
    assert!(verified.max_claim_graph_workspace_bytes() <= 1_048_576);
}

#[test]
fn graph_v1_keeps_each_intent_reference_namespace_separate() {
    let source = r#"
intent first {
  uncertainty { claim a: Boolean { evidence b } }
}
intent second {
  uncertainty { claim b: Boolean {} }
}
"#;
    let diagnostics = diagnostics(source);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2206"),
        "cross-intent reference must retain the existing unknown-reference diagnostic"
    );
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2210")
    );
}

#[test]
fn graph_v1_preserves_duplicate_and_unknown_reference_diagnostics() {
    let duplicate = source_for_claims(&[("a", vec![]), ("a", vec![])]);
    let duplicate_diagnostics = diagnostics(&duplicate);
    assert!(
        duplicate_diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2205")
    );

    let unknown = source_for_claims(&[("a", vec!["missing"])]);
    let unknown_diagnostics = diagnostics(&unknown);
    assert!(
        unknown_diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2206")
    );
}

#[test]
fn graph_v1_accepts_exact_claim_count_limit_and_rejects_one_over() {
    let exact_names: Vec<String> = (0..1_024)
        .map(|index| format!("claim_{index:04}"))
        .collect();
    let exact: Vec<(&str, Vec<&str>)> = exact_names
        .iter()
        .map(|name| (name.as_str(), Vec::new()))
        .collect();
    let exact_source = source_for_claims(&exact);
    compile_source_with_profile(
        &exact_source,
        SemanticVerificationProfile::ClaimReferenceGraphV1,
    )
    .expect("exactly 1,024 claims must pass the declaration-count gate");

    let over_names: Vec<String> = (0..1_025)
        .map(|index| format!("claim_{index:04}"))
        .collect();
    let over: Vec<(&str, Vec<&str>)> = over_names
        .iter()
        .map(|name| (name.as_str(), Vec::new()))
        .collect();
    let over_source = source_for_claims(&over);
    let errors = diagnostics(&over_source);
    assert!(
        errors
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2209" && diagnostic.message.contains("1024"))
    );
}

#[test]
fn graph_v1_accepts_exact_edge_count_limit_and_rejects_one_over() {
    let exact_references = vec!["target_0000"; 4_096];
    let mut exact_source = String::from("intent graph { uncertainty {\n");
    exact_source.push_str("claim root: Boolean {\n");
    for target in &exact_references {
        exact_source.push_str(&format!("evidence {target};\n"));
    }
    exact_source.push_str("}\n");
    for index in 0..1_023 {
        exact_source.push_str(&format!("claim target_{index:04}: Boolean {{}}\n"));
    }
    exact_source.push_str("} }\n");
    let exact = compile_source_with_profile(
        &exact_source,
        SemanticVerificationProfile::ClaimReferenceGraphV1,
    )
    .expect("exactly 4,096 edges and 1,024 claims must pass both count gates");
    assert!(exact.max_claim_graph_workspace_bytes() > 0);
    assert!(exact.max_claim_graph_workspace_bytes() <= 1_048_576);

    let over_references = vec!["target"; 4_097];
    let over_source = source_for_claims(&[("root", over_references), ("target", Vec::new())]);
    let errors = diagnostics(&over_source);
    assert!(
        errors
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2209" && diagnostic.message.contains("4096"))
    );
}

#[test]
fn cognitive_ir_retains_the_selected_semantic_profile() {
    let source = source_for_claims(&[("root", vec!["leaf"]), ("leaf", Vec::new())]);
    let ir = compile_cognitive_ir_with_profile(
        &source,
        SemanticVerificationProfile::ClaimReferenceGraphV1,
    )
    .expect("acyclic graph compiles under GraphV1");

    assert_eq!(
        ir.semantic().verification_profile(),
        SemanticVerificationProfile::ClaimReferenceGraphV1
    );
}

#[test]
fn graph_v1_preserves_claim_metadata_type_and_source_provenance() {
    let source = r#"
intent mission {
  uncertainty {
    claim completion: Outcome<Evidence> {
      confidence 0.8;
      evidence foundation;
      source "operator supplied label";
    }
    claim foundation: Boolean {
      confidence 0.75;
      source "synthetic source label";
    }
  }
}
"#;
    let current = compile_source(source).expect("BaselineV1 accepts the fixture");
    let graph =
        compile_source_with_profile(source, SemanticVerificationProfile::ClaimReferenceGraphV1)
            .expect("GraphV1 accepts the acyclic fixture");
    let current_semantic = SemanticProgram::from_verified(&current);
    let graph_semantic = SemanticProgram::from_verified(&graph);
    let current_claim = &current_semantic.intents()[0].uncertainty.claims[0];
    let graph_claim = &graph_semantic.intents()[0].uncertainty.claims[0];

    assert_eq!(current_claim.name, graph_claim.name);
    assert_eq!(current_claim.name_span.start, graph_claim.name_span.start);
    assert_eq!(current_claim.name_span.end, graph_claim.name_span.end);
    assert_eq!(current_claim.confidence, graph_claim.confidence);
    assert_eq!(current_claim.span.start, graph_claim.span.start);
    assert_eq!(current_claim.span.end, graph_claim.span.end);
    assert_eq!(
        current_claim.declared_type.name,
        graph_claim.declared_type.name
    );
    assert_eq!(
        current_claim.declared_type.arguments[0].name,
        graph_claim.declared_type.arguments[0].name
    );
    assert_eq!(
        current_claim
            .evidence
            .iter()
            .map(|item| (item.value, item.span.start, item.span.end))
            .collect::<Vec<_>>(),
        graph_claim
            .evidence
            .iter()
            .map(|item| (item.value, item.span.start, item.span.end))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        current_claim
            .sources
            .iter()
            .map(|item| (item.value, item.span.start, item.span.end))
            .collect::<Vec<_>>(),
        graph_claim
            .sources
            .iter()
            .map(|item| (item.value, item.span.start, item.span.end))
            .collect::<Vec<_>>()
    );

    assert_eq!(
        graph_claim.provenance.kind(),
        syntra_lang::AstArtifactKind::Claim
    );
    assert_eq!(
        graph_claim.provenance.node().origin().span(),
        graph_claim.span
    );
    assert_eq!(
        graph_claim.declared_type.provenance.kind(),
        syntra_lang::AstArtifactKind::TypeRef
    );
    assert_eq!(
        graph_claim.declared_type.provenance.node().origin().span(),
        graph_claim.declared_type.span
    );
    assert_eq!(
        graph_claim
            .confidence_provenance
            .expect("confidence provenance")
            .kind(),
        syntra_lang::AstArtifactKind::ClaimMember
    );
    assert_eq!(
        graph_claim.evidence[0].provenance.kind(),
        syntra_lang::AstArtifactKind::ClaimMember
    );
    assert_eq!(
        graph_claim.sources[0].provenance.kind(),
        syntra_lang::AstArtifactKind::ClaimMember
    );
    assert_eq!(
        source.get(graph_claim.declared_type.span.start..graph_claim.declared_type.span.end),
        Some("Outcome<Evidence>")
    );
}

#[test]
fn graph_v1_does_not_change_existing_epistemic_gate_diagnostics() {
    let source = r#"
intent mission {
  uncertainty { confidence 0.95 }
  goal deploy {
    condition control_gate(signal)
  }
}
"#;
    let current = compile_source(source).expect_err("unknown epistemic input remains blocked");
    let graph =
        compile_source_with_profile(source, SemanticVerificationProfile::ClaimReferenceGraphV1)
            .expect_err("GraphV1 must preserve the same unrelated gate failure");
    let current_diagnostics: Vec<_> = current
        .diagnostics()
        .iter()
        .map(|diagnostic| (diagnostic.code, diagnostic.span.start, diagnostic.span.end))
        .collect();
    let graph_diagnostics: Vec<_> = graph
        .diagnostics()
        .iter()
        .map(|diagnostic| (diagnostic.code, diagnostic.span.start, diagnostic.span.end))
        .collect();

    assert_eq!(current_diagnostics, graph_diagnostics);
    assert!(
        current_diagnostics
            .iter()
            .any(|(code, _, _)| *code == "SYN2002")
    );
    assert!(
        !current_diagnostics
            .iter()
            .any(|(code, _, _)| *code == "SYN2210")
    );
}

#[test]
fn graph_v1_bounds_cycle_diagnostic_storage_for_long_claim_names() {
    let name_a = "a".repeat(600_000);
    let name_b = "b".repeat(600_000);
    let mut source = String::from("intent bounded { uncertainty {\n");
    for name in [&name_a, &name_b] {
        source.push_str("claim ");
        source.push_str(name);
        source.push_str(": Boolean { evidence ");
        source.push_str(name);
        source.push_str("; }\n");
    }
    source.push_str("} }\n");

    let error =
        compile_source_with_profile(&source, SemanticVerificationProfile::ClaimReferenceGraphV1)
            .expect_err("unbounded cycle diagnostic text must fail before formatting");
    let diagnostics = error.diagnostics();

    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "SYN2209")
            .count(),
        1
    );
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2210"),
        "oversized diagnostic names must not be copied into cycle messages"
    );
    assert!(diagnostics[0].message.len() < 256);
}

#[test]
fn graph_v1_reports_many_disconnected_cycles_without_exceeding_graph_limits() {
    let mut source = String::from("intent many_cycles { uncertainty {\n");
    for index in 0..512 {
        source.push_str("claim c");
        source.push_str(&index.to_string());
        source.push_str(": Boolean { evidence c");
        source.push_str(&index.to_string());
        source.push_str("; }\n");
    }
    source.push_str("} }\n");

    let error =
        compile_source_with_profile(&source, SemanticVerificationProfile::ClaimReferenceGraphV1)
            .expect_err("self-cycles must be rejected by GraphV1");
    let diagnostics = error.diagnostics();

    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "SYN2210")
            .count(),
        512
    );
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2209"),
        "512 bounded cycle diagnostics must fit within GraphV1 limits"
    );
}

#[test]
fn graph_v1_maximum_edge_dag_has_bounded_deterministic_workspace() {
    let mut source = String::from("intent maximum { uncertainty {\n");
    for source_index in 0..512 {
        source.push_str(&format!("claim node_{source_index:04}: Boolean {{\n"));
        for target_index in 512..520 {
            source.push_str(&format!("evidence node_{target_index:04};\n"));
        }
        source.push_str("}\n");
    }
    for target_index in 512..1_024 {
        source.push_str(&format!("claim node_{target_index:04}: Boolean {{}}\n"));
    }
    source.push_str("} }\n");

    let first =
        compile_source_with_profile(&source, SemanticVerificationProfile::ClaimReferenceGraphV1)
            .expect("1,024-claim, 4,096-edge acyclic graph must pass");
    let second =
        compile_source_with_profile(&source, SemanticVerificationProfile::ClaimReferenceGraphV1)
            .expect("repeated maximum graph must pass deterministically");
    let workspace = first.max_claim_graph_workspace_bytes();

    assert!(workspace > 0);
    assert!(workspace <= 1_048_576);
    assert_eq!(workspace, second.max_claim_graph_workspace_bytes());
    assert_eq!(
        first.profile(),
        SemanticVerificationProfile::ClaimReferenceGraphV1
    );
    assert_eq!(
        SemanticProgram::from_verified(&first).intents()[0]
            .uncertainty
            .claims
            .len(),
        1_024
    );
}
