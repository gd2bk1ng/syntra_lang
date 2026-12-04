//! Runtime audit vocabulary and typed cross-domain references.
//!
//! This module is intentionally observational. It does not mutate the runtime
//! registry or capability ledger, grant authority, authenticate a host, or prove
//! that an external-world effect occurred.
//!
//! Audit events may associate runtime identities with compiler provenance, but
//! each identity remains owned by its original authority boundary.

use super::capability_runtime::{CapabilityInstanceId, CapabilityTransferState, TransferId};
use super::identity::LedgerId;
use super::runtime::{InvocationId, InvocationState, RegistryId};
use crate::provenance::{ProvenanceContextId, ProvenanceId};

/// The runtime event vocabulary exposed by the first audit boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RuntimeAuditEventKind {
    InvocationPrepared,
    InvocationCommitted,
    InvocationStarted,
    InvocationReturned,
    InvocationAbandoned,
    CapabilityGranted,
    CapabilityTransferStarted,
    CapabilityTransferReturned,
    CapabilityTransferAbandoned,
    CapabilityConsumed,
}

/// Runtime identity binding against which an audit event can be validated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeAuditBinding {
    registry_id: RegistryId,
    ledger_id: LedgerId,
    provenance_context: Option<ProvenanceContextId>,
}

/// An immutable association between one verified Cognitive IR program and one
/// runtime coordinator boundary.
///
/// This is a binding, not an authorization credential. It carries the exact
/// provenance root already present on the Cognitive IR program while retaining
/// the runtime registry/ledger identities supplied by the coordinator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeProgramBinding {
    audit: RuntimeAuditBinding,
    provenance_root: ProvenanceId,
}

impl RuntimeProgramBinding {
    pub const fn new(
        registry_id: RegistryId,
        ledger_id: LedgerId,
        provenance_root: ProvenanceId,
    ) -> Self {
        Self {
            audit: RuntimeAuditBinding::new(
                registry_id,
                ledger_id,
                Some(provenance_root.context()),
            ),
            provenance_root,
        }
    }

    pub const fn audit_binding(self) -> RuntimeAuditBinding {
        self.audit
    }

    pub const fn provenance_root(self) -> ProvenanceId {
        self.provenance_root
    }

    /// Validate an observational event against this program/runtime binding.
    ///
    /// This establishes structural and identity-domain compatibility only. It
    /// does not prove that the referenced provenance artifact is semantically
    /// related to the event, nor that any external effect occurred.
    pub fn validate_event(self, event: RuntimeAuditEvent) -> Result<(), RuntimeAuditError> {
        event.validate_against(self.audit)?;
        if event.provenance() != Some(self.provenance_root) {
            return Err(RuntimeAuditError::ProgramProvenanceMismatch {
                expected: self.provenance_root,
                actual: event.provenance(),
            });
        }
        Ok(())
    }
}

impl RuntimeAuditBinding {
    pub const fn new(
        registry_id: RegistryId,
        ledger_id: LedgerId,
        provenance_context: Option<ProvenanceContextId>,
    ) -> Self {
        Self {
            registry_id,
            ledger_id,
            provenance_context,
        }
    }

    pub const fn registry_id(self) -> RegistryId {
        self.registry_id
    }

    pub const fn ledger_id(self) -> LedgerId {
        self.ledger_id
    }

    pub const fn provenance_context(self) -> Option<ProvenanceContextId> {
        self.provenance_context
    }
}

/// Errors produced by audit event structure, identity, or coordinator-binding validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeAuditError {
    ForeignInvocation {
        expected: RegistryId,
        actual: RegistryId,
    },
    ForeignCapability {
        expected: LedgerId,
        actual: LedgerId,
    },
    ForeignTransfer {
        expected: LedgerId,
        actual: LedgerId,
    },
    ForeignProvenance {
        expected: ProvenanceContextId,
        actual: ProvenanceContextId,
    },
    UnexpectedProvenance {
        actual: ProvenanceContextId,
    },
    InvalidEventShape {
        kind: RuntimeAuditEventKind,
    },
    ProgramBindingAlreadyConfigured,
    ProgramBindingAfterRuntimeStart,
    /// A bound coordinator event must carry the exact Cognitive IR provenance root.
    ProgramProvenanceMismatch {
        expected: ProvenanceId,
        actual: Option<ProvenanceId>,
    },
    UnknownInvocation(InvocationId),
    /// The coordinator's retained invocation registry failed structural validation.
    InvalidInvocationRegistryStructure,
    InvocationStateMismatch {
        invocation: InvocationId,
        event: RuntimeAuditEventKind,
        actual: InvocationState,
    },
    UnknownCapability(CapabilityInstanceId),
    UnknownTransfer(TransferId),
    /// A child transfer's retained parent must match its capability and handoff endpoint.
    TransferAncestryMismatch {
        child: TransferId,
        parent: TransferId,
    },
    CapabilityTransferMismatch {
        expected: CapabilityInstanceId,
        actual: CapabilityInstanceId,
    },
    TransferInvocationMismatch {
        expected: InvocationId,
        actual: InvocationId,
    },
    TransferOwnerMismatch {
        transfer: TransferId,
        invocation: InvocationId,
    },
    /// A retained transfer's source must remain an ancestor of its destination.
    InvocationAncestryMismatch {
        source: InvocationId,
        destination: InvocationId,
    },
    TransferStateMismatch {
        transfer: TransferId,
        expected: CapabilityTransferState,
        actual: CapabilityTransferState,
    },
    /// A returned child transfer must precede its returned parent in retained chronology.
    ChildReturnedAfterParent {
        child: TransferId,
        child_returned_at: u64,
        parent: TransferId,
        parent_returned_at: u64,
    },
    /// A terminal child transfer may not reference a consumed parent transfer.
    InvalidTerminalParentState {
        child: TransferId,
        parent: TransferId,
        event: RuntimeAuditEventKind,
        actual: CapabilityTransferState,
    },
    CapabilityNotConsumed(CapabilityInstanceId),
    /// A consumed-in-transit event must retain the transfer that consumption terminated.
    MissingConsumedTransferReference {
        invocation: InvocationId,
        capability: CapabilityInstanceId,
    },
    CapabilityOwnerMismatch {
        invocation: InvocationId,
        capability: CapabilityInstanceId,
    },
    CapabilityGrantOwnerMismatch {
        invocation: InvocationId,
        capability: CapabilityInstanceId,
    },
    /// The event is state-consistent but absent from this coordinator's retained log.
    UnrecordedAuditEvent,
}

/// A typed, observational reference from one runtime event to existing
/// compiler/runtime identities.
///
/// None is meaningful: the runtime must not fabricate provenance or capability
/// relationships merely because an event exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeAuditEvent {
    invocation: InvocationId,
    kind: RuntimeAuditEventKind,
    provenance: Option<ProvenanceId>,
    capability: Option<CapabilityInstanceId>,
    transfer: Option<TransferId>,
}

impl RuntimeAuditEvent {
    pub const fn new(
        invocation: InvocationId,
        kind: RuntimeAuditEventKind,
        provenance: Option<ProvenanceId>,
        capability: Option<CapabilityInstanceId>,
        transfer: Option<TransferId>,
    ) -> Self {
        Self {
            invocation,
            kind,
            provenance,
            capability,
            transfer,
        }
    }

    pub const fn invocation(self) -> InvocationId {
        self.invocation
    }

    pub const fn kind(self) -> RuntimeAuditEventKind {
        self.kind
    }

    pub const fn provenance(self) -> Option<ProvenanceId> {
        self.provenance
    }

    pub const fn capability(self) -> Option<CapabilityInstanceId> {
        self.capability
    }

    pub const fn transfer(self) -> Option<TransferId> {
        self.transfer
    }

    /// Validate the event's required and forbidden reference combinations.
    ///
    /// This checks structural consistency only; it does not establish that any
    /// referenced runtime object exists.
    pub fn validate_shape(self) -> Result<(), RuntimeAuditError> {
        let valid = match self.kind {
            RuntimeAuditEventKind::InvocationPrepared
            | RuntimeAuditEventKind::InvocationCommitted
            | RuntimeAuditEventKind::InvocationStarted
            | RuntimeAuditEventKind::InvocationReturned
            | RuntimeAuditEventKind::InvocationAbandoned => {
                self.capability.is_none() && self.transfer.is_none()
            }
            RuntimeAuditEventKind::CapabilityGranted => {
                self.capability.is_some() && self.transfer.is_none()
            }
            // A consumed capability may have been in transit. In that case,
            // retain the active transfer identity that consumption terminated.
            RuntimeAuditEventKind::CapabilityConsumed => self.capability.is_some(),
            RuntimeAuditEventKind::CapabilityTransferStarted
            | RuntimeAuditEventKind::CapabilityTransferReturned
            | RuntimeAuditEventKind::CapabilityTransferAbandoned => {
                self.capability.is_some() && self.transfer.is_some()
            }
        };

        if valid {
            Ok(())
        } else {
            Err(RuntimeAuditError::InvalidEventShape { kind: self.kind })
        }
    }

    /// Validate identity ownership without changing runtime state.
    ///
    /// This proves only that the referenced IDs belong to the supplied runtime
    /// domains and, when present, the supplied provenance context. It does not
    /// prove that an effect happened or that provenance is true/authenticated.
    pub fn validate_against(self, binding: RuntimeAuditBinding) -> Result<(), RuntimeAuditError> {
        self.validate_shape()?;

        if self.invocation.registry_id() != binding.registry_id {
            return Err(RuntimeAuditError::ForeignInvocation {
                expected: binding.registry_id,
                actual: self.invocation.registry_id(),
            });
        }

        if let Some(capability) = self.capability
            && capability.ledger_id() != binding.ledger_id
        {
            return Err(RuntimeAuditError::ForeignCapability {
                expected: binding.ledger_id,
                actual: capability.ledger_id(),
            });
        }

        if let Some(transfer) = self.transfer
            && transfer.ledger_id() != binding.ledger_id
        {
            return Err(RuntimeAuditError::ForeignTransfer {
                expected: binding.ledger_id,
                actual: transfer.ledger_id(),
            });
        }

        if let Some(provenance) = self.provenance {
            let actual = provenance.context();
            let Some(expected) = binding.provenance_context else {
                return Err(RuntimeAuditError::UnexpectedProvenance { actual });
            };
            if actual != expected {
                return Err(RuntimeAuditError::ForeignProvenance { expected, actual });
            }
        }

        Ok(())
    }
}

/// Read-only collection of runtime audit events emitted by the coordinator.
///
/// The log records successful lifecycle observations in execution order. It is
/// deliberately not an authority mechanism and does not prove external effects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuntimeAuditLog {
    events: Vec<RuntimeAuditEvent>,
}

impl RuntimeAuditLog {
    pub const fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn events(&self) -> &[RuntimeAuditEvent] {
        &self.events
    }

    pub const fn len(&self) -> usize {
        self.events.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub(crate) fn record(&mut self, event: RuntimeAuditEvent) {
        self.events.push(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CapabilityId;
    use crate::engine::{CapabilityTransferRequest, RuntimeCoordinator};

    #[test]
    fn program_binding_preserves_cognitive_ir_provenance_root() {
        let verified =
            crate::compile_source("intent release { goal deploy { description \"ship\" } }")
                .expect("source should verify");
        let semantic = crate::SemanticProgram::from_verified(&verified);
        let program = crate::CognitiveIrProgram::from_semantic(semantic);
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();

        let binding = coordinator.bind_cognitive_ir(&program).unwrap();

        assert_eq!(binding.provenance_root(), program.provenance().node().id());
        assert_eq!(
            binding.audit_binding().provenance_context(),
            Some(program.provenance().node().id().context())
        );

        let invocation = coordinator.prepare_root().unwrap();
        let prepared = coordinator.audit_events()[0];
        assert_eq!(prepared.kind(), RuntimeAuditEventKind::InvocationPrepared);
        assert_eq!(
            prepared.provenance(),
            Some(program.provenance().node().id())
        );
        assert_eq!(binding.validate_event(prepared), Ok(()));

        coordinator.commit(invocation).unwrap();
        coordinator.begin_execution(invocation).unwrap();
        let capability = coordinator
            .grant_capability(&manager, invocation, CapabilityId::ReadFile)
            .unwrap();
        assert!(
            coordinator
                .audit_events()
                .iter()
                .all(|event| { event.provenance() == Some(program.provenance().node().id()) })
        );
        assert_eq!(
            coordinator.audit_events().last().unwrap().capability(),
            Some(capability)
        );
    }

    #[test]
    fn unbound_coordinator_keeps_provenance_absent_on_emitted_events() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let invocation = coordinator.prepare_root().unwrap();
        coordinator.commit(invocation).unwrap();
        coordinator.begin_execution(invocation).unwrap();
        coordinator
            .grant_capability(&manager, invocation, CapabilityId::ReadFile)
            .unwrap();

        assert!(
            coordinator
                .audit_events()
                .iter()
                .all(|event| event.provenance().is_none())
        );
    }

    #[test]
    fn coordinator_program_binding_is_single_and_must_precede_invocations() {
        let verified =
            crate::compile_source("intent release { goal deploy { description \"ship\" } }")
                .expect("source should verify");
        let semantic = crate::SemanticProgram::from_verified(&verified);
        let program = crate::CognitiveIrProgram::from_semantic(semantic);

        let (mut fresh, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        fresh.bind_cognitive_ir(&program).unwrap();
        let before_rebind = fresh.audit_events().to_vec();
        assert_eq!(
            fresh.bind_cognitive_ir(&program),
            Err(RuntimeAuditError::ProgramBindingAlreadyConfigured)
        );
        assert_eq!(fresh.audit_events(), before_rebind.as_slice());

        let (mut started, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        started.prepare_root().unwrap();
        let before_late_bind = started.audit_events().to_vec();
        assert_eq!(
            started.bind_cognitive_ir(&program),
            Err(RuntimeAuditError::ProgramBindingAfterRuntimeStart)
        );
        assert_eq!(started.audit_events(), before_late_bind.as_slice());
    }

    #[test]
    fn program_binding_rejects_event_from_another_provenance_context() {
        let verified =
            crate::compile_source("intent release { goal deploy { description \"ship\" } }")
                .expect("source should verify");
        let semantic = crate::SemanticProgram::from_verified(&verified);
        let program = crate::CognitiveIrProgram::from_semantic(semantic);
        let (mut coordinator, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();

        let binding = coordinator.bind_cognitive_ir(&program).unwrap();
        let invocation = coordinator.prepare_root().unwrap();
        let foreign = ProvenanceId::new(
            ProvenanceContextId::new(program.provenance().node().id().context().value() + 10_000),
            1,
        );
        let event = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationStarted,
            Some(foreign),
            None,
            None,
        );

        assert!(matches!(
            binding.validate_event(event),
            Err(RuntimeAuditError::ForeignProvenance { .. })
        ));
    }

    #[test]
    fn program_binding_rejects_different_provenance_id_in_same_context() {
        let verified =
            crate::compile_source("intent release { goal deploy { description \"ship\" } }")
                .expect("source should verify");
        let semantic = crate::SemanticProgram::from_verified(&verified);
        let program = crate::CognitiveIrProgram::from_semantic(semantic);
        let (mut coordinator, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let binding = coordinator.bind_cognitive_ir(&program).unwrap();
        let root = binding.provenance_root();
        let invocation = coordinator.prepare_root().unwrap();
        let same_context_different_id = ProvenanceId::new(root.context(), root.local() + 1);

        for actual in [Some(same_context_different_id), None] {
            let event = RuntimeAuditEvent::new(
                invocation,
                RuntimeAuditEventKind::InvocationPrepared,
                actual,
                None,
                None,
            );
            assert_eq!(
                binding.validate_event(event),
                Err(RuntimeAuditError::ProgramProvenanceMismatch {
                    expected: root,
                    actual,
                })
            );
        }
    }

    #[test]
    fn audit_event_accepts_matching_runtime_and_provenance_domains() {
        let (mut coordinator, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let invocation = coordinator.prepare_root().unwrap();
        let provenance = ProvenanceId::new(ProvenanceContextId::new(7), 1);
        let event = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationPrepared,
            Some(provenance),
            None,
            None,
        );
        let binding = RuntimeAuditBinding::new(
            coordinator.registry_id(),
            coordinator.capability_ledger_id(),
            Some(provenance.context()),
        );

        assert_eq!(event.validate_against(binding), Ok(()));
    }

    #[test]
    fn audit_event_rejects_foreign_invocation_without_mutation() {
        let (first, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let (mut second, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let invocation = second.prepare_root().unwrap();
        let binding =
            RuntimeAuditBinding::new(first.registry_id(), first.capability_ledger_id(), None);
        let event = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationPrepared,
            None,
            None,
            None,
        );

        assert!(matches!(
            event.validate_against(binding),
            Err(RuntimeAuditError::ForeignInvocation { .. })
        ));
    }

    #[test]
    fn audit_event_rejects_foreign_provenance_context() {
        let (mut coordinator, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let invocation = coordinator.prepare_root().unwrap();
        let provenance = ProvenanceId::new(ProvenanceContextId::new(2), 1);
        let binding = RuntimeAuditBinding::new(
            coordinator.registry_id(),
            coordinator.capability_ledger_id(),
            Some(ProvenanceContextId::new(1)),
        );
        let event = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationStarted,
            Some(provenance),
            None,
            None,
        );

        assert!(matches!(
            event.validate_against(binding),
            Err(RuntimeAuditError::ForeignProvenance { .. })
        ));
    }

    #[test]
    fn audit_event_rejects_foreign_capability_and_transfer_ledgers() {
        let (mut first, first_manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let (mut second, second_manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();

        let first_invocation = first.prepare_root().unwrap();
        first.commit(first_invocation).unwrap();
        first.begin_execution(first_invocation).unwrap();
        let foreign_capability = first
            .grant_capability(&first_manager, first_invocation, CapabilityId::ReadFile)
            .unwrap();

        let first_child = first.prepare_child(first_invocation).unwrap();
        first.commit(first_child).unwrap();
        first.begin_execution(first_child).unwrap();
        let foreign_transfer = first
            .transfer_batch(
                first_invocation,
                &[CapabilityTransferRequest::new(
                    foreign_capability,
                    first_child,
                )],
            )
            .unwrap()[0];

        let invocation = second.prepare_root().unwrap();
        second.commit(invocation).unwrap();
        second.begin_execution(invocation).unwrap();

        let binding =
            RuntimeAuditBinding::new(second.registry_id(), second.capability_ledger_id(), None);

        let foreign_capability_event = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::CapabilityGranted,
            None,
            Some(foreign_capability),
            None,
        );
        assert!(matches!(
            foreign_capability_event.validate_against(binding),
            Err(RuntimeAuditError::ForeignCapability { .. })
        ));

        let local_capability = second
            .grant_capability(&second_manager, invocation, CapabilityId::ReadFile)
            .unwrap();

        let foreign_transfer_event = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::CapabilityTransferStarted,
            None,
            Some(local_capability),
            Some(foreign_transfer),
        );
        assert!(matches!(
            foreign_transfer_event.validate_against(binding),
            Err(RuntimeAuditError::ForeignTransfer { .. })
        ));
        assert_eq!(
            second.capability_instance(local_capability).unwrap().id(),
            local_capability
        );
    }

    #[test]
    fn provenance_is_rejected_when_binding_has_no_provenance_context() {
        let (mut coordinator, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let invocation = coordinator.prepare_root().unwrap();
        let provenance = ProvenanceId::new(ProvenanceContextId::new(17), 1);
        let event = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationPrepared,
            Some(provenance),
            None,
            None,
        );
        let binding = RuntimeAuditBinding::new(
            coordinator.registry_id(),
            coordinator.capability_ledger_id(),
            None,
        );

        assert_eq!(
            event.validate_against(binding),
            Err(RuntimeAuditError::UnexpectedProvenance {
                actual: provenance.context(),
            })
        );
    }

    #[test]
    fn audit_event_shape_requires_kind_specific_references() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let invocation = coordinator.prepare_root().unwrap();
        coordinator.commit(invocation).unwrap();
        coordinator.begin_execution(invocation).unwrap();
        let capability = coordinator
            .grant_capability(&manager, invocation, CapabilityId::ReadFile)
            .unwrap();
        let root = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationPrepared,
            None,
            Some(capability),
            None,
        );
        assert!(matches!(
            root.validate_shape(),
            Err(RuntimeAuditError::InvalidEventShape {
                kind: RuntimeAuditEventKind::InvocationPrepared,
            })
        ));
        let missing_transfer = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::CapabilityTransferStarted,
            None,
            Some(capability),
            None,
        );
        assert!(matches!(
            missing_transfer.validate_shape(),
            Err(RuntimeAuditError::InvalidEventShape {
                kind: RuntimeAuditEventKind::CapabilityTransferStarted,
            })
        ));

        let child = coordinator.prepare_child(invocation).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let transfer = coordinator
            .transfer_batch(
                invocation,
                &[CapabilityTransferRequest::new(capability, child)],
            )
            .unwrap()[0];
        let consumed_in_transit = RuntimeAuditEvent::new(
            child,
            RuntimeAuditEventKind::CapabilityConsumed,
            None,
            Some(capability),
            Some(transfer),
        );
        assert_eq!(consumed_in_transit.validate_shape(), Ok(()));
    }

    #[test]
    fn audit_validation_is_observational_under_foreign_runtime_references() {
        let (mut first, first_manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let (mut second, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();

        let first_root = first.prepare_root().unwrap();
        first.commit(first_root).unwrap();
        first.begin_execution(first_root).unwrap();
        let foreign_capability = first
            .grant_capability(&first_manager, first_root, CapabilityId::ReadFile)
            .unwrap();

        let second_root = second.prepare_root().unwrap();
        second.commit(second_root).unwrap();
        second.begin_execution(second_root).unwrap();

        let binding =
            RuntimeAuditBinding::new(second.registry_id(), second.capability_ledger_id(), None);
        let event = RuntimeAuditEvent::new(
            second_root,
            RuntimeAuditEventKind::CapabilityGranted,
            None,
            Some(foreign_capability),
            None,
        );
        let before = second.audit_events().to_vec();

        assert!(matches!(
            event.validate_against(binding),
            Err(RuntimeAuditError::ForeignCapability { .. })
        ));
        assert_eq!(second.audit_events(), before.as_slice());
        assert_eq!(
            second.capability_ledger_version(),
            0,
            "audit validation must not mutate the capability ledger"
        );
    }

    #[test]
    fn failed_invocation_transitions_do_not_append_audit_events() {
        let (mut coordinator, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();

        let root = coordinator.prepare_root().unwrap();
        assert_eq!(coordinator.audit_events().len(), 1);

        assert!(matches!(
            coordinator.begin_execution(root),
            Err(crate::engine::RuntimeError::InvalidTransition { .. })
        ));
        assert_eq!(coordinator.audit_events().len(), 1);

        coordinator.commit(root).unwrap();
        coordinator.begin_execution(root).unwrap();
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let before_failed_termination = coordinator.audit_events().len();

        assert!(matches!(
            coordinator.return_invocation(root),
            Err(crate::engine::RuntimeError::NonTerminalDescendant(_))
        ));
        assert_eq!(coordinator.audit_events().len(), before_failed_termination);

        assert!(matches!(
            coordinator.abandon_invocation(root),
            Err(crate::engine::RuntimeError::NonTerminalDescendant(_))
        ));
        assert_eq!(coordinator.audit_events().len(), before_failed_termination);
    }
}
