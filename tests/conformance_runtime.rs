//! Public-runtime conformance for lifecycle, failure atomicity, and audit observation.

use syntra_lang::engine::identity::CapabilityId;
use syntra_lang::engine::{
    CapabilityTransferRequest, InvocationState, RuntimeAuditError, RuntimeAuditEvent,
    RuntimeAuditEventKind, RuntimeCoordinator, RuntimeError,
};

fn event_kinds(coordinator: &RuntimeCoordinator) -> Vec<RuntimeAuditEventKind> {
    coordinator
        .audit_events()
        .iter()
        .map(|event| event.kind())
        .collect()
}

#[test]
fn sl_con_run_001_public_coordinator_follows_monotonic_lifecycle() {
    let mut coordinator = RuntimeCoordinator::new().expect("coordinator");
    let root = coordinator.prepare_root().expect("prepare root");

    assert_eq!(
        coordinator.invocation(root).expect("root record").state(),
        InvocationState::Prepared
    );
    assert_eq!(
        event_kinds(&coordinator),
        vec![RuntimeAuditEventKind::InvocationPrepared]
    );

    coordinator.commit(root).expect("commit");
    assert_eq!(
        coordinator.invocation(root).expect("root record").state(),
        InvocationState::Committed
    );

    coordinator.begin_execution(root).expect("begin execution");
    assert_eq!(
        coordinator.invocation(root).expect("root record").state(),
        InvocationState::Executing
    );

    coordinator.return_invocation(root).expect("return");
    assert_eq!(
        coordinator.invocation(root).expect("root record").state(),
        InvocationState::Returned
    );
    assert_eq!(
        event_kinds(&coordinator),
        vec![
            RuntimeAuditEventKind::InvocationPrepared,
            RuntimeAuditEventKind::InvocationCommitted,
            RuntimeAuditEventKind::InvocationStarted,
            RuntimeAuditEventKind::InvocationReturned,
        ]
    );
    assert_eq!(
        coordinator.resource_usage().invocation_records(),
        1,
        "terminal records remain retained"
    );
}

#[test]
fn sl_con_fail_001_public_rejected_transitions_preserve_state_and_audit() {
    let mut coordinator = RuntimeCoordinator::new().expect("coordinator");
    let root = coordinator.prepare_root().expect("prepare root");
    coordinator.commit(root).expect("commit root");

    let record_before = coordinator.invocation(root).cloned().expect("root record");
    let usage_before = coordinator.resource_usage();
    let events_before = coordinator.audit_events().to_vec();

    assert_eq!(
        coordinator.commit(root),
        Err(RuntimeError::InvalidTransition {
            from: InvocationState::Committed,
            to: InvocationState::Committed,
        })
    );
    assert_eq!(
        coordinator.invocation(root),
        Some(&record_before),
        "a rejected transition must retain the complete invocation record"
    );
    assert_eq!(coordinator.resource_usage(), usage_before);
    assert_eq!(coordinator.audit_events(), events_before);

    coordinator.begin_execution(root).expect("begin execution");
    let child = coordinator.prepare_child(root).expect("prepare child");
    coordinator.commit(child).expect("commit child");
    coordinator
        .begin_execution(child)
        .expect("begin child execution");

    let root_before = coordinator.invocation(root).cloned().expect("root record");
    let child_before = coordinator
        .invocation(child)
        .cloned()
        .expect("child record");
    let usage_before = coordinator.resource_usage();
    let events_before = coordinator.audit_events().to_vec();

    assert_eq!(
        coordinator.return_invocation(root),
        Err(RuntimeError::NonTerminalDescendant(child))
    );
    assert_eq!(coordinator.invocation(root), Some(&root_before));
    assert_eq!(coordinator.invocation(child), Some(&child_before));
    assert_eq!(coordinator.resource_usage(), usage_before);
    assert_eq!(coordinator.audit_events(), events_before);

    coordinator.return_invocation(child).expect("return child");
    coordinator
        .return_invocation(root)
        .expect("return root after child");
    assert_eq!(
        coordinator.invocation(root).expect("root record").state(),
        InvocationState::Returned
    );
}

#[test]
fn sl_con_aud_001_public_state_validation_is_observational() {
    let mut coordinator = RuntimeCoordinator::new().expect("coordinator");
    let root = coordinator.prepare_root().expect("prepare root");
    let prepared = RuntimeAuditEvent::new(
        root,
        RuntimeAuditEventKind::InvocationPrepared,
        None,
        None,
        None,
    );
    assert_eq!(coordinator.validate_audit_event_state(prepared), Ok(()));

    let impossible = RuntimeAuditEvent::new(
        root,
        RuntimeAuditEventKind::InvocationStarted,
        None,
        None,
        None,
    );
    let usage_before = coordinator.resource_usage();
    let events_before = coordinator.audit_events().to_vec();
    let record_before = coordinator.invocation(root).cloned().expect("root record");

    assert!(coordinator.validate_audit_event_state(impossible).is_err());
    assert_eq!(coordinator.resource_usage(), usage_before);
    assert_eq!(coordinator.audit_events(), events_before);
    assert_eq!(coordinator.invocation(root), Some(&record_before));
}

#[test]
fn sl_con_aud_001_public_event_shape_requires_kind_specific_references() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager().expect("coordinator and manager");
    let root = coordinator.prepare_root().expect("prepare root");
    coordinator.commit(root).expect("commit root");
    coordinator.begin_execution(root).expect("start root");
    let capability = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("grant capability");

    let child = coordinator.prepare_child(root).expect("prepare child");
    coordinator.commit(child).expect("commit child");
    coordinator.begin_execution(child).expect("start child");
    let transfer = coordinator
        .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
        .expect("transfer capability")[0];

    let valid_grant = RuntimeAuditEvent::new(
        root,
        RuntimeAuditEventKind::CapabilityGranted,
        None,
        Some(capability),
        None,
    );
    assert_eq!(valid_grant.validate_shape(), Ok(()));

    let valid_transfer = RuntimeAuditEvent::new(
        child,
        RuntimeAuditEventKind::CapabilityTransferStarted,
        None,
        Some(capability),
        Some(transfer),
    );
    assert_eq!(valid_transfer.validate_shape(), Ok(()));

    let missing_capability = RuntimeAuditEvent::new(
        root,
        RuntimeAuditEventKind::CapabilityGranted,
        None,
        None,
        None,
    );
    assert_eq!(
        missing_capability.validate_shape(),
        Err(RuntimeAuditError::InvalidEventShape {
            kind: RuntimeAuditEventKind::CapabilityGranted,
        })
    );

    let forbidden_capability = RuntimeAuditEvent::new(
        root,
        RuntimeAuditEventKind::InvocationStarted,
        None,
        Some(capability),
        None,
    );
    assert_eq!(
        forbidden_capability.validate_shape(),
        Err(RuntimeAuditError::InvalidEventShape {
            kind: RuntimeAuditEventKind::InvocationStarted,
        })
    );

    let missing_transfer = RuntimeAuditEvent::new(
        child,
        RuntimeAuditEventKind::CapabilityTransferStarted,
        None,
        Some(capability),
        None,
    );
    assert_eq!(
        missing_transfer.validate_shape(),
        Err(RuntimeAuditError::InvalidEventShape {
            kind: RuntimeAuditEventKind::CapabilityTransferStarted,
        })
    );
}
