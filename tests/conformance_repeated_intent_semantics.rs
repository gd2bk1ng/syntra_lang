//! Public-pipeline conformance for semantic validation of repeated intent blocks.

use syntra_lang::{Lexer, Parser, SemanticReport, SemanticVerifier, validate_program_invariants};

fn verify(source: &str) -> SemanticReport<'_> {
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    let mut parser = Parser::new(&tokens);
    let program = parser.parse_program().expect("source should parse");
    let validated =
        validate_program_invariants(program, source).expect("source should satisfy AST invariants");

    match SemanticVerifier::new(source).verify(validated) {
        Ok(verified) => verified.report().clone(),
        Err(diagnostics) => SemanticReport { diagnostics },
    }
}

#[test]
fn sl_con_sem_001_public_pipeline_rejects_duplicate_effects_across_repeated_blocks() {
    let source = concat!(
        "intent mission {\n",
        "  effects { Network }\n",
        "  effects { Network }\n",
        "}\n",
    );
    let report = verify(source);

    let diagnostic = report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2101")
        .expect("duplicate effect across repeated blocks must be rejected");

    let effect_occurrences: Vec<_> = source.match_indices("Network").collect();
    assert_eq!(effect_occurrences.len(), 2);
    let (second_start, second_text) = effect_occurrences[1];
    assert_eq!(diagnostic.span.start, second_start);
    assert_eq!(diagnostic.span.end, second_start + second_text.len());
    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("Network")
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_validates_later_repeated_uncertainty_blocks() {
    let source = concat!(
        "intent mission {\n",
        "  uncertainty { confidence 0.8 }\n",
        "  uncertainty { confidence 1.2 }\n",
        "}\n",
    );
    let report = verify(source);

    let diagnostic = report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2001")
        .expect("out-of-range confidence in a later block must be rejected");

    let invalid_member = source
        .get(diagnostic.span.start..diagnostic.span.end)
        .expect("diagnostic span must be source-bounded");
    assert!(
        invalid_member.contains("1.2"),
        "expected the later confidence value, got {invalid_member:?}"
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_validates_later_repeated_goal_blocks() {
    let source = concat!(
        "intent mission {\n",
        "  goal first { description \"valid\" }\n",
        "  goal second { description \"\" }\n",
        "}\n",
    );
    let report = verify(source);

    let diagnostic = report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2202")
        .expect("empty description in a later goal block must be rejected");

    let invalid_member = source
        .get(diagnostic.span.start..diagnostic.span.end)
        .expect("diagnostic span must be source-bounded");
    assert!(
        invalid_member.contains("\"\""),
        "expected the empty description value, got {invalid_member:?}"
    );
}

#[test]
fn sl_con_sem_001_public_pipeline_validates_later_repeated_governance_blocks() {
    let source = concat!(
        "intent mission {\n",
        "  governance { policy \"valid\" }\n",
        "  governance { policy \"\" }\n",
        "}\n",
    );
    let report = verify(source);

    let diagnostic = report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "SYN2202")
        .expect("empty policy in a later governance block must be rejected");

    let invalid_member = source
        .get(diagnostic.span.start..diagnostic.span.end)
        .expect("diagnostic span must be source-bounded");
    assert!(
        invalid_member.contains("\"\""),
        "expected the empty policy value, got {invalid_member:?}"
    );
}
