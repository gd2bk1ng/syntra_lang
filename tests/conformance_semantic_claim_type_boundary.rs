//! Public-pipeline conformance for the boundary between declared claim types
//! and host-authenticated runtime type evidence.

use syntra_lang::{PipelineError, SemanticProgram, compile_source};

#[test]
fn declared_claim_type_and_full_confidence_do_not_promote_unknown_value() {
    let source = concat!(
        "intent telemetry {\n",
        "  uncertainty {\n",
        "    claim reading: SensorReading {\n",
        "      confidence 1.0\n",
        "      source \"manufacturer-authenticated-device\"\n",
        "    }\n",
        "  }\n",
        "  goal publish { condition control_gate(reading) }\n",
        "}\n",
    );

    let diagnostics = match compile_source(source) {
        Err(PipelineError::Semantic(diagnostics)) => diagnostics,
        Err(error) => panic!("expected semantic-stage rejection, got {error:?}"),
        Ok(_) => panic!("a declared TypeRef and source label must not certify a runtime value"),
    };
    let gate_errors = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "SYN2002")
        .collect::<Vec<_>>();

    assert_eq!(gate_errors.len(), 1, "{diagnostics:?}");
    assert_eq!(
        source.get(gate_errors[0].span.start..gate_errors[0].span.end),
        Some("control_gate(reading)")
    );
    assert!(
        gate_errors[0].message.contains("unknown epistemic state"),
        "{:?}",
        gate_errors[0]
    );
}

#[test]
fn semantic_model_retains_declared_type_as_provenance_bearing_syntax_only() {
    let source = concat!(
        "intent telemetry {\n",
        "  uncertainty {\n",
        "    claim reading: SensorReading<Metric> {\n",
        "      confidence 0.99\n",
        "      source \"operator-supplied-label\"\n",
        "    }\n",
        "  }\n",
        "}\n",
    );
    let verified = compile_source(source).expect("declarative type metadata remains admissible");
    let semantic = SemanticProgram::from_verified(&verified);
    let claim = &semantic.intents()[0].uncertainty.claims[0];

    assert_eq!(claim.name, "reading");
    assert_eq!(claim.declared_type.name, "SensorReading");
    assert_eq!(claim.declared_type.arguments.len(), 1);
    assert_eq!(claim.declared_type.arguments[0].name, "Metric");
    assert_eq!(
        source.get(
            claim.declared_type.span.start..claim.declared_type.span.end
        ),
        Some("SensorReading<Metric>")
    );
    assert_eq!(
        claim.declared_type.provenance.kind(),
        syntra_lang::AstArtifactKind::TypeRef
    );
    assert_eq!(claim.confidence, Some(0.99));
    assert_eq!(claim.sources[0].value, "operator-supplied-label");
}
