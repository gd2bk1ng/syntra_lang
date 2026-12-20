//! Public audit conformance for coordinator-bound invocation and capability IDs.

use syntra_lang::engine::identity::CapabilityId;
use syntra_lang::engine::{
    RuntimeAuditError, RuntimeAuditEvent, RuntimeAuditEventKind, RuntimeCoordinator,
};

#[test]
fn sl_con_aud_001_public_audit_rejects_foreign_invocation_without_mutation() {
    let mut receiver = RuntimeCoordinator::new().expect("receiver coordinator");
    let mut foreign = RuntimeCoordinator::new().expect("foreign coordinator");
    let local_root = receiver.prepare_root().expect("local root");
    let foreign_root = foreign.prepare_root().expect("foreign root");

    let event = RuntimeAuditEvent::new(
        foreign_root,
        RuntimeAuditEventKind::InvocationPrepared,
        None,
        None,
        None,
    );
    let local_registry = receiver.registry_id();
    assert_ne!(local_registry, foreign.registry_id());

    let record_before = receiver
        .invocation(local_root)
        .cloned()
        .expect("local record");
    let usage_before = receiver.resource_usage();
    let events_before = receiver.audit_events().to_vec();

    assert_eq!(
        receiver.validate_audit_event_state(event),
        Err(RuntimeAuditError::ForeignInvocation {
            expected: local_registry,
            actual: foreign.registry_id(),
        })
    );
    assert_eq!(receiver.invocation(local_root), Some(&record_before));
    assert_eq!(receiver.resource_usage(), usage_before);
    assert_eq!(receiver.audit_events(), events_before);
}

#[test]
fn sl_con_aud_001_public_audit_rejects_foreign_capability_without_mutation() {
    let (mut receiver, _) =
        RuntimeCoordinator::new_with_host_provision_manager().expect("receiver");
    let (mut foreign, foreign_manager) =
        RuntimeCoordinator::new_with_host_provision_manager().expect("foreign coordinator");

    let local_root = receiver.prepare_root().expect("local root");
    receiver.commit(local_root).expect("commit local root");
    receiver
        .begin_execution(local_root)
        .expect("start local root");

    let foreign_root = foreign.prepare_root().expect("foreign root");
    foreign.commit(foreign_root).expect("commit foreign root");
    foreign
        .begin_execution(foreign_root)
        .expect("start foreign root");
    let foreign_capability = foreign
        .grant_capability(&foreign_manager, foreign_root, CapabilityId::ReadFile)
        .expect("foreign capability");

    let event = RuntimeAuditEvent::new(
        local_root,
        RuntimeAuditEventKind::CapabilityGranted,
        None,
        Some(foreign_capability),
        None,
    );
    assert_ne!(
        receiver.capability_ledger_id(),
        foreign.capability_ledger_id()
    );

    let record_before = receiver
        .invocation(local_root)
        .cloned()
        .expect("local record");
    let usage_before = receiver.resource_usage();
    let events_before = receiver.audit_events().to_vec();

    assert_eq!(
        receiver.validate_audit_event_state(event),
        Err(RuntimeAuditError::ForeignCapability {
            expected: receiver.capability_ledger_id(),
            actual: foreign.capability_ledger_id(),
        })
    );
    assert_eq!(receiver.invocation(local_root), Some(&record_before));
    assert_eq!(receiver.resource_usage(), usage_before);
    assert_eq!(receiver.audit_events(), events_before);
    assert!(receiver.capability_instance(foreign_capability).is_none());
}
