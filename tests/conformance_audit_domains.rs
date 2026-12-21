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

#[test]
fn sl_con_aud_001_public_audit_rejects_foreign_transfer_without_mutation() {
    use syntra_lang::engine::CapabilityTransferRequest;

    let (mut receiver, receiver_manager) =
        RuntimeCoordinator::new_with_host_provision_manager().expect("receiver");
    let (mut foreign, foreign_manager) =
        RuntimeCoordinator::new_with_host_provision_manager().expect("foreign coordinator");

    let local_root = receiver.prepare_root().expect("local root");
    receiver.commit(local_root).expect("commit local root");
    receiver
        .begin_execution(local_root)
        .expect("start local root");
    let local_capability = receiver
        .grant_capability(&receiver_manager, local_root, CapabilityId::ReadFile)
        .expect("local capability");

    let foreign_root = foreign.prepare_root().expect("foreign root");
    foreign.commit(foreign_root).expect("commit foreign root");
    foreign
        .begin_execution(foreign_root)
        .expect("start foreign root");
    let foreign_capability = foreign
        .grant_capability(&foreign_manager, foreign_root, CapabilityId::ReadFile)
        .expect("foreign capability");
    let foreign_child = foreign.prepare_child(foreign_root).expect("foreign child");
    foreign.commit(foreign_child).expect("commit foreign child");
    foreign
        .begin_execution(foreign_child)
        .expect("start foreign child");
    let foreign_transfer = foreign
        .transfer_batch(
            foreign_root,
            &[CapabilityTransferRequest::new(
                foreign_capability,
                foreign_child,
            )],
        )
        .expect("foreign transfer")[0];

    let event = RuntimeAuditEvent::new(
        local_root,
        RuntimeAuditEventKind::CapabilityTransferStarted,
        None,
        Some(local_capability),
        Some(foreign_transfer),
    );
    assert_ne!(
        receiver.capability_ledger_id(),
        foreign.capability_ledger_id()
    );

    let record_before = receiver
        .invocation(local_root)
        .cloned()
        .expect("local record");
    let capability_before = *receiver
        .capability_instance(local_capability)
        .expect("local capability record");
    let usage_before = receiver.resource_usage();
    let ledger_version_before = receiver.capability_ledger_version();
    let events_before = receiver.audit_events().to_vec();

    assert_eq!(
        receiver.validate_audit_event_state(event),
        Err(RuntimeAuditError::ForeignTransfer {
            expected: receiver.capability_ledger_id(),
            actual: foreign.capability_ledger_id(),
        })
    );
    assert_eq!(receiver.invocation(local_root), Some(&record_before));
    assert_eq!(
        receiver.capability_instance(local_capability),
        Some(&capability_before)
    );
    assert_eq!(receiver.resource_usage(), usage_before);
    assert_eq!(receiver.capability_ledger_version(), ledger_version_before);
    assert_eq!(receiver.audit_events(), events_before);
}

#[test]
fn sl_con_aud_001_public_audit_rejects_foreign_provenance_context() {
    use syntra_lang::compile_cognitive_ir;

    let local_program =
        compile_cognitive_ir("intent local { goal deploy { description \"local\" } }")
            .expect("local program");
    let foreign_program =
        compile_cognitive_ir("intent foreign { goal deploy { description \"foreign\" } }")
            .expect("foreign program");
    let mut receiver = RuntimeCoordinator::new().expect("receiver");
    let binding = receiver
        .bind_cognitive_ir(&local_program)
        .expect("bind local program");
    let local_root = receiver.prepare_root().expect("local root");
    let local_context = binding
        .audit_binding()
        .provenance_context()
        .expect("bound provenance context");
    let foreign_provenance = foreign_program.provenance().node().id();
    assert_ne!(local_context, foreign_provenance.context());

    let foreign_event = RuntimeAuditEvent::new(
        local_root,
        RuntimeAuditEventKind::InvocationPrepared,
        Some(foreign_provenance),
        None,
        None,
    );
    let record_before = receiver
        .invocation(local_root)
        .cloned()
        .expect("local record");
    let usage_before = receiver.resource_usage();
    let events_before = receiver.audit_events().to_vec();

    assert_eq!(
        receiver.validate_audit_event_state(foreign_event),
        Err(RuntimeAuditError::ForeignProvenance {
            expected: local_context,
            actual: foreign_provenance.context(),
        })
    );
    let missing_provenance = RuntimeAuditEvent::new(
        local_root,
        RuntimeAuditEventKind::InvocationPrepared,
        None,
        None,
        None,
    );
    assert_eq!(
        receiver.validate_audit_event_state(missing_provenance),
        Err(RuntimeAuditError::ProgramProvenanceMismatch {
            expected: binding.provenance_root(),
            actual: None,
        })
    );

    let recorded = *receiver.audit_events().first().expect("recorded event");
    assert_eq!(receiver.validate_audit_event_state(recorded), Ok(()));
    assert_eq!(receiver.invocation(local_root), Some(&record_before));
    assert_eq!(receiver.resource_usage(), usage_before);
    assert_eq!(receiver.audit_events(), events_before);
}
