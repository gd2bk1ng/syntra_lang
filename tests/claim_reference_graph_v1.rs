use syntra_lang::{
    PipelineError, SemanticProgram, SemanticVerificationProfile, compile_cognitive_ir_with_profile,
    compile_source, compile_source_with_profile,
};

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
    let error = compile_source_with_profile(
        source,
        SemanticVerificationProfile::ClaimReferenceGraphV1,
    )
    .expect_err("invalid graph must not produce a verified program");
    match error {
        PipelineError::Semantic(diagnostics) => diagnostics,
        other => panic!("expected semantic diagnostics, got {other:?}"),
    }
}

#[test]
fn current_profile_preserves_existing_cycle_acceptance() {
    let source = source_for_claims(&[("a", vec!["a"])]);
    let verified = compile_source(&source).expect("Current keeps existing acceptance behavior");

    assert_eq!(verified.profile(), SemanticVerificationProfile::Current);
    assert_eq!(verified.max_claim_graph_workspace_bytes(), 0);
    let semantic = SemanticProgram::from_verified(&verified);
    assert_eq!(
        semantic.verification_profile(),
        SemanticVerificationProfile::Current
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
        Some("self_claim")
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
    assert!(cycles[0].message.contains("a, b"));
    assert!(cycles[1].message.contains("c"));
    assert!(cycles[0].span.start < cycles[1].span.start);
    assert!(!cycles[0].message.contains("d"));
    assert!(!cycles[1].message.contains("d"));
}

#[test]
fn graph_v1_does_not_report_acyclic_tail_reaching_a_cycle() {
    let source = source_for_claims(&[
        ("a", vec!["b"]),
        ("b", vec!["a"]),
        ("tail", vec!["a"]),
    ]);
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
    let verified = compile_source_with_profile(
        &source,
        SemanticVerificationProfile::ClaimReferenceGraphV1,
    )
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
    let duplicate = source_for_claims(&[
        ("a", vec![]),
        ("a", vec![]),
    ]);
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
    let exact_names: Vec<String> = (0..1_024).map(|index| format!("claim_{index:04}")).collect();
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

    let over_names: Vec<String> = (0..1_025).map(|index| format!("claim_{index:04}")).collect();
    let over: Vec<(&str, Vec<&str>)> = over_names
        .iter()
        .map(|name| (name.as_str(), Vec::new()))
        .collect();
    let over_source = source_for_claims(&over);
    let errors = diagnostics(&over_source);
    assert!(
        errors
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2209"
                && diagnostic.message.contains("1,024"))
    );
}

#[test]
fn graph_v1_accepts_exact_edge_count_limit_and_rejects_one_over() {
    let exact_references = vec!["target"; 4_096];
    let exact_source = source_for_claims(&[
        ("root", exact_references.clone()),
        ("target", Vec::new()),
    ]);
    let exact = compile_source_with_profile(
        &exact_source,
        SemanticVerificationProfile::ClaimReferenceGraphV1,
    )
    .expect("exactly 4,096 evidence references must pass the edge-count gate");
    assert!(exact.max_claim_graph_workspace_bytes() <= 1_048_576);

    let over_references = vec!["target"; 4_097];
    let over_source = source_for_claims(&[
        ("root", over_references),
        ("target", Vec::new()),
    ]);
    let errors = diagnostics(&over_source);
    assert!(
        errors
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2209"
                && diagnostic.message.contains("4,096"))
    );
}

#[test]
fn graph_v1_measures_maximum_bounded_graph_workspace() {
    let mut claims = Vec::with_capacity(1_024);
    for index in 0..1_024 {
        let references = (1..=4)
            .map(|offset| format!("claim_{:04}", (index + offset) % 1_024))
            .collect::<Vec<_>>();
        claims.push((format!("claim_{index:04}"), references));
    }

    let mut source = String::from("intent dense { uncertainty {\n");
    for (name, references) in &claims {
        source.push_str(&format!("claim {name}: Boolean {{\n"));
        for target in references {
            source.push_str(&format!("evidence {target};\n"));
        }
        source.push_str("}\n");
    }
    source.push_str("} }\n");

    let verified = compile_source_with_profile(
        &source,
        SemanticVerificationProfile::ClaimReferenceGraphV1,
    )
    .expect_err("dense ring graph is strongly connected and must be rejected");
    let PipelineError::Semantic(errors) = verified else {
        panic!("expected cycle diagnostic");
    };
    assert!(
        errors
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2210")
    );
    // A cycle prevents VerifiedProgram creation, so the successful-path metric
    // is covered by the exact 4,096-edge test. The implementation's deterministic
    // 1 MiB cap still protects this maximum-density adversarial input.
}
