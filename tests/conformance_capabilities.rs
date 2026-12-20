//! Public capability-ledger conformance for transfer, consumption, and ancestry.

use syntra_lang::engine::capability_runtime::CapabilityRuntimeError;
use syntra_lang::engine::identity::CapabilityId;
use syntra_lang::engine::{
    CapabilityInstanceState, CapabilityTransferRequest, CapabilityTransferState,
    RuntimeAuditEventKind, RuntimeCoordinator,
};

fn start_root_and_child(
    coordinator: &mut RuntimeCoordinator,
) -> (
    syntra_lang::engine::InvocationId,
    syntra_lang::engine::InvocationId,
) {
    let root = coordinator.prepare_root().expect("prepare root");
    coordinator.commit(root).expect("commit root");
    coordinator.begin_execution(root).expect("start root");
    let child = coordinator.prepare_child(root).expect("prepare child");
    coordinator.commit(child).expect("commit child");
    coordinator.begin_execution(child).expect("start child");
    (root, child)
}

#[test]
fn sl_con_run_003_public_child_consumes_only_the_capability_in_transit_to_it() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager().expect("coordinator and manager");
    let (root, child) = start_root_and_child(&mut coordinator);
    let capability = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("grant capability");
    let transfer = coordinator
        .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
        .expect("transfer to child")[0];

    assert_eq!(
        coordinator
            .capability_instance(capability)
            .expect("capability")
            .state(),
        CapabilityInstanceState::InTransit { transfer }
    );
    assert_eq!(
        coordinator
            .capability_transfer(transfer)
            .expect("transfer")
            .state(),
        CapabilityTransferState::Active
    );

    let capability_before = *coordinator.capability_instance(capability).unwrap();
    let transfer_before = *coordinator.capability_transfer(transfer).unwrap();
    let usage_before = coordinator.resource_usage();
    let ledger_version_before = coordinator.capability_ledger_version();
    let events_before = coordinator.audit_events().to_vec();

    assert!(matches!(
        coordinator.consume_capability(root, capability),
        Err(CapabilityRuntimeError::CapabilityNotOwned { .. })
    ));
    assert_eq!(
        *coordinator.capability_instance(capability).unwrap(),
        capability_before
    );
    assert_eq!(
        *coordinator.capability_transfer(transfer).unwrap(),
        transfer_before
    );
    assert_eq!(coordinator.resource_usage(), usage_before);
    assert_eq!(
        coordinator.capability_ledger_version(),
        ledger_version_before
    );
    assert_eq!(coordinator.audit_events(), events_before);

    coordinator
        .consume_capability(child, capability)
        .expect("destination child consumes its incoming capability");
    assert_eq!(
        coordinator.capability_instance(capability).unwrap().state(),
        CapabilityInstanceState::Consumed
    );
    assert_eq!(
        coordinator.capability_transfer(transfer).unwrap().state(),
        CapabilityTransferState::Consumed
    );
    let consumed = coordinator
        .audit_events()
        .last()
        .expect("consumption event");
    assert_eq!(consumed.kind(), RuntimeAuditEventKind::CapabilityConsumed);
    assert_eq!(consumed.invocation(), child);
    assert_eq!(consumed.capability(), Some(capability));
    assert_eq!(consumed.transfer(), Some(transfer));
}

#[test]
fn sl_con_run_003_public_child_return_restores_incoming_capability_to_parent() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager().expect("coordinator and manager");
    let (root, child) = start_root_and_child(&mut coordinator);
    let capability = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("grant capability");
    let transfer = coordinator
        .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
        .expect("transfer to child")[0];

    coordinator
        .return_invocation(child)
        .expect("child returns and reconciles incoming capability");

    let transfer_record = coordinator.capability_transfer(transfer).unwrap();
    assert_eq!(transfer_record.state(), CapabilityTransferState::Returned);
    assert_eq!(transfer_record.returned_at(), Some(1));
    assert_eq!(
        coordinator.capability_instance(capability).unwrap().state(),
        CapabilityInstanceState::Available
    );
    assert!(coordinator.audit_events().iter().any(|event| {
        event.kind() == RuntimeAuditEventKind::CapabilityTransferReturned
            && event.invocation() == child
            && event.capability() == Some(capability)
            && event.transfer() == Some(transfer)
    }));

    coordinator
        .consume_capability(root, capability)
        .expect("returned capability is available to its parent");
    assert_eq!(
        coordinator.capability_instance(capability).unwrap().state(),
        CapabilityInstanceState::Consumed
    );
}

#[test]
fn sl_con_run_003_public_sibling_handoff_rejection_preserves_ledger_and_audit() {
    let (mut coordinator, manager) =
        RuntimeCoordinator::new_with_host_provision_manager().expect("coordinator and manager");
    let root = coordinator.prepare_root().expect("prepare root");
    coordinator.commit(root).expect("commit root");
    coordinator.begin_execution(root).expect("start root");

    let first_child = coordinator
        .prepare_child(root)
        .expect("prepare first child");
    coordinator.commit(first_child).expect("commit first child");
    coordinator
        .begin_execution(first_child)
        .expect("start first child");

    let sibling = coordinator.prepare_child(root).expect("prepare sibling");
    coordinator.commit(sibling).expect("commit sibling");
    coordinator.begin_execution(sibling).expect("start sibling");

    let capability = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .expect("grant capability");
    let transfer = coordinator
        .transfer_batch(
            root,
            &[CapabilityTransferRequest::new(capability, first_child)],
        )
        .expect("transfer to first child")[0];

    let capability_before = *coordinator.capability_instance(capability).unwrap();
    let transfer_before = *coordinator.capability_transfer(transfer).unwrap();
    let usage_before = coordinator.resource_usage();
    let ledger_version_before = coordinator.capability_ledger_version();
    let events_before = coordinator.audit_events().to_vec();

    assert_eq!(
        coordinator.transfer_batch(
            first_child,
            &[CapabilityTransferRequest::new(capability, sibling)]
        ),
        Err(CapabilityRuntimeError::InvalidTransferRelationship {
            source: first_child,
            destination: sibling,
        })
    );

    assert_eq!(
        *coordinator.capability_instance(capability).unwrap(),
        capability_before
    );
    assert_eq!(
        *coordinator.capability_transfer(transfer).unwrap(),
        transfer_before
    );
    assert_eq!(coordinator.resource_usage(), usage_before);
    assert_eq!(
        coordinator.capability_ledger_version(),
        ledger_version_before
    );
    assert_eq!(coordinator.audit_events(), events_before);
}
