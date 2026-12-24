//! Invocation registry and coordinator boundary for the runtime engine.
//!
//! The registry owns invocation identities and lifecycle state. Mutation is
//! deliberately private: callers interact through RuntimeCoordinator, which
//! holds the unforgeable coordinator privilege token.

use std::collections::BTreeMap;

use super::audit::{
    RuntimeAuditError, RuntimeAuditEvent, RuntimeAuditEventKind, RuntimeAuditLog,
    RuntimeProgramBinding,
};
use super::capability_runtime::{
    CapabilityAbandonmentPlan, CapabilityInstanceId, CapabilityInstanceState, CapabilityLedger,
    CapabilityRuntimeError, CapabilityTerminationPlan, CapabilityTransferRecord,
    CapabilityTransferRequest, CapabilityTransferState,
};
use super::identity::{CapabilityOwnerId, LedgerId};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_REGISTRY_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegistryId(u64);

impl RegistryId {
    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InvocationId {
    registry: RegistryId,
    sequence: u64,
}

impl InvocationId {
    #[cfg(test)]
    pub(crate) const fn new_for_test(sequence: u64) -> Self {
        Self {
            registry: RegistryId(0),
            sequence,
        }
    }

    /// Return the registry-qualified sequence number.
    pub const fn value(self) -> u64 {
        self.sequence
    }

    /// Return the registry that minted this invocation identity.
    pub const fn registry_id(self) -> RegistryId {
        self.registry
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvocationState {
    Prepared,
    Committed,
    Executing,
    Returned,
    Abandoned,
}

/// Host-configured lifetime limits for records retained by one runtime coordinator.
///
/// Limits are deliberately finite. Reaching one rejects new work before the
/// corresponding registry, ledger, or audit state is mutated. Historical
/// records are never pruned automatically.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeResourceLimits {
    max_invocations: usize,
    max_capability_instances: usize,
    max_capability_transfers: usize,
    max_audit_events: usize,
}

impl RuntimeResourceLimits {
    /// Create explicit lifetime limits.
    ///
    /// Invocation and audit limits must be nonzero because every accepted
    /// invocation requires retained records and lifecycle audit events.
    /// Zero capability-instance or transfer limits are valid and disable
    /// grants or handoffs respectively.
    pub fn new(
        max_invocations: usize,
        max_capability_instances: usize,
        max_capability_transfers: usize,
        max_audit_events: usize,
    ) -> Result<Self, RuntimeError> {
        if max_invocations == 0 || max_audit_events == 0 {
            return Err(RuntimeError::InvalidResourceLimits);
        }
        Ok(Self {
            max_invocations,
            max_capability_instances,
            max_capability_transfers,
            max_audit_events,
        })
    }

    pub const fn max_invocations(self) -> usize {
        self.max_invocations
    }
    pub const fn max_capability_instances(self) -> usize {
        self.max_capability_instances
    }
    pub const fn max_capability_transfers(self) -> usize {
        self.max_capability_transfers
    }
    pub const fn max_audit_events(self) -> usize {
        self.max_audit_events
    }
}

impl Default for RuntimeResourceLimits {
    fn default() -> Self {
        Self {
            max_invocations: 4_096,
            max_capability_instances: 4_096,
            max_capability_transfers: 16_384,
            max_audit_events: 65_536,
        }
    }
}

/// Snapshot of retained and reserved runtime resources.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeResourceUsage {
    invocation_records: usize,
    capability_instances: usize,
    capability_transfers: usize,
    audit_events: usize,
    reserved_audit_events: usize,
}

impl RuntimeResourceUsage {
    pub const fn invocation_records(self) -> usize {
        self.invocation_records
    }
    pub const fn capability_instances(self) -> usize {
        self.capability_instances
    }
    pub const fn capability_transfers(self) -> usize {
        self.capability_transfers
    }
    pub const fn audit_events(self) -> usize {
        self.audit_events
    }
    pub const fn reserved_audit_events(self) -> usize {
        self.reserved_audit_events
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeError {
    InvalidResourceLimits,
    InvocationLimitReached {
        limit: usize,
    },
    AuditEventCapacityExhausted {
        limit: usize,
    },
    RegistryIdExhausted,
    LedgerIdExhausted,
    InvocationIdExhausted,
    RegistryVersionExhausted,
    OwnerIdExhausted,
    UnknownInvocation(InvocationId),
    ForeignInvocation {
        expected_registry: RegistryId,
        actual_registry: RegistryId,
    },
    InvalidTransition {
        from: InvocationState,
        to: InvocationState,
    },
    ParentNotExecuting(InvocationId),
    ParentIdNotLessThanChild {
        parent: InvocationId,
        child: InvocationId,
    },
    NonTerminalDescendant(InvocationId),
    RegistryInvariantViolation,
    Capability(CapabilityRuntimeError),
    StaleTerminationPlan {
        expected_registry_version: u64,
        actual_registry_version: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeInvocationRecord {
    id: InvocationId,
    parent: Option<InvocationId>,
    owner: CapabilityOwnerId,
    state: InvocationState,
}

impl RuntimeInvocationRecord {
    pub const fn id(&self) -> InvocationId {
        self.id
    }
    pub const fn parent(&self) -> Option<InvocationId> {
        self.parent
    }
    pub const fn owner(&self) -> CapabilityOwnerId {
        self.owner
    }
    pub const fn state(&self) -> InvocationState {
        self.state
    }
}

#[derive(Debug)]
struct CoordinatorPrivilegeToken {
    _private: (),
}

impl CoordinatorPrivilegeToken {
    fn new() -> Self {
        Self { _private: () }
    }
}

#[derive(Debug)]
struct RuntimeInvocationRegistry {
    id: RegistryId,
    next_invocation_id: Option<u64>,
    version: u64,
    max_invocations: usize,
    records: BTreeMap<InvocationId, RuntimeInvocationRecord>,
}

impl RuntimeInvocationRegistry {
    fn new(max_invocations: usize) -> Result<Self, RuntimeError> {
        let mut next = NEXT_REGISTRY_ID.load(Ordering::Relaxed);
        let id = loop {
            let following = next
                .checked_add(1)
                .ok_or(RuntimeError::RegistryIdExhausted)?;
            match NEXT_REGISTRY_ID.compare_exchange_weak(
                next,
                following,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break next,
                Err(actual) => next = actual,
            }
        };
        Ok(Self {
            id: RegistryId(id),
            next_invocation_id: Some(1),
            version: 0,
            max_invocations,
            records: BTreeMap::new(),
        })
    }

    fn allocate_id(&mut self) -> Result<InvocationId, RuntimeError> {
        let value = self
            .next_invocation_id
            .ok_or(RuntimeError::InvocationIdExhausted)?;
        // Preserve the full u64 identity space: None means the maximum ID was
        // already issued and no further invocation can be allocated.
        self.next_invocation_id = value.checked_add(1);
        Ok(InvocationId {
            registry: self.id,
            sequence: value,
        })
    }

    fn prepare(
        &mut self,
        _authority: &CoordinatorPrivilegeToken,
        parent: Option<InvocationId>,
        owner: CapabilityOwnerId,
    ) -> Result<InvocationId, RuntimeError> {
        self.validate_structure()?;
        if self.records.len() >= self.max_invocations {
            return Err(RuntimeError::InvocationLimitReached {
                limit: self.max_invocations,
            });
        }
        let next_version = self
            .version
            .checked_add(1)
            .ok_or(RuntimeError::RegistryVersionExhausted)?;
        if let Some(parent_id) = parent {
            if parent_id.registry != self.id {
                return Err(RuntimeError::ForeignInvocation {
                    expected_registry: self.id,
                    actual_registry: parent_id.registry,
                });
            }
            let parent_record = self
                .records
                .get(&parent_id)
                .ok_or(RuntimeError::UnknownInvocation(parent_id))?;
            if parent_record.state != InvocationState::Executing {
                return Err(RuntimeError::ParentNotExecuting(parent_id));
            }
        }

        let id = self.allocate_id()?;
        if let Some(parent_id) = parent.filter(|parent_id| *parent_id >= id) {
            return Err(RuntimeError::ParentIdNotLessThanChild {
                parent: parent_id,
                child: id,
            });
        }

        self.records.insert(
            id,
            RuntimeInvocationRecord {
                id,
                parent,
                owner,
                state: InvocationState::Prepared,
            },
        );
        self.version = next_version;
        Ok(id)
    }

    fn transition(
        &mut self,
        _authority: &CoordinatorPrivilegeToken,
        id: InvocationId,
        to: InvocationState,
    ) -> Result<(), RuntimeError> {
        self.validate_structure()?;
        if id.registry != self.id {
            return Err(RuntimeError::ForeignInvocation {
                expected_registry: self.id,
                actual_registry: id.registry,
            });
        }
        let record = self
            .records
            .get(&id)
            .ok_or(RuntimeError::UnknownInvocation(id))?;
        let from = record.state;
        let legal = matches!(
            (from, to),
            (InvocationState::Prepared, InvocationState::Committed)
                | (InvocationState::Committed, InvocationState::Executing)
                | (InvocationState::Executing, InvocationState::Returned)
                | (InvocationState::Executing, InvocationState::Abandoned)
        );
        if !legal {
            return Err(RuntimeError::InvalidTransition { from, to });
        }

        if let Some(descendant) = self
            .first_nonterminal_descendant(id)
            .filter(|_| matches!(to, InvocationState::Returned | InvocationState::Abandoned))
        {
            return Err(RuntimeError::NonTerminalDescendant(descendant));
        }
        let next_version = self
            .version
            .checked_add(1)
            .ok_or(RuntimeError::RegistryVersionExhausted)?;

        let Some(record) = self.records.get_mut(&id) else {
            return Err(RuntimeError::UnknownInvocation(id));
        };
        record.state = to;
        self.version = next_version;
        Ok(())
    }

    /// Check the registry's complete parent graph before any lifecycle mutation.
    /// Public APIs maintain these invariants; the full scan also makes future
    /// staged/replacement-state integration fail closed on malformed ancestry.
    fn validate_structure(&self) -> Result<(), RuntimeError> {
        for (key, record) in &self.records {
            if *key != record.id || key.registry != self.id || record.id.registry != self.id {
                return Err(RuntimeError::RegistryInvariantViolation);
            }

            let mut visited = std::collections::BTreeSet::new();
            visited.insert(record.id);
            let mut cursor = record.parent;
            while let Some(parent_id) = cursor {
                if parent_id.registry != self.id
                    || parent_id >= record.id
                    || !visited.insert(parent_id)
                {
                    return Err(RuntimeError::RegistryInvariantViolation);
                }
                let Some(parent) = self.records.get(&parent_id) else {
                    return Err(RuntimeError::RegistryInvariantViolation);
                };
                let parent_terminal = matches!(
                    parent.state,
                    InvocationState::Returned | InvocationState::Abandoned
                );
                let record_terminal = matches!(
                    record.state,
                    InvocationState::Returned | InvocationState::Abandoned
                );
                if (parent.state != InvocationState::Executing && !parent_terminal)
                    || (parent_terminal && !record_terminal)
                {
                    return Err(RuntimeError::RegistryInvariantViolation);
                }
                cursor = parent.parent;
            }
        }
        Ok(())
    }

    fn first_nonterminal_descendant(&self, ancestor: InvocationId) -> Option<InvocationId> {
        self.records.values().find_map(|candidate| {
            if candidate.state == InvocationState::Returned
                || candidate.state == InvocationState::Abandoned
            {
                return None;
            }
            let mut cursor = candidate.parent;
            while let Some(parent) = cursor {
                if parent == ancestor {
                    return Some(candidate.id);
                }
                cursor = self.records.get(&parent).and_then(|record| record.parent);
            }
            None
        })
    }

    /// Return whether the first invocation is the same as, or an ancestor of,
    /// the second invocation in this registry's invocation tree.
    fn is_ancestor_or_self(&self, ancestor: InvocationId, descendant: InvocationId) -> bool {
        if ancestor.registry != self.id || descendant.registry != self.id {
            return false;
        }

        let mut visited = std::collections::BTreeSet::new();
        let mut cursor = Some(descendant);
        while let Some(current) = cursor {
            if !visited.insert(current) {
                return false;
            }
            if current == ancestor {
                return true;
            }
            cursor = self.records.get(&current).and_then(|record| record.parent);
        }
        false
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeTerminationPlan {
    registry_version: u64,
    invocation: InvocationId,
    registry_snapshot: BTreeMap<InvocationId, RuntimeInvocationRecord>,
    capability: CapabilityTerminationPlan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeAbandonmentPlan {
    registry_version: u64,
    invocation: InvocationId,
    registry_snapshot: BTreeMap<InvocationId, RuntimeInvocationRecord>,
    capability: CapabilityAbandonmentPlan,
}

/// Sole public authority for creating invocations and advancing their lifecycle.
#[derive(Debug)]
pub struct RuntimeCoordinator {
    registry: RuntimeInvocationRegistry,
    authority: CoordinatorPrivilegeToken,
    capability_ledger: CapabilityLedger,
    audit_log: RuntimeAuditLog,
    resource_limits: RuntimeResourceLimits,
    program_binding: Option<RuntimeProgramBinding>,
}

/// Host-held authority to provision capability instances into exactly one
/// runtime coordinator.
///
/// This token is intentionally non-cloneable and has no public constructor.
/// Keep it within the trusted host boundary; do not pass it to untrusted agents.
#[must_use = "the host provisioning manager is required to grant runtime capabilities"]
#[derive(Debug)]
pub struct HostProvisionManager {
    registry_id: RegistryId,
    ledger_id: LedgerId,
}

impl RuntimeCoordinator {
    /// Construct a coordinator with conservative finite default retention limits.
    pub fn new() -> Result<Self, RuntimeError> {
        Self::new_with_limits(RuntimeResourceLimits::default())
    }

    /// Construct a coordinator with explicit host-owned lifetime limits.
    pub fn new_with_limits(limits: RuntimeResourceLimits) -> Result<Self, RuntimeError> {
        let ledger_id = LedgerId::mint().ok_or(RuntimeError::LedgerIdExhausted)?;
        Ok(Self {
            registry: RuntimeInvocationRegistry::new(limits.max_invocations)?,
            authority: CoordinatorPrivilegeToken::new(),
            capability_ledger: CapabilityLedger::new_with_limits(
                ledger_id,
                limits.max_capability_instances,
                limits.max_capability_transfers,
            ),
            audit_log: RuntimeAuditLog::new(),
            resource_limits: limits,
            program_binding: None,
        })
    }

    /// Create a coordinator together with the host-only authority required to
    /// provision capability instances into it, using finite default limits.
    pub fn new_with_host_provision_manager() -> Result<(Self, HostProvisionManager), RuntimeError> {
        Self::new_with_host_provision_manager_and_limits(RuntimeResourceLimits::default())
    }

    /// Create a coordinator and host provisioning authority with explicit limits.
    pub fn new_with_host_provision_manager_and_limits(
        limits: RuntimeResourceLimits,
    ) -> Result<(Self, HostProvisionManager), RuntimeError> {
        let coordinator = Self::new_with_limits(limits)?;
        let manager = HostProvisionManager {
            registry_id: coordinator.registry_id(),
            ledger_id: coordinator.capability_ledger_id(),
        };
        Ok((coordinator, manager))
    }

    pub const fn resource_limits(&self) -> RuntimeResourceLimits {
        self.resource_limits
    }

    /// Return current retained-record counts and audit capacity reserved for
    /// lifecycle completion and active capability transfers.
    pub fn resource_usage(&self) -> RuntimeResourceUsage {
        RuntimeResourceUsage {
            invocation_records: self.registry.records.len(),
            capability_instances: self.capability_ledger.instances().count(),
            capability_transfers: self.capability_ledger.transfers().count(),
            audit_events: self.audit_log.len(),
            reserved_audit_events: self.reserved_audit_event_count(),
        }
    }

    fn reserved_audit_event_count(&self) -> usize {
        let lifecycle = self
            .registry
            .records
            .values()
            .map(|record| match record.state {
                InvocationState::Prepared => 3,
                InvocationState::Committed => 2,
                InvocationState::Executing => 1,
                InvocationState::Returned | InvocationState::Abandoned => 0,
            })
            .sum::<usize>();
        let transfers = self
            .capability_ledger
            .transfers()
            .filter(|record| record.state() == CapabilityTransferState::Active)
            .count();
        lifecycle + transfers
    }

    fn ensure_audit_capacity(&self, additional: usize) -> Result<(), RuntimeError> {
        let limit = self.resource_limits.max_audit_events;
        let occupied = self
            .audit_log
            .len()
            .checked_add(self.reserved_audit_event_count())
            .and_then(|count| count.checked_add(additional))
            .ok_or(RuntimeError::AuditEventCapacityExhausted { limit })?;
        if occupied > limit {
            return Err(RuntimeError::AuditEventCapacityExhausted { limit });
        }
        Ok(())
    }

    pub const fn registry_id(&self) -> RegistryId {
        self.registry.id
    }

    pub const fn capability_ledger_id(&self) -> LedgerId {
        self.capability_ledger.ledger_id()
    }

    /// Return the immutable runtime lifecycle audit observations emitted by this coordinator.
    pub fn audit_events(&self) -> &[RuntimeAuditEvent] {
        self.audit_log.events()
    }

    /// Validate an audit event against this coordinator's retained runtime records.
    ///
    /// This is a read-only, state-backed consistency check. It verifies that
    /// referenced objects exist and that event-specific transfer relationships
    /// agree with the retained records. It does not authenticate provenance,
    /// reconstruct overwritten historical ownership, or prove external effects.
    pub fn validate_audit_event_state(
        &self,
        event: RuntimeAuditEvent,
    ) -> Result<(), RuntimeAuditError> {
        self.registry
            .validate_structure()
            .map_err(|_| RuntimeAuditError::InvalidInvocationRegistryStructure)?;

        if let Some(binding) = self.program_binding {
            binding.validate_event(event)?;
        } else {
            event.validate_against(super::audit::RuntimeAuditBinding::new(
                self.registry_id(),
                self.capability_ledger_id(),
                None,
            ))?;
        }

        let invocation = self
            .registry
            .records
            .get(&event.invocation())
            .ok_or(RuntimeAuditError::UnknownInvocation(event.invocation()))?;

        // Lifecycle events describe a monotonic invocation history. Current
        // state can therefore rule out events that could not have occurred,
        // while still accepting valid historical prefix events after later
        // transitions.
        let lifecycle_state_matches =
            audit_event_matches_invocation_state(event.kind(), invocation.state());
        if !lifecycle_state_matches {
            return Err(RuntimeAuditError::InvocationStateMismatch {
                invocation: event.invocation(),
                event: event.kind(),
                actual: invocation.state(),
            });
        }

        let Some(capability_id) = event.capability() else {
            return Ok(());
        };
        let capability = self
            .capability_ledger
            .instance(capability_id)
            .ok_or(RuntimeAuditError::UnknownCapability(capability_id))?;

        match event.kind() {
            RuntimeAuditEventKind::CapabilityGranted => {
                // The earliest transfer for this capability preserves its
                // original grant owner even after later transfers or returns.
                let first_transfer = self
                    .capability_ledger
                    .transfers()
                    .filter(|transfer| transfer.capability() == capability_id)
                    .min_by_key(|transfer| transfer.id());
                if let Some(transfer) = first_transfer {
                    self.validate_transfer_owner_bindings(*transfer)?;
                }
                let grant_owner = first_transfer
                    .map(|transfer| transfer.source_owner())
                    .unwrap_or_else(|| capability.owner());
                let grant_invocation_matches = first_transfer
                    .is_none_or(|transfer| transfer.source_invocation() == event.invocation());

                if invocation.owner() != grant_owner || !grant_invocation_matches {
                    Err(RuntimeAuditError::CapabilityGrantOwnerMismatch {
                        invocation: event.invocation(),
                        capability: capability_id,
                    })
                } else {
                    Ok(())
                }
            }
            RuntimeAuditEventKind::CapabilityConsumed => {
                if capability.state() != CapabilityInstanceState::Consumed {
                    return Err(RuntimeAuditError::CapabilityNotConsumed(capability_id));
                }
                if capability.owner() != invocation.owner() {
                    return Err(RuntimeAuditError::CapabilityOwnerMismatch {
                        invocation: event.invocation(),
                        capability: capability_id,
                    });
                }
                let has_consumed_transfer_for_invocation =
                    self.capability_ledger.transfers().any(|transfer| {
                        transfer.capability() == capability_id
                            && transfer.destination_invocation() == event.invocation()
                            && transfer.state() == CapabilityTransferState::Consumed
                    });
                if event.transfer().is_none() && has_consumed_transfer_for_invocation {
                    return Err(RuntimeAuditError::MissingConsumedTransferReference {
                        invocation: event.invocation(),
                        capability: capability_id,
                    });
                }
                if let Some(transfer_id) = event.transfer() {
                    let transfer = self
                        .capability_ledger
                        .transfer(transfer_id)
                        .ok_or(RuntimeAuditError::UnknownTransfer(transfer_id))?;
                    if transfer.capability() != capability_id {
                        return Err(RuntimeAuditError::CapabilityTransferMismatch {
                            expected: capability_id,
                            actual: transfer.capability(),
                        });
                    }
                    self.validate_transfer_owner_bindings(*transfer)?;
                    self.validate_transfer_invocation_ancestry(*transfer, event.kind())?;
                    if transfer.destination_invocation() != event.invocation() {
                        return Err(RuntimeAuditError::TransferInvocationMismatch {
                            expected: event.invocation(),
                            actual: transfer.destination_invocation(),
                        });
                    }
                    if let Some(parent_transfer) = transfer.parent_transfer() {
                        let parent = self
                            .capability_ledger
                            .transfer(parent_transfer)
                            .ok_or(RuntimeAuditError::UnknownTransfer(parent_transfer))?;
                        if parent.capability() != transfer.capability()
                            || parent.destination_invocation() != transfer.source_invocation()
                            || parent.destination_owner() != transfer.source_owner()
                        {
                            return Err(RuntimeAuditError::TransferAncestryMismatch {
                                child: transfer_id,
                                parent: parent_transfer,
                            });
                        }
                        self.validate_transfer_owner_bindings(*parent)?;
                        if matches!(
                            parent.state(),
                            CapabilityTransferState::Returned | CapabilityTransferState::Abandoned
                        ) {
                            return Err(RuntimeAuditError::InvalidTerminalParentState {
                                child: transfer_id,
                                parent: parent_transfer,
                                event: event.kind(),
                                actual: parent.state(),
                            });
                        }
                    }
                    if transfer.state() != CapabilityTransferState::Consumed {
                        return Err(RuntimeAuditError::TransferStateMismatch {
                            transfer: transfer_id,
                            expected: CapabilityTransferState::Consumed,
                            actual: transfer.state(),
                        });
                    }
                }
                Ok(())
            }
            RuntimeAuditEventKind::CapabilityTransferStarted
            | RuntimeAuditEventKind::CapabilityTransferReturned
            | RuntimeAuditEventKind::CapabilityTransferAbandoned => {
                let transfer_id = event
                    .transfer()
                    .expect("event shape requires transfer reference");
                let transfer = self
                    .capability_ledger
                    .transfer(transfer_id)
                    .ok_or(RuntimeAuditError::UnknownTransfer(transfer_id))?;
                if transfer.capability() != capability_id {
                    return Err(RuntimeAuditError::CapabilityTransferMismatch {
                        expected: capability_id,
                        actual: transfer.capability(),
                    });
                }
                self.validate_transfer_owner_bindings(*transfer)?;
                self.validate_transfer_invocation_ancestry(*transfer, event.kind())?;

                if let Some(parent_transfer) = transfer.parent_transfer() {
                    let parent = self
                        .capability_ledger
                        .transfer(parent_transfer)
                        .ok_or(RuntimeAuditError::UnknownTransfer(parent_transfer))?;
                    if parent.capability() != transfer.capability()
                        || parent.destination_invocation() != transfer.source_invocation()
                        || parent.destination_owner() != transfer.source_owner()
                    {
                        return Err(RuntimeAuditError::TransferAncestryMismatch {
                            child: transfer_id,
                            parent: parent_transfer,
                        });
                    }
                    self.validate_transfer_owner_bindings(*parent)?;

                    match event.kind() {
                        RuntimeAuditEventKind::CapabilityTransferStarted
                            if parent.state() != CapabilityTransferState::Active =>
                        {
                            return Err(RuntimeAuditError::TransferStateMismatch {
                                transfer: parent_transfer,
                                expected: CapabilityTransferState::Active,
                                actual: parent.state(),
                            });
                        }
                        RuntimeAuditEventKind::CapabilityTransferStarted => {}
                        RuntimeAuditEventKind::CapabilityTransferReturned
                        | RuntimeAuditEventKind::CapabilityTransferAbandoned
                            if parent.state() == CapabilityTransferState::Consumed =>
                        {
                            return Err(RuntimeAuditError::InvalidTerminalParentState {
                                child: transfer_id,
                                parent: parent_transfer,
                                event: event.kind(),
                                actual: parent.state(),
                            });
                        }
                        RuntimeAuditEventKind::CapabilityTransferReturned
                            if parent.state() == CapabilityTransferState::Returned =>
                        {
                            let child_returned_at = transfer.returned_at().ok_or(
                                RuntimeAuditError::TransferStateMismatch {
                                    transfer: transfer_id,
                                    expected: CapabilityTransferState::Returned,
                                    actual: transfer.state(),
                                },
                            )?;
                            let parent_returned_at = parent.returned_at().ok_or(
                                RuntimeAuditError::TransferStateMismatch {
                                    transfer: parent_transfer,
                                    expected: CapabilityTransferState::Returned,
                                    actual: parent.state(),
                                },
                            )?;
                            if child_returned_at >= parent_returned_at {
                                return Err(RuntimeAuditError::ChildReturnedAfterParent {
                                    child: transfer_id,
                                    child_returned_at,
                                    parent: parent_transfer,
                                    parent_returned_at,
                                });
                            }
                        }
                        _ => {}
                    }
                }

                let (expected_invocation, expected_state) = match event.kind() {
                    RuntimeAuditEventKind::CapabilityTransferStarted => (
                        transfer.source_invocation(),
                        Some(CapabilityTransferState::Active),
                    ),
                    RuntimeAuditEventKind::CapabilityTransferReturned => (
                        transfer.destination_invocation(),
                        Some(CapabilityTransferState::Returned),
                    ),
                    RuntimeAuditEventKind::CapabilityTransferAbandoned => (
                        transfer.destination_invocation(),
                        Some(CapabilityTransferState::Abandoned),
                    ),
                    _ => unreachable!("transfer event kind was matched above"),
                };
                if expected_invocation != event.invocation() {
                    return Err(RuntimeAuditError::TransferInvocationMismatch {
                        expected: event.invocation(),
                        actual: expected_invocation,
                    });
                }
                if let Some(expected) = expected_state
                    && transfer.state() != expected
                {
                    return Err(RuntimeAuditError::TransferStateMismatch {
                        transfer: transfer_id,
                        expected,
                        actual: transfer.state(),
                    });
                }
                Ok(())
            }
            RuntimeAuditEventKind::InvocationPrepared
            | RuntimeAuditEventKind::InvocationCommitted
            | RuntimeAuditEventKind::InvocationStarted
            | RuntimeAuditEventKind::InvocationReturned
            | RuntimeAuditEventKind::InvocationAbandoned => {
                Err(RuntimeAuditError::InvalidEventShape { kind: event.kind() })
            }
        }
    }

    /// Check invocation ancestry and endpoint continuity across the retained
    /// transfer and every ancestor transfer in its parent chain.
    ///
    /// This is a consistency check over current retained state; it does not
    /// authenticate that state or reconstruct historical ancestry.
    fn validate_transfer_invocation_ancestry(
        &self,
        transfer: CapabilityTransferRecord,
        event: RuntimeAuditEventKind,
    ) -> Result<(), RuntimeAuditError> {
        let mut current = transfer;
        let mut is_direct_parent = true;
        let mut visited = std::collections::BTreeSet::new();

        loop {
            if !visited.insert(current.id()) {
                return Err(RuntimeAuditError::TransferAncestryMismatch {
                    child: current.id(),
                    parent: current.parent_transfer().unwrap_or(current.id()),
                });
            }

            self.validate_transfer_owner_bindings(current)?;
            let source = current.source_invocation();
            let destination = current.destination_invocation();
            if !self.registry.is_ancestor_or_self(source, destination) {
                return Err(RuntimeAuditError::InvocationAncestryMismatch {
                    source,
                    destination,
                });
            }

            let Some(parent_id) = current.parent_transfer() else {
                return Ok(());
            };
            let parent = self
                .capability_ledger
                .transfer(parent_id)
                .ok_or(RuntimeAuditError::UnknownTransfer(parent_id))?;
            if parent.capability() != current.capability()
                || parent.destination_invocation() != current.source_invocation()
                || parent.destination_owner() != current.source_owner()
            {
                return Err(RuntimeAuditError::TransferAncestryMismatch {
                    child: current.id(),
                    parent: parent_id,
                });
            }

            // Transfer-start events require every ancestor to remain active.
            // Consumed events are historical: normal descendant-first termination
            // may later mark an ancestor transfer consumed, but returned or
            // abandoned ancestors remain incompatible with that history.
            let invalid_ancestor_state = match event {
                RuntimeAuditEventKind::CapabilityTransferStarted => {
                    parent.state() != CapabilityTransferState::Active
                }
                RuntimeAuditEventKind::CapabilityConsumed => matches!(
                    parent.state(),
                    CapabilityTransferState::Returned | CapabilityTransferState::Abandoned
                ),
                _ => false,
            };
            if !is_direct_parent && invalid_ancestor_state {
                return Err(RuntimeAuditError::InvalidTerminalParentState {
                    child: transfer.id(),
                    parent: parent_id,
                    event,
                    actual: parent.state(),
                });
            }

            is_direct_parent = false;
            current = *parent;
        }
    }

    /// Check both retained transfer endpoints against the registry's immutable owner identities.
    fn validate_transfer_owner_bindings(
        &self,
        transfer: CapabilityTransferRecord,
    ) -> Result<(), RuntimeAuditError> {
        let source = self
            .registry
            .records
            .get(&transfer.source_invocation())
            .ok_or(RuntimeAuditError::UnknownInvocation(
                transfer.source_invocation(),
            ))?;
        if source.owner() != transfer.source_owner() {
            return Err(RuntimeAuditError::TransferOwnerMismatch {
                transfer: transfer.id(),
                invocation: transfer.source_invocation(),
            });
        }

        let destination = self
            .registry
            .records
            .get(&transfer.destination_invocation())
            .ok_or(RuntimeAuditError::UnknownInvocation(
                transfer.destination_invocation(),
            ))?;
        if destination.owner() != transfer.destination_owner() {
            return Err(RuntimeAuditError::TransferOwnerMismatch {
                transfer: transfer.id(),
                invocation: transfer.destination_invocation(),
            });
        }

        Ok(())
    }

    /// Validate that an event is state-consistent and present in this coordinator's audit log.
    ///
    /// Exact membership establishes only that this coordinator retained the event;
    /// it is not cryptographic integrity, tamper resistance, host authentication,
    /// provenance authenticity, or proof that an external effect occurred.
    pub fn validate_audit_event_recorded(
        &self,
        event: RuntimeAuditEvent,
    ) -> Result<(), RuntimeAuditError> {
        self.validate_audit_event_state(event)?;
        if self.audit_log.events().contains(&event) {
            Ok(())
        } else {
            Err(RuntimeAuditError::UnrecordedAuditEvent)
        }
    }

    fn record_audit_event(&mut self, invocation: InvocationId, kind: RuntimeAuditEventKind) {
        let provenance = self
            .program_binding
            .map(|binding| binding.provenance_root());
        self.audit_log.record(RuntimeAuditEvent::new(
            invocation, kind, provenance, None, None,
        ));
    }

    fn record_capability_audit_event(
        &mut self,
        invocation: InvocationId,
        kind: RuntimeAuditEventKind,
        capability: Option<CapabilityInstanceId>,
        transfer: Option<super::capability_runtime::TransferId>,
    ) {
        let provenance = self
            .program_binding
            .map(|binding| binding.provenance_root());
        self.audit_log.record(RuntimeAuditEvent::new(
            invocation, kind, provenance, capability, transfer,
        ));
    }

    /// Bind one Cognitive IR program's existing provenance root to this
    /// coordinator's audit stream.
    ///
    /// Binding is allowed exactly once and only before the first invocation is
    /// prepared. Every subsequent coordinator-emitted event then carries this
    /// program-level root association. This is observational metadata, not
    /// authorization, source-level event attribution, or effect proof.
    pub fn bind_cognitive_ir(
        &mut self,
        program: &crate::cognitive_ir::CognitiveIrProgram<'_>,
    ) -> Result<RuntimeProgramBinding, RuntimeAuditError> {
        if self.program_binding.is_some() {
            return Err(RuntimeAuditError::ProgramBindingAlreadyConfigured);
        }
        if !self.registry.records.is_empty() || !self.audit_log.is_empty() {
            return Err(RuntimeAuditError::ProgramBindingAfterRuntimeStart);
        }

        let binding = RuntimeProgramBinding::new(
            self.registry_id(),
            self.capability_ledger_id(),
            program.provenance().node().id(),
        );
        self.program_binding = Some(binding);
        Ok(binding)
    }

    pub fn prepare_root(&mut self) -> Result<InvocationId, RuntimeError> {
        self.registry.validate_structure()?;
        self.ensure_audit_capacity(4)?;
        if self.registry.next_invocation_id.is_none() {
            return Err(RuntimeError::InvocationIdExhausted);
        }
        if self.registry.version.checked_add(1).is_none() {
            return Err(RuntimeError::RegistryVersionExhausted);
        }

        let owner = CapabilityOwnerId::mint().ok_or(RuntimeError::OwnerIdExhausted)?;
        let invocation = self.registry.prepare(&self.authority, None, owner)?;
        self.record_audit_event(invocation, RuntimeAuditEventKind::InvocationPrepared);
        Ok(invocation)
    }

    pub fn prepare_child(&mut self, parent: InvocationId) -> Result<InvocationId, RuntimeError> {
        if parent.registry != self.registry.id {
            return Err(RuntimeError::ForeignInvocation {
                expected_registry: self.registry.id,
                actual_registry: parent.registry,
            });
        }

        let parent_record = self
            .registry
            .records
            .get(&parent)
            .ok_or(RuntimeError::UnknownInvocation(parent))?;
        if parent_record.state != InvocationState::Executing {
            return Err(RuntimeError::ParentNotExecuting(parent));
        }
        self.ensure_audit_capacity(4)?;
        if self.registry.version.checked_add(1).is_none() {
            return Err(RuntimeError::RegistryVersionExhausted);
        }
        if self.registry.next_invocation_id.is_none() {
            return Err(RuntimeError::InvocationIdExhausted);
        }

        // Every invocation receives a distinct engine-minted authority
        // identity. Capability ownership therefore cannot alias merely because
        // two invocations share an ancestry chain.
        let owner = CapabilityOwnerId::mint().ok_or(RuntimeError::OwnerIdExhausted)?;
        let invocation = self
            .registry
            .prepare(&self.authority, Some(parent), owner)?;
        self.record_audit_event(invocation, RuntimeAuditEventKind::InvocationPrepared);
        Ok(invocation)
    }

    pub fn commit(&mut self, id: InvocationId) -> Result<(), RuntimeError> {
        self.registry
            .transition(&self.authority, id, InvocationState::Committed)?;
        self.record_audit_event(id, RuntimeAuditEventKind::InvocationCommitted);
        Ok(())
    }

    pub fn begin_execution(&mut self, id: InvocationId) -> Result<(), RuntimeError> {
        self.registry
            .transition(&self.authority, id, InvocationState::Executing)?;
        self.record_audit_event(id, RuntimeAuditEventKind::InvocationStarted);
        Ok(())
    }

    pub(crate) fn prepare_termination(
        &self,
        id: InvocationId,
    ) -> Result<RuntimeTerminationPlan, RuntimeError> {
        self.registry.validate_structure()?;
        if id.registry != self.registry.id {
            return Err(RuntimeError::ForeignInvocation {
                expected_registry: self.registry.id,
                actual_registry: id.registry,
            });
        }

        let record = self
            .registry
            .records
            .get(&id)
            .ok_or(RuntimeError::UnknownInvocation(id))?;
        if record.state != InvocationState::Executing {
            return Err(RuntimeError::InvalidTransition {
                from: record.state,
                to: InvocationState::Returned,
            });
        }
        if let Some(descendant) = self.registry.first_nonterminal_descendant(id) {
            return Err(RuntimeError::NonTerminalDescendant(descendant));
        }

        let _next_registry_version = self
            .registry
            .version
            .checked_add(1)
            .ok_or(RuntimeError::RegistryVersionExhausted)?;
        let snapshot = self
            .registry
            .records
            .iter()
            .map(|(&invocation, record)| (invocation, record.state))
            .collect::<BTreeMap<_, _>>();
        let capability = self
            .capability_ledger
            .plan_termination(id, |invocation| snapshot.get(&invocation).copied())
            .map_err(RuntimeError::Capability)?;

        Ok(RuntimeTerminationPlan {
            registry_version: self.registry.version,
            invocation: id,
            registry_snapshot: self.registry.records.clone(),
            capability,
        })
    }

    pub(crate) fn commit_termination(
        &mut self,
        plan: &RuntimeTerminationPlan,
    ) -> Result<(), RuntimeError> {
        self.registry.validate_structure()?;
        if plan.invocation.registry != self.registry.id {
            return Err(RuntimeError::ForeignInvocation {
                expected_registry: self.registry.id,
                actual_registry: plan.invocation.registry,
            });
        }
        if self.registry.version != plan.registry_version {
            return Err(RuntimeError::StaleTerminationPlan {
                expected_registry_version: plan.registry_version,
                actual_registry_version: self.registry.version,
            });
        }
        if self.registry.records != plan.registry_snapshot {
            return Err(RuntimeError::RegistryInvariantViolation);
        }

        let record = self
            .registry
            .records
            .get(&plan.invocation)
            .ok_or(RuntimeError::UnknownInvocation(plan.invocation))?;
        if record.state != InvocationState::Executing {
            return Err(RuntimeError::InvalidTransition {
                from: record.state,
                to: InvocationState::Returned,
            });
        }
        if let Some(descendant) = self.registry.first_nonterminal_descendant(plan.invocation) {
            return Err(RuntimeError::NonTerminalDescendant(descendant));
        }
        let next_registry_version = self
            .registry
            .version
            .checked_add(1)
            .ok_or(RuntimeError::RegistryVersionExhausted)?;

        let snapshot = self
            .registry
            .records
            .iter()
            .map(|(&invocation, record)| (invocation, record.state))
            .collect::<BTreeMap<_, _>>();
        let planned_transfers = plan.capability.transfers().to_vec();
        self.capability_ledger
            .commit_termination(&plan.capability, |invocation| {
                snapshot.get(&invocation).copied()
            })
            .map_err(RuntimeError::Capability)?;

        for transfer in planned_transfers {
            let record = self
                .capability_ledger
                .transfer(transfer)
                .expect("committed termination transfer remains indexed");
            if record.state() == super::capability_runtime::CapabilityTransferState::Returned {
                self.record_capability_audit_event(
                    record.destination_invocation(),
                    RuntimeAuditEventKind::CapabilityTransferReturned,
                    Some(record.capability()),
                    Some(transfer),
                );
            }
        }
        let record = self
            .registry
            .records
            .get_mut(&plan.invocation)
            .ok_or(RuntimeError::UnknownInvocation(plan.invocation))?;
        record.state = InvocationState::Returned;
        self.registry.version = next_registry_version;
        debug_assert!(self.registry.validate_structure().is_ok());
        Ok(())
    }

    pub(crate) fn prepare_abandonment(
        &self,
        id: InvocationId,
    ) -> Result<RuntimeAbandonmentPlan, RuntimeError> {
        self.registry.validate_structure()?;
        if id.registry != self.registry.id {
            return Err(RuntimeError::ForeignInvocation {
                expected_registry: self.registry.id,
                actual_registry: id.registry,
            });
        }
        let record = self
            .registry
            .records
            .get(&id)
            .ok_or(RuntimeError::UnknownInvocation(id))?;
        if record.state != InvocationState::Executing {
            return Err(RuntimeError::InvalidTransition {
                from: record.state,
                to: InvocationState::Abandoned,
            });
        }
        if let Some(descendant) = self.registry.first_nonterminal_descendant(id) {
            return Err(RuntimeError::NonTerminalDescendant(descendant));
        }
        self.registry
            .version
            .checked_add(1)
            .ok_or(RuntimeError::RegistryVersionExhausted)?;

        let snapshot = self
            .registry
            .records
            .iter()
            .map(|(&invocation, record)| (invocation, record.state))
            .collect::<BTreeMap<_, _>>();
        let capability = self
            .capability_ledger
            .plan_abandonment(id, |invocation| snapshot.get(&invocation).copied())
            .map_err(RuntimeError::Capability)?;

        Ok(RuntimeAbandonmentPlan {
            registry_version: self.registry.version,
            invocation: id,
            registry_snapshot: self.registry.records.clone(),
            capability,
        })
    }

    pub(crate) fn commit_abandonment(
        &mut self,
        plan: &RuntimeAbandonmentPlan,
    ) -> Result<(), RuntimeError> {
        self.registry.validate_structure()?;
        if plan.invocation.registry != self.registry.id {
            return Err(RuntimeError::ForeignInvocation {
                expected_registry: self.registry.id,
                actual_registry: plan.invocation.registry,
            });
        }
        if self.registry.version != plan.registry_version {
            return Err(RuntimeError::StaleTerminationPlan {
                expected_registry_version: plan.registry_version,
                actual_registry_version: self.registry.version,
            });
        }
        if self.registry.records != plan.registry_snapshot {
            return Err(RuntimeError::RegistryInvariantViolation);
        }
        let record = self
            .registry
            .records
            .get(&plan.invocation)
            .ok_or(RuntimeError::UnknownInvocation(plan.invocation))?;
        if record.state != InvocationState::Executing {
            return Err(RuntimeError::InvalidTransition {
                from: record.state,
                to: InvocationState::Abandoned,
            });
        }
        if let Some(descendant) = self.registry.first_nonterminal_descendant(plan.invocation) {
            return Err(RuntimeError::NonTerminalDescendant(descendant));
        }
        let next_registry_version = self
            .registry
            .version
            .checked_add(1)
            .ok_or(RuntimeError::RegistryVersionExhausted)?;

        let planned_transfers = plan.capability.transfers().to_vec();
        self.capability_ledger
            .commit_abandonment(&plan.capability)
            .map_err(RuntimeError::Capability)?;

        for transfer in planned_transfers {
            let record = self
                .capability_ledger
                .transfer(transfer)
                .expect("committed abandonment transfer remains indexed");
            if record.state() == super::capability_runtime::CapabilityTransferState::Abandoned {
                self.record_capability_audit_event(
                    record.destination_invocation(),
                    RuntimeAuditEventKind::CapabilityTransferAbandoned,
                    Some(record.capability()),
                    Some(transfer),
                );
            }
        }

        let record = self
            .registry
            .records
            .get_mut(&plan.invocation)
            .expect("invocation was preflighted before capability commit");
        record.state = InvocationState::Abandoned;
        self.registry.version = next_registry_version;
        debug_assert!(self.registry.validate_structure().is_ok());
        Ok(())
    }

    pub fn return_invocation(&mut self, id: InvocationId) -> Result<(), RuntimeError> {
        let plan = self.prepare_termination(id)?;
        self.commit_termination(&plan)?;
        self.record_audit_event(id, RuntimeAuditEventKind::InvocationReturned);
        Ok(())
    }

    pub fn abandon_invocation(&mut self, id: InvocationId) -> Result<(), RuntimeError> {
        let plan = self.prepare_abandonment(id)?;
        self.commit_abandonment(&plan)?;
        self.record_audit_event(id, RuntimeAuditEventKind::InvocationAbandoned);
        Ok(())
    }

    pub fn invocation(&self, id: InvocationId) -> Option<&RuntimeInvocationRecord> {
        self.registry.records.get(&id)
    }

    pub fn capability_instance(
        &self,
        id: CapabilityInstanceId,
    ) -> Option<&super::capability_runtime::CapabilityInstanceRecord> {
        self.capability_ledger.instance(id)
    }

    pub fn capability_transfer(
        &self,
        id: super::capability_runtime::TransferId,
    ) -> Option<&CapabilityTransferRecord> {
        self.capability_ledger.transfer(id)
    }

    pub fn capability_ledger_version(&self) -> u64 {
        self.capability_ledger.version()
    }

    /// Grant a capability only when supplied with the host manager created
    /// alongside this exact coordinator.
    pub fn grant_capability(
        &mut self,
        manager: &HostProvisionManager,
        invocation: InvocationId,
        kind: super::identity::CapabilityId,
    ) -> Result<CapabilityInstanceId, CapabilityRuntimeError> {
        self.registry
            .validate_structure()
            .map_err(|_| CapabilityRuntimeError::RegistryInvariantViolation)?;

        if manager.registry_id != self.registry.id
            || manager.ledger_id != self.capability_ledger.ledger_id()
        {
            return Err(CapabilityRuntimeError::InvalidProvisioningAuthority);
        }
        self.ensure_audit_capacity(1).map_err(|_| {
            CapabilityRuntimeError::AuditEventCapacityExhausted {
                limit: self.resource_limits.max_audit_events,
            }
        })?;

        let capability = self.grant_capability_internal(invocation, kind)?;
        self.record_capability_audit_event(
            invocation,
            RuntimeAuditEventKind::CapabilityGranted,
            Some(capability),
            None,
        );
        Ok(capability)
    }

    /// Internal grant path. It still validates invocation state, but bypasses
    /// the manager check and remains private to this module.
    fn grant_capability_internal(
        &mut self,
        invocation: InvocationId,
        kind: super::identity::CapabilityId,
    ) -> Result<CapabilityInstanceId, CapabilityRuntimeError> {
        let owner = self
            .registry
            .records
            .get(&invocation)
            .filter(|record| record.state == InvocationState::Executing)
            .map(|record| record.owner)
            .ok_or(CapabilityRuntimeError::InvalidInvocationState(invocation))?;
        self.capability_ledger.grant(owner, kind)
    }

    pub fn transfer_batch(
        &mut self,
        source: InvocationId,
        requests: &[CapabilityTransferRequest],
    ) -> Result<Vec<super::capability_runtime::TransferId>, CapabilityRuntimeError> {
        self.registry
            .validate_structure()
            .map_err(|_| CapabilityRuntimeError::RegistryInvariantViolation)?;

        // Capability transfers must move down the invocation tree. The
        // descendant-first termination protocol cannot safely reconcile
        // ancestor or sibling handoffs when a source invocation terminates.
        for request in requests {
            if !self
                .registry
                .is_ancestor_or_self(source, request.destination())
            {
                return Err(CapabilityRuntimeError::InvalidTransferRelationship {
                    source,
                    destination: request.destination(),
                });
            }
        }

        let audit_reservation = requests.len().checked_mul(2).ok_or(
            CapabilityRuntimeError::AuditEventCapacityExhausted {
                limit: self.resource_limits.max_audit_events,
            },
        )?;
        self.ensure_audit_capacity(audit_reservation).map_err(|_| {
            CapabilityRuntimeError::AuditEventCapacityExhausted {
                limit: self.resource_limits.max_audit_events,
            }
        })?;

        let snapshot = self
            .registry
            .records
            .iter()
            .map(|(&id, record)| (id, (record.owner, record.state)))
            .collect::<BTreeMap<_, _>>();

        let transfers = self
            .capability_ledger
            .transfer_batch(source, requests, |id| snapshot.get(&id).copied())?;

        for transfer in &transfers {
            let record = self
                .capability_ledger
                .transfer(*transfer)
                .expect("successful transfer remains indexed");
            self.record_capability_audit_event(
                source,
                RuntimeAuditEventKind::CapabilityTransferStarted,
                Some(record.capability()),
                Some(*transfer),
            );
        }

        Ok(transfers)
    }

    pub fn consume_capability(
        &mut self,
        invocation: InvocationId,
        capability: CapabilityInstanceId,
    ) -> Result<(), CapabilityRuntimeError> {
        self.registry
            .validate_structure()
            .map_err(|_| CapabilityRuntimeError::RegistryInvariantViolation)?;

        let snapshot = self
            .registry
            .records
            .iter()
            .map(|(&id, record)| (id, (record.owner, record.state)))
            .collect::<BTreeMap<_, _>>();

        let active_transfer = self
            .capability_ledger
            .instance(capability)
            .and_then(|instance| match instance.state() {
                CapabilityInstanceState::InTransit { transfer } => Some(transfer),
                CapabilityInstanceState::Available | CapabilityInstanceState::Consumed => None,
            });
        if active_transfer.is_none() {
            self.ensure_audit_capacity(1).map_err(|_| {
                CapabilityRuntimeError::AuditEventCapacityExhausted {
                    limit: self.resource_limits.max_audit_events,
                }
            })?;
        }

        self.capability_ledger
            .consume(invocation, capability, |id| snapshot.get(&id).copied())?;
        self.record_capability_audit_event(
            invocation,
            RuntimeAuditEventKind::CapabilityConsumed,
            Some(capability),
            active_transfer,
        );
        Ok(())
    }

    pub fn invocations(&self) -> impl Iterator<Item = &RuntimeInvocationRecord> {
        self.registry.records.values()
    }
}

fn audit_event_matches_invocation_state(
    kind: RuntimeAuditEventKind,
    state: InvocationState,
) -> bool {
    match kind {
        RuntimeAuditEventKind::InvocationPrepared => true,
        RuntimeAuditEventKind::InvocationCommitted => state != InvocationState::Prepared,
        RuntimeAuditEventKind::InvocationStarted => matches!(
            state,
            InvocationState::Executing | InvocationState::Returned | InvocationState::Abandoned
        ),
        RuntimeAuditEventKind::InvocationReturned
        | RuntimeAuditEventKind::CapabilityTransferReturned => state == InvocationState::Returned,
        RuntimeAuditEventKind::InvocationAbandoned
        | RuntimeAuditEventKind::CapabilityTransferAbandoned => state == InvocationState::Abandoned,
        RuntimeAuditEventKind::CapabilityGranted
        | RuntimeAuditEventKind::CapabilityTransferStarted
        | RuntimeAuditEventKind::CapabilityConsumed => matches!(
            state,
            InvocationState::Executing | InvocationState::Returned | InvocationState::Abandoned
        ),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::CapabilityId;

    fn executing_root(coordinator: &mut RuntimeCoordinator) -> InvocationId {
        let root = coordinator.prepare_root().unwrap();
        coordinator.commit(root).unwrap();
        coordinator.begin_execution(root).unwrap();
        root
    }

    #[test]
    fn state_backed_audit_validation_requires_exact_bound_program_provenance() {
        let verified =
            crate::compile_source("intent release { goal deploy { description \"ship\" } }")
                .expect("source should verify");
        let semantic = crate::SemanticProgram::from_verified(&verified);
        let program = crate::CognitiveIrProgram::from_semantic(semantic);
        let (mut coordinator, _) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let binding = coordinator.bind_cognitive_ir(&program).unwrap();
        let root = binding.provenance_root();
        let invocation = coordinator.prepare_root().unwrap();
        let emitted = coordinator.audit_events()[0];
        assert_eq!(coordinator.validate_audit_event_state(emitted), Ok(()));

        let same_context_different_id =
            crate::provenance::ProvenanceId::new(root.context(), root.local() + 1);
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        for actual in [Some(same_context_different_id), None] {
            let fabricated = RuntimeAuditEvent::new(
                invocation,
                RuntimeAuditEventKind::InvocationPrepared,
                actual,
                None,
                None,
            );
            assert_eq!(
                coordinator.validate_audit_event_state(fabricated),
                Err(RuntimeAuditError::ProgramProvenanceMismatch {
                    expected: root,
                    actual,
                })
            );
        }

        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn capability_audit_event_kinds_match_only_possible_invocation_states() {
        let cases = [
            (
                RuntimeAuditEventKind::InvocationPrepared,
                [true, true, true, true, true],
            ),
            (
                RuntimeAuditEventKind::InvocationCommitted,
                [false, true, true, true, true],
            ),
            (
                RuntimeAuditEventKind::InvocationStarted,
                [false, false, true, true, true],
            ),
            (
                RuntimeAuditEventKind::InvocationReturned,
                [false, false, false, true, false],
            ),
            (
                RuntimeAuditEventKind::InvocationAbandoned,
                [false, false, false, false, true],
            ),
            (
                RuntimeAuditEventKind::CapabilityGranted,
                [false, false, true, true, true],
            ),
            (
                RuntimeAuditEventKind::CapabilityTransferStarted,
                [false, false, true, true, true],
            ),
            (
                RuntimeAuditEventKind::CapabilityTransferReturned,
                [false, false, false, true, false],
            ),
            (
                RuntimeAuditEventKind::CapabilityTransferAbandoned,
                [false, false, false, false, true],
            ),
            (
                RuntimeAuditEventKind::CapabilityConsumed,
                [false, false, true, true, true],
            ),
        ];
        let states = [
            InvocationState::Prepared,
            InvocationState::Committed,
            InvocationState::Executing,
            InvocationState::Returned,
            InvocationState::Abandoned,
        ];

        for (kind, expected) in cases {
            for (state, expected_match) in states.into_iter().zip(expected) {
                let actual = audit_event_matches_invocation_state(kind, state);
                assert_eq!(
                    actual, expected_match,
                    "unexpected compatibility for {kind:?} with {state:?}"
                );
            }
        }
    }

    #[test]
    fn state_backed_audit_validation_rejects_capability_event_for_pre_execution_invocation_without_mutation()
     {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let prepared = coordinator.prepare_child(root).unwrap();
        let committed = coordinator.prepare_child(root).unwrap();
        coordinator.commit(committed).unwrap();

        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        for (invocation, state) in [
            (prepared, InvocationState::Prepared),
            (committed, InvocationState::Committed),
        ] {
            let fabricated = RuntimeAuditEvent::new(
                invocation,
                RuntimeAuditEventKind::CapabilityGranted,
                None,
                Some(capability),
                None,
            );
            assert_eq!(
                coordinator.validate_audit_event_state(fabricated),
                Err(RuntimeAuditError::InvocationStateMismatch {
                    invocation,
                    event: RuntimeAuditEventKind::CapabilityGranted,
                    actual: state,
                })
            );
        }

        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }
    #[test]
    fn state_backed_audit_validation_rejects_transfer_source_owner_mismatch_without_mutation() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap();
        let started = *coordinator
            .audit_events()
            .iter()
            .find(|event| event.kind() == RuntimeAuditEventKind::CapabilityTransferStarted)
            .unwrap();

        coordinator.registry.records.get_mut(&root).unwrap().owner =
            CapabilityOwnerId::mint().unwrap();
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(started),
            Err(RuntimeAuditError::TransferOwnerMismatch {
                transfer: started.transfer().unwrap(),
                invocation: root,
            })
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_transfer_destination_owner_mismatch_without_mutation()
    {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap();
        coordinator.return_invocation(child).unwrap();
        let returned = *coordinator
            .audit_events()
            .iter()
            .find(|event| event.kind() == RuntimeAuditEventKind::CapabilityTransferReturned)
            .unwrap();

        coordinator.registry.records.get_mut(&child).unwrap().owner =
            CapabilityOwnerId::mint().unwrap();
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(returned),
            Err(RuntimeAuditError::TransferOwnerMismatch {
                transfer: returned.transfer().unwrap(),
                invocation: child,
            })
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_validation_binds_capability_grant_to_original_owner() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let untouched_capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let grant_event = coordinator
            .audit_events()
            .iter()
            .copied()
            .find(|event| {
                event.kind() == RuntimeAuditEventKind::CapabilityGranted
                    && event.capability() == Some(capability)
            })
            .unwrap();
        let untouched_grant_event = coordinator
            .audit_events()
            .iter()
            .copied()
            .find(|event| {
                event.kind() == RuntimeAuditEventKind::CapabilityGranted
                    && event.capability() == Some(untouched_capability)
            })
            .unwrap();

        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap();
        coordinator.return_invocation(child).unwrap();

        // A second root transfer gets a later ID; the first transfer still
        // preserves the original grant attribution.
        let second_child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(second_child).unwrap();
        coordinator.begin_execution(second_child).unwrap();
        coordinator
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, second_child)],
            )
            .unwrap();

        // Historical grant attribution remains valid after ownership moves.
        assert_eq!(coordinator.validate_audit_event_state(grant_event), Ok(()));
        // The no-transfer path still resolves the original owner from the instance.
        assert_eq!(
            coordinator.validate_audit_event_state(untouched_grant_event),
            Ok(())
        );

        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        for capability in [capability, untouched_capability] {
            let fabricated = RuntimeAuditEvent::new(
                second_child,
                RuntimeAuditEventKind::CapabilityGranted,
                None,
                Some(capability),
                None,
            );
            assert_eq!(
                coordinator.validate_audit_event_state(fabricated),
                Err(RuntimeAuditError::CapabilityGrantOwnerMismatch {
                    invocation: second_child,
                    capability,
                })
            );
        }
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_unknown_same_registry_invocation() {
        let coordinator = RuntimeCoordinator::new().unwrap();
        let fabricated = InvocationId {
            registry: coordinator.registry_id(),
            sequence: u64::MAX,
        };
        let event = RuntimeAuditEvent::new(
            fabricated,
            RuntimeAuditEventKind::InvocationPrepared,
            None,
            None,
            None,
        );

        assert_eq!(
            coordinator.validate_audit_event_state(event),
            Err(RuntimeAuditError::UnknownInvocation(fabricated))
        );
    }

    #[test]
    fn state_backed_audit_validation_accepts_retained_lifecycle_history() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let invocation = coordinator.prepare_root().unwrap();
        let prepared = coordinator.audit_events()[0];
        coordinator.commit(invocation).unwrap();
        let committed = coordinator.audit_events()[1];
        coordinator.begin_execution(invocation).unwrap();
        let started = coordinator.audit_events()[2];
        coordinator.return_invocation(invocation).unwrap();
        let returned = coordinator.audit_events()[3];

        for event in [prepared, committed, started, returned] {
            assert_eq!(coordinator.validate_audit_event_state(event), Ok(()));
        }
    }

    #[test]
    fn state_backed_audit_validation_rejects_impossible_lifecycle_state_pairs() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let invocation = coordinator.prepare_root().unwrap();

        let returned_while_prepared = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationReturned,
            None,
            None,
            None,
        );
        assert_eq!(
            coordinator.validate_audit_event_state(returned_while_prepared),
            Err(RuntimeAuditError::InvocationStateMismatch {
                invocation,
                event: RuntimeAuditEventKind::InvocationReturned,
                actual: InvocationState::Prepared,
            })
        );

        coordinator.commit(invocation).unwrap();
        let started_while_committed = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationStarted,
            None,
            None,
            None,
        );
        assert_eq!(
            coordinator.validate_audit_event_state(started_while_committed),
            Err(RuntimeAuditError::InvocationStateMismatch {
                invocation,
                event: RuntimeAuditEventKind::InvocationStarted,
                actual: InvocationState::Committed,
            })
        );

        coordinator.begin_execution(invocation).unwrap();
        let abandoned_while_executing = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationAbandoned,
            None,
            None,
            None,
        );
        assert_eq!(
            coordinator.validate_audit_event_state(abandoned_while_executing),
            Err(RuntimeAuditError::InvocationStateMismatch {
                invocation,
                event: RuntimeAuditEventKind::InvocationAbandoned,
                actual: InvocationState::Executing,
            })
        );

        coordinator.return_invocation(invocation).unwrap();
        let abandoned_after_return = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationAbandoned,
            None,
            None,
            None,
        );
        assert_eq!(
            coordinator.validate_audit_event_state(abandoned_after_return),
            Err(RuntimeAuditError::InvocationStateMismatch {
                invocation,
                event: RuntimeAuditEventKind::InvocationAbandoned,
                actual: InvocationState::Returned,
            })
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_mismatched_transfer_references() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let transferred = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let unrelated = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(transferred, child)])
            .unwrap()[0];

        let started = coordinator
            .audit_events()
            .iter()
            .copied()
            .find(|event| event.kind() == RuntimeAuditEventKind::CapabilityTransferStarted)
            .unwrap();
        assert_eq!(coordinator.validate_audit_event_state(started), Ok(()));

        let mismatched_capability = RuntimeAuditEvent::new(
            root,
            RuntimeAuditEventKind::CapabilityTransferStarted,
            None,
            Some(unrelated),
            Some(transfer),
        );
        assert_eq!(
            coordinator.validate_audit_event_state(mismatched_capability),
            Err(RuntimeAuditError::CapabilityTransferMismatch {
                expected: unrelated,
                actual: transferred,
            })
        );

        let mismatched_invocation = RuntimeAuditEvent::new(
            child,
            RuntimeAuditEventKind::CapabilityTransferStarted,
            None,
            Some(transferred),
            Some(transfer),
        );
        assert_eq!(
            coordinator.validate_audit_event_state(mismatched_invocation),
            Err(RuntimeAuditError::TransferInvocationMismatch {
                expected: child,
                actual: root,
            })
        );

        coordinator.return_invocation(child).unwrap();
        let returned = coordinator.audit_events().last().copied().unwrap();
        assert_eq!(returned.kind(), RuntimeAuditEventKind::InvocationReturned);
        let transfer_return = coordinator
            .audit_events()
            .iter()
            .copied()
            .find(|event| event.kind() == RuntimeAuditEventKind::CapabilityTransferReturned)
            .unwrap();
        assert_eq!(
            coordinator.validate_audit_event_state(transfer_return),
            Ok(())
        );
    }

    #[test]
    fn state_backed_audit_validation_accepts_abandoned_transfer_terminal_event() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        coordinator.abandon_invocation(child).unwrap();

        let abandoned = coordinator
            .audit_events()
            .iter()
            .copied()
            .find(|event| event.kind() == RuntimeAuditEventKind::CapabilityTransferAbandoned)
            .unwrap();
        assert_eq!(abandoned.invocation(), child);
        assert_eq!(abandoned.capability(), Some(capability));
        assert_eq!(abandoned.transfer(), Some(transfer));
        assert_eq!(coordinator.validate_audit_event_state(abandoned), Ok(()));
    }

    #[test]
    fn state_backed_audit_validation_requires_transfer_reference_for_in_transit_consumption() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap();
        coordinator.consume_capability(child, capability).unwrap();

        let actual = coordinator.audit_events().last().copied().unwrap();
        assert_eq!(actual.kind(), RuntimeAuditEventKind::CapabilityConsumed);
        assert_eq!(coordinator.validate_audit_event_state(actual), Ok(()));

        let fabricated_without_transfer = RuntimeAuditEvent::new(
            child,
            RuntimeAuditEventKind::CapabilityConsumed,
            actual.provenance(),
            Some(capability),
            None,
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(fabricated_without_transfer),
            Err(RuntimeAuditError::MissingConsumedTransferReference {
                invocation: child,
                capability,
            })
        );
        assert_eq!(coordinator.audit_events(), before_events);
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_consumed_transfer_with_terminal_ancestor() {
        for (terminal_state, returned_at) in [
            (CapabilityTransferState::Returned, Some(1)),
            (CapabilityTransferState::Abandoned, None),
        ] {
            let (mut coordinator, manager) =
                RuntimeCoordinator::new_with_host_provision_manager().unwrap();
            let root = executing_root(&mut coordinator);
            let child = coordinator.prepare_child(root).unwrap();
            coordinator.commit(child).unwrap();
            coordinator.begin_execution(child).unwrap();
            let grandchild = coordinator.prepare_child(child).unwrap();
            coordinator.commit(grandchild).unwrap();
            coordinator.begin_execution(grandchild).unwrap();
            let great_grandchild = coordinator.prepare_child(grandchild).unwrap();
            coordinator.commit(great_grandchild).unwrap();
            coordinator.begin_execution(great_grandchild).unwrap();

            let capability = coordinator
                .grant_capability(&manager, root, CapabilityId::ReadFile)
                .unwrap();
            let root_to_child = coordinator
                .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
                .unwrap()[0];
            coordinator
                .transfer_batch(
                    child,
                    &[CapabilityTransferRequest::new(capability, grandchild)],
                )
                .unwrap();
            let grandchild_to_great_grandchild = coordinator
                .transfer_batch(
                    grandchild,
                    &[CapabilityTransferRequest::new(capability, great_grandchild)],
                )
                .unwrap()[0];

            coordinator
                .consume_capability(great_grandchild, capability)
                .unwrap();

            let consumed = coordinator.audit_events().last().copied().unwrap();
            assert_eq!(consumed.kind(), RuntimeAuditEventKind::CapabilityConsumed);
            assert_eq!(consumed.transfer(), Some(grandchild_to_great_grandchild));

            coordinator
                .capability_ledger
                .set_transfer_state_for_test(root_to_child, terminal_state, returned_at)
                .unwrap();

            let before_events = coordinator.audit_events().to_vec();
            let before_registry_version = coordinator.registry.version;
            let before_ledger_version = coordinator.capability_ledger.version();

            assert_eq!(
                coordinator.validate_audit_event_state(consumed),
                Err(RuntimeAuditError::InvalidTerminalParentState {
                    child: grandchild_to_great_grandchild,
                    parent: root_to_child,
                    event: RuntimeAuditEventKind::CapabilityConsumed,
                    actual: terminal_state,
                })
            );
            assert_eq!(coordinator.audit_events(), before_events);
            assert_eq!(coordinator.registry.version, before_registry_version);
            assert_eq!(
                coordinator.capability_ledger.version(),
                before_ledger_version
            );
        }
    }

    #[test]
    fn state_backed_audit_validation_checks_consumed_transfer_terminal_state() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        coordinator.consume_capability(child, capability).unwrap();

        let consumed = coordinator.audit_events().last().copied().unwrap();
        assert_eq!(consumed.kind(), RuntimeAuditEventKind::CapabilityConsumed);
        assert_eq!(consumed.transfer(), Some(transfer));
        assert_eq!(coordinator.validate_audit_event_state(consumed), Ok(()));
        assert_eq!(
            coordinator.capability_transfer(transfer).unwrap().state(),
            CapabilityTransferState::Consumed
        );
    }

    #[test]
    fn state_backed_audit_validation_accepts_consumed_event_after_ancestor_termination() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let root_to_child = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_to_grandchild = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        coordinator
            .consume_capability(grandchild, capability)
            .unwrap();
        let consumed = *coordinator.audit_events().last().unwrap();
        assert_eq!(consumed.kind(), RuntimeAuditEventKind::CapabilityConsumed);
        assert_eq!(consumed.transfer(), Some(child_to_grandchild));

        coordinator.return_invocation(grandchild).unwrap();
        coordinator.return_invocation(child).unwrap();

        assert_eq!(
            coordinator
                .capability_transfer(root_to_child)
                .unwrap()
                .state(),
            CapabilityTransferState::Consumed
        );

        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(coordinator.validate_audit_event_state(consumed), Ok(()));
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[derive(Clone, Copy)]
    struct ModelInvocation {
        id: InvocationId,
        parent: Option<InvocationId>,
        state: InvocationState,
    }

    fn model_is_terminal(state: InvocationState) -> bool {
        matches!(
            state,
            InvocationState::Returned | InvocationState::Abandoned
        )
    }

    fn model_has_nonterminal_descendant(model: &[ModelInvocation], ancestor: InvocationId) -> bool {
        model.iter().any(|candidate| {
            if model_is_terminal(candidate.state) {
                return false;
            }

            let mut cursor = candidate.parent;
            while let Some(parent_id) = cursor {
                if parent_id == ancestor {
                    return true;
                }
                cursor = model
                    .iter()
                    .find(|entry| entry.id == parent_id)
                    .expect("every modeled parent must exist")
                    .parent;
            }
            false
        })
    }

    fn assert_runtime_matches_model(coordinator: &RuntimeCoordinator, model: &[ModelInvocation]) {
        let actual: Vec<_> = coordinator.invocations().collect();
        assert_eq!(actual.len(), model.len());

        for (record, expected) in actual.iter().zip(model) {
            assert_eq!(record.id(), expected.id);
            assert_eq!(record.parent(), expected.parent);
            assert_eq!(record.state(), expected.state);
            assert_eq!(record.id().registry_id(), coordinator.registry_id());

            let mut cursor = expected.parent;
            while let Some(ancestor_id) = cursor {
                assert!(ancestor_id.value() < expected.id.value());
                let ancestor = model
                    .iter()
                    .find(|entry| entry.id == ancestor_id)
                    .expect("every modeled ancestor must exist");
                if ancestor.state != InvocationState::Executing {
                    assert!(model_is_terminal(ancestor.state));
                    assert!(
                        model_is_terminal(expected.state),
                        "a nonterminal invocation cannot descend from a terminal ancestor"
                    );
                }
                cursor = ancestor.parent;
            }
        }

        assert_eq!(coordinator.registry.validate_structure(), Ok(()));
    }

    #[test]
    fn capability_grant_emits_only_after_successful_provisioning() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        assert_eq!(coordinator.audit_events().len(), 3);

        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();

        let events = coordinator.audit_events();
        assert_eq!(events.len(), 4);
        let event = events.last().copied().unwrap();
        assert_eq!(event.kind(), RuntimeAuditEventKind::CapabilityGranted);
        assert_eq!(event.invocation(), root);
        assert_eq!(event.capability(), Some(capability));
        assert_eq!(event.transfer(), None);
        assert_eq!(event.provenance(), None);
    }

    #[test]
    fn capability_transfer_emits_start_only_after_successful_transfer() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let before = coordinator.audit_events().len();

        let transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];

        let events = coordinator.audit_events();
        assert_eq!(events.len(), before + 1);
        let event = events.last().copied().unwrap();
        assert_eq!(
            event.kind(),
            RuntimeAuditEventKind::CapabilityTransferStarted
        );
        assert_eq!(event.invocation(), root);
        assert_eq!(event.capability(), Some(capability));
        assert_eq!(event.transfer(), Some(transfer));
    }

    #[test]
    fn capability_consumption_emits_after_successful_consumption() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let before = coordinator.audit_events().len();

        coordinator.consume_capability(root, capability).unwrap();

        let events = coordinator.audit_events();
        assert_eq!(events.len(), before + 1);
        let event = events.last().copied().unwrap();
        assert_eq!(event.kind(), RuntimeAuditEventKind::CapabilityConsumed);
        assert_eq!(event.invocation(), root);
        assert_eq!(event.capability(), Some(capability));
        assert_eq!(event.transfer(), None);
        assert_eq!(coordinator.validate_audit_event_state(event), Ok(()));
    }

    #[test]
    fn consuming_in_transit_capability_audits_the_terminated_transfer() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let before = coordinator.audit_events().len();

        coordinator.consume_capability(child, capability).unwrap();

        let event = coordinator.audit_events().last().copied().unwrap();
        assert_eq!(coordinator.audit_events().len(), before + 1);
        assert_eq!(event.kind(), RuntimeAuditEventKind::CapabilityConsumed);
        assert_eq!(event.invocation(), child);
        assert_eq!(event.capability(), Some(capability));
        assert_eq!(event.transfer(), Some(transfer));
        assert_eq!(
            coordinator.capability_transfer(transfer).unwrap().state(),
            super::super::capability_runtime::CapabilityTransferState::Consumed
        );
    }

    #[test]
    fn capability_return_and_abandonment_emit_distinct_transfer_events() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();

        let transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let before_return = coordinator.audit_events().len();

        coordinator.return_invocation(child).unwrap();

        let events = coordinator.audit_events();
        assert_eq!(events.len(), before_return + 2);
        let return_event = events[events.len() - 2];
        assert_eq!(
            return_event.kind(),
            RuntimeAuditEventKind::CapabilityTransferReturned
        );
        assert_eq!(return_event.invocation(), child);
        assert_eq!(return_event.capability(), Some(capability));
        assert_eq!(return_event.transfer(), Some(transfer));
        assert_eq!(
            events.last().unwrap().kind(),
            RuntimeAuditEventKind::InvocationReturned
        );

        let child_two = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child_two).unwrap();
        coordinator.begin_execution(child_two).unwrap();
        let transfer_two = coordinator
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child_two)],
            )
            .unwrap()[0];
        let before_abandon = coordinator.audit_events().len();

        coordinator.abandon_invocation(child_two).unwrap();

        let events = coordinator.audit_events();
        assert_eq!(events.len(), before_abandon + 2);
        let abandon_event = events[events.len() - 2];
        assert_eq!(
            abandon_event.kind(),
            RuntimeAuditEventKind::CapabilityTransferAbandoned
        );
        assert_eq!(abandon_event.invocation(), child_two);
        assert_eq!(abandon_event.capability(), Some(capability));
        assert_eq!(abandon_event.transfer(), Some(transfer_two));
        assert_eq!(
            events.last().unwrap().kind(),
            RuntimeAuditEventKind::InvocationAbandoned
        );
    }

    #[test]
    fn rejected_capability_operations_do_not_append_audit_events() {
        let (mut first, first_manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let (mut second, second_manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let first_root = executing_root(&mut first);
        let second_root = executing_root(&mut second);
        let capability = first
            .grant_capability(&first_manager, first_root, CapabilityId::ReadFile)
            .unwrap();

        let first_before = first.audit_events().len();
        assert!(matches!(
            first.transfer_batch(
                first_root,
                &[CapabilityTransferRequest::new(capability, second_root)],
            ),
            Err(CapabilityRuntimeError::InvalidTransferRelationship { .. })
        ));
        assert_eq!(first.audit_events().len(), first_before);

        let second_before = second.audit_events().len();
        assert!(matches!(
            second.grant_capability(&first_manager, second_root, CapabilityId::ReadFile),
            Err(CapabilityRuntimeError::InvalidProvisioningAuthority)
        ));
        assert_eq!(second.audit_events().len(), second_before);

        let local_capability = second
            .grant_capability(&second_manager, second_root, CapabilityId::ReadFile)
            .unwrap();
        assert_eq!(second.audit_events().len(), second_before + 1);
        assert_eq!(
            second.audit_events().last().unwrap().capability(),
            Some(local_capability)
        );
    }

    #[test]
    fn transfer_batch_audit_events_preserve_request_order() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let first_capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let second_capability = coordinator
            .grant_capability(&manager, root, CapabilityId::WriteFile)
            .unwrap();
        let before = coordinator.audit_events().len();

        let transfers = coordinator
            .transfer_batch(
                root,
                &[
                    CapabilityTransferRequest::new(first_capability, child),
                    CapabilityTransferRequest::new(second_capability, child),
                ],
            )
            .unwrap();

        let events = &coordinator.audit_events()[before..];
        assert_eq!(transfers.len(), 2);
        assert_eq!(events.len(), 2);
        assert_eq!(
            events.iter().map(|event| event.kind()).collect::<Vec<_>>(),
            vec![
                RuntimeAuditEventKind::CapabilityTransferStarted,
                RuntimeAuditEventKind::CapabilityTransferStarted,
            ]
        );
        assert_eq!(
            events
                .iter()
                .map(|event| event.capability())
                .collect::<Vec<_>>(),
            vec![Some(first_capability), Some(second_capability)]
        );
        assert_eq!(
            events
                .iter()
                .map(|event| event.transfer())
                .collect::<Vec<_>>(),
            vec![Some(transfers[0]), Some(transfers[1])]
        );
        assert!(events.iter().all(|event| event.invocation() == root));
    }

    #[test]
    fn nested_return_audit_events_are_descendant_first_and_terminal_last() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let root_to_child = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_to_grandchild = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        let before_grandchild = coordinator.audit_events().len();
        coordinator.return_invocation(grandchild).unwrap();
        let grandchild_events = &coordinator.audit_events()[before_grandchild..];
        assert_eq!(grandchild_events.len(), 2);
        assert_eq!(
            grandchild_events[0].kind(),
            RuntimeAuditEventKind::CapabilityTransferReturned
        );
        assert_eq!(grandchild_events[0].invocation(), grandchild);
        assert_eq!(grandchild_events[0].capability(), Some(capability));
        assert_eq!(grandchild_events[0].transfer(), Some(child_to_grandchild));
        assert_eq!(
            grandchild_events[1].kind(),
            RuntimeAuditEventKind::InvocationReturned
        );
        assert_eq!(grandchild_events[1].invocation(), grandchild);

        let before_child = coordinator.audit_events().len();
        coordinator.return_invocation(child).unwrap();
        let child_events = &coordinator.audit_events()[before_child..];
        assert_eq!(child_events.len(), 2);
        assert_eq!(
            child_events[0].kind(),
            RuntimeAuditEventKind::CapabilityTransferReturned
        );
        assert_eq!(child_events[0].invocation(), child);
        assert_eq!(child_events[0].capability(), Some(capability));
        assert_eq!(child_events[0].transfer(), Some(root_to_child));
        assert_eq!(
            child_events[1].kind(),
            RuntimeAuditEventKind::InvocationReturned
        );
        assert_eq!(child_events[1].invocation(), child);
    }

    #[test]
    fn nested_abandonment_audit_events_are_descendant_first_and_terminal_last() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        let root_to_child = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_to_grandchild = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        let before_grandchild = coordinator.audit_events().len();
        coordinator.abandon_invocation(grandchild).unwrap();
        let grandchild_events = &coordinator.audit_events()[before_grandchild..];
        assert_eq!(grandchild_events.len(), 2);
        assert_eq!(
            grandchild_events[0].kind(),
            RuntimeAuditEventKind::CapabilityTransferAbandoned
        );
        assert_eq!(grandchild_events[0].invocation(), grandchild);
        assert_eq!(grandchild_events[0].capability(), Some(capability));
        assert_eq!(grandchild_events[0].transfer(), Some(child_to_grandchild));
        assert_eq!(
            grandchild_events[1].kind(),
            RuntimeAuditEventKind::InvocationAbandoned
        );
        assert_eq!(grandchild_events[1].invocation(), grandchild);

        let before_child = coordinator.audit_events().len();
        coordinator.abandon_invocation(child).unwrap();
        let child_events = &coordinator.audit_events()[before_child..];
        assert_eq!(child_events.len(), 2);
        assert_eq!(
            child_events[0].kind(),
            RuntimeAuditEventKind::CapabilityTransferAbandoned
        );
        assert_eq!(child_events[0].invocation(), child);
        assert_eq!(child_events[0].capability(), Some(capability));
        assert_eq!(child_events[0].transfer(), Some(root_to_child));
        assert_eq!(
            child_events[1].kind(),
            RuntimeAuditEventKind::InvocationAbandoned
        );
        assert_eq!(child_events[1].invocation(), child);
    }

    fn assert_audit_matches_model(
        coordinator: &RuntimeCoordinator,
        expected: &[RuntimeAuditEvent],
    ) {
        assert_eq!(coordinator.audit_events(), expected);
    }

    #[test]
    fn generated_lifecycle_sequences_match_independent_reference_model() {
        const SEEDS: [u64; 8] = [
            1, 7, 42, 0x5EED, 0xC0FFEE, 0xDEADBEEF, 0x12345678, 0xA5A5A5A5,
        ];
        const STEPS_PER_SEED: usize = 256;

        for seed in SEEDS {
            let mut random = seed;
            let mut coordinator = RuntimeCoordinator::new().unwrap();
            let mut model: Vec<ModelInvocation> = Vec::new();
            let mut expected_audit: Vec<RuntimeAuditEvent> = Vec::new();

            for step in 0..STEPS_PER_SEED {
                random ^= random << 13;
                random ^= random >> 7;
                random ^= random << 17;

                let operation = (random % 6) as u8;
                let version_before = coordinator.registry.version;

                if model.is_empty() {
                    let root = coordinator.prepare_root().unwrap();
                    assert_eq!(root.value(), 1);
                    model.push(ModelInvocation {
                        id: root,
                        parent: None,
                        state: InvocationState::Prepared,
                    });
                    expected_audit.push(RuntimeAuditEvent::new(
                        root,
                        RuntimeAuditEventKind::InvocationPrepared,
                        None,
                        None,
                        None,
                    ));
                    assert_eq!(coordinator.registry.version, version_before + 1);
                    assert_runtime_matches_model(&coordinator, &model);
                    assert_audit_matches_model(&coordinator, &expected_audit);
                    continue;
                }

                let target_index = (random as usize) % model.len();
                let target = model[target_index].id;

                let expected_success = match operation {
                    0 => {
                        let id = coordinator.prepare_root().unwrap();
                        assert_eq!(id.value(), model.len() as u64 + 1);
                        model.push(ModelInvocation {
                            id,
                            parent: None,
                            state: InvocationState::Prepared,
                        });
                        true
                    }
                    1 => {
                        let can_prepare = model[target_index].state == InvocationState::Executing;
                        let result = coordinator.prepare_child(target);
                        if can_prepare {
                            let child = result.unwrap();
                            assert_eq!(child.value(), model.len() as u64 + 1);
                            model.push(ModelInvocation {
                                id: child,
                                parent: Some(target),
                                state: InvocationState::Prepared,
                            });
                            true
                        } else {
                            assert!(result.is_err());
                            false
                        }
                    }
                    2 => {
                        let can_commit = model[target_index].state == InvocationState::Prepared;
                        let result = coordinator.commit(target);
                        if can_commit {
                            result.unwrap();
                            model[target_index].state = InvocationState::Committed;
                        } else {
                            assert!(result.is_err());
                        }
                        can_commit
                    }
                    3 => {
                        let can_execute = model[target_index].state == InvocationState::Committed;
                        let result = coordinator.begin_execution(target);
                        if can_execute {
                            result.unwrap();
                            model[target_index].state = InvocationState::Executing;
                        } else {
                            assert!(result.is_err());
                        }
                        can_execute
                    }
                    4 => {
                        let can_return = model[target_index].state == InvocationState::Executing
                            && !model_has_nonterminal_descendant(&model, target);
                        let result = coordinator.return_invocation(target);
                        if can_return {
                            result.unwrap();
                            model[target_index].state = InvocationState::Returned;
                        } else {
                            assert!(result.is_err());
                        }
                        can_return
                    }
                    _ => {
                        let can_abandon = model[target_index].state == InvocationState::Executing
                            && !model_has_nonterminal_descendant(&model, target);
                        let result = coordinator.abandon_invocation(target);
                        if can_abandon {
                            result.unwrap();
                            model[target_index].state = InvocationState::Abandoned;
                        } else {
                            assert!(result.is_err());
                        }
                        can_abandon
                    }
                };

                if expected_success {
                    let (event_invocation, event_kind) = match operation {
                        0 | 1 => (
                            model
                                .last()
                                .expect("successful prepare adds an invocation")
                                .id,
                            RuntimeAuditEventKind::InvocationPrepared,
                        ),
                        2 => (target, RuntimeAuditEventKind::InvocationCommitted),
                        3 => (target, RuntimeAuditEventKind::InvocationStarted),
                        4 => (target, RuntimeAuditEventKind::InvocationReturned),
                        _ => (target, RuntimeAuditEventKind::InvocationAbandoned),
                    };
                    expected_audit.push(RuntimeAuditEvent::new(
                        event_invocation,
                        event_kind,
                        None,
                        None,
                        None,
                    ));
                }

                assert_eq!(
                    coordinator.registry.version,
                    version_before + u64::from(expected_success),
                    "registry version mismatch: seed={seed:#x}, step={step}, operation={operation}"
                );
                assert_runtime_matches_model(&coordinator, &model);
                assert_audit_matches_model(&coordinator, &expected_audit);
            }
        }
    }

    #[test]
    fn capability_instance_ids_are_bound_to_their_ledger() {
        let mut first = RuntimeCoordinator::new().unwrap();
        let first_root = executing_root(&mut first);
        let first_cap = first
            .grant_capability_internal(first_root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let mut second = RuntimeCoordinator::new().unwrap();
        let second_root = executing_root(&mut second);
        let second_cap = second
            .grant_capability_internal(second_root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        assert_ne!(first.capability_ledger_id(), second.capability_ledger_id());
        assert_ne!(first_cap, second_cap);
        assert_eq!(first_cap.value(), second_cap.value());
        assert_eq!(first_cap.ledger_id(), first.capability_ledger_id());
        assert!(second.capability_instance(first_cap).is_none());
        assert_eq!(
            second.consume_capability(second_root, first_cap),
            Err(CapabilityRuntimeError::UnknownCapability(first_cap))
        );
    }

    #[test]
    fn transfer_ids_are_bound_to_their_ledger() {
        let mut first = RuntimeCoordinator::new().unwrap();
        let first_root = executing_root(&mut first);
        let first_child = first.prepare_child(first_root).unwrap();
        first.commit(first_child).unwrap();
        first.begin_execution(first_child).unwrap();
        let first_cap = first
            .grant_capability_internal(first_root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let first_transfer = first
            .transfer_batch(
                first_root,
                &[CapabilityTransferRequest::new(first_cap, first_child)],
            )
            .unwrap()[0];
        let mut second = RuntimeCoordinator::new().unwrap();
        let second_root = executing_root(&mut second);
        let second_child = second.prepare_child(second_root).unwrap();
        second.commit(second_child).unwrap();
        second.begin_execution(second_child).unwrap();
        let second_cap = second
            .grant_capability_internal(second_root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let second_transfer = second
            .transfer_batch(
                second_root,
                &[CapabilityTransferRequest::new(second_cap, second_child)],
            )
            .unwrap()[0];
        assert_ne!(first_transfer, second_transfer);
        assert_eq!(first_transfer.value(), second_transfer.value());
        assert_eq!(first_transfer.ledger_id(), first.capability_ledger_id());
        assert!(second.capability_transfer(first_transfer).is_none());
    }

    #[test]
    fn cross_ledger_capability_transfer_is_rejected_without_mutation() {
        let mut first = RuntimeCoordinator::new().unwrap();
        let first_root = executing_root(&mut first);
        let first_capability = first
            .grant_capability_internal(first_root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();

        let mut second = RuntimeCoordinator::new().unwrap();
        let second_root = executing_root(&mut second);
        let second_child = second.prepare_child(second_root).unwrap();
        second.commit(second_child).unwrap();
        second.begin_execution(second_child).unwrap();
        let second_capability = second
            .grant_capability_internal(second_root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();

        assert_eq!(first_capability.value(), second_capability.value());
        assert_ne!(first_capability, second_capability);

        let first_version = first.capability_ledger_version();
        let second_version = second.capability_ledger_version();
        let first_instance_count = first.capability_ledger.instances().count();
        let first_transfer_count = first.capability_ledger.transfers().count();
        let second_instance_count = second.capability_ledger.instances().count();
        let second_transfer_count = second.capability_ledger.transfers().count();

        assert_eq!(
            second.transfer_batch(
                second_root,
                &[CapabilityTransferRequest::new(
                    first_capability,
                    second_child
                )],
            ),
            Err(CapabilityRuntimeError::UnknownCapability(first_capability))
        );

        assert_eq!(first.capability_ledger_version(), first_version);
        assert_eq!(second.capability_ledger_version(), second_version);
        assert_eq!(
            first.capability_ledger.instances().count(),
            first_instance_count
        );
        assert_eq!(
            first.capability_ledger.transfers().count(),
            first_transfer_count
        );
        assert_eq!(
            second.capability_ledger.instances().count(),
            second_instance_count
        );
        assert_eq!(
            second.capability_ledger.transfers().count(),
            second_transfer_count
        );
        assert_eq!(
            first.capability_instance(first_capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::Available
        );
        assert_eq!(
            second
                .capability_instance(second_capability)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityInstanceState::Available
        );
    }

    #[test]
    fn host_provision_manager_can_grant_to_its_bound_coordinator() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let ledger_version = coordinator.capability_ledger_version();

        let capability = coordinator
            .grant_capability(
                &manager,
                root,
                super::super::identity::CapabilityId::ReadFile,
            )
            .unwrap();

        assert_eq!(coordinator.capability_ledger_version(), ledger_version + 1);
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::Available
        );
        assert_eq!(capability.ledger_id(), coordinator.capability_ledger_id());
    }

    #[test]
    fn foreign_host_provision_manager_is_rejected_without_mutation() {
        let (first, first_manager) = RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let (mut second, second_manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let second_root = executing_root(&mut second);

        let first_version = first.capability_ledger_version();
        let second_version = second.capability_ledger_version();
        let first_instances = first.capability_ledger.instances().count();
        let first_transfers = first.capability_ledger.transfers().count();
        let second_instances = second.capability_ledger.instances().count();
        let second_transfers = second.capability_ledger.transfers().count();

        assert_eq!(
            second.grant_capability(
                &first_manager,
                second_root,
                super::super::identity::CapabilityId::ReadFile,
            ),
            Err(CapabilityRuntimeError::InvalidProvisioningAuthority)
        );

        assert_eq!(first.capability_ledger_version(), first_version);
        assert_eq!(second.capability_ledger_version(), second_version);
        assert_eq!(first.capability_ledger.instances().count(), first_instances);
        assert_eq!(first.capability_ledger.transfers().count(), first_transfers);
        assert_eq!(
            second.capability_ledger.instances().count(),
            second_instances
        );
        assert_eq!(
            second.capability_ledger.transfers().count(),
            second_transfers
        );

        let capability = second
            .grant_capability(
                &second_manager,
                second_root,
                super::super::identity::CapabilityId::ReadFile,
            )
            .unwrap();
        assert_eq!(
            second.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::Available
        );
    }

    #[test]
    fn lifecycle_follows_only_the_declared_forward_edges() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = coordinator.prepare_root().unwrap();
        assert!(matches!(
            coordinator.begin_execution(root),
            Err(RuntimeError::InvalidTransition { .. })
        ));
        coordinator.commit(root).unwrap();
        coordinator.begin_execution(root).unwrap();
        coordinator.return_invocation(root).unwrap();
        assert_eq!(
            coordinator.invocation(root).unwrap().state(),
            InvocationState::Returned
        );
        assert!(matches!(
            coordinator.abandon_invocation(root),
            Err(RuntimeError::InvalidTransition { .. })
        ));
    }

    #[test]
    fn child_ids_are_monotonic_and_parent_must_be_executing() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = coordinator.prepare_root().unwrap();
        assert!(matches!(
            coordinator.prepare_child(root),
            Err(RuntimeError::ParentNotExecuting(_))
        ));
        coordinator.commit(root).unwrap();
        coordinator.begin_execution(root).unwrap();
        let child = coordinator.prepare_child(root).unwrap();
        assert!(child.value() > root.value());
        assert_eq!(coordinator.invocation(child).unwrap().parent(), Some(root));
    }

    #[test]
    fn lifecycle_mutation_rejects_forged_or_missing_ancestry() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();

        coordinator.registry.records.get_mut(&child).unwrap().parent = Some(InvocationId {
            registry: coordinator.registry.id,
            sequence: u64::MAX,
        });

        assert_eq!(
            coordinator.commit(child),
            Err(RuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(
            coordinator.invocation(child).unwrap().state(),
            InvocationState::Prepared
        );
    }

    #[test]
    fn parent_cannot_terminate_before_nonterminal_descendants() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        assert_eq!(
            coordinator.return_invocation(root),
            Err(RuntimeError::NonTerminalDescendant(child))
        );
        coordinator.return_invocation(child).unwrap();
        coordinator.return_invocation(root).unwrap();
    }

    #[test]
    fn invocation_allocator_issues_maximum_id_once_then_exhausts() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        coordinator.registry.next_invocation_id = Some(u64::MAX);

        let final_id = coordinator.prepare_root().unwrap();
        assert_eq!(final_id.value(), u64::MAX);
        assert_eq!(
            coordinator.prepare_root(),
            Err(RuntimeError::InvocationIdExhausted)
        );
        assert_eq!(coordinator.invocations().count(), 1);
    }

    #[test]
    fn invocation_ids_are_bound_to_the_registry_that_minted_them() {
        let mut first = RuntimeCoordinator::new().unwrap();
        let mut second = RuntimeCoordinator::new().unwrap();

        let first_root = first.prepare_root().unwrap();
        let second_root = second.prepare_root().unwrap();

        // Each registry starts its local sequence at one. The registry
        // component prevents these otherwise-colliding IDs from aliasing.
        assert_eq!(first_root.value(), second_root.value());
        assert_ne!(first_root.registry_id(), second_root.registry_id());
        assert_ne!(first_root, second_root);

        assert!(matches!(
            second.commit(first_root),
            Err(RuntimeError::ForeignInvocation {
                expected_registry,
                actual_registry,
            }) if expected_registry == second.registry_id()
                && actual_registry == first.registry_id()
        ));
        assert!(matches!(
            second.prepare_child(first_root),
            Err(RuntimeError::ForeignInvocation { .. })
        ));
        assert!(second.invocation(first_root).is_none());

        // A foreign ID must not mutate the receiving registry's own record.
        assert_eq!(
            second.invocation(second_root).unwrap().state(),
            InvocationState::Prepared
        );
    }

    #[test]
    fn registry_version_advances_only_after_successful_mutations() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        assert_eq!(coordinator.registry.version, 0);

        let root = coordinator.prepare_root().unwrap();
        assert_eq!(coordinator.registry.version, 1);

        assert!(matches!(
            coordinator.begin_execution(root),
            Err(RuntimeError::InvalidTransition { .. })
        ));
        assert_eq!(coordinator.registry.version, 1);

        coordinator.commit(root).unwrap();
        assert_eq!(coordinator.registry.version, 2);
        coordinator.begin_execution(root).unwrap();
        assert_eq!(coordinator.registry.version, 3);
        coordinator.return_invocation(root).unwrap();
        assert_eq!(coordinator.registry.version, 4);
    }

    #[test]
    fn terminal_parent_cannot_have_a_nonterminal_child() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();

        // Simulate corrupted internal state. Every public mutation must reject
        // the malformed snapshot before changing the child.
        coordinator.registry.records.get_mut(&root).unwrap().state = InvocationState::Returned;

        assert_eq!(
            coordinator.return_invocation(child),
            Err(RuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(
            coordinator.invocation(child).unwrap().state(),
            InvocationState::Executing
        );
    }

    #[test]
    fn invocation_owners_are_engine_minted_and_child_inherits_parent_authority() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();

        assert_ne!(
            coordinator.invocation(root).unwrap().owner(),
            CapabilityOwnerId::new_for_test(0)
        );
        assert_ne!(
            coordinator.invocation(child).unwrap().owner(),
            coordinator.invocation(root).unwrap().owner()
        );
    }

    #[test]
    fn coordinator_controls_atomic_capability_transfer_and_consumption() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();

        let transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap();

        assert_eq!(transfer.len(), 1);
        assert!(matches!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::InTransit { .. }
        ));

        coordinator.consume_capability(child, capability).unwrap();
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::Consumed
        );
        assert_eq!(
            coordinator.consume_capability(child, capability),
            Err(CapabilityRuntimeError::CapabilityNotAvailable(capability))
        );
    }

    #[test]
    fn abandoned_invocation_is_terminal_and_irreversible() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        coordinator.abandon_invocation(root).unwrap();
        assert!(matches!(
            coordinator.return_invocation(root),
            Err(RuntimeError::InvalidTransition { .. })
        ));
    }

    #[test]
    fn abandonment_reconciles_active_transfer_without_return_chronology() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];

        let ledger_version = coordinator.capability_ledger_version();
        let registry_version = coordinator.registry.version;
        let return_sequence = coordinator.capability_ledger.next_return_sequence();
        coordinator.abandon_invocation(child).unwrap();

        assert_eq!(
            coordinator.invocation(child).unwrap().state(),
            InvocationState::Abandoned
        );
        assert_eq!(coordinator.registry.version, registry_version + 1);
        assert_eq!(coordinator.capability_ledger_version(), ledger_version + 1);
        assert_eq!(
            coordinator.capability_ledger.next_return_sequence(),
            return_sequence
        );
        assert_eq!(
            coordinator.capability_transfer(transfer).unwrap().state(),
            super::super::capability_runtime::CapabilityTransferState::Abandoned
        );
        assert_eq!(
            coordinator
                .capability_transfer(transfer)
                .unwrap()
                .returned_at(),
            None
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::Available
        );
        assert!(coordinator.capability_ledger.validate_structure().is_ok());
    }

    #[test]
    fn nested_abandonment_restores_parent_transfer_without_return_sequence() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        coordinator.abandon_invocation(grandchild).unwrap();
        assert_eq!(
            coordinator
                .capability_transfer(child_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Abandoned
        );
        assert_eq!(
            coordinator
                .capability_transfer(child_transfer)
                .unwrap()
                .returned_at(),
            None
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::InTransit {
                transfer: parent_transfer
            }
        );
        coordinator.abandon_invocation(child).unwrap();
        assert_eq!(
            coordinator
                .capability_transfer(parent_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Abandoned
        );
        assert_eq!(
            coordinator
                .capability_transfer(parent_transfer)
                .unwrap()
                .returned_at(),
            None
        );
        assert_eq!(coordinator.capability_ledger.validate_structure(), Ok(()));
    }

    #[test]
    fn forged_registry_record_rejects_termination_plan_without_mutation() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let plan = coordinator.prepare_termination(root).unwrap();
        let registry_version = coordinator.registry.version;
        let ledger_version = coordinator.capability_ledger_version();

        coordinator.registry.records.get_mut(&root).unwrap().owner =
            CapabilityOwnerId::new_for_test(99);

        assert_eq!(
            coordinator.commit_termination(&plan),
            Err(RuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(coordinator.registry.version, registry_version);
        assert_eq!(coordinator.capability_ledger_version(), ledger_version);
        assert_eq!(
            coordinator.invocation(root).unwrap().state(),
            InvocationState::Executing
        );
    }

    #[test]
    fn forged_registry_record_rejects_abandonment_plan_without_mutation() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let plan = coordinator.prepare_abandonment(root).unwrap();
        let registry_version = coordinator.registry.version;
        let ledger_version = coordinator.capability_ledger_version();

        coordinator.registry.records.get_mut(&root).unwrap().owner =
            CapabilityOwnerId::new_for_test(99);

        assert_eq!(
            coordinator.commit_abandonment(&plan),
            Err(RuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(coordinator.registry.version, registry_version);
        assert_eq!(coordinator.capability_ledger_version(), ledger_version);
        assert_eq!(
            coordinator.invocation(root).unwrap().state(),
            InvocationState::Executing
        );
    }

    #[test]
    fn three_level_return_plan_rejects_forged_registry_ancestry_atomically() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        let plan = coordinator.prepare_termination(grandchild).unwrap();
        let registry_version = coordinator.registry.version;
        let ledger_version = coordinator.capability_ledger_version();

        coordinator
            .registry
            .records
            .get_mut(&grandchild)
            .unwrap()
            .parent = Some(root);

        assert_eq!(
            coordinator.commit_termination(&plan),
            Err(RuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(coordinator.registry.version, registry_version);
        assert_eq!(coordinator.capability_ledger_version(), ledger_version);
        assert_eq!(
            coordinator.invocation(grandchild).unwrap().parent(),
            Some(root)
        );
        assert_eq!(
            coordinator
                .capability_transfer(child_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Active
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::InTransit {
                transfer: child_transfer
            }
        );
        assert_eq!(
            coordinator
                .capability_transfer(parent_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Active
        );
    }

    #[test]
    fn three_level_abandonment_plan_rejects_forged_registry_owner_atomically() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        let plan = coordinator.prepare_abandonment(grandchild).unwrap();
        let registry_version = coordinator.registry.version;
        let ledger_version = coordinator.capability_ledger_version();

        let forged_owner = CapabilityOwnerId::new_for_test(99);
        coordinator.registry.records.get_mut(&child).unwrap().owner = forged_owner;

        assert_eq!(
            coordinator.commit_abandonment(&plan),
            Err(RuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(coordinator.registry.version, registry_version);
        assert_eq!(coordinator.capability_ledger_version(), ledger_version);
        assert_eq!(coordinator.invocation(child).unwrap().owner(), forged_owner);
        assert_eq!(
            coordinator
                .capability_transfer(child_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Active
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::InTransit {
                transfer: child_transfer
            }
        );
        assert_eq!(
            coordinator
                .capability_transfer(parent_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Active
        );
    }

    #[test]
    fn stale_abandonment_plan_rejects_registry_version_change_atomically() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let plan = coordinator.prepare_abandonment(root).unwrap();
        let ledger_version = coordinator.capability_ledger_version();
        let child = coordinator.prepare_child(root).unwrap();
        let registry_version = coordinator.registry.version;

        assert!(matches!(
            coordinator.commit_abandonment(&plan),
            Err(RuntimeError::StaleTerminationPlan { .. })
        ));
        assert_eq!(coordinator.registry.version, registry_version);
        assert_eq!(coordinator.capability_ledger_version(), ledger_version);
        assert_eq!(
            coordinator.invocation(root).unwrap().state(),
            InvocationState::Executing
        );
        assert_eq!(
            coordinator.invocation(child).unwrap().state(),
            InvocationState::Prepared
        );
    }

    #[test]
    fn rejected_abandonment_preserves_registry_and_ledger_state_and_versions() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let registry_version = coordinator.registry.version;
        let ledger_version = coordinator.capability_ledger_version();

        assert_eq!(
            coordinator.abandon_invocation(root),
            Err(RuntimeError::NonTerminalDescendant(child))
        );
        assert_eq!(coordinator.registry.version, registry_version);
        assert_eq!(coordinator.capability_ledger_version(), ledger_version);
        assert_eq!(
            coordinator.invocation(root).unwrap().state(),
            InvocationState::Executing
        );
        assert_eq!(
            coordinator.invocation(child).unwrap().state(),
            InvocationState::Executing
        );
        assert_eq!(
            coordinator.capability_transfer(transfer).unwrap().state(),
            super::super::capability_runtime::CapabilityTransferState::Active
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::InTransit { transfer }
        );
    }

    #[test]
    fn stale_abandonment_plan_preserves_both_ledgers() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let plan = coordinator.prepare_abandonment(root).unwrap();
        let registry_version = coordinator.registry.version;
        let ledger_version = coordinator.capability_ledger_version();

        coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let changed_ledger_version = coordinator.capability_ledger_version();
        assert!(changed_ledger_version > ledger_version);
        assert!(matches!(
            coordinator.commit_abandonment(&plan),
            Err(RuntimeError::Capability(
                CapabilityRuntimeError::StaleTerminationPlan { .. }
            ))
        ));
        assert_eq!(coordinator.registry.version, registry_version);
        assert_eq!(
            coordinator.invocation(root).unwrap().state(),
            InvocationState::Executing
        );
        assert_eq!(
            coordinator.capability_ledger_version(),
            changed_ledger_version
        );
    }

    #[test]
    fn staged_termination_is_stale_after_an_unrelated_registry_mutation() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();

        let plan = coordinator.prepare_termination(child).unwrap();
        let sibling = coordinator.prepare_child(root).unwrap();
        assert_eq!(sibling.registry_id(), coordinator.registry_id());

        assert!(matches!(
            coordinator.commit_termination(&plan),
            Err(RuntimeError::StaleTerminationPlan { .. })
        ));
        assert_eq!(
            coordinator.invocation(child).unwrap().state(),
            InvocationState::Executing
        );
    }

    #[test]
    fn nested_capability_termination_is_descendant_first_and_atomic() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        assert_eq!(
            coordinator.return_invocation(child),
            Err(RuntimeError::NonTerminalDescendant(grandchild))
        );
        assert_eq!(
            coordinator
                .capability_transfer(child_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Active
        );

        coordinator.return_invocation(grandchild).unwrap();
        assert_eq!(
            coordinator
                .capability_transfer(child_transfer)
                .unwrap()
                .returned_at(),
            Some(1)
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::InTransit {
                transfer: parent_transfer
            }
        );

        coordinator.return_invocation(child).unwrap();
        assert_eq!(
            coordinator
                .capability_transfer(parent_transfer)
                .unwrap()
                .returned_at(),
            Some(2)
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::Available
        );
        coordinator.return_invocation(root).unwrap();
    }

    #[test]
    fn capability_transfer_rejects_return_to_ancestor_without_mutation() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let incoming = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let registry_version = coordinator.registry.version;
        let ledger_version = coordinator.capability_ledger_version();

        let reverse =
            coordinator.transfer_batch(child, &[CapabilityTransferRequest::new(capability, root)]);

        assert!(
            reverse.is_err(),
            "a child must not transfer an inherited capability back to an ancestor"
        );
        assert_eq!(coordinator.registry.version, registry_version);
        assert_eq!(coordinator.capability_ledger_version(), ledger_version);
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::InTransit {
                transfer: incoming
            }
        );
        assert_eq!(
            coordinator.capability_transfer(incoming).unwrap().state(),
            super::super::capability_runtime::CapabilityTransferState::Active
        );
    }

    #[test]
    fn capability_transfer_rejects_sibling_handoff_without_mutation() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);

        let first_child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(first_child).unwrap();
        coordinator.begin_execution(first_child).unwrap();

        let sibling = coordinator.prepare_child(root).unwrap();
        coordinator.commit(sibling).unwrap();
        coordinator.begin_execution(sibling).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let incoming = coordinator
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, first_child)],
            )
            .unwrap()[0];
        let registry_version = coordinator.registry.version;
        let ledger_version = coordinator.capability_ledger_version();

        let sibling_handoff = coordinator.transfer_batch(
            first_child,
            &[CapabilityTransferRequest::new(capability, sibling)],
        );

        assert!(
            sibling_handoff.is_err(),
            "capability transfer ancestry must follow the invocation tree"
        );
        assert_eq!(coordinator.registry.version, registry_version);
        assert_eq!(coordinator.capability_ledger_version(), ledger_version);
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::InTransit {
                transfer: incoming
            }
        );
        assert_eq!(
            coordinator.capability_transfer(incoming).unwrap().state(),
            super::super::capability_runtime::CapabilityTransferState::Active
        );
    }

    #[test]
    fn sequential_child_transfer_after_return_preserves_ledger_structure() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let first_grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(first_grandchild).unwrap();
        coordinator.begin_execution(first_grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let first_child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, first_grandchild)],
            )
            .unwrap()[0];

        coordinator.return_invocation(first_grandchild).unwrap();
        assert_eq!(
            coordinator
                .capability_transfer(first_child_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Returned
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::InTransit {
                transfer: parent_transfer
            }
        );

        let second_grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(second_grandchild).unwrap();
        coordinator.begin_execution(second_grandchild).unwrap();

        let retransfer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            coordinator.transfer_batch(
                child,
                &[CapabilityTransferRequest::new(
                    capability,
                    second_grandchild,
                )],
            )
        }));
        assert!(
            retransfer.is_ok(),
            "sequential re-transfer after child return must not panic after mutating the ledger"
        );
        let second_child_transfer = retransfer.unwrap().unwrap()[0];
        assert_ne!(first_child_transfer, second_child_transfer);
        assert_eq!(
            coordinator
                .capability_transfer(first_child_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Returned
        );
        assert_eq!(
            coordinator
                .capability_transfer(second_child_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Active
        );
        assert!(coordinator.capability_ledger.validate_structure().is_ok());
    }

    #[test]
    fn sequential_child_transfer_after_abandonment_preserves_ledger_structure() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let first_grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(first_grandchild).unwrap();
        coordinator.begin_execution(first_grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, super::super::identity::CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let first_child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, first_grandchild)],
            )
            .unwrap()[0];

        coordinator.abandon_invocation(first_grandchild).unwrap();
        assert_eq!(
            coordinator
                .capability_transfer(first_child_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Abandoned
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            super::super::capability_runtime::CapabilityInstanceState::InTransit {
                transfer: parent_transfer
            }
        );

        let second_grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(second_grandchild).unwrap();
        coordinator.begin_execution(second_grandchild).unwrap();

        let retransfer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            coordinator.transfer_batch(
                child,
                &[CapabilityTransferRequest::new(
                    capability,
                    second_grandchild,
                )],
            )
        }));
        assert!(
            retransfer.is_ok(),
            "sequential re-transfer after child abandonment must not panic after mutating the ledger"
        );
        let second_child_transfer = retransfer.unwrap().unwrap()[0];
        assert_ne!(first_child_transfer, second_child_transfer);
        assert_eq!(
            coordinator
                .capability_transfer(first_child_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Abandoned
        );
        assert_eq!(
            coordinator
                .capability_transfer(second_child_transfer)
                .unwrap()
                .state(),
            super::super::capability_runtime::CapabilityTransferState::Active
        );
        assert!(coordinator.capability_ledger.validate_structure().is_ok());
    }

    #[test]
    fn lifecycle_emits_only_successful_invocation_audit_events() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        assert!(coordinator.audit_events().is_empty());

        let root = coordinator.prepare_root().unwrap();
        assert_eq!(
            coordinator.audit_events(),
            &[RuntimeAuditEvent::new(
                root,
                RuntimeAuditEventKind::InvocationPrepared,
                None,
                None,
                None,
            )]
        );

        coordinator.commit(root).unwrap();
        coordinator.begin_execution(root).unwrap();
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
            ]
        );

        let audit_len = coordinator.audit_events().len();
        assert!(coordinator.commit(root).is_err());
        assert_eq!(coordinator.audit_events().len(), audit_len);

        coordinator.return_invocation(root).unwrap();
        assert_eq!(
            coordinator.audit_events().last().map(|event| event.kind()),
            Some(RuntimeAuditEventKind::InvocationReturned)
        );
        assert_eq!(coordinator.audit_events().len(), audit_len + 1);
    }

    #[test]
    fn abandoned_invocation_emits_abandonment_without_return_event() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);

        let before = coordinator.audit_events().len();
        coordinator.abandon_invocation(root).unwrap();

        assert_eq!(
            coordinator.audit_events().last().map(|event| event.kind()),
            Some(RuntimeAuditEventKind::InvocationAbandoned)
        );
        assert_eq!(coordinator.audit_events().len(), before + 1);
        assert!(
            coordinator
                .audit_events()
                .iter()
                .all(|event| event.kind() != RuntimeAuditEventKind::InvocationReturned)
        );
    }
    #[test]
    fn recorded_audit_validation_accepts_exact_retained_event() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let invocation = coordinator.prepare_root().unwrap();
        let event = coordinator.audit_events()[0];

        assert_eq!(coordinator.validate_audit_event_recorded(event), Ok(()));
        assert_eq!(event.invocation(), invocation);
    }

    #[test]
    fn recorded_audit_validation_rejects_fabricated_lifecycle_event_without_mutation() {
        let verified =
            crate::compile_source("intent release { goal deploy { description \"ship\" } }")
                .expect("source should verify");
        let semantic = crate::SemanticProgram::from_verified(&verified);
        let program = crate::CognitiveIrProgram::from_semantic(semantic);
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let binding = coordinator.bind_cognitive_ir(&program).unwrap();
        let invocation = coordinator.prepare_root().unwrap();
        // Same provenance context and a valid lifecycle state, but not the
        // exact program-root provenance attached to the retained event.
        let fabricated_provenance =
            crate::provenance::ProvenanceId::new(binding.provenance_root().context(), u64::MAX);
        let fabricated = RuntimeAuditEvent::new(
            invocation,
            RuntimeAuditEventKind::InvocationPrepared,
            Some(fabricated_provenance),
            None,
            None,
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(fabricated),
            Err(RuntimeAuditError::ProgramProvenanceMismatch {
                expected: binding.provenance_root(),
                actual: Some(fabricated_provenance),
            })
        );
        assert_eq!(
            coordinator.validate_audit_event_recorded(fabricated),
            Err(RuntimeAuditError::ProgramProvenanceMismatch {
                expected: binding.provenance_root(),
                actual: Some(fabricated_provenance),
            })
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_active_child_transfer_with_terminal_parent() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        coordinator
            .capability_ledger
            .set_transfer_state_for_test(
                parent_transfer,
                CapabilityTransferState::Returned,
                Some(1),
            )
            .unwrap();

        let fabricated = RuntimeAuditEvent::new(
            child,
            RuntimeAuditEventKind::CapabilityTransferStarted,
            None,
            Some(capability),
            Some(child_transfer),
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(fabricated),
            Err(RuntimeAuditError::TransferStateMismatch {
                transfer: parent_transfer,
                expected: CapabilityTransferState::Active,
                actual: CapabilityTransferState::Returned,
            })
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_child_return_after_parent() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        coordinator.return_invocation(grandchild).unwrap();
        coordinator.return_invocation(child).unwrap();

        coordinator
            .capability_ledger
            .set_transfer_state_for_test(child_transfer, CapabilityTransferState::Returned, Some(3))
            .unwrap();

        let fabricated = RuntimeAuditEvent::new(
            grandchild,
            RuntimeAuditEventKind::CapabilityTransferReturned,
            None,
            Some(capability),
            Some(child_transfer),
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(fabricated),
            Err(RuntimeAuditError::ChildReturnedAfterParent {
                child: child_transfer,
                child_returned_at: 3,
                parent: parent_transfer,
                parent_returned_at: 2,
            })
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_consumed_transfer_parent_identity_mismatch() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, CapabilityId::ReadFile)
            .unwrap();
        let unrelated_capability = coordinator
            .grant_capability_internal(root, CapabilityId::WriteFile)
            .unwrap();
        coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap();
        let unrelated_parent_transfer = coordinator
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(unrelated_capability, child)],
            )
            .unwrap()[0];
        let child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        coordinator
            .consume_capability(grandchild, capability)
            .unwrap();
        let consumed_event = *coordinator.audit_events().last().unwrap();
        assert_eq!(
            consumed_event.kind(),
            RuntimeAuditEventKind::CapabilityConsumed
        );
        assert_eq!(consumed_event.transfer(), Some(child_transfer));

        coordinator
            .capability_ledger
            .set_transfer_parent_for_test(child_transfer, Some(unrelated_parent_transfer))
            .unwrap();

        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(consumed_event),
            Err(RuntimeAuditError::TransferAncestryMismatch {
                child: child_transfer,
                parent: unrelated_parent_transfer,
            })
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_consumed_transfer_with_terminal_parent() {
        for parent_state in [
            CapabilityTransferState::Returned,
            CapabilityTransferState::Abandoned,
        ] {
            let mut coordinator = RuntimeCoordinator::new().unwrap();
            let root = executing_root(&mut coordinator);
            let child = coordinator.prepare_child(root).unwrap();
            coordinator.commit(child).unwrap();
            coordinator.begin_execution(child).unwrap();
            let grandchild = coordinator.prepare_child(child).unwrap();
            coordinator.commit(grandchild).unwrap();
            coordinator.begin_execution(grandchild).unwrap();

            let capability = coordinator
                .grant_capability_internal(root, CapabilityId::ReadFile)
                .unwrap();
            let parent_transfer = coordinator
                .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
                .unwrap()[0];
            let child_transfer = coordinator
                .transfer_batch(
                    child,
                    &[CapabilityTransferRequest::new(capability, grandchild)],
                )
                .unwrap()[0];

            coordinator
                .consume_capability(grandchild, capability)
                .unwrap();
            let consumed_event = *coordinator.audit_events().last().unwrap();
            assert_eq!(
                consumed_event.kind(),
                RuntimeAuditEventKind::CapabilityConsumed
            );
            assert_eq!(consumed_event.transfer(), Some(child_transfer));

            let returned_at = (parent_state == CapabilityTransferState::Returned).then_some(1);
            coordinator
                .capability_ledger
                .set_transfer_state_for_test(parent_transfer, parent_state, returned_at)
                .unwrap();

            let before_events = coordinator.audit_events().to_vec();
            let before_registry_version = coordinator.registry.version;
            let before_ledger_version = coordinator.capability_ledger.version();

            assert_eq!(
                coordinator.validate_audit_event_state(consumed_event),
                Err(RuntimeAuditError::InvalidTerminalParentState {
                    child: child_transfer,
                    parent: parent_transfer,
                    event: RuntimeAuditEventKind::CapabilityConsumed,
                    actual: parent_state,
                })
            );
            assert_eq!(coordinator.audit_events(), before_events.as_slice());
            assert_eq!(coordinator.registry.version, before_registry_version);
            assert_eq!(
                coordinator.capability_ledger.version(),
                before_ledger_version
            );
        }
    }

    #[test]
    fn state_backed_audit_validation_rejects_parent_transfer_identity_mismatch() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, CapabilityId::ReadFile)
            .unwrap();
        let unrelated_capability = coordinator
            .grant_capability_internal(root, CapabilityId::WriteFile)
            .unwrap();
        let parent_transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let unrelated_parent_transfer = coordinator
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(unrelated_capability, child)],
            )
            .unwrap()[0];
        let child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        coordinator
            .capability_ledger
            .set_transfer_parent_for_test(child_transfer, Some(unrelated_parent_transfer))
            .unwrap();

        let fabricated = RuntimeAuditEvent::new(
            child,
            RuntimeAuditEventKind::CapabilityTransferStarted,
            None,
            Some(capability),
            Some(child_transfer),
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(fabricated),
            Err(RuntimeAuditError::TransferAncestryMismatch {
                child: child_transfer,
                parent: unrelated_parent_transfer,
            })
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
        assert_ne!(parent_transfer, unrelated_parent_transfer);
    }

    #[test]
    fn state_backed_audit_validation_rejects_terminal_transfer_with_consumed_parent() {
        let mut returned_coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut returned_coordinator);
        let child = returned_coordinator.prepare_child(root).unwrap();
        returned_coordinator.commit(child).unwrap();
        returned_coordinator.begin_execution(child).unwrap();
        let grandchild = returned_coordinator.prepare_child(child).unwrap();
        returned_coordinator.commit(grandchild).unwrap();
        returned_coordinator.begin_execution(grandchild).unwrap();

        let capability = returned_coordinator
            .grant_capability_internal(root, CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = returned_coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_transfer = returned_coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        returned_coordinator.return_invocation(grandchild).unwrap();

        returned_coordinator
            .capability_ledger
            .set_transfer_state_for_test(parent_transfer, CapabilityTransferState::Consumed, None)
            .unwrap();

        let returned_event = RuntimeAuditEvent::new(
            grandchild,
            RuntimeAuditEventKind::CapabilityTransferReturned,
            None,
            Some(capability),
            Some(child_transfer),
        );
        let before_events = returned_coordinator.audit_events().to_vec();
        let before_registry_version = returned_coordinator.registry.version;
        let before_ledger_version = returned_coordinator.capability_ledger.version();

        assert_eq!(
            returned_coordinator.validate_audit_event_state(returned_event),
            Err(RuntimeAuditError::InvalidTerminalParentState {
                child: child_transfer,
                parent: parent_transfer,
                event: RuntimeAuditEventKind::CapabilityTransferReturned,
                actual: CapabilityTransferState::Consumed,
            })
        );
        assert_eq!(
            returned_coordinator.audit_events(),
            before_events.as_slice()
        );
        assert_eq!(
            returned_coordinator.registry.version,
            before_registry_version
        );
        assert_eq!(
            returned_coordinator.capability_ledger.version(),
            before_ledger_version
        );

        let mut abandoned_coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut abandoned_coordinator);
        let child = abandoned_coordinator.prepare_child(root).unwrap();
        abandoned_coordinator.commit(child).unwrap();
        abandoned_coordinator.begin_execution(child).unwrap();
        let grandchild = abandoned_coordinator.prepare_child(child).unwrap();
        abandoned_coordinator.commit(grandchild).unwrap();
        abandoned_coordinator.begin_execution(grandchild).unwrap();

        let capability = abandoned_coordinator
            .grant_capability_internal(root, CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = abandoned_coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_transfer = abandoned_coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];

        abandoned_coordinator
            .abandon_invocation(grandchild)
            .unwrap();

        abandoned_coordinator
            .capability_ledger
            .set_transfer_state_for_test(parent_transfer, CapabilityTransferState::Consumed, None)
            .unwrap();

        let abandoned_event = RuntimeAuditEvent::new(
            grandchild,
            RuntimeAuditEventKind::CapabilityTransferAbandoned,
            None,
            Some(capability),
            Some(child_transfer),
        );
        let before_events = abandoned_coordinator.audit_events().to_vec();
        let before_registry_version = abandoned_coordinator.registry.version;
        let before_ledger_version = abandoned_coordinator.capability_ledger.version();

        assert_eq!(
            abandoned_coordinator.validate_audit_event_state(abandoned_event),
            Err(RuntimeAuditError::InvalidTerminalParentState {
                child: child_transfer,
                parent: parent_transfer,
                event: RuntimeAuditEventKind::CapabilityTransferAbandoned,
                actual: CapabilityTransferState::Consumed,
            })
        );
        assert_eq!(
            abandoned_coordinator.audit_events(),
            before_events.as_slice()
        );
        assert_eq!(
            abandoned_coordinator.registry.version,
            before_registry_version
        );
        assert_eq!(
            abandoned_coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_non_active_transfer_start() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, CapabilityId::ReadFile)
            .unwrap();
        let transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];

        coordinator.return_invocation(child).unwrap();
        let fabricated = RuntimeAuditEvent::new(
            root,
            RuntimeAuditEventKind::CapabilityTransferStarted,
            None,
            Some(capability),
            Some(transfer),
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(fabricated),
            Err(RuntimeAuditError::TransferStateMismatch {
                transfer,
                expected: CapabilityTransferState::Active,
                actual: CapabilityTransferState::Returned,
            })
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn recorded_audit_validation_rejects_fabricated_capability_event_without_mutation() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        // The capability exists, but the child is not its original grant owner.
        // R-A13 rejects this attribution before exact retained-log membership.
        let fabricated = RuntimeAuditEvent::new(
            child,
            RuntimeAuditEventKind::CapabilityGranted,
            None,
            Some(capability),
            None,
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_recorded(fabricated),
            Err(RuntimeAuditError::CapabilityGrantOwnerMismatch {
                invocation: child,
                capability,
            })
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_transfer_between_non_ancestor_invocations() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let source = executing_root(&mut coordinator);
        let unrelated_root = executing_root(&mut coordinator);
        let destination = coordinator.prepare_child(source).unwrap();
        coordinator.commit(destination).unwrap();
        coordinator.begin_execution(destination).unwrap();

        let capability = coordinator
            .grant_capability_internal(source, CapabilityId::ReadFile)
            .unwrap();
        let transfer = coordinator
            .transfer_batch(
                source,
                &[CapabilityTransferRequest::new(capability, destination)],
            )
            .unwrap()[0];
        let started = *coordinator
            .audit_events()
            .iter()
            .find(|event| {
                event.kind() == RuntimeAuditEventKind::CapabilityTransferStarted
                    && event.transfer() == Some(transfer)
            })
            .unwrap();

        // Preserve a structurally valid registry graph while severing the
        // actual source→destination ancestry required by transfer creation.
        coordinator
            .registry
            .records
            .get_mut(&destination)
            .unwrap()
            .parent = Some(unrelated_root);

        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(started),
            Err(RuntimeAuditError::InvocationAncestryMismatch {
                source,
                destination,
            }),
            "a retained transfer event must not validate when its source is no longer an ancestor of its destination"
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_invalid_ancestor_transfer_invocation_ancestry() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);
        let unrelated_root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, CapabilityId::ReadFile)
            .unwrap();
        let parent_transfer = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_transfer = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];
        let started = *coordinator
            .audit_events()
            .iter()
            .find(|event| {
                event.kind() == RuntimeAuditEventKind::CapabilityTransferStarted
                    && event.transfer() == Some(child_transfer)
            })
            .unwrap();

        // The child transfer remains locally ancestry-valid, but its parent
        // transfer no longer has a valid source→destination invocation path.
        coordinator.registry.records.get_mut(&child).unwrap().parent = Some(unrelated_root);
        assert!(coordinator.registry.is_ancestor_or_self(child, grandchild));

        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(started),
            Err(RuntimeAuditError::InvocationAncestryMismatch {
                source: root,
                destination: child,
            }),
            "a child transfer must not validate when an ancestor transfer's invocation ancestry is invalid"
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
        assert_ne!(parent_transfer, child_transfer);
    }

    #[test]
    fn state_backed_audit_validation_rejects_terminal_ancestor_transfer_state() {
        let mut coordinator = RuntimeCoordinator::new().unwrap();
        let root = executing_root(&mut coordinator);

        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();

        let grandchild = coordinator.prepare_child(child).unwrap();
        coordinator.commit(grandchild).unwrap();
        coordinator.begin_execution(grandchild).unwrap();

        let great_grandchild = coordinator.prepare_child(grandchild).unwrap();
        coordinator.commit(great_grandchild).unwrap();
        coordinator.begin_execution(great_grandchild).unwrap();

        let capability = coordinator
            .grant_capability_internal(root, CapabilityId::ReadFile)
            .unwrap();
        let root_to_child = coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap()[0];
        let child_to_grandchild = coordinator
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
            )
            .unwrap()[0];
        let grandchild_to_great_grandchild = coordinator
            .transfer_batch(
                grandchild,
                &[CapabilityTransferRequest::new(capability, great_grandchild)],
            )
            .unwrap()[0];
        let started = *coordinator
            .audit_events()
            .iter()
            .find(|event| {
                event.kind() == RuntimeAuditEventKind::CapabilityTransferStarted
                    && event.transfer() == Some(grandchild_to_great_grandchild)
            })
            .unwrap();

        // Keep the directly referenced transfer and its immediate parent
        // Active, but make the oldest ancestor transfer terminal. The full
        // identity/owner/invocation chain remains connected.
        coordinator
            .capability_ledger
            .set_transfer_state_for_test(root_to_child, CapabilityTransferState::Returned, Some(1))
            .unwrap();

        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(started),
            Err(RuntimeAuditError::InvalidTerminalParentState {
                child: grandchild_to_great_grandchild,
                parent: root_to_child,
                event: RuntimeAuditEventKind::CapabilityTransferStarted,
                actual: CapabilityTransferState::Returned,
            }),
            "a transfer event must not validate when any ancestor transfer is terminal"
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
        assert_eq!(
            coordinator
                .capability_transfer(child_to_grandchild)
                .unwrap()
                .state(),
            CapabilityTransferState::Active
        );
    }

    #[test]
    fn state_backed_audit_validation_rejects_transfer_when_source_ancestry_is_malformed() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();
        coordinator
            .transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)])
            .unwrap();
        let started = *coordinator
            .audit_events()
            .iter()
            .find(|event| event.kind() == RuntimeAuditEventKind::CapabilityTransferStarted)
            .unwrap();

        let missing_parent = InvocationId {
            registry: coordinator.registry_id(),
            sequence: u64::MAX,
        };
        coordinator.registry.records.get_mut(&root).unwrap().parent = Some(missing_parent);

        assert_eq!(
            coordinator.registry.validate_structure(),
            Err(RuntimeError::RegistryInvariantViolation)
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.validate_audit_event_state(started),
            Err(RuntimeAuditError::InvalidInvocationRegistryStructure)
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
    }

    #[test]
    fn transfer_batch_rejects_malformed_registry_ancestry_without_mutation() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let child = coordinator.prepare_child(root).unwrap();
        coordinator.commit(child).unwrap();
        coordinator.begin_execution(child).unwrap();
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();

        let missing_parent = InvocationId {
            registry: coordinator.registry_id(),
            sequence: u64::MAX,
        };
        coordinator.registry.records.get_mut(&root).unwrap().parent = Some(missing_parent);

        assert_eq!(
            coordinator.registry.validate_structure(),
            Err(RuntimeError::RegistryInvariantViolation)
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.transfer_batch(root, &[CapabilityTransferRequest::new(capability, child)],),
            Err(CapabilityRuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            CapabilityInstanceState::Available
        );
    }

    #[test]
    fn grant_capability_rejects_malformed_invocation_registry_without_mutation() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);

        let missing_parent = InvocationId {
            registry: coordinator.registry_id(),
            sequence: u64::MAX,
        };
        coordinator.registry.records.get_mut(&root).unwrap().parent = Some(missing_parent);

        assert_eq!(
            coordinator.registry.validate_structure(),
            Err(RuntimeError::RegistryInvariantViolation)
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();
        let before_instances = coordinator.capability_ledger.instances().count();

        assert_eq!(
            coordinator.grant_capability(&manager, root, CapabilityId::ReadFile),
            Err(CapabilityRuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
        assert_eq!(
            coordinator.capability_ledger.instances().count(),
            before_instances
        );
    }

    #[test]
    fn consume_capability_rejects_malformed_invocation_registry_without_mutation() {
        let (mut coordinator, manager) =
            RuntimeCoordinator::new_with_host_provision_manager().unwrap();
        let root = executing_root(&mut coordinator);
        let capability = coordinator
            .grant_capability(&manager, root, CapabilityId::ReadFile)
            .unwrap();

        let missing_parent = InvocationId {
            registry: coordinator.registry_id(),
            sequence: u64::MAX,
        };
        coordinator.registry.records.get_mut(&root).unwrap().parent = Some(missing_parent);

        assert_eq!(
            coordinator.registry.validate_structure(),
            Err(RuntimeError::RegistryInvariantViolation)
        );
        let before_events = coordinator.audit_events().to_vec();
        let before_registry_version = coordinator.registry.version;
        let before_ledger_version = coordinator.capability_ledger.version();

        assert_eq!(
            coordinator.consume_capability(root, capability),
            Err(CapabilityRuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(coordinator.audit_events(), before_events.as_slice());
        assert_eq!(coordinator.registry.version, before_registry_version);
        assert_eq!(
            coordinator.capability_ledger.version(),
            before_ledger_version
        );
        assert_eq!(
            coordinator.capability_instance(capability).unwrap().state(),
            CapabilityInstanceState::Available
        );
    }
}
