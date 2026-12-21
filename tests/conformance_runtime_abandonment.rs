//! Public-runtime conformance for terminal invocation abandonment.

use syntra_lang::engine::{
    InvocationState, RuntimeAuditEventKind, RuntimeCoordinator, RuntimeError,
};

#[test]
fn sl_con_run_001_public_abandonment_is_terminal_and_audited() {
    let mut coordinator = RuntimeCoordinator::new().expect("coordinator");
    let invocation = coordinator.prepare_root().expect("prepare root");
    coordinator.commit(invocation).expect("commit root");
    coordinator
        .begin_execution(invocation)
        .expect("begin execution");

    coordinator
        .abandon_invocation(invocation)
        .expect("abandon executing invocation");

    assert_eq!(
        coordinator
            .invocation(invocation)
            .expect("retained invocation")
            .state(),
        InvocationState::Abandoned
    );
    assert_eq!(
        coordinator
            .audit_events()
            .iter()
            .map(|event| event.kind())
            .collect::<Vec<_>>(),
        vec![
            RuntimeAuditEventKind::InvocationPrepared,
            RuntimeAuditEventKind::InvocationCommitted,
            RuntimeAuditEventKind::InvocationStarted,
            RuntimeAuditEventKind::InvocationAbandoned,
        ],
        "abandonment must be recorded as a distinct terminal event, not a return"
    );

    let abandonment_event = *coordinator
        .audit_events()
        .last()
        .expect("abandonment event must be retained");
    assert_eq!(abandonment_event.invocation(), invocation);
    assert_eq!(
        coordinator.validate_audit_event_state(abandonment_event),
        Ok(())
    );
    assert_eq!(
        coordinator.validate_audit_event_recorded(abandonment_event),
        Ok(())
    );

    let record_before = coordinator
        .invocation(invocation)
        .cloned()
        .expect("invocation record");
    let usage_before = coordinator.resource_usage();
    let events_before = coordinator.audit_events().to_vec();

    assert!(matches!(
        coordinator.return_invocation(invocation),
        Err(RuntimeError::InvalidTransition { .. })
    ));
    assert!(matches!(
        coordinator.abandon_invocation(invocation),
        Err(RuntimeError::InvalidTransition { .. })
    ));

    assert_eq!(
        coordinator.invocation(invocation),
        Some(&record_before),
        "rejected terminal transitions must preserve the complete record"
    );
    assert_eq!(coordinator.resource_usage(), usage_before);
    assert_eq!(coordinator.audit_events(), events_before);
}
