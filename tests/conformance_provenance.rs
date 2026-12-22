//! Public provenance conformance for compilation-scoped identity and lineage.

use syntra_lang::{
    LineageEdge, LineageRelation, ProvenanceError, ProvenanceId, ProvenanceNode, ProvenanceOrigin,
    ProvenanceTrust, ProvenanceTrustLevel, Span, validate_source,
};

#[test]
fn sl_con_prov_001_public_index_accepts_real_edges_and_rejects_unknown_endpoints() {
    let validated = validate_source("fn compute() {}")
        .expect("structurally valid source should produce an immutable provenance index");
    let index = validated.provenance();
    let records = index.records();
    let edge = LineageEdge::new(
        records[1].node().id(),
        LineageRelation::DerivedFrom,
        records[0].node().id(),
    )
    .expect("compiler-indexed endpoints share one context");

    assert_eq!(index.validate_edge(edge), Ok(()));

    let missing = ProvenanceId::new(index.context(), u64::MAX);
    let missing_source =
        LineageEdge::new(missing, LineageRelation::Supports, records[0].node().id())
            .expect("the edge labels share this index context");
    assert_eq!(
        index.validate_edge(missing_source),
        Err(ProvenanceError::UnknownSource(missing))
    );

    let missing_target =
        LineageEdge::new(records[0].node().id(), LineageRelation::Supports, missing)
            .expect("the edge labels share this index context");
    assert_eq!(
        index.validate_edge(missing_target),
        Err(ProvenanceError::UnknownTarget(missing))
    );
}

#[test]
fn sl_con_prov_001_public_lineage_cannot_cross_compilation_contexts() {
    let first = validate_source("fn first() {}").expect("first source should validate");
    let second = validate_source("fn second() {}").expect("second source should validate");
    let first_id = first.provenance().records()[0].node().id();
    let second_id = second.provenance().records()[0].node().id();

    assert_ne!(first_id.context(), second_id.context());
    assert_eq!(
        LineageEdge::new(second_id, LineageRelation::DerivedFrom, first_id),
        Err(ProvenanceError::ContextMismatch {
            expected: second_id.context(),
            actual: first_id.context(),
        })
    );
}

#[test]
fn sl_con_prov_001_public_index_rejects_foreign_compilation_edges() {
    let first = validate_source("fn first() {}").expect("first source should validate");
    let second = validate_source("fn second() {}").expect("second source should validate");
    let first_index = first.provenance();
    let second_index = second.provenance();
    let foreign_source = second_index.records()[0].node().id();
    let foreign_target = second_index.records()[1].node().id();
    let edge = LineageEdge::new(
        foreign_source,
        LineageRelation::TransformedFrom,
        foreign_target,
    )
    .expect("the foreign endpoints share their own compilation context");

    assert_eq!(
        first_index.validate_edge(edge),
        Err(ProvenanceError::ContextMismatch {
            expected: first_index.context(),
            actual: second_index.context(),
        })
    );
}

#[test]
fn sl_con_prov_001_public_caller_metadata_cannot_claim_verified_trust() {
    let validated = validate_source("fn compute() {}").expect("source should validate");
    let index = validated.provenance();
    let context = index.context();
    let id = ProvenanceId::new(context, u64::MAX);
    let origin = ProvenanceOrigin::new(context, Span::new(usize::MAX, 0));
    let asserted = ProvenanceNode::new(id, origin, ProvenanceTrust::asserted())
        .expect("caller metadata checks matching context labels");
    let unknown = ProvenanceNode::new(id, origin, ProvenanceTrust::unknown())
        .expect("unknown caller metadata also shares the context");

    assert_eq!(asserted.trust().level(), ProvenanceTrustLevel::Asserted);
    assert_eq!(unknown.trust().level(), ProvenanceTrustLevel::Unknown);
    assert!(index.get(id).is_none());
    assert_eq!(asserted.origin().span(), Span::new(usize::MAX, 0));
}

#[test]
fn sl_con_prov_001_public_index_validates_every_lineage_relation_and_rule_artifacts() {
    use syntra_lang::AstArtifactKind;

    let validated = validate_source("rule calculate(value: Integer) -> Integer { return value; }")
        .expect("rule source should validate");
    let index = validated.provenance();
    let records = index.records();
    let kinds = records
        .iter()
        .map(|record| record.kind())
        .collect::<Vec<_>>();

    for required in [
        AstArtifactKind::Program,
        AstArtifactKind::Rule,
        AstArtifactKind::Parameter,
        AstArtifactKind::TypeRef,
        AstArtifactKind::Block,
        AstArtifactKind::Statement,
        AstArtifactKind::Expression,
    ] {
        assert!(
            kinds.contains(&required),
            "the validated rule AST must index {required:?}"
        );
    }

    let other = validate_source("fn other() {}").expect("other source should validate");
    let relations = [
        LineageRelation::DerivedFrom,
        LineageRelation::Supports,
        LineageRelation::TransformedFrom,
        LineageRelation::ConstrainedBy,
        LineageRelation::AuthorizedBy,
    ];
    let source = records[1].node().id();
    let target = records[0].node().id();
    let foreign_source = other.provenance().records()[1].node().id();
    let foreign_target = other.provenance().records()[0].node().id();

    for relation in relations {
        let edge =
            LineageEdge::new(source, relation, target).expect("same-context edge construction");
        assert_eq!(edge.relation(), relation);
        assert_eq!(index.validate_edge(edge), Ok(()));

        let foreign_edge = LineageEdge::new(foreign_source, relation, foreign_target)
            .expect("foreign endpoints share their own context");
        assert_eq!(
            index.validate_edge(foreign_edge),
            Err(ProvenanceError::ContextMismatch {
                expected: index.context(),
                actual: other.provenance().context(),
            })
        );

        assert_eq!(
            LineageEdge::new(source, relation, foreign_target),
            Err(ProvenanceError::ContextMismatch {
                expected: source.context(),
                actual: foreign_target.context(),
            })
        );
    }
}
