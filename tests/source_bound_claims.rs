use syntra_lang::{
    ClaimMember, Declaration, IntentValue, Lexer, Parser, SemanticProgram, UncertaintyMember,
    compile_source,
};

fn parse(source: &str) -> syntra_lang::Program<'_> {
    let tokens = Lexer::new(source).tokenize().expect("lexing succeeds");
    Parser::new(&tokens)
        .parse_program()
        .expect("parsing succeeds")
}

const VALID: &str = r#"
intent mission {
  uncertainty {
    claim completion: Outcome<Evidence> {
      confidence 1.0;
      evidence foundation;
      source "operator supplied label";
    }
    claim foundation: Boolean {
      confidence 0.75
      source "synthetic source label"
    }
  }
}
"#;

#[test]
fn parses_claim_ast_with_typed_identity_member_spans_and_forward_reference() {
    let program = parse(VALID);
    let Declaration::Intent(intent) = &program.declarations[0] else {
        panic!("expected intent");
    };
    let IntentValue::Uncertainty(uncertainty) = &intent.members[0].value else {
        panic!("expected uncertainty");
    };
    let UncertaintyMember::Claim(completion) = &uncertainty.members[0] else {
        panic!("expected first claim");
    };
    assert_eq!(completion.name, "completion");
    assert_eq!(
        VALID.get(completion.name_span.start..completion.name_span.end),
        Some("completion")
    );
    assert_eq!(completion.declared_type.name, "Outcome");
    assert_eq!(completion.declared_type.arguments.len(), 1);
    assert_eq!(completion.declared_type.arguments[0].name, "Evidence");
    assert_eq!(completion.members.len(), 3);
    assert!(matches!(
        completion.members[0],
        ClaimMember::Confidence { value: 1.0, .. }
    ));
    assert!(matches!(
        &completion.members[1],
        ClaimMember::Evidence {
            name: "foundation",
            ..
        }
    ));
    assert!(matches!(
        &completion.members[2],
        ClaimMember::Source {
            value: "operator supplied label",
            ..
        }
    ));
    for member in &completion.members {
        let span = match member {
            ClaimMember::Confidence { span, .. }
            | ClaimMember::Evidence { span, .. }
            | ClaimMember::Source { span, .. } => *span,
        };
        assert!(VALID.get(span.start..span.end).is_some());
        assert!(span.start < span.end);
    }
}

#[test]
fn public_compile_pipeline_resolves_forward_claim_references_and_preserves_semantics() {
    let verified = compile_source(VALID).expect("forward reference in same intent resolves");
    let semantic = SemanticProgram::from_verified(&verified);
    let claims = &semantic.intents()[0].uncertainty.claims;
    assert_eq!(claims.len(), 2);
    assert_eq!(claims[0].name, "completion");
    assert_eq!(
        VALID.get(claims[0].name_span.start..claims[0].name_span.end),
        Some("completion")
    );
    assert_eq!(claims[0].declared_type.name, "Outcome");
    assert_eq!(claims[0].declared_type.arguments[0].name, "Evidence");
    assert_eq!(claims[0].confidence, Some(1.0));
    assert_eq!(claims[0].evidence[0].value, "foundation");
    assert_eq!(claims[0].sources[0].value, "operator supplied label");
    assert_eq!(claims[1].name, "foundation");
    assert!(
        (claims[1].confidence.expect("claim confidence") - 0.75).abs() <= f64::EPSILON,
        "parsed confidence must preserve the existing lexer value within one ULP"
    );
    assert_ne!(claims[0].provenance, claims[1].provenance);
}

#[test]
fn rejects_expression_calls_for_claim_evidence_and_nonliteral_confidence() {
    for source in [
        r#"intent x { uncertainty { claim a: T { evidence fetch() } } }"#,
        r#"intent x { uncertainty { claim a: T { confidence score } } }"#,
        r#"intent x { uncertainty { claim a: T { confidence 0.2 + 0.1 } } }"#,
    ] {
        let tokens = Lexer::new(source).tokenize().expect("source lexes");
        assert!(
            Parser::new(&tokens).parse_program().is_err(),
            "source must be rejected: {source}"
        );
    }
}

#[test]
fn rejects_duplicate_claims_and_unknown_evidence_references() {
    for source in [
        r#"intent x { uncertainty {
            claim a: T {}
            claim a: T {}
        } }"#,
        r#"intent x { uncertainty {
            claim a: T { evidence missing }
        } }"#,
    ] {
        let error = compile_source(source).expect_err("invalid claim graph must fail closed");
        assert!(!error.diagnostics().is_empty());
    }
}

#[test]
fn rejects_claim_confidence_outside_unit_interval_and_duplicate_confidence() {
    for source in [
        r#"intent x { uncertainty { claim a: T { confidence 1.01 } } }"#,
        r#"intent x { uncertainty { claim a: T { confidence 0.5; confidence 0.6 } } }"#,
    ] {
        assert!(
            compile_source(source).is_err(),
            "invalid claim confidence must fail closed: {source}"
        );
    }
}

#[test]
fn rejects_claim_names_that_shadow_intent_local_bindings() {
    let source = r#"
intent x {
  uncertainty { claim result: Boolean {} }
  let result = true
}
"#;
    assert!(compile_source(source).is_err());
}

#[test]
fn rejects_claim_names_that_shadow_goal_priority_block_bindings() {
    let source = r#"
intent x {
  goal rank {
    priority { let result = true; result; }
  }
  uncertainty { claim result: Boolean {} }
}
"#;
    let error = compile_source(source)
        .expect_err("a goal priority block binding must share the intent claim namespace");
    assert!(
        error
            .diagnostics()
            .iter()
            .any(|diagnostic| { diagnostic.code == "SYN2208" })
    );
}

#[test]
fn rejects_claim_names_that_shadow_governance_constraint_block_bindings() {
    let source = r#"
intent x {
  governance {
    constraint { let result = true; result; }
  }
  uncertainty { claim result: Boolean {} }
}
"#;
    let error = compile_source(source)
        .expect_err("a governance constraint block binding must share the intent claim namespace");
    assert!(
        error
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.code == "SYN2208")
    );
}

#[test]
fn source_labels_and_confidence_do_not_create_a_trust_receipt() {
    let verified = compile_source(VALID).expect("declarative claims compile");
    let semantic = SemanticProgram::from_verified(&verified);
    let claim = &semantic.intents()[0].uncertainty.claims[0];
    assert_eq!(claim.confidence, Some(1.0));
    assert_eq!(claim.sources[0].value, "operator supplied label");
    assert_eq!(
        claim
            .confidence_provenance
            .expect("confidence provenance")
            .kind(),
        syntra_lang::AstArtifactKind::ClaimMember
    );
    assert_eq!(claim.provenance.kind(), syntra_lang::AstArtifactKind::Claim);
}

#[test]
fn claim_evidence_references_cannot_cross_intent_boundaries() {
    let source = r#"
intent first {
  uncertainty { claim a: Boolean { evidence b } }
}
intent second {
  uncertainty { claim b: Boolean {} }
}
"#;
    assert!(
        compile_source(source).is_err(),
        "claim evidence in one intent cannot resolve in another intent"
    );
}
