//! End-to-end contract tests for the deterministic agent governance example.

use syntra_lang::engine::identity::CapabilityId;
use syntra_lang::engine::{
    CapabilityInstanceState, CapabilityRuntimeError, RuntimeAuditEventKind, RuntimeCoordinator,
};
use syntra_lang::{
    CognitiveIrProgram, ExecutionPolicyValidationError, SemanticProgram, compile_source,
};

const SOURCE: &str = "intent release { goal deploy { description \"ship\" } }";

fn verified_program() -> CognitiveIrProgram<'static> {
    let verified = compile_source(SOURCE).expect("fixture source must verify");
    let semantic = SemanticProgram::from_verified(&verified);
    CognitiveIrProgram::from_semantic(semantic)
}

fn executing_root(runtime: &mut RuntimeCoordinator) -> syntra_lang::engine::InvocationId {
    let invocation = runtime.prepare_root().unwrap();
    runtime.commit(invocation).unwrap();
    runtime.begin_execution(invocation).unwrap();
    invocation
}

#[test]
fn reference_flow_binds_provenance_and_validates_retained_audit_events() {
    let program = verified_program();
    assert!(program.execution.validate().is_ok());

    let (mut runtime, host_authority) =
        RuntimeCoordinator::new_with_host_provision_manager().unwrap();
    let binding = runtime.bind_cognitive_ir(&program).unwrap();
    let invocation = executing_root(&mut runtime);

    let capability = runtime
        .grant_capability(&host_authority, invocation, CapabilityId::ReadFile)
        .unwrap();
    assert_eq!(
        runtime.capability_instance(capability).unwrap().state(),
        CapabilityInstanceState::Available
    );

    runtime.return_invocation(invocation).unwrap();

    let events = runtime.audit_events();
    assert_eq!(
        events.iter().map(|event| event.kind()).collect::<Vec<_>>(),
        vec![
            RuntimeAuditEventKind::InvocationPrepared,
            RuntimeAuditEventKind::InvocationCommitted,
            RuntimeAuditEventKind::InvocationStarted,
            RuntimeAuditEventKind::CapabilityGranted,
            RuntimeAuditEventKind::InvocationReturned,
        ]
    );

    for event in events {
        assert_eq!(binding.validate_event(*event), Ok(()));
        assert_eq!(runtime.validate_audit_event_state(*event), Ok(()));
    }
}

#[test]
fn contradictory_policy_is_rejected_without_changing_the_original_policy() {
    let program = verified_program();
    let original = program.execution.clone();
    let mut contradictory = original.clone();
    contradictory.constraints.local_only = true;
    contradictory.constraints.allow_network = true;

    let errors = contradictory.validate().unwrap_err();
    assert!(errors.contains(&ExecutionPolicyValidationError::LocalOnlyNetworkConflict));
    assert!(original.validate().is_ok());
    assert!(program.execution.validate().is_ok());
}

#[test]
fn foreign_host_authority_is_rejected_without_runtime_mutation() {
    let (mut runtime, host_authority) =
        RuntimeCoordinator::new_with_host_provision_manager().unwrap();
    let (_foreign_runtime, foreign_authority) =
        RuntimeCoordinator::new_with_host_provision_manager().unwrap();
    let invocation = executing_root(&mut runtime);

    let ledger_version_before = runtime.capability_ledger_version();
    let audit_before = runtime.audit_events().to_vec();

    assert_eq!(
        runtime.grant_capability(&foreign_authority, invocation, CapabilityId::ReadFile),
        Err(CapabilityRuntimeError::InvalidProvisioningAuthority)
    );
    assert_eq!(runtime.capability_ledger_version(), ledger_version_before);
    assert_eq!(runtime.audit_events(), audit_before.as_slice());

    let capability = runtime
        .grant_capability(&host_authority, invocation, CapabilityId::ReadFile)
        .unwrap();
    assert_eq!(
        runtime.capability_ledger_version(),
        ledger_version_before + 1
    );
    assert_eq!(
        runtime.capability_instance(capability).unwrap().state(),
        CapabilityInstanceState::Available
    );
}
