use syntra_lang::engine::identity::CapabilityId;
use syntra_lang::engine::{
    CapabilityInstanceState, CapabilityRuntimeError, CapabilityTransferRequest,
    HostProvisionManager, InvocationId, RuntimeCoordinator,
};

fn executing_root(coordinator: &mut RuntimeCoordinator) -> InvocationId {
    let root = coordinator.prepare_root().unwrap();
    coordinator.commit(root).unwrap();
    coordinator.begin_execution(root).unwrap();
    root
}

#[test]
fn host_manager_grants_capability_to_its_bound_coordinator() {
    let (mut coordinator, manager): (RuntimeCoordinator, HostProvisionManager) =
        RuntimeCoordinator::new_with_host_provision_manager().unwrap();
    let root = executing_root(&mut coordinator);
    let before = coordinator.capability_ledger_version();

    let capability = coordinator
        .grant_capability(&manager, root, CapabilityId::ReadFile)
        .unwrap();

    assert_eq!(coordinator.capability_ledger_version(), before + 1);
    assert_eq!(
        coordinator
            .capability_instance(capability)
            .copied()
            .unwrap()
            .state(),
        CapabilityInstanceState::Available
    );
    assert_eq!(capability.ledger_id(), coordinator.capability_ledger_id());
}

#[test]
fn foreign_host_manager_is_rejected_without_mutation() {
    let (first, foreign_manager) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
    let (mut second, valid_manager) =
        RuntimeCoordinator::new_with_host_provision_manager().unwrap();
    let root = executing_root(&mut second);
    let existing = second
        .grant_capability(&valid_manager, root, CapabilityId::ReadFile)
        .unwrap();
    let child = second.prepare_child(root).unwrap();
    second.commit(child).unwrap();
    second.begin_execution(child).unwrap();
    let transfer = second
        .transfer_batch(root, &[CapabilityTransferRequest::new(existing, child)])
        .unwrap()[0];
    let instance_before = second.capability_instance(existing).copied().unwrap();
    let transfer_before = second.capability_transfer(transfer).copied().unwrap();

    let first_before = first.capability_ledger_version();
    let second_before = second.capability_ledger_version();

    assert_eq!(
        second.grant_capability(&foreign_manager, root, CapabilityId::WriteFile),
        Err(CapabilityRuntimeError::InvalidProvisioningAuthority)
    );

    assert_eq!(first.capability_ledger_version(), first_before);
    assert_eq!(second.capability_ledger_version(), second_before);
    assert_eq!(
        second.capability_instance(existing).copied(),
        Some(instance_before)
    );
    assert_eq!(
        second.capability_transfer(transfer).copied(),
        Some(transfer_before)
    );

    let capability = second
        .grant_capability(&valid_manager, root, CapabilityId::WriteFile)
        .unwrap();
    assert_eq!(second.capability_ledger_version(), second_before + 1);
    assert_eq!(
        second
            .capability_instance(capability)
            .copied()
            .unwrap()
            .state(),
        CapabilityInstanceState::Available
    );
}

#[test]
fn host_manager_cannot_grant_to_non_executing_or_foreign_invocations() {
    let (mut coordinator, manager) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();

    // Establish existing state so every rejected operation can compare the
    // complete observable records, not merely the version counter.
    let executing = executing_root(&mut coordinator);
    let capability = coordinator
        .grant_capability(&manager, executing, CapabilityId::ReadFile)
        .unwrap();
    let child = coordinator.prepare_child(executing).unwrap();
    coordinator.commit(child).unwrap();
    coordinator.begin_execution(child).unwrap();
    let transfer = coordinator
        .transfer_batch(
            executing,
            &[CapabilityTransferRequest::new(capability, child)],
        )
        .unwrap()[0];
    let instance_before = coordinator
        .capability_instance(capability)
        .copied()
        .unwrap();
    let transfer_before = coordinator.capability_transfer(transfer).copied().unwrap();

    let prepared = coordinator.prepare_root().unwrap();
    let version_before_prepared = coordinator.capability_ledger_version();
    assert_eq!(
        coordinator.grant_capability(&manager, prepared, CapabilityId::ReadFile),
        Err(CapabilityRuntimeError::InvalidInvocationState(prepared))
    );
    assert_eq!(
        coordinator.capability_ledger_version(),
        version_before_prepared
    );
    assert_eq!(
        coordinator.capability_instance(capability).copied(),
        Some(instance_before)
    );
    assert_eq!(
        coordinator.capability_transfer(transfer).copied(),
        Some(transfer_before)
    );

    coordinator.commit(prepared).unwrap();
    let version_before_committed = coordinator.capability_ledger_version();
    assert_eq!(
        coordinator.grant_capability(&manager, prepared, CapabilityId::ReadFile),
        Err(CapabilityRuntimeError::InvalidInvocationState(prepared))
    );
    assert_eq!(
        coordinator.capability_ledger_version(),
        version_before_committed
    );
    assert_eq!(
        coordinator.capability_instance(capability).copied(),
        Some(instance_before)
    );
    assert_eq!(
        coordinator.capability_transfer(transfer).copied(),
        Some(transfer_before)
    );

    let (mut foreign_coordinator, foreign_manager) =
        RuntimeCoordinator::new_with_host_provision_manager().unwrap();
    let foreign_invocation = foreign_coordinator.prepare_root().unwrap();
    foreign_coordinator.commit(foreign_invocation).unwrap();
    foreign_coordinator
        .begin_execution(foreign_invocation)
        .unwrap();

    let version_before_foreign = coordinator.capability_ledger_version();
    assert_eq!(
        coordinator.grant_capability(&manager, foreign_invocation, CapabilityId::ReadFile),
        Err(CapabilityRuntimeError::InvalidInvocationState(
            foreign_invocation
        ))
    );
    assert_eq!(
        coordinator.capability_ledger_version(),
        version_before_foreign
    );
    assert_eq!(
        coordinator.capability_instance(capability).copied(),
        Some(instance_before)
    );
    assert_eq!(
        coordinator.capability_transfer(transfer).copied(),
        Some(transfer_before)
    );

    // The manager remains bound to its own coordinator; the foreign manager
    // cannot be substituted to provision into this coordinator either.
    let version_before_wrong_manager = coordinator.capability_ledger_version();
    assert_eq!(
        coordinator.grant_capability(&foreign_manager, executing, CapabilityId::ReadFile),
        Err(CapabilityRuntimeError::InvalidProvisioningAuthority)
    );
    assert_eq!(
        coordinator.capability_ledger_version(),
        version_before_wrong_manager
    );
    assert_eq!(
        coordinator.capability_instance(capability).copied(),
        Some(instance_before)
    );
    assert_eq!(
        coordinator.capability_transfer(transfer).copied(),
        Some(transfer_before)
    );
}
