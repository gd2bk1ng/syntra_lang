//! SYS-008 contract tests for bounded runtime retention.
//!
//! These tests define host-configured lifetime quotas and audit-event
//! reservations. They intentionally exercise public APIs only.

use syntra_lang::{
    CapabilityId,
    engine::{
        CapabilityRuntimeError, CapabilityTransferRequest, InvocationId, RuntimeCoordinator,
        RuntimeError, RuntimeResourceLimits,
    },
};

fn limits(
    invocations: usize,
    instances: usize,
    transfers: usize,
    audit_events: usize,
) -> RuntimeResourceLimits {
    RuntimeResourceLimits::new(invocations, instances, transfers, audit_events)
        .expect("test limits should be valid")
}

fn start_root(coordinator: &mut RuntimeCoordinator) -> InvocationId {
    let root = coordinator.prepare_root().expect("prepare root");
    coordinator.commit(root).expect("commit root");
    coordinator.begin_execution(root).expect("start root");
    root
}

#[test]
fn default_runtime_limits_are_finite_and_nonzero() {
    let coordinator = RuntimeCoordinator::new().expect("coordinator");
    let limits = coordinator.resource_limits();

    assert!(limits.max_invocations() > 0);
    assert!(limits.max_capability_instances() > 0);
    assert!(limits.max_capability_transfers() > 0);
    assert!(limits.max_audit_events() > 0);
    assert!(limits.max_invocations() < usize::MAX);
    assert!(limits.max_capability_instances() < usize::MAX);
    assert!(limits.max_capability_transfers() < usize::MAX);
    assert!(limits.max_audit_events() < usize::MAX);
}

#[test]
fn invocation_quota_rejects_before_registry_or_audit_mutation() {
    let mut coordinator = RuntimeCoordinator::new_with_limits(limits(1, 1, 1, 8))
        .expect("coordinator with limits");

    let root = coordinator.prepare_root().expect("first invocation");
    let before_usage = coordinator.resource_usage();
    let before_events = coordinator.audit_events().to_vec();

    assert!(matches!(
        coordinator.prepare_root(),
        Err(RuntimeError::InvocationLimitReached { limit: 1 })
    ));
    assert_eq!(coordinator.invocation(root).unwrap().id(), root);
    assert_eq!(coordinator.resource_usage(), before_usage);
    assert_eq!(coordinator.audit_events(), before_events);
}

#[test]
fn capability_instance_quota_rejects_before_ledger_or_audit_mutation() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager_and_limits(limits(4, 1, 1, 32))
            .expect("coordinator and host manager");
    let root = start_root(&mut coordinator);

    coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("first capability");
    let before_version = coordinator.capability_ledger_version();
    let before_usage = coordinator.resource_usage();
    let before_events = coordinator.audit_events().to_vec();

    assert!(matches!(
        coordinator.grant_capability(&manager, root, CapabilityId::WriteFile),
        Err(CapabilityRuntimeError::InstanceLimitReached { limit: 1 })
    ));
    assert_eq!(coordinator.capability_ledger_version(), before_version);
    assert_eq!(coordinator.resource_usage(), before_usage);
    assert_eq!(coordinator.audit_events(), before_events);
}

#[test]
fn capability_transfer_quota_rejects_batch_atomically() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager_and_limits(limits(4, 2, 1, 64))
            .expect("coordinator and host manager");
    let root = start_root(&mut coordinator);

    let first_child = coordinator.prepare_child(root).expect("first child");
    coordinator.commit(first_child).expect("commit first child");
    coordinator
        .begin_execution(first_child)
        .expect("start first child");
    let second_child = coordinator.prepare_child(root).expect("second child");
    coordinator.commit(second_child).expect("commit second child");
    coordinator
        .begin_execution(second_child)
        .expect("start second child");

    let first = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("first capability");
    let second = coordinator
        .grant_capability(&manager, root, CapabilityId::WriteFile)
        .expect("second capability");

    coordinator
        .transfer_batch(
            root,
            &[CapabilityTransferRequest::new(first, first_child)],
        )
        .expect("first transfer");

    let before_version = coordinator.capability_ledger_version();
    let before_usage = coordinator.resource_usage();
    let before_events = coordinator.audit_events().to_vec();

    assert!(matches!(
        coordinator.transfer_batch(
            root,
            &[CapabilityTransferRequest::new(second, second_child)],
        ),
        Err(CapabilityRuntimeError::TransferLimitReached { limit: 1 })
    ));
    assert_eq!(coordinator.capability_ledger_version(), before_version);
    assert_eq!(coordinator.resource_usage(), before_usage);
    assert_eq!(coordinator.audit_events(), before_events);
}

#[test]
fn lifecycle_completion_capacity_is_reserved_before_execution() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager_and_limits(limits(1, 1, 1, 4))
            .expect("coordinator and host manager");

    let root = coordinator.prepare_root().expect("prepare root");
    coordinator.commit(root).expect("commit root");
    coordinator.begin_execution(root).expect("start root");

    let before_grant_usage = coordinator.resource_usage();
    let before_grant_events = coordinator.audit_events().to_vec();
    assert!(
        coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .is_err()
    );
    assert_eq!(coordinator.resource_usage(), before_grant_usage);
    assert_eq!(coordinator.audit_events(), before_grant_events);

    coordinator
        .return_invocation(root)
        .expect("reserved capacity permits terminal event");
    assert_eq!(coordinator.audit_events().len(), 4);
    assert_eq!(coordinator.resource_usage().reserved_audit_events(), 0);
}


#[test]
fn transfer_completion_capacity_is_reserved_before_handoff() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager_and_limits(limits(2, 1, 1, 11))
            .expect("coordinator and host manager");
    let root = start_root(&mut coordinator);
    let child = coordinator.prepare_child(root).expect("prepare child");
    coordinator.commit(child).expect("commit child");
    coordinator.begin_execution(child).expect("start child");

    let capability = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("grant capability");
    coordinator
        .transfer_batch(
            root,
            &[CapabilityTransferRequest::new(capability, child)],
        )
        .expect("transfer capability");

    coordinator
        .return_invocation(child)
        .expect("reserved transfer and invocation events permit return");
    coordinator
        .return_invocation(root)
        .expect("reserved root lifecycle event permits return");
    assert_eq!(coordinator.audit_events().len(), 11);
    assert_eq!(coordinator.resource_usage().reserved_audit_events(), 0);
}

#[test]
fn transfer_audit_capacity_rejects_handoff_without_mutation() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager_and_limits(limits(2, 1, 1, 10))
            .expect("coordinator and host manager");
    let root = start_root(&mut coordinator);
    let child = coordinator.prepare_child(root).expect("prepare child");
    coordinator.commit(child).expect("commit child");
    coordinator.begin_execution(child).expect("start child");
    let capability = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("grant capability");

    let before_version = coordinator.capability_ledger_version();
    let before_usage = coordinator.resource_usage();
    let before_events = coordinator.audit_events().to_vec();
    assert!(matches!(
        coordinator.transfer_batch(
            root,
            &[CapabilityTransferRequest::new(capability, child)],
        ),
        Err(CapabilityRuntimeError::AuditEventCapacityExhausted { limit: 10 })
    ));
    assert_eq!(coordinator.capability_ledger_version(), before_version);
    assert_eq!(coordinator.resource_usage(), before_usage);
    assert_eq!(coordinator.audit_events(), before_events);

    coordinator.return_invocation(child).expect("child can return");
    coordinator.return_invocation(root).expect("root can return");
}

#[test]
fn consuming_transferred_capability_releases_transfer_event_reservation() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager_and_limits(limits(2, 1, 1, 11))
            .expect("coordinator and host manager");
    let root = start_root(&mut coordinator);
    let child = coordinator.prepare_child(root).expect("prepare child");
    coordinator.commit(child).expect("commit child");
    coordinator.begin_execution(child).expect("start child");
    let capability = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("grant capability");
    coordinator
        .transfer_batch(
            root,
            &[CapabilityTransferRequest::new(capability, child)],
        )
        .expect("transfer capability");

    coordinator
        .consume_capability(child, capability)
        .expect("consume capability");
    coordinator
        .return_invocation(child)
        .expect("child lifecycle reservation remains available");
    coordinator
        .return_invocation(root)
        .expect("root lifecycle reservation remains available");
    assert_eq!(coordinator.audit_events().len(), 11);
    assert_eq!(coordinator.resource_usage().reserved_audit_events(), 0);
}

#[test]
fn abandonment_consumes_reserved_transfer_and_invocation_events() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager_and_limits(limits(2, 1, 1, 11))
            .expect("coordinator and host manager");
    let root = start_root(&mut coordinator);
    let child = coordinator.prepare_child(root).expect("prepare child");
    coordinator.commit(child).expect("commit child");
    coordinator.begin_execution(child).expect("start child");
    let capability = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("grant capability");
    coordinator
        .transfer_batch(
            root,
            &[CapabilityTransferRequest::new(capability, child)],
        )
        .expect("transfer capability");

    coordinator
        .abandon_invocation(child)
        .expect("reserved abandonment events remain available");
    coordinator
        .return_invocation(root)
        .expect("root lifecycle reservation remains available");
    assert_eq!(coordinator.audit_events().len(), 11);
    assert_eq!(coordinator.resource_usage().reserved_audit_events(), 0);
}

#[test]
fn audit_capacity_rejection_does_not_create_an_invocation() {
    let mut coordinator = RuntimeCoordinator::new_with_limits(limits(1, 1, 1, 3))
        .expect("coordinator with deliberately small audit capacity");

    assert!(matches!(
        coordinator.prepare_root(),
        Err(RuntimeError::AuditEventCapacityExhausted { limit: 3 })
    ));
    assert_eq!(coordinator.invocations().count(), 0);
    assert!(coordinator.audit_events().is_empty());
    assert_eq!(coordinator.resource_usage().reserved_audit_events(), 0);
}

#[test]
fn terminal_records_remain_retained_and_count_against_lifetime_quotas() {
    let mut coordinator = RuntimeCoordinator::new_with_limits(limits(1, 1, 1, 8))
        .expect("coordinator with limits");
    let root = start_root(&mut coordinator);
    coordinator.return_invocation(root).expect("return root");

    let usage = coordinator.resource_usage();
    assert_eq!(usage.invocation_records(), 1);
    assert!(coordinator.invocation(root).is_some());
    assert_eq!(coordinator.audit_events().len(), 4);
    assert!(coordinator.prepare_root().is_err());
}

#[test]
fn zero_capability_instance_limit_explicitly_disables_grants() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager_and_limits(limits(1, 0, 1, 8))
            .expect("zero capability quota is valid");
    let root = start_root(&mut coordinator);
    let before_usage = coordinator.resource_usage();
    let before_events = coordinator.audit_events().to_vec();

    assert!(matches!(
        coordinator.grant_capability(&manager, root, CapabilityId::ReadFile),
        Err(CapabilityRuntimeError::InstanceLimitReached { limit: 0 })
    ));
    assert_eq!(coordinator.resource_usage(), before_usage);
    assert_eq!(coordinator.audit_events(), before_events);
}

#[test]
fn zero_transfer_limit_explicitly_disables_handoffs() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager_and_limits(limits(2, 1, 0, 16))
            .expect("zero transfer quota is valid");
    let root = start_root(&mut coordinator);
    let child = coordinator.prepare_child(root).expect("prepare child");
    coordinator.commit(child).expect("commit child");
    coordinator.begin_execution(child).expect("start child");
    let capability = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("grant capability");

    let before_version = coordinator.capability_ledger_version();
    let before_usage = coordinator.resource_usage();
    let before_events = coordinator.audit_events().to_vec();
    assert!(matches!(
        coordinator.transfer_batch(
            root,
            &[CapabilityTransferRequest::new(capability, child)],
        ),
        Err(CapabilityRuntimeError::TransferLimitReached { limit: 0 })
    ));
    assert_eq!(coordinator.capability_ledger_version(), before_version);
    assert_eq!(coordinator.resource_usage(), before_usage);
    assert_eq!(coordinator.audit_events(), before_events);
}

#[test]
fn zero_limits_are_rejected_explicitly() {
    assert!(matches!(
        RuntimeResourceLimits::new(0, 1, 1, 4),
        Err(RuntimeError::InvalidResourceLimits)
    ));
    assert!(matches!(
        RuntimeResourceLimits::new(1, 1, 1, 0),
        Err(RuntimeError::InvalidResourceLimits)
    ));
    assert!(RuntimeResourceLimits::new(1, 0, 1, 4).is_ok());
    assert!(RuntimeResourceLimits::new(1, 1, 0, 4).is_ok());
}
