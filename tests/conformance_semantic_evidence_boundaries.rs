//! Public-pipeline tests for the boundary between epistemic metadata and evidence.

use syntra_lang::{PipelineError, compile_source};

#[test]
fn confidence_assumption_evidence_and_source_metadata_do_not_certify_an_identifier() {
    let source = concat!(
        "intent mission {\n",
        "  uncertainty {\n",
        "    confidence 0.99\n",
        "    assumption \"the sensor is calibrated\"\n",
        "    evidence telemetry_reading\n",
        "    source \"sensor-a\"\n",
        "  }\n",
        "  goal deploy { condition control_gate(telemetry_reading) }\n",
        "}\n",
    );
    let diagnostics = match compile_source(source) {
        Err(PipelineError::Semantic(diagnostics)) => diagnostics,
        Err(error) => panic!("expected semantic-stage diagnostics, got {error:?}"),
        Ok(_) => panic!("unverified evidence metadata must not certify an identifier"),
    };
    let gate_errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "SYN2002")
        .collect();

    assert_eq!(
        gate_errors.len(),
        1,
        "metadata must not change the referenced identifier's unknown state: {diagnostics:?}"
    );
    let diagnostic = gate_errors[0];
    assert_eq!(
        source.get(diagnostic.span.start..diagnostic.span.end),
        Some("control_gate(telemetry_reading)")
    );
    assert!(diagnostic.message.contains("unknown epistemic state"));
}
