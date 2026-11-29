use syntra_lang::engine::{
    CapabilityInstanceState, CapabilityRuntimeError, HostProvisionManager, InvocationId,
    RuntimeCoordinator,
};
use syntra_lang::engine::identity::CapabilityId;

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
        coordinator.capability_instance(capability).unwrap().state(),
        CapabilityInstanceState::Available
    );
    assert_eq!(capability.ledger_id(), coordinator.capability_ledger_id());
}

#[test]
fn foreign_host_manager_is_rejected_without_mutation() {
    let (first, foreign_manager) =
        RuntimeCoordinator::new_with_host_provision_manager().unwrap();
    let (mut second, valid_manager) =
        RuntimeCoordinator::new_with_host_provision_manager().unwrap();
    let root = executing_root(&mut second);

    let first_before = first.capability_ledger_version();
    let second_before = second.capability_ledger_version();

    assert_eq!(
        second.grant_capability(&foreign_manager, root, CapabilityId::ReadFile),
        Err(CapabilityRuntimeError::InvalidProvisioningAuthority)
    );

    assert_eq!(first.capability_ledger_version(), first_before);
    assert_eq!(second.capability_ledger_version(), second_before);

    let capability = second
        .grant_capability(&valid_manager, root, CapabilityId::ReadFile)
        .unwrap();
    assert_eq!(second.capability_ledger_version(), second_before + 1);
    assert_eq!(
        second.capability_instance(capability).unwrap().state(),
        CapabilityInstanceState::Available
    );
}
