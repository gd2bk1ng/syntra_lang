//! Public audit-event conformance for kind-specific reference requirements.

use syntra_lang::engine::identity::CapabilityId;
use syntra_lang::engine::{
    CapabilityTransferRequest, RuntimeAuditError, RuntimeAuditEvent, RuntimeAuditEventKind,
    RuntimeCoordinator,
};

fn event(
    invocation: syntra_lang::engine::InvocationId,
    kind: RuntimeAuditEventKind,
    capability: Option<syntra_lang::engine::CapabilityInstanceId>,
    transfer: Option<syntra_lang::engine::TransferId>,
) -> RuntimeAuditEvent {
    RuntimeAuditEvent::new(invocation, kind, None, capability, transfer)
}

fn assert_valid_shape(event: RuntimeAuditEvent) {
    assert_eq!(event.validate_shape(), Ok(()));
}

fn assert_invalid_shape(event: RuntimeAuditEvent, kind: RuntimeAuditEventKind) {
    assert_eq!(
        event.validate_shape(),
        Err(RuntimeAuditError::InvalidEventShape { kind })
    );
}

#[test]
fn sl_con_aud_001_public_event_shape_matrix_requires_kind_specific_references() {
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

    let invocation_kinds = [
        RuntimeAuditEventKind::InvocationPrepared,
        RuntimeAuditEventKind::InvocationCommitted,
        RuntimeAuditEventKind::InvocationStarted,
        RuntimeAuditEventKind::InvocationReturned,
        RuntimeAuditEventKind::InvocationAbandoned,
    ];
    for kind in invocation_kinds {
        assert_valid_shape(event(root, kind, None, None));
        assert_invalid_shape(event(root, kind, Some(capability), None), kind);
        assert_invalid_shape(event(root, kind, None, Some(transfer)), kind);
        assert_invalid_shape(event(root, kind, Some(capability), Some(transfer)), kind);
    }

    assert_valid_shape(event(
        root,
        RuntimeAuditEventKind::CapabilityGranted,
        Some(capability),
        None,
    ));
    assert_invalid_shape(
        event(root, RuntimeAuditEventKind::CapabilityGranted, None, None),
        RuntimeAuditEventKind::CapabilityGranted,
    );
    assert_invalid_shape(
        event(
            root,
            RuntimeAuditEventKind::CapabilityGranted,
            None,
            Some(transfer),
        ),
        RuntimeAuditEventKind::CapabilityGranted,
    );
    assert_invalid_shape(
        event(
            root,
            RuntimeAuditEventKind::CapabilityGranted,
            Some(capability),
            Some(transfer),
        ),
        RuntimeAuditEventKind::CapabilityGranted,
    );

    assert_valid_shape(event(
        child,
        RuntimeAuditEventKind::CapabilityConsumed,
        Some(capability),
        None,
    ));
    assert_valid_shape(event(
        child,
        RuntimeAuditEventKind::CapabilityConsumed,
        Some(capability),
        Some(transfer),
    ));
    assert_invalid_shape(
        event(child, RuntimeAuditEventKind::CapabilityConsumed, None, None),
        RuntimeAuditEventKind::CapabilityConsumed,
    );
    assert_invalid_shape(
        event(
            child,
            RuntimeAuditEventKind::CapabilityConsumed,
            None,
            Some(transfer),
        ),
        RuntimeAuditEventKind::CapabilityConsumed,
    );

    for kind in [
        RuntimeAuditEventKind::CapabilityTransferStarted,
        RuntimeAuditEventKind::CapabilityTransferReturned,
        RuntimeAuditEventKind::CapabilityTransferAbandoned,
    ] {
        assert_valid_shape(event(root, kind, Some(capability), Some(transfer)));
        assert_invalid_shape(event(root, kind, Some(capability), None), kind);
        assert_invalid_shape(event(root, kind, None, Some(transfer)), kind);
        assert_invalid_shape(event(root, kind, None, None), kind);
    }
}
