//! Public-runtime conformance for the complete invocation transition matrix.

use std::fmt::Debug;

use syntra_lang::engine::{InvocationState, RuntimeCoordinator, RuntimeError};

fn assert_rejected_without_mutation<T: Debug + PartialEq>(
    coordinator: &mut RuntimeCoordinator,
    expected: RuntimeError,
    operation: impl FnOnce(&mut RuntimeCoordinator) -> Result<T, RuntimeError>,
) {
    let invocations_before = coordinator.invocations().cloned().collect::<Vec<_>>();
    let usage_before = coordinator.resource_usage();
    let events_before = coordinator.audit_events().to_vec();

    assert_eq!(operation(coordinator), Err(expected));
    assert_eq!(
        coordinator.invocations().cloned().collect::<Vec<_>>(),
        invocations_before,
        "rejected lifecycle operations must preserve every invocation record"
    );
    assert_eq!(coordinator.resource_usage(), usage_before);
    assert_eq!(coordinator.audit_events(), events_before);
}

#[test]
fn sl_con_run_001_public_transition_matrix_rejects_illegal_edges_atomically() {
    let mut coordinator = RuntimeCoordinator::new().expect("coordinator");

    let prepared = coordinator.prepare_root().expect("prepare root");
    assert_eq!(
        coordinator.invocation(prepared).unwrap().state(),
        InvocationState::Prepared
    );

    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Prepared,
            to: InvocationState::Executing,
        },
        |coordinator| coordinator.begin_execution(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Prepared,
            to: InvocationState::Returned,
        },
        |coordinator| coordinator.return_invocation(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Prepared,
            to: InvocationState::Abandoned,
        },
        |coordinator| coordinator.abandon_invocation(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::ParentNotExecuting(prepared),
        |coordinator| coordinator.prepare_child(prepared),
    );

    coordinator.commit(prepared).expect("commit root");
    assert_eq!(
        coordinator.invocation(prepared).unwrap().state(),
        InvocationState::Committed
    );

    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Committed,
            to: InvocationState::Committed,
        },
        |coordinator| coordinator.commit(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Committed,
            to: InvocationState::Returned,
        },
        |coordinator| coordinator.return_invocation(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Committed,
            to: InvocationState::Abandoned,
        },
        |coordinator| coordinator.abandon_invocation(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::ParentNotExecuting(prepared),
        |coordinator| coordinator.prepare_child(prepared),
    );

    coordinator
        .begin_execution(prepared)
        .expect("committed root begins execution");
    assert_eq!(
        coordinator.invocation(prepared).unwrap().state(),
        InvocationState::Executing
    );

    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Executing,
            to: InvocationState::Committed,
        },
        |coordinator| coordinator.commit(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Executing,
            to: InvocationState::Executing,
        },
        |coordinator| coordinator.begin_execution(prepared),
    );

    coordinator
        .return_invocation(prepared)
        .expect("executing root returns");
    assert_eq!(
        coordinator.invocation(prepared).unwrap().state(),
        InvocationState::Returned
    );

    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Returned,
            to: InvocationState::Committed,
        },
        |coordinator| coordinator.commit(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Returned,
            to: InvocationState::Executing,
        },
        |coordinator| coordinator.begin_execution(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Returned,
            to: InvocationState::Returned,
        },
        |coordinator| coordinator.return_invocation(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Returned,
            to: InvocationState::Abandoned,
        },
        |coordinator| coordinator.abandon_invocation(prepared),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::ParentNotExecuting(prepared),
        |coordinator| coordinator.prepare_child(prepared),
    );

    let abandoned = coordinator.prepare_root().expect("prepare second root");
    coordinator.commit(abandoned).expect("commit second root");
    coordinator
        .begin_execution(abandoned)
        .expect("start second root");
    coordinator
        .abandon_invocation(abandoned)
        .expect("executing root can be abandoned");
    assert_eq!(
        coordinator.invocation(abandoned).unwrap().state(),
        InvocationState::Abandoned
    );

    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Abandoned,
            to: InvocationState::Committed,
        },
        |coordinator| coordinator.commit(abandoned),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Abandoned,
            to: InvocationState::Executing,
        },
        |coordinator| coordinator.begin_execution(abandoned),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Abandoned,
            to: InvocationState::Returned,
        },
        |coordinator| coordinator.return_invocation(abandoned),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::InvalidTransition {
            from: InvocationState::Abandoned,
            to: InvocationState::Abandoned,
        },
        |coordinator| coordinator.abandon_invocation(abandoned),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::ParentNotExecuting(abandoned),
        |coordinator| coordinator.prepare_child(abandoned),
    );
}

#[test]
fn sl_con_run_001_public_parent_cannot_return_or_abandon_before_descendants_terminate() {
    let mut coordinator = RuntimeCoordinator::new().expect("coordinator");
    let root = coordinator.prepare_root().expect("prepare root");
    coordinator.commit(root).expect("commit root");
    coordinator.begin_execution(root).expect("start root");

    let child = coordinator.prepare_child(root).expect("prepare child");
    coordinator.commit(child).expect("commit child");
    coordinator.begin_execution(child).expect("start child");

    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::NonTerminalDescendant(child),
        |coordinator| coordinator.return_invocation(root),
    );
    assert_rejected_without_mutation(
        &mut coordinator,
        RuntimeError::NonTerminalDescendant(child),
        |coordinator| coordinator.abandon_invocation(root),
    );

    coordinator
        .abandon_invocation(child)
        .expect("executing child can be abandoned");
    coordinator
        .return_invocation(root)
        .expect("parent can return after descendant is terminal");

    assert_eq!(
        coordinator.invocation(child).unwrap().state(),
        InvocationState::Abandoned
    );
    assert_eq!(
        coordinator.invocation(root).unwrap().state(),
        InvocationState::Returned
    );
}
