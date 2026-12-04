//! Versioned production capability ledger.
//!
//! This module is deliberately independent from `crate::verify::CapabilityLedger`.
//! The verifier ledger answers a semantic question ("was this capability kind
//! declared?"). This ledger answers a runtime question ("which unique instance
//! exists, who owns it, and what irreversible state transitions occurred?").

use std::collections::{BTreeMap, BTreeSet};

use super::identity::{CapabilityId, CapabilityOwnerId, LedgerId};
use super::runtime::{InvocationId, InvocationState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CapabilityInstanceId {
    ledger: LedgerId,
    sequence: u64,
}

impl CapabilityInstanceId {
    pub const fn ledger_id(self) -> LedgerId {
        self.ledger
    }
    pub const fn value(self) -> u64 {
        self.sequence
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TransferId {
    ledger: LedgerId,
    sequence: u64,
}

impl TransferId {
    pub const fn ledger_id(self) -> LedgerId {
        self.ledger
    }
    pub const fn value(self) -> u64 {
        self.sequence
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityInstanceState {
    Available,
    InTransit { transfer: TransferId },
    Consumed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityTransferState {
    Active,
    Returned,
    Abandoned,
    Consumed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapabilityInstanceRecord {
    id: CapabilityInstanceId,
    kind: CapabilityId,
    owner: CapabilityOwnerId,
    state: CapabilityInstanceState,
}

impl CapabilityInstanceRecord {
    pub const fn id(self) -> CapabilityInstanceId {
        self.id
    }

    pub const fn kind(self) -> CapabilityId {
        self.kind
    }

    pub const fn owner(self) -> CapabilityOwnerId {
        self.owner
    }

    pub const fn state(self) -> CapabilityInstanceState {
        self.state
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapabilityTransferRecord {
    id: TransferId,
    capability: CapabilityInstanceId,
    source_invocation: InvocationId,
    destination_invocation: InvocationId,
    source_owner: CapabilityOwnerId,
    destination_owner: CapabilityOwnerId,
    parent_transfer: Option<TransferId>,
    state: CapabilityTransferState,
    returned_at: Option<u64>,
}

impl CapabilityTransferRecord {
    pub const fn id(self) -> TransferId {
        self.id
    }

    pub const fn capability(self) -> CapabilityInstanceId {
        self.capability
    }

    pub const fn source_invocation(self) -> InvocationId {
        self.source_invocation
    }

    pub const fn destination_invocation(self) -> InvocationId {
        self.destination_invocation
    }

    pub const fn source_owner(self) -> CapabilityOwnerId {
        self.source_owner
    }

    pub const fn destination_owner(self) -> CapabilityOwnerId {
        self.destination_owner
    }

    pub const fn parent_transfer(self) -> Option<TransferId> {
        self.parent_transfer
    }

    pub const fn state(self) -> CapabilityTransferState {
        self.state
    }

    pub const fn returned_at(self) -> Option<u64> {
        self.returned_at
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CapabilityRuntimeError {
    InstanceIdExhausted,
    TransferIdExhausted,
    InstanceLimitReached {
        limit: usize,
    },
    TransferLimitReached {
        limit: usize,
    },
    AuditEventCapacityExhausted {
        limit: usize,
    },
    VersionExhausted,
    InvalidProvisioningAuthority,
    UnknownCapability(CapabilityInstanceId),
    UnknownTransfer(TransferId),
    DuplicateCapability(CapabilityInstanceId),
    CapabilityNotOwned {
        capability: CapabilityInstanceId,
        expected: CapabilityOwnerId,
        actual: CapabilityOwnerId,
    },
    CapabilityNotAvailable(CapabilityInstanceId),
    InvalidInvocationState(InvocationId),
    SameInvocationTransfer(InvocationId),
    InvalidTransferRelationship {
        source: InvocationId,
        destination: InvocationId,
    },
    InvalidTransferState(TransferId),
    RegistryInvariantViolation,
    ReturnSequenceExhausted,
    ReturnSequenceMismatch,
    DuplicateReturnSequence(u64),
    NonMonotonicReturnSequence,
    ChildReturnedAfterParent,
    StaleTerminationPlan {
        expected_version: u64,
        actual_version: u64,
    },
    InvalidTerminationTransfer(TransferId),
    InvalidTerminationAncestry(TransferId),
    ReturnSequenceOverflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapabilityTransferRequest {
    capability: CapabilityInstanceId,
    destination: InvocationId,
}

impl CapabilityTransferRequest {
    pub const fn new(capability: CapabilityInstanceId, destination: InvocationId) -> Self {
        Self {
            capability,
            destination,
        }
    }

    pub const fn capability(self) -> CapabilityInstanceId {
        self.capability
    }

    pub const fn destination(self) -> InvocationId {
        self.destination
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapabilityReturn {
    transfer: TransferId,
    returned_at: u64,
}

impl CapabilityReturn {
    pub const fn transfer(self) -> TransferId {
        self.transfer
    }

    pub const fn returned_at(self) -> u64 {
        self.returned_at
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CapabilityTerminationPlan {
    expected_version: u64,
    invocation: InvocationId,
    transfers: Vec<TransferId>,
    snapshots: Vec<CapabilityTransferRecord>,
}

impl CapabilityTerminationPlan {
    pub(crate) fn transfers(&self) -> &[TransferId] {
        &self.transfers
    }
}

/// Independent staged plan for abandonment. Unlike return plans, committing
/// this plan never allocates or writes a return chronology sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CapabilityAbandonmentPlan {
    expected_version: u64,
    invocation: InvocationId,
    transfers: Vec<TransferId>,
    snapshots: Vec<CapabilityTransferRecord>,
}

impl CapabilityAbandonmentPlan {
    pub(crate) fn transfers(&self) -> &[TransferId] {
        &self.transfers
    }
}

#[derive(Debug, Clone)]
struct PlannedTransfer {
    id: TransferId,
    capability: CapabilityInstanceId,
    source_invocation: InvocationId,
    destination_invocation: InvocationId,
    source_owner: CapabilityOwnerId,
    destination_owner: CapabilityOwnerId,
    parent_transfer: Option<TransferId>,
}

#[derive(Debug)]
pub struct CapabilityLedger {
    ledger_id: LedgerId,
    version: u64,
    next_instance_id: Option<u64>,
    next_transfer_id: Option<u64>,
    next_return_sequence: Option<u64>,
    max_instances: usize,
    max_transfers: usize,
    #[cfg(test)]
    return_sequence_floor: u64,
    instances: BTreeMap<CapabilityInstanceId, CapabilityInstanceRecord>,
    transfers: BTreeMap<TransferId, CapabilityTransferRecord>,
}

impl CapabilityLedger {
    #[cfg(test)]
    pub(crate) fn new(ledger_id: LedgerId) -> Self {
        Self::new_with_limits(ledger_id, 4_096, 16_384)
    }

    pub(crate) fn new_with_limits(
        ledger_id: LedgerId,
        max_instances: usize,
        max_transfers: usize,
    ) -> Self {
        Self {
            ledger_id,
            version: 0,
            next_instance_id: Some(1),
            next_transfer_id: Some(1),
            next_return_sequence: Some(1),
            max_instances,
            max_transfers,
            #[cfg(test)]
            return_sequence_floor: 1,
            instances: BTreeMap::new(),
            transfers: BTreeMap::new(),
        }
    }

    pub const fn ledger_id(&self) -> LedgerId {
        self.ledger_id
    }

    pub const fn version(&self) -> u64 {
        self.version
    }

    #[cfg(test)]
    pub(crate) const fn next_return_sequence(&self) -> Option<u64> {
        self.next_return_sequence
    }

    pub fn instance(&self, id: CapabilityInstanceId) -> Option<&CapabilityInstanceRecord> {
        self.instances.get(&id)
    }

    pub fn transfer(&self, id: TransferId) -> Option<&CapabilityTransferRecord> {
        self.transfers.get(&id)
    }

    pub fn instances(&self) -> impl Iterator<Item = &CapabilityInstanceRecord> {
        self.instances.values()
    }

    pub fn transfers(&self) -> impl Iterator<Item = &CapabilityTransferRecord> {
        self.transfers.values()
    }

    #[cfg(test)]
    pub(super) fn set_transfer_parent_for_test(
        &mut self,
        transfer: TransferId,
        parent_transfer: Option<TransferId>,
    ) -> Result<(), CapabilityRuntimeError> {
        let record = self
            .transfers
            .get_mut(&transfer)
            .ok_or(CapabilityRuntimeError::UnknownTransfer(transfer))?;
        record.parent_transfer = parent_transfer;
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn set_transfer_state_for_test(
        &mut self,
        transfer: TransferId,
        state: CapabilityTransferState,
        returned_at: Option<u64>,
    ) -> Result<(), CapabilityRuntimeError> {
        let record = self
            .transfers
            .get_mut(&transfer)
            .ok_or(CapabilityRuntimeError::UnknownTransfer(transfer))?;
        record.state = state;
        record.returned_at = returned_at;
        Ok(())
    }

    /// Mint one capability instance for a coordinator-resolved owner.
    ///
    /// The owner identity is supplied by the engine, not manufactured by the
    /// caller. This method is crate-private so bootstrap/grant authority stays
    /// inside the engine boundary.
    pub(crate) fn grant(
        &mut self,
        owner: CapabilityOwnerId,
        kind: CapabilityId,
    ) -> Result<CapabilityInstanceId, CapabilityRuntimeError> {
        self.validate_structure()?;
        if self.instances.len() >= self.max_instances {
            return Err(CapabilityRuntimeError::InstanceLimitReached {
                limit: self.max_instances,
            });
        }

        let next_version = self.next_version()?;
        let sequence = self
            .next_instance_id
            .ok_or(CapabilityRuntimeError::InstanceIdExhausted)?;
        let next_instance_id = sequence.checked_add(1);

        let id = CapabilityInstanceId {
            ledger: self.ledger_id,
            sequence,
        };
        self.instances.insert(
            id,
            CapabilityInstanceRecord {
                id,
                kind,
                owner,
                state: CapabilityInstanceState::Available,
            },
        );
        self.next_instance_id = next_instance_id;
        self.version = next_version;
        Ok(id)
    }

    /// Preflight every requested transfer before changing any ledger state.
    ///
    /// Destination owners/states are resolved by the coordinator. The ledger
    /// never accepts a caller-supplied owner identity as transfer authority.
    pub(crate) fn transfer_batch<F>(
        &mut self,
        source_invocation: InvocationId,
        requests: &[CapabilityTransferRequest],
        resolve_invocation: F,
    ) -> Result<Vec<TransferId>, CapabilityRuntimeError>
    where
        F: Fn(InvocationId) -> Option<(CapabilityOwnerId, InvocationState)>,
    {
        self.validate_structure()?;
        let resulting_transfer_count = self.transfers.len().checked_add(requests.len()).ok_or(
            CapabilityRuntimeError::TransferLimitReached {
                limit: self.max_transfers,
            },
        )?;
        if resulting_transfer_count > self.max_transfers {
            return Err(CapabilityRuntimeError::TransferLimitReached {
                limit: self.max_transfers,
            });
        }

        let Some((source_owner, source_state)) = resolve_invocation(source_invocation) else {
            return Err(CapabilityRuntimeError::InvalidInvocationState(
                source_invocation,
            ));
        };
        if source_state != InvocationState::Executing {
            return Err(CapabilityRuntimeError::InvalidInvocationState(
                source_invocation,
            ));
        }

        let mut seen = BTreeSet::new();
        let mut planned = Vec::with_capacity(requests.len());
        let mut next_transfer_id = self.next_transfer_id;

        for request in requests {
            if !seen.insert(request.capability) {
                return Err(CapabilityRuntimeError::DuplicateCapability(
                    request.capability,
                ));
            }

            let instance = self.instances.get(&request.capability).ok_or(
                CapabilityRuntimeError::UnknownCapability(request.capability),
            )?;

            if instance.owner != source_owner {
                return Err(CapabilityRuntimeError::CapabilityNotOwned {
                    capability: request.capability,
                    expected: source_owner,
                    actual: instance.owner,
                });
            }

            if matches!(instance.state, CapabilityInstanceState::Consumed) {
                return Err(CapabilityRuntimeError::CapabilityNotAvailable(
                    request.capability,
                ));
            }

            if request.destination == source_invocation {
                return Err(CapabilityRuntimeError::SameInvocationTransfer(
                    source_invocation,
                ));
            }

            let Some((destination_owner, destination_state)) =
                resolve_invocation(request.destination)
            else {
                return Err(CapabilityRuntimeError::InvalidInvocationState(
                    request.destination,
                ));
            };
            if destination_state != InvocationState::Executing {
                return Err(CapabilityRuntimeError::InvalidInvocationState(
                    request.destination,
                ));
            }

            let transfer_sequence =
                next_transfer_id.ok_or(CapabilityRuntimeError::TransferIdExhausted)?;
            next_transfer_id = transfer_sequence.checked_add(1);

            let parent_transfer = match instance.state {
                CapabilityInstanceState::Available => None,
                CapabilityInstanceState::InTransit { transfer } => {
                    let parent = self
                        .transfers
                        .get(&transfer)
                        .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
                    if parent.state != CapabilityTransferState::Active
                        || parent.destination_invocation != source_invocation
                        || parent.destination_owner != source_owner
                    {
                        return Err(CapabilityRuntimeError::RegistryInvariantViolation);
                    }
                    Some(transfer)
                }
                CapabilityInstanceState::Consumed => {
                    return Err(CapabilityRuntimeError::CapabilityNotAvailable(
                        request.capability,
                    ));
                }
            };

            planned.push(PlannedTransfer {
                id: TransferId {
                    ledger: self.ledger_id,
                    sequence: transfer_sequence,
                },
                capability: request.capability,
                source_invocation,
                destination_invocation: request.destination,
                source_owner,
                destination_owner,
                parent_transfer,
            });
        }

        if requests.is_empty() {
            return Ok(Vec::new());
        }
        let next_version = self.next_version()?;

        // Every fallible lookup has completed in the preflight phase. The
        // mutation phase therefore contains no recoverable failure path.
        for plan in &planned {
            let instance = self
                .instances
                .get_mut(&plan.capability)
                .expect("preflighted capability instance");
            instance.owner = plan.destination_owner;
            instance.state = CapabilityInstanceState::InTransit { transfer: plan.id };

            self.transfers.insert(
                plan.id,
                CapabilityTransferRecord {
                    id: plan.id,
                    capability: plan.capability,
                    source_invocation: plan.source_invocation,
                    destination_invocation: plan.destination_invocation,
                    source_owner: plan.source_owner,
                    destination_owner: plan.destination_owner,
                    parent_transfer: plan.parent_transfer,
                    state: CapabilityTransferState::Active,
                    returned_at: None,
                },
            );
        }

        self.next_transfer_id = next_transfer_id;
        self.version = next_version;
        debug_assert!(self.validate_structure().is_ok());
        Ok(planned.into_iter().map(|plan| plan.id).collect())
    }

    /// Irreversibly consume an available capability instance.
    pub(crate) fn consume<F>(
        &mut self,
        invocation: InvocationId,
        capability: CapabilityInstanceId,
        resolve_invocation: F,
    ) -> Result<(), CapabilityRuntimeError>
    where
        F: Fn(InvocationId) -> Option<(CapabilityOwnerId, InvocationState)>,
    {
        self.validate_structure()?;

        let Some((owner, state)) = resolve_invocation(invocation) else {
            return Err(CapabilityRuntimeError::InvalidInvocationState(invocation));
        };
        if state != InvocationState::Executing {
            return Err(CapabilityRuntimeError::InvalidInvocationState(invocation));
        }

        let instance = self
            .instances
            .get(&capability)
            .ok_or(CapabilityRuntimeError::UnknownCapability(capability))?;

        if instance.owner != owner {
            return Err(CapabilityRuntimeError::CapabilityNotOwned {
                capability,
                expected: owner,
                actual: instance.owner,
            });
        }

        let active_transfer = match instance.state {
            CapabilityInstanceState::Available => None,
            CapabilityInstanceState::InTransit { transfer } => Some(transfer),
            CapabilityInstanceState::Consumed => {
                return Err(CapabilityRuntimeError::CapabilityNotAvailable(capability));
            }
        };

        if let Some(transfer) = active_transfer {
            let transfer_record = self
                .transfers
                .get(&transfer)
                .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
            if transfer_record.state != CapabilityTransferState::Active
                || transfer_record.destination_invocation != invocation
                || transfer_record.destination_owner != owner
            {
                return Err(CapabilityRuntimeError::CapabilityNotAvailable(capability));
            }
        }

        let next_version = self.next_version()?;
        // Both the instance and optional transfer were validated above.
        // Do not introduce a fallible operation after the first mutation.
        let instance = self
            .instances
            .get_mut(&capability)
            .expect("preflighted capability instance");
        instance.state = CapabilityInstanceState::Consumed;

        if let Some(transfer) = active_transfer {
            let transfer_record = self
                .transfers
                .get_mut(&transfer)
                .expect("preflighted active transfer");
            transfer_record.state = CapabilityTransferState::Consumed;
        }

        self.version = next_version;

        debug_assert!(self.validate_structure().is_ok());
        Ok(())
    }

    /// Stage termination of one executing invocation.
    ///
    /// The plan captures the ledger version and the exact active incoming
    /// transfer set. No return sequence is allocated during planning. A plan
    /// therefore becomes stale as soon as any other ledger mutation occurs.
    pub(crate) fn plan_termination<F>(
        &self,
        invocation: InvocationId,
        resolve_invocation: F,
    ) -> Result<CapabilityTerminationPlan, CapabilityRuntimeError>
    where
        F: Fn(InvocationId) -> Option<InvocationState>,
    {
        self.validate_structure()?;

        let state = resolve_invocation(invocation)
            .ok_or(CapabilityRuntimeError::InvalidInvocationState(invocation))?;
        if state != InvocationState::Executing {
            return Err(CapabilityRuntimeError::InvalidInvocationState(invocation));
        }

        let snapshots = self
            .transfers
            .values()
            .filter(|record| {
                record.destination_invocation == invocation
                    && record.state == CapabilityTransferState::Active
            })
            .copied()
            .collect::<Vec<_>>();
        let transfers = snapshots.iter().map(|record| record.id).collect();

        Ok(CapabilityTerminationPlan {
            expected_version: self.version,
            invocation,
            transfers,
            snapshots,
        })
    }

    /// Stage abandonment without creating return chronology.
    pub(crate) fn plan_abandonment<F>(
        &self,
        invocation: InvocationId,
        resolve_invocation: F,
    ) -> Result<CapabilityAbandonmentPlan, CapabilityRuntimeError>
    where
        F: Fn(InvocationId) -> Option<InvocationState>,
    {
        self.validate_structure()?;
        if resolve_invocation(invocation) != Some(InvocationState::Executing) {
            return Err(CapabilityRuntimeError::InvalidInvocationState(invocation));
        }

        let snapshots = self
            .transfers
            .values()
            .filter(|record| {
                record.destination_invocation == invocation
                    && record.state == CapabilityTransferState::Active
            })
            .copied()
            .collect::<Vec<_>>();
        let transfers = snapshots.iter().map(|record| record.id).collect();

        Ok(CapabilityAbandonmentPlan {
            expected_version: self.version,
            invocation,
            transfers,
            snapshots,
        })
    }

    /// Commit abandonment after validating the complete transfer set and
    /// ancestry. All checks precede mutation; no returned_at value is touched.
    pub(crate) fn commit_abandonment(
        &mut self,
        plan: &CapabilityAbandonmentPlan,
    ) -> Result<(), CapabilityRuntimeError> {
        if self.version != plan.expected_version {
            return Err(CapabilityRuntimeError::StaleTerminationPlan {
                expected_version: plan.expected_version,
                actual_version: self.version,
            });
        }

        let next_version = self.next_version()?;
        if plan.transfers.len() != plan.snapshots.len()
            || plan
                .transfers
                .iter()
                .zip(&plan.snapshots)
                .any(|(id, snapshot)| *id != snapshot.id)
        {
            return Err(CapabilityRuntimeError::InvalidTerminationTransfer(
                plan.transfers.first().copied().unwrap_or(TransferId {
                    ledger: self.ledger_id,
                    sequence: 0,
                }),
            ));
        }

        for (transfer_id, snapshot) in plan.transfers.iter().zip(&plan.snapshots) {
            let record = self.transfers.get(transfer_id).ok_or(
                CapabilityRuntimeError::InvalidTerminationTransfer(*transfer_id),
            )?;
            if record != snapshot {
                if record.source_invocation != snapshot.source_invocation
                    || record.destination_invocation != snapshot.destination_invocation
                    || record.source_owner != snapshot.source_owner
                    || record.destination_owner != snapshot.destination_owner
                {
                    return Err(CapabilityRuntimeError::InvalidTerminationAncestry(
                        *transfer_id,
                    ));
                }
                return Err(CapabilityRuntimeError::InvalidTerminationTransfer(
                    *transfer_id,
                ));
            }
        }

        self.validate_structure()?;
        let expected: Vec<_> = self
            .transfers
            .values()
            .filter(|record| {
                record.destination_invocation == plan.invocation
                    && record.state == CapabilityTransferState::Active
            })
            .map(|record| record.id)
            .collect();
        if expected != plan.transfers {
            return Err(CapabilityRuntimeError::InvalidTerminationTransfer(
                plan.transfers.first().copied().unwrap_or(TransferId {
                    ledger: self.ledger_id,
                    sequence: 0,
                }),
            ));
        }

        let mut staged = Vec::with_capacity(plan.transfers.len());
        for (transfer_id, snapshot) in plan.transfers.iter().zip(&plan.snapshots) {
            let record = self.transfers.get(transfer_id).ok_or(
                CapabilityRuntimeError::InvalidTerminationTransfer(*transfer_id),
            )?;
            if record != snapshot {
                return Err(CapabilityRuntimeError::InvalidTerminationTransfer(
                    *transfer_id,
                ));
            }
            if record.state != CapabilityTransferState::Active
                || record.destination_invocation != plan.invocation
                || record.returned_at.is_some()
            {
                return Err(CapabilityRuntimeError::InvalidTerminationTransfer(
                    *transfer_id,
                ));
            }
            let instance = self
                .instances
                .get(&record.capability)
                .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
            let consumed = match instance.state {
                CapabilityInstanceState::InTransit { transfer } if transfer == *transfer_id => {
                    false
                }
                CapabilityInstanceState::Consumed => true,
                _ => return Err(CapabilityRuntimeError::RegistryInvariantViolation),
            };
            if let Some(parent_id) = record.parent_transfer {
                let parent = self.transfers.get(&parent_id).ok_or(
                    CapabilityRuntimeError::InvalidTerminationAncestry(*transfer_id),
                )?;
                if parent_id >= *transfer_id
                    || parent.state != CapabilityTransferState::Active
                    || parent.capability != record.capability
                    || parent.destination_invocation != record.source_invocation
                    || parent.destination_owner != record.source_owner
                {
                    return Err(CapabilityRuntimeError::InvalidTerminationAncestry(
                        *transfer_id,
                    ));
                }
            }
            staged.push((
                *transfer_id,
                record.capability,
                record.source_owner,
                record.parent_transfer,
                consumed,
            ));
        }

        // No fallible operation remains after this point. A consumed
        // descendant closes its still-active ancestor as Consumed; an
        // in-transit capability is restored and the transfer is Abandoned.
        for (transfer_id, capability, source_owner, parent_transfer, consumed) in staged {
            let instance = self
                .instances
                .get_mut(&capability)
                .expect("preflighted instance");
            let record = self
                .transfers
                .get_mut(&transfer_id)
                .expect("preflighted transfer");
            if consumed {
                record.state = CapabilityTransferState::Consumed;
            } else {
                instance.owner = source_owner;
                instance.state = match parent_transfer {
                    Some(parent) => CapabilityInstanceState::InTransit { transfer: parent },
                    None => CapabilityInstanceState::Available,
                };
                record.state = CapabilityTransferState::Abandoned;
            }
            record.returned_at = None;
        }

        self.version = next_version;
        debug_assert!(self.validate_structure().is_ok());
        Ok(())
    }

    /// Commit a previously staged termination.
    ///
    /// Every failure is detected before the first mutation. Return sequence
    /// numbers are allocated privately here, in transfer-ID order, and only
    /// for transfers whose capability remains in transit. Consumed capabilities
    /// close their active transfer without receiving a return sequence.
    pub(crate) fn commit_termination<F>(
        &mut self,
        plan: &CapabilityTerminationPlan,
        resolve_invocation: F,
    ) -> Result<Vec<CapabilityReturn>, CapabilityRuntimeError>
    where
        F: Fn(InvocationId) -> Option<InvocationState>,
    {
        self.validate_structure()?;

        if self.version != plan.expected_version {
            return Err(CapabilityRuntimeError::StaleTerminationPlan {
                expected_version: plan.expected_version,
                actual_version: self.version,
            });
        }

        let state = resolve_invocation(plan.invocation).ok_or(
            CapabilityRuntimeError::InvalidInvocationState(plan.invocation),
        )?;
        if state != InvocationState::Executing {
            return Err(CapabilityRuntimeError::InvalidInvocationState(
                plan.invocation,
            ));
        }

        let next_version = self.next_version()?;
        let mut next_return_sequence = self.next_return_sequence;
        let mut staged_returns = Vec::new();

        if plan.transfers.len() != plan.snapshots.len()
            || plan
                .transfers
                .iter()
                .zip(&plan.snapshots)
                .any(|(id, snapshot)| *id != snapshot.id)
        {
            return Err(CapabilityRuntimeError::InvalidTerminationTransfer(
                plan.transfers.first().copied().unwrap_or(TransferId {
                    ledger: self.ledger_id,
                    sequence: 0,
                }),
            ));
        }

        for (transfer_id, snapshot) in plan.transfers.iter().zip(&plan.snapshots) {
            let record = self.transfers.get(transfer_id).ok_or(
                CapabilityRuntimeError::InvalidTerminationTransfer(*transfer_id),
            )?;
            if record != snapshot {
                return Err(CapabilityRuntimeError::InvalidTerminationTransfer(
                    *transfer_id,
                ));
            }
            if record.state != CapabilityTransferState::Active
                || record.destination_invocation != plan.invocation
            {
                return Err(CapabilityRuntimeError::InvalidTerminationTransfer(
                    *transfer_id,
                ));
            }

            let instance = self
                .instances
                .get(&record.capability)
                .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;

            match instance.state {
                CapabilityInstanceState::InTransit { transfer } if transfer == *transfer_id => {
                    if let Some(parent_transfer) = record.parent_transfer {
                        let parent = self.transfers.get(&parent_transfer).ok_or(
                            CapabilityRuntimeError::InvalidTerminationAncestry(*transfer_id),
                        )?;
                        if parent.state != CapabilityTransferState::Active
                            || parent.destination_invocation != record.source_invocation
                            || parent.capability != record.capability
                            || parent.destination_owner != record.source_owner
                        {
                            return Err(CapabilityRuntimeError::InvalidTerminationAncestry(
                                *transfer_id,
                            ));
                        }
                    }

                    let sequence = next_return_sequence
                        .ok_or(CapabilityRuntimeError::ReturnSequenceExhausted)?;
                    next_return_sequence = sequence.checked_add(1);
                    staged_returns.push(CapabilityReturn {
                        transfer: *transfer_id,
                        returned_at: sequence,
                    });
                }
                CapabilityInstanceState::Consumed => {}
                _ => {
                    return Err(CapabilityRuntimeError::RegistryInvariantViolation);
                }
            }
        }

        for staged in &staged_returns {
            let record = self
                .transfers
                .get(&staged.transfer)
                .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
            if let Some(parent_transfer) = record.parent_transfer {
                if let Some(parent) = self.transfers.get(&parent_transfer) {
                    if parent.state == CapabilityTransferState::Returned {
                        let parent_sequence = parent
                            .returned_at
                            .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
                        if staged.returned_at >= parent_sequence {
                            return Err(CapabilityRuntimeError::ChildReturnedAfterParent);
                        }
                    } else if parent.state != CapabilityTransferState::Active {
                        return Err(CapabilityRuntimeError::InvalidTerminationAncestry(
                            staged.transfer,
                        ));
                    }
                } else {
                    return Err(CapabilityRuntimeError::InvalidTerminationAncestry(
                        staged.transfer,
                    ));
                }
            }
        }

        for transfer_id in &plan.transfers {
            let record = *self
                .transfers
                .get(transfer_id)
                .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
            // The complete mutation set was preflighted above; these lookups
            // cannot fail without violating an internal invariant.
            let instance = self
                .instances
                .get_mut(&record.capability)
                .expect("preflighted capability instance");

            if let Some(staged) = staged_returns
                .iter()
                .find(|item| item.transfer == *transfer_id)
            {
                if let Some(parent_transfer) = record.parent_transfer {
                    instance.owner = record.source_owner;
                    instance.state = CapabilityInstanceState::InTransit {
                        transfer: parent_transfer,
                    };
                } else {
                    instance.owner = record.source_owner;
                    instance.state = CapabilityInstanceState::Available;
                }

                let record = self
                    .transfers
                    .get_mut(transfer_id)
                    .expect("preflighted transfer");
                record.state = CapabilityTransferState::Returned;
                record.returned_at = Some(staged.returned_at);
            } else {
                instance.state = CapabilityInstanceState::Consumed;
                let record = self
                    .transfers
                    .get_mut(transfer_id)
                    .expect("preflighted transfer");
                record.state = CapabilityTransferState::Consumed;
            }
        }

        self.next_return_sequence = next_return_sequence;
        self.version = next_version;
        debug_assert!(self.validate_structure().is_ok());
        Ok(staged_returns)
    }

    /// Validate all internal ownership, transfer, ancestry, and sequence invariants.
    pub(crate) fn validate_structure(&self) -> Result<(), CapabilityRuntimeError> {
        let mut seen_return_sequences = BTreeSet::new();
        let mut max_return_sequence: Option<u64> = None;

        for (id, instance) in &self.instances {
            if id.ledger_id() != self.ledger_id
                || instance.id.ledger_id() != self.ledger_id
                || *id != instance.id
            {
                return Err(CapabilityRuntimeError::RegistryInvariantViolation);
            }

            if let CapabilityInstanceState::InTransit { transfer } = instance.state {
                let record = self
                    .transfers
                    .get(&transfer)
                    .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
                if record.capability != *id || record.state != CapabilityTransferState::Active {
                    return Err(CapabilityRuntimeError::RegistryInvariantViolation);
                }
                if instance.owner != record.destination_owner {
                    return Err(CapabilityRuntimeError::RegistryInvariantViolation);
                }
            }
        }

        for (id, transfer) in &self.transfers {
            if id.ledger_id() != self.ledger_id
                || transfer.id.ledger_id() != self.ledger_id
                || transfer.capability.ledger_id() != self.ledger_id
                || transfer
                    .parent_transfer
                    .is_some_and(|parent| parent.ledger_id() != self.ledger_id)
                || *id != transfer.id
            {
                return Err(CapabilityRuntimeError::RegistryInvariantViolation);
            }

            let instance = self
                .instances
                .get(&transfer.capability)
                .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;

            if let Some(parent_id) = transfer.parent_transfer {
                let parent = self
                    .transfers
                    .get(&parent_id)
                    .ok_or(CapabilityRuntimeError::InvalidTerminationAncestry(*id))?;
                if parent.capability != transfer.capability
                    || parent.destination_invocation != transfer.source_invocation
                    || parent.destination_owner != transfer.source_owner
                {
                    return Err(CapabilityRuntimeError::InvalidTerminationAncestry(*id));
                }
                if parent_id >= *id {
                    return Err(CapabilityRuntimeError::InvalidTerminationAncestry(*id));
                }
            }

            match transfer.state {
                CapabilityTransferState::Active => {
                    if transfer.returned_at.is_some() {
                        return Err(CapabilityRuntimeError::RegistryInvariantViolation);
                    }

                    // An active transfer may be an ancestor of the current
                    // in-transit transfer, or of a consumed descendant whose
                    // invocation has not yet reached its terminal state.
                    let is_active_ancestor = match instance.state {
                        CapabilityInstanceState::InTransit {
                            transfer: current_transfer,
                        } => {
                            let mut cursor = Some(current_transfer);
                            let mut found = false;
                            while let Some(cursor_id) = cursor {
                                if cursor_id == *id {
                                    found = true;
                                    break;
                                }
                                cursor = self
                                    .transfers
                                    .get(&cursor_id)
                                    .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?
                                    .parent_transfer;
                            }
                            found
                        }
                        CapabilityInstanceState::Consumed => {
                            let mut found = false;
                            for candidate in self.transfers.values() {
                                if candidate.capability != transfer.capability
                                    || candidate.state != CapabilityTransferState::Consumed
                                {
                                    continue;
                                }
                                let mut cursor = candidate.parent_transfer;
                                while let Some(parent_id) = cursor {
                                    if parent_id == *id {
                                        found = true;
                                        break;
                                    }
                                    cursor = self
                                        .transfers
                                        .get(&parent_id)
                                        .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?
                                        .parent_transfer;
                                }
                                if found {
                                    break;
                                }
                            }
                            found
                        }
                        CapabilityInstanceState::Available => false,
                    };
                    if !is_active_ancestor {
                        return Err(CapabilityRuntimeError::RegistryInvariantViolation);
                    }

                    if let Some(parent_id) = transfer.parent_transfer {
                        let parent = self
                            .transfers
                            .get(&parent_id)
                            .ok_or(CapabilityRuntimeError::InvalidTerminationAncestry(*id))?;
                        if parent.state != CapabilityTransferState::Active {
                            return Err(CapabilityRuntimeError::InvalidTerminationAncestry(*id));
                        }
                    }
                }
                CapabilityTransferState::Returned => {
                    let sequence = transfer
                        .returned_at
                        .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
                    if sequence == 0 {
                        return Err(CapabilityRuntimeError::NonMonotonicReturnSequence);
                    }
                    if !seen_return_sequences.insert(sequence) {
                        return Err(CapabilityRuntimeError::DuplicateReturnSequence(sequence));
                    }
                    max_return_sequence =
                        Some(max_return_sequence.map_or(sequence, |max| max.max(sequence)));

                    match transfer.parent_transfer {
                        None => {}
                        Some(parent_id) => {
                            let parent = self
                                .transfers
                                .get(&parent_id)
                                .ok_or(CapabilityRuntimeError::InvalidTerminationAncestry(*id))?;
                            match parent.state {
                                CapabilityTransferState::Active => {
                                    if !self.instance_remains_within_active_transfer(
                                        parent_id,
                                        transfer.capability,
                                        instance,
                                    )? {
                                        return Err(
                                            CapabilityRuntimeError::RegistryInvariantViolation,
                                        );
                                    }
                                }
                                CapabilityTransferState::Returned => {
                                    let parent_sequence = parent.returned_at.ok_or(
                                        CapabilityRuntimeError::RegistryInvariantViolation,
                                    )?;
                                    if sequence >= parent_sequence {
                                        return Err(
                                            CapabilityRuntimeError::ChildReturnedAfterParent,
                                        );
                                    }
                                    // Once the parent transfer has also returned,
                                    // ownership has propagated all the way to the
                                    // parent's source, not the child's former source.
                                    if instance.state != CapabilityInstanceState::Available
                                        || instance.owner != parent.source_owner
                                    {
                                        return Err(
                                            CapabilityRuntimeError::RegistryInvariantViolation,
                                        );
                                    }
                                }
                                CapabilityTransferState::Abandoned => {
                                    if parent.returned_at.is_some()
                                        || instance.state != CapabilityInstanceState::Available
                                        || instance.owner != parent.source_owner
                                    {
                                        return Err(
                                            CapabilityRuntimeError::RegistryInvariantViolation,
                                        );
                                    }
                                }
                                CapabilityTransferState::Consumed => {
                                    return Err(
                                        CapabilityRuntimeError::InvalidTerminationAncestry(*id),
                                    );
                                }
                            }
                        }
                    }
                }
                CapabilityTransferState::Abandoned => {
                    if transfer.returned_at.is_some() {
                        return Err(CapabilityRuntimeError::RegistryInvariantViolation);
                    }
                    match transfer.parent_transfer {
                        None => {}
                        Some(parent_id) => {
                            let parent = self
                                .transfers
                                .get(&parent_id)
                                .ok_or(CapabilityRuntimeError::InvalidTerminationAncestry(*id))?;
                            match parent.state {
                                CapabilityTransferState::Active => {
                                    if !self.instance_remains_within_active_transfer(
                                        parent_id,
                                        transfer.capability,
                                        instance,
                                    )? {
                                        return Err(
                                            CapabilityRuntimeError::RegistryInvariantViolation,
                                        );
                                    }
                                }
                                CapabilityTransferState::Returned
                                | CapabilityTransferState::Abandoned => {
                                    if instance.state != CapabilityInstanceState::Available
                                        || instance.owner != parent.source_owner
                                    {
                                        return Err(
                                            CapabilityRuntimeError::RegistryInvariantViolation,
                                        );
                                    }
                                }
                                CapabilityTransferState::Consumed => {
                                    return Err(
                                        CapabilityRuntimeError::InvalidTerminationAncestry(*id),
                                    );
                                }
                            }
                        }
                    }
                }
                CapabilityTransferState::Consumed => {
                    if transfer.returned_at.is_some()
                        || instance.state != CapabilityInstanceState::Consumed
                    {
                        return Err(CapabilityRuntimeError::RegistryInvariantViolation);
                    }
                    if let Some(parent_id) = transfer.parent_transfer {
                        let parent = self
                            .transfers
                            .get(&parent_id)
                            .ok_or(CapabilityRuntimeError::InvalidTerminationAncestry(*id))?;
                        if matches!(
                            parent.state,
                            CapabilityTransferState::Returned | CapabilityTransferState::Abandoned
                        ) {
                            return Err(CapabilityRuntimeError::InvalidTerminationAncestry(*id));
                        }
                    }
                }
            }
        }

        #[cfg(test)]
        let first_return_sequence = self.return_sequence_floor;
        #[cfg(not(test))]
        let first_return_sequence = 1u64;

        match (max_return_sequence, self.next_return_sequence) {
            (None, Some(next)) if next == first_return_sequence => {}
            (Some(max), Some(next)) if max < u64::MAX && next == max + 1 => {
                let mut expected = first_return_sequence;
                for actual in &seen_return_sequences {
                    if *actual != expected {
                        return Err(CapabilityRuntimeError::NonMonotonicReturnSequence);
                    }
                    expected = expected
                        .checked_add(1)
                        .ok_or(CapabilityRuntimeError::ReturnSequenceOverflow)?;
                }
                if expected != next {
                    return Err(CapabilityRuntimeError::ReturnSequenceMismatch);
                }
            }
            (Some(u64::MAX), None) => {
                let mut expected = first_return_sequence;
                for actual in &seen_return_sequences {
                    if *actual != expected {
                        return Err(CapabilityRuntimeError::NonMonotonicReturnSequence);
                    }
                    if *actual != u64::MAX {
                        expected = expected
                            .checked_add(1)
                            .ok_or(CapabilityRuntimeError::ReturnSequenceOverflow)?;
                    }
                }
                if expected != u64::MAX {
                    return Err(CapabilityRuntimeError::ReturnSequenceMismatch);
                }
            }
            _ => return Err(CapabilityRuntimeError::RegistryInvariantViolation),
        }

        Ok(())
    }

    /// Check that the current capability state still descends from an
    /// active transfer. Historical returned/abandoned siblings must not
    /// require the instance to remain directly attached to their parent.
    fn instance_remains_within_active_transfer(
        &self,
        ancestor: TransferId,
        capability: CapabilityInstanceId,
        instance: &CapabilityInstanceRecord,
    ) -> Result<bool, CapabilityRuntimeError> {
        match instance.state {
            CapabilityInstanceState::InTransit { transfer: current } => {
                let current_record = self
                    .transfers
                    .get(&current)
                    .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
                if current_record.capability != capability
                    || current_record.state != CapabilityTransferState::Active
                    || instance.owner != current_record.destination_owner
                {
                    return Ok(false);
                }

                let mut cursor = Some(current);
                while let Some(transfer_id) = cursor {
                    let record = self
                        .transfers
                        .get(&transfer_id)
                        .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
                    if record.capability != capability {
                        return Err(CapabilityRuntimeError::RegistryInvariantViolation);
                    }
                    if transfer_id == ancestor {
                        return Ok(true);
                    }
                    cursor = record.parent_transfer;
                }
                Ok(false)
            }
            CapabilityInstanceState::Consumed => {
                for candidate in self.transfers.values() {
                    if candidate.capability != capability
                        || candidate.state != CapabilityTransferState::Consumed
                    {
                        continue;
                    }

                    let mut cursor = candidate.parent_transfer;
                    while let Some(parent_id) = cursor {
                        let parent = self
                            .transfers
                            .get(&parent_id)
                            .ok_or(CapabilityRuntimeError::RegistryInvariantViolation)?;
                        if parent.capability != capability {
                            return Err(CapabilityRuntimeError::RegistryInvariantViolation);
                        }
                        if parent_id == ancestor {
                            return Ok(true);
                        }
                        cursor = parent.parent_transfer;
                    }
                }
                Ok(false)
            }
            CapabilityInstanceState::Available => Ok(false),
        }
    }

    fn next_version(&self) -> Result<u64, CapabilityRuntimeError> {
        self.version
            .checked_add(1)
            .ok_or(CapabilityRuntimeError::VersionExhausted)
    }
}

#[cfg(test)]
mod tests {
    fn ids_three() -> (
        InvocationId,
        InvocationId,
        InvocationId,
        CapabilityOwnerId,
        CapabilityOwnerId,
        CapabilityOwnerId,
    ) {
        (
            InvocationId::new_for_test(1),
            InvocationId::new_for_test(2),
            InvocationId::new_for_test(3),
            CapabilityOwnerId::new_for_test(1),
            CapabilityOwnerId::new_for_test(2),
            CapabilityOwnerId::new_for_test(3),
        )
    }

    use super::*;

    fn ids() -> (
        InvocationId,
        InvocationId,
        CapabilityOwnerId,
        CapabilityOwnerId,
    ) {
        let root = InvocationId::new_for_test(1);
        let child = InvocationId::new_for_test(2);
        let root_owner = CapabilityOwnerId::new_for_test(1);
        let child_owner = CapabilityOwnerId::new_for_test(2);
        (root, child, root_owner, child_owner)
    }

    #[test]
    fn forged_zero_return_sequence_is_rejected() {
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let (root, child, root_owner, child_owner) = ids();
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];
        let record = ledger.transfers.get_mut(&transfer).unwrap();
        record.state = CapabilityTransferState::Returned;
        record.returned_at = Some(0);
        let instance = ledger.instances.get_mut(&capability).unwrap();
        instance.state = CapabilityInstanceState::Available;
        instance.owner = root_owner;
        assert_eq!(
            ledger.validate_structure(),
            Err(CapabilityRuntimeError::NonMonotonicReturnSequence)
        );
    }

    #[test]
    fn forged_return_sequence_gap_is_rejected() {
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let (root, child, root_owner, child_owner) = ids();
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];
        let record = ledger.transfers.get_mut(&transfer).unwrap();
        record.state = CapabilityTransferState::Returned;
        record.returned_at = Some(2);
        ledger.next_return_sequence = Some(3);
        let instance = ledger.instances.get_mut(&capability).unwrap();
        instance.state = CapabilityInstanceState::Available;
        instance.owner = root_owner;
        assert_eq!(
            ledger.validate_structure(),
            Err(CapabilityRuntimeError::NonMonotonicReturnSequence)
        );
    }

    #[test]
    fn return_sequence_counter_rejects_missing_intermediate_sequence() {
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let (root, child, root_owner, child_owner) = ids();
        let first = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let second = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfers = ledger
            .transfer_batch(
                root,
                &[
                    CapabilityTransferRequest::new(first, child),
                    CapabilityTransferRequest::new(second, child),
                ],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap();
        for transfer in &transfers {
            let record = ledger.transfers.get_mut(transfer).unwrap();
            record.state = CapabilityTransferState::Returned;
        }
        ledger.transfers.get_mut(&transfers[0]).unwrap().returned_at = Some(1);
        ledger.transfers.get_mut(&transfers[1]).unwrap().returned_at = Some(3);
        ledger.next_return_sequence = Some(4);
        for capability in [first, second] {
            let instance = ledger.instances.get_mut(&capability).unwrap();
            instance.state = CapabilityInstanceState::Available;
            instance.owner = root_owner;
        }
        assert_eq!(
            ledger.validate_structure(),
            Err(CapabilityRuntimeError::NonMonotonicReturnSequence)
        );
    }

    #[test]
    fn forged_replacement_parent_link_is_rejected_by_structure_validation() {
        let (root, child, grandchild, root_owner, child_owner, grandchild_owner) = ids_three();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let parent_transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    id if id == grandchild => Some((grandchild_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];
        let child_transfer = ledger
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    id if id == grandchild => Some((grandchild_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        let plan = ledger
            .plan_termination(grandchild, |id| {
                (id == grandchild).then_some(InvocationState::Executing)
            })
            .unwrap();
        let version = ledger.version();

        // Keep the replacement record otherwise plausible, but sever its
        // authenticated ancestry without changing the ledger version.
        ledger
            .transfers
            .get_mut(&child_transfer)
            .unwrap()
            .parent_transfer = None;

        assert_eq!(
            ledger.commit_termination(&plan, |id| {
                (id == grandchild).then_some(InvocationState::Executing)
            }),
            Err(CapabilityRuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(ledger.version(), version);
        assert_eq!(
            ledger.transfer(parent_transfer).unwrap().state(),
            CapabilityTransferState::Active
        );
        assert_eq!(
            ledger.transfer(child_transfer).unwrap().parent_transfer(),
            None
        );
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::InTransit {
                transfer: child_transfer
            }
        );
    }

    #[test]
    fn forged_replacement_capability_is_rejected_by_abandonment_snapshot() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let replacement = ledger.grant(root_owner, CapabilityId::WriteFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        let plan = ledger
            .plan_abandonment(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        let version = ledger.version();

        // Rebind the transfer to a different existing capability instance
        // without changing the ledger version. The forged replacement must
        // not commit.
        ledger.transfers.get_mut(&transfer).unwrap().capability = replacement;

        assert_eq!(
            ledger.commit_abandonment(&plan),
            Err(CapabilityRuntimeError::InvalidTerminationTransfer(transfer))
        );
        assert_eq!(ledger.version(), version);
        assert_eq!(
            ledger.transfer(transfer).unwrap().state(),
            CapabilityTransferState::Active
        );
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::InTransit { transfer }
        );
        assert_eq!(
            ledger.instance(replacement).unwrap().state(),
            CapabilityInstanceState::Available
        );
    }

    #[test]
    fn forged_replacement_transfer_is_rejected_by_termination_snapshot() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        let plan = ledger
            .plan_termination(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        let version = ledger.version();

        // This is intentionally a same-version forged replacement: the
        // transfer remains structurally Active, but its authenticated source
        // identity has changed underneath the staged plan.
        ledger.transfers.get_mut(&transfer).unwrap().source_owner = child_owner;

        assert_eq!(
            ledger.commit_termination(&plan, |id| {
                (id == child).then_some(InvocationState::Executing)
            }),
            Err(CapabilityRuntimeError::InvalidTerminationTransfer(transfer))
        );
        assert_eq!(ledger.version(), version);
        assert_eq!(
            ledger.transfer(transfer).unwrap().state(),
            CapabilityTransferState::Active
        );
        assert_eq!(
            ledger.transfer(transfer).unwrap().source_owner(),
            child_owner
        );
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::InTransit { transfer }
        );
    }

    #[test]
    fn forged_parent_link_is_rejected_by_termination_snapshot() {
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let (root, child, root_owner, child_owner) = ids();
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let parent = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        let plan = ledger
            .plan_termination(child, |id| match id {
                id if id == root || id == child => Some(InvocationState::Executing),
                _ => None,
            })
            .unwrap();

        let forged_parent = TransferId {
            ledger: ledger.ledger_id,
            sequence: parent.value() + 1,
        };
        ledger.transfers.get_mut(&parent).unwrap().parent_transfer = Some(forged_parent);
        let version = ledger.version;

        assert_eq!(
            ledger.commit_termination(&plan, |id| match id {
                id if id == root || id == child => Some(InvocationState::Executing),
                _ => None,
            }),
            Err(CapabilityRuntimeError::InvalidTerminationAncestry(parent))
        );
        assert_eq!(ledger.version, version);
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::InTransit { transfer: parent }
        );
        assert_eq!(
            ledger.transfer(parent).unwrap().state(),
            CapabilityTransferState::Active
        );
    }

    #[test]
    fn forged_destination_invocation_is_rejected_by_abandonment_snapshot() {
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let (root, child, root_owner, child_owner) = ids();
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        let plan = ledger
            .plan_abandonment(child, |id| match id {
                id if id == root || id == child => Some(InvocationState::Executing),
                _ => None,
            })
            .unwrap();

        ledger
            .transfers
            .get_mut(&transfer)
            .unwrap()
            .destination_invocation = InvocationId::new_for_test(99);
        let version = ledger.version;

        assert_eq!(
            ledger.commit_abandonment(&plan),
            Err(CapabilityRuntimeError::InvalidTerminationAncestry(transfer))
        );
        assert_eq!(ledger.version, version);
        assert_eq!(
            ledger.transfer(transfer).unwrap().state(),
            CapabilityTransferState::Active
        );
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::InTransit { transfer }
        );
    }

    #[test]
    fn forged_capability_association_is_rejected_by_termination_snapshot() {
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let (root, child, root_owner, child_owner) = ids();
        let first = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let second = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(first, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        let plan = ledger
            .plan_termination(child, |id| match id {
                id if id == root || id == child => Some(InvocationState::Executing),
                _ => None,
            })
            .unwrap();

        ledger.transfers.get_mut(&transfer).unwrap().capability = second;
        let version = ledger.version;

        assert_eq!(
            ledger.commit_termination(&plan, |id| match id {
                id if id == root || id == child => Some(InvocationState::Executing),
                _ => None,
            }),
            Err(CapabilityRuntimeError::RegistryInvariantViolation)
        );
        assert_eq!(ledger.version, version);
        assert_eq!(ledger.transfer(transfer).unwrap().capability(), second);
        assert_eq!(
            ledger.instance(first).unwrap().state(),
            CapabilityInstanceState::InTransit { transfer }
        );
        assert_eq!(
            ledger.instance(second).unwrap().state(),
            CapabilityInstanceState::Available
        );
    }

    #[test]
    fn forged_source_owner_is_rejected_by_abandonment_snapshot() {
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let (root, child, root_owner, child_owner) = ids();
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        let plan = ledger
            .plan_abandonment(child, |id| match id {
                id if id == root || id == child => Some(InvocationState::Executing),
                _ => None,
            })
            .unwrap();

        ledger.transfers.get_mut(&transfer).unwrap().source_owner =
            CapabilityOwnerId::new_for_test(99);
        let version = ledger.version;

        assert_eq!(
            ledger.commit_abandonment(&plan),
            Err(CapabilityRuntimeError::InvalidTerminationAncestry(transfer))
        );
        assert_eq!(ledger.version, version);
        assert_eq!(
            ledger.transfer(transfer).unwrap().state(),
            CapabilityTransferState::Active
        );
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::InTransit { transfer }
        );
    }

    #[test]
    fn forged_replacement_source_owner_is_rejected_by_abandonment_snapshot() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        let plan = ledger
            .plan_abandonment(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        let version = ledger.version();

        ledger.transfers.get_mut(&transfer).unwrap().source_owner = child_owner;

        assert_eq!(
            ledger.commit_abandonment(&plan),
            Err(CapabilityRuntimeError::InvalidTerminationAncestry(transfer))
        );
        assert_eq!(ledger.version(), version);
        assert_eq!(
            ledger.transfer(transfer).unwrap().state(),
            CapabilityTransferState::Active
        );
        assert_eq!(
            ledger.transfer(transfer).unwrap().source_owner(),
            child_owner
        );
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::InTransit { transfer }
        );
    }

    #[test]
    fn capability_kind_and_instance_identity_are_distinct() {
        let (_, _, root_owner, _) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let first = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let second = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();

        assert_ne!(first, second);
        assert_eq!(
            ledger.instance(first).unwrap().kind(),
            CapabilityId::ReadFile
        );
        assert_eq!(
            ledger.instance(second).unwrap().kind(),
            CapabilityId::ReadFile
        );
    }

    #[test]
    fn transfer_batch_preflights_all_entries_before_mutation() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let first = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let second = ledger.grant(root_owner, CapabilityId::WriteFile).unwrap();
        let version = ledger.version();

        let result = ledger.transfer_batch(
            root,
            &[
                CapabilityTransferRequest::new(first, child),
                CapabilityTransferRequest::new(second, root),
            ],
            |invocation| match invocation {
                id if id == root => Some((root_owner, InvocationState::Executing)),
                id if id == child => Some((child_owner, InvocationState::Executing)),
                _ => None,
            },
        );

        assert_eq!(
            result,
            Err(CapabilityRuntimeError::SameInvocationTransfer(root))
        );
        assert_eq!(ledger.version(), version);
        assert_eq!(
            ledger.instance(first).unwrap().state(),
            CapabilityInstanceState::Available
        );
        assert_eq!(
            ledger.instance(second).unwrap().state(),
            CapabilityInstanceState::Available
        );
        assert!(ledger.transfers().next().is_none());
    }

    #[test]
    fn consumption_requires_an_executing_authority() {
        let (root, _, root_owner, _) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();

        assert_eq!(
            ledger.consume(root, capability, |id| {
                (id == root).then_some((root_owner, InvocationState::Committed))
            }),
            Err(CapabilityRuntimeError::InvalidInvocationState(root))
        );

        assert_eq!(ledger.version(), 1);
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::Available
        );
    }

    #[test]
    fn consumption_rejects_non_owner_without_mutation() {
        let (_, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let version = ledger.version();
        let instances = ledger.instances.clone();
        let transfers = ledger.transfers.clone();

        assert_eq!(
            ledger.consume(child, capability, |id| {
                (id == child).then_some((child_owner, InvocationState::Executing))
            }),
            Err(CapabilityRuntimeError::CapabilityNotOwned {
                capability,
                expected: child_owner,
                actual: root_owner,
            })
        );
        assert_eq!(ledger.version(), version);
        assert_eq!(ledger.instances, instances);
        assert_eq!(ledger.transfers, transfers);
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::Available
        );
    }

    #[test]
    fn consumed_capability_cannot_be_consumed_again() {
        let (root, _, root_owner, _) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();

        ledger
            .consume(root, capability, |id| {
                (id == root).then_some((root_owner, InvocationState::Executing))
            })
            .unwrap();

        assert_eq!(
            ledger.consume(root, capability, |id| (id == root)
                .then_some((root_owner, InvocationState::Executing))),
            Err(CapabilityRuntimeError::CapabilityNotAvailable(capability))
        );
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::Consumed
        );
    }

    #[test]
    fn nested_transfer_return_is_descendant_first_and_restores_parent_state() {
        let (root, child, root_owner, child_owner) = ids();
        let grandchild = InvocationId::new_for_test(3);
        let grandchild_owner = CapabilityOwnerId::new_for_test(3);
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();

        let parent_transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];
        let child_transfer = ledger
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
                |id| match id {
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    id if id == grandchild => Some((grandchild_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        assert_eq!(
            ledger.transfer(child_transfer).unwrap().parent_transfer(),
            Some(parent_transfer)
        );

        let grandchild_plan = ledger
            .plan_termination(grandchild, |id| {
                (id == grandchild).then_some(InvocationState::Executing)
            })
            .unwrap();
        let child_return = ledger
            .commit_termination(&grandchild_plan, |id| {
                (id == grandchild).then_some(InvocationState::Executing)
            })
            .unwrap();
        assert_eq!(child_return[0].transfer(), child_transfer);
        assert_eq!(child_return[0].returned_at(), 1);
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::InTransit {
                transfer: parent_transfer
            }
        );

        let parent_plan = ledger
            .plan_termination(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        let parent_return = ledger
            .commit_termination(&parent_plan, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        assert_eq!(parent_return[0].transfer(), parent_transfer);
        assert_eq!(parent_return[0].returned_at(), 2);
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::Available
        );
        assert!(ledger.validate_structure().is_ok());
    }

    #[test]
    fn consumed_nested_transfer_closes_ancestor_without_return_sequence() {
        let (root, child, root_owner, child_owner) = ids();
        let grandchild = InvocationId::new_for_test(3);
        let grandchild_owner = CapabilityOwnerId::new_for_test(3);
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();

        let parent_transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];
        let child_transfer = ledger
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
                |id| match id {
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    id if id == grandchild => Some((grandchild_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];
        ledger
            .consume(grandchild, capability, |id| {
                (id == grandchild).then_some((grandchild_owner, InvocationState::Executing))
            })
            .unwrap();

        let grandchild_plan = ledger
            .plan_termination(grandchild, |id| {
                (id == grandchild).then_some(InvocationState::Executing)
            })
            .unwrap();
        assert!(
            ledger
                .commit_termination(&grandchild_plan, |id| (id == grandchild)
                    .then_some(InvocationState::Executing))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            ledger.transfer(child_transfer).unwrap().state(),
            CapabilityTransferState::Consumed
        );

        let child_plan = ledger
            .plan_termination(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        assert!(
            ledger
                .commit_termination(&child_plan, |id| (id == child)
                    .then_some(InvocationState::Executing))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            ledger.transfer(parent_transfer).unwrap().state(),
            CapabilityTransferState::Consumed
        );
        assert_eq!(
            ledger.instance(capability).unwrap().state(),
            CapabilityInstanceState::Consumed
        );
        assert_eq!(ledger.next_return_sequence, Some(1));
    }

    #[test]
    fn consumed_child_transfer_rejects_terminal_parent_state() {
        let (root, child, root_owner, child_owner) = ids();
        let grandchild = InvocationId::new_for_test(3);
        let grandchild_owner = CapabilityOwnerId::new_for_test(3);

        for (parent_state, returned_at, next_return_sequence) in [
            (CapabilityTransferState::Returned, Some(1), Some(2)),
            (CapabilityTransferState::Abandoned, None, Some(1)),
        ] {
            let mut ledger =
                CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
            let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
            let parent_transfer = ledger
                .transfer_batch(
                    root,
                    &[CapabilityTransferRequest::new(capability, child)],
                    |id| match id {
                        id if id == root => Some((root_owner, InvocationState::Executing)),
                        id if id == child => Some((child_owner, InvocationState::Executing)),
                        _ => None,
                    },
                )
                .unwrap()[0];
            let child_transfer = ledger
                .transfer_batch(
                    child,
                    &[CapabilityTransferRequest::new(capability, grandchild)],
                    |id| match id {
                        id if id == child => Some((child_owner, InvocationState::Executing)),
                        id if id == grandchild => {
                            Some((grandchild_owner, InvocationState::Executing))
                        }
                        _ => None,
                    },
                )
                .unwrap()[0];
            ledger
                .consume(grandchild, capability, |id| {
                    (id == grandchild).then_some((grandchild_owner, InvocationState::Executing))
                })
                .unwrap();

            ledger
                .set_transfer_state_for_test(parent_transfer, parent_state, returned_at)
                .unwrap();
            ledger.next_return_sequence = next_return_sequence;

            let version = ledger.version();
            assert_eq!(
                ledger.validate_structure(),
                Err(CapabilityRuntimeError::InvalidTerminationAncestry(
                    child_transfer
                )),
                "a consumed child cannot retain a {parent_state:?} parent"
            );
            assert_eq!(ledger.version(), version);
            assert_eq!(
                ledger.transfer(child_transfer).unwrap().state(),
                CapabilityTransferState::Consumed
            );
            assert_eq!(
                ledger.transfer(parent_transfer).unwrap().state(),
                parent_state
            );
        }
    }

    #[test]
    fn stale_termination_plan_cannot_mutate_the_ledger() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap();
        let plan = ledger
            .plan_termination(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        ledger.grant(root_owner, CapabilityId::WriteFile).unwrap();
        let version = ledger.version();
        let instances = ledger.instances.clone();
        let transfers = ledger.transfers.clone();
        let next_return_sequence = ledger.next_return_sequence;

        assert!(matches!(
            ledger.commit_termination(&plan, |id| (id == child)
                .then_some(InvocationState::Executing)),
            Err(CapabilityRuntimeError::StaleTerminationPlan { .. })
        ));
        assert_eq!(ledger.version(), version);
        assert_eq!(ledger.instances, instances);
        assert_eq!(ledger.transfers, transfers);
        assert_eq!(ledger.next_return_sequence, next_return_sequence);
    }

    #[test]
    fn stale_abandonment_plan_cannot_mutate_the_ledger() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap();
        let plan = ledger
            .plan_abandonment(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();

        ledger.grant(root_owner, CapabilityId::WriteFile).unwrap();
        let version = ledger.version();
        let instances = ledger.instances.clone();
        let transfers = ledger.transfers.clone();
        let next_return_sequence = ledger.next_return_sequence;

        assert!(matches!(
            ledger.commit_abandonment(&plan),
            Err(CapabilityRuntimeError::StaleTerminationPlan { .. })
        ));
        assert_eq!(ledger.version(), version);
        assert_eq!(ledger.instances, instances);
        assert_eq!(ledger.transfers, transfers);
        assert_eq!(ledger.next_return_sequence, next_return_sequence);
        assert_eq!(
            ledger.transfer(plan.transfers[0]).unwrap().state(),
            CapabilityTransferState::Active
        );
    }

    #[test]
    fn forged_return_sequence_state_is_rejected() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        ledger.transfers.get_mut(&transfer).unwrap().state = CapabilityTransferState::Returned;
        ledger.transfers.get_mut(&transfer).unwrap().returned_at = Some(0);
        ledger.instances.get_mut(&capability).unwrap().owner = root_owner;
        ledger.instances.get_mut(&capability).unwrap().state = CapabilityInstanceState::Available;
        ledger.next_return_sequence = Some(1);
        assert_eq!(
            ledger.validate_structure(),
            Err(CapabilityRuntimeError::NonMonotonicReturnSequence)
        );
    }

    #[test]
    fn duplicate_return_sequences_are_rejected_independently() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let first = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let second = ledger.grant(root_owner, CapabilityId::WriteFile).unwrap();
        ledger
            .transfer_batch(
                root,
                &[
                    CapabilityTransferRequest::new(first, child),
                    CapabilityTransferRequest::new(second, child),
                ],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap();
        let plan = ledger
            .plan_termination(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        ledger
            .commit_termination(&plan, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        let ids = plan.transfers();
        let first_sequence = ledger.transfer(ids[0]).unwrap().returned_at().unwrap();
        ledger.transfers.get_mut(&ids[1]).unwrap().returned_at = Some(first_sequence);
        ledger.next_return_sequence = Some(3);
        assert_eq!(
            ledger.validate_structure(),
            Err(CapabilityRuntimeError::DuplicateReturnSequence(
                first_sequence
            ))
        );
    }

    #[test]
    fn missing_return_sequence_is_rejected_independently() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];
        let plan = ledger
            .plan_termination(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        ledger
            .commit_termination(&plan, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        ledger.transfers.get_mut(&transfer).unwrap().returned_at = None;
        assert_eq!(
            ledger.validate_structure(),
            Err(CapabilityRuntimeError::RegistryInvariantViolation)
        );
    }

    #[test]
    fn final_nested_return_snapshot_preserves_child_before_parent_chronology() {
        let (root, child, root_owner, child_owner) = ids();
        let grandchild = InvocationId::new_for_test(3);
        let grandchild_owner = CapabilityOwnerId::new_for_test(3);
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();

        let parent_transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];
        let child_transfer = ledger
            .transfer_batch(
                child,
                &[CapabilityTransferRequest::new(capability, grandchild)],
                |id| match id {
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    id if id == grandchild => Some((grandchild_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        let child_plan = ledger
            .plan_termination(grandchild, |id| {
                (id == grandchild).then_some(InvocationState::Executing)
            })
            .unwrap();
        ledger
            .commit_termination(&child_plan, |id| {
                (id == grandchild).then_some(InvocationState::Executing)
            })
            .unwrap();

        let parent_plan = ledger
            .plan_termination(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        ledger
            .commit_termination(&parent_plan, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();

        assert_eq!(
            ledger.transfer(child_transfer).unwrap().returned_at(),
            Some(1)
        );
        assert_eq!(
            ledger.transfer(parent_transfer).unwrap().returned_at(),
            Some(2)
        );
        assert!(ledger.validate_structure().is_ok());

        let child_record = *ledger.transfer(child_transfer).unwrap();
        let parent_record = *ledger.transfer(parent_transfer).unwrap();
        assert_eq!(child_record.state(), CapabilityTransferState::Returned);
        assert_eq!(parent_record.state(), CapabilityTransferState::Returned);
        assert!(child_record.returned_at().unwrap() < parent_record.returned_at().unwrap());
    }

    #[test]
    fn returned_child_cannot_be_forged_after_parent_return() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let parent_transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(capability, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        ledger.transfers.get_mut(&parent_transfer).unwrap().state =
            CapabilityTransferState::Returned;
        ledger
            .transfers
            .get_mut(&parent_transfer)
            .unwrap()
            .returned_at = Some(1);
        ledger.instances.get_mut(&capability).unwrap().state = CapabilityInstanceState::Available;
        ledger.instances.get_mut(&capability).unwrap().owner = root_owner;
        ledger.next_return_sequence = Some(2);
        assert!(ledger.validate_structure().is_ok());

        let forged_child = TransferId {
            ledger: ledger.ledger_id,
            sequence: 2,
        };
        ledger.transfers.insert(
            forged_child,
            CapabilityTransferRecord {
                id: forged_child,
                capability,
                source_invocation: child,
                destination_invocation: InvocationId::new_for_test(3),
                source_owner: child_owner,
                destination_owner: CapabilityOwnerId::new_for_test(3),
                parent_transfer: Some(parent_transfer),
                state: CapabilityTransferState::Returned,
                returned_at: Some(2),
            },
        );
        ledger.next_transfer_id = Some(3);

        assert_eq!(
            ledger.validate_structure(),
            Err(CapabilityRuntimeError::ChildReturnedAfterParent)
        );
    }

    #[test]
    fn return_sequence_maximum_is_allocated_then_exhausted_atomically() {
        let (root, child, root_owner, child_owner) = ids();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let first = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(first, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        ledger.transfers.get_mut(&transfer).unwrap().state = CapabilityTransferState::Returned;
        ledger.transfers.get_mut(&transfer).unwrap().returned_at = Some(u64::MAX - 1);
        ledger.instances.get_mut(&first).unwrap().owner = root_owner;
        ledger.instances.get_mut(&first).unwrap().state = CapabilityInstanceState::Available;
        ledger.next_return_sequence = Some(u64::MAX);
        ledger.return_sequence_floor = u64::MAX - 1;
        assert!(ledger.validate_structure().is_ok());

        let second = ledger.grant(root_owner, CapabilityId::WriteFile).unwrap();
        let second_transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(second, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];

        let max_plan = ledger
            .plan_termination(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        let max_return = ledger
            .commit_termination(&max_plan, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        assert_eq!(max_return[0].transfer(), second_transfer);
        assert_eq!(max_return[0].returned_at(), u64::MAX);
        assert_eq!(ledger.next_return_sequence, None);
        assert!(ledger.validate_structure().is_ok());

        let third = ledger.grant(root_owner, CapabilityId::WriteFile).unwrap();
        let third_transfer = ledger
            .transfer_batch(
                root,
                &[CapabilityTransferRequest::new(third, child)],
                |id| match id {
                    id if id == root => Some((root_owner, InvocationState::Executing)),
                    id if id == child => Some((child_owner, InvocationState::Executing)),
                    _ => None,
                },
            )
            .unwrap()[0];
        let stale = ledger
            .plan_termination(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        let before = ledger.version();

        assert_eq!(
            ledger.commit_termination(&stale, |id| {
                (id == child).then_some(InvocationState::Executing)
            }),
            Err(CapabilityRuntimeError::ReturnSequenceExhausted)
        );
        assert_eq!(ledger.version(), before);
        assert_eq!(
            ledger.instance(third).unwrap().state(),
            CapabilityInstanceState::InTransit {
                transfer: third_transfer
            }
        );
        assert_eq!(
            ledger.transfer(second_transfer).unwrap().returned_at(),
            Some(u64::MAX)
        );
        assert_eq!(
            ledger.transfer(transfer).unwrap().returned_at(),
            Some(u64::MAX - 1)
        );
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct CapabilityLedgerSnapshot {
        version: u64,
        next_instance_id: Option<u64>,
        next_transfer_id: Option<u64>,
        next_return_sequence: Option<u64>,
        instances: BTreeMap<CapabilityInstanceId, CapabilityInstanceRecord>,
        transfers: BTreeMap<TransferId, CapabilityTransferRecord>,
    }

    fn capability_ledger_snapshot(ledger: &CapabilityLedger) -> CapabilityLedgerSnapshot {
        CapabilityLedgerSnapshot {
            version: ledger.version,
            next_instance_id: ledger.next_instance_id,
            next_transfer_id: ledger.next_transfer_id,
            next_return_sequence: ledger.next_return_sequence,
            instances: ledger.instances.clone(),
            transfers: ledger.transfers.clone(),
        }
    }

    #[test]
    fn generated_rejected_capability_operations_preserve_complete_ledger_state() {
        const SEEDS: [u64; 8] = [
            1, 7, 42, 0x5EED, 0xC0FFEE, 0xDEADBEEF, 0x12345678, 0xA5A5A5A5,
        ];

        let (root, child, grandchild, root_owner, child_owner, grandchild_owner) = ids_three();
        let missing_invocation = InvocationId::new_for_test(99);
        let resolve = |id| match id {
            id if id == root => Some((root_owner, InvocationState::Executing)),
            id if id == child => Some((child_owner, InvocationState::Executing)),
            id if id == grandchild => Some((grandchild_owner, InvocationState::Executing)),
            _ => None,
        };

        for seed in SEEDS {
            let mut random = seed;
            let mut ledger =
                CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
            let nested = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
            let first_batch = ledger
                .transfer_batch(
                    root,
                    &[CapabilityTransferRequest::new(nested, child)],
                    resolve,
                )
                .unwrap();
            ledger
                .transfer_batch(
                    child,
                    &[CapabilityTransferRequest::new(nested, grandchild)],
                    resolve,
                )
                .unwrap();
            let sibling_a = ledger.grant(root_owner, CapabilityId::WriteFile).unwrap();
            let sibling_b = ledger
                .grant(root_owner, CapabilityId::DispatchNetworkCommand)
                .unwrap();
            ledger
                .transfer_batch(
                    root,
                    &[
                        CapabilityTransferRequest::new(sibling_a, child),
                        CapabilityTransferRequest::new(sibling_b, child),
                    ],
                    resolve,
                )
                .unwrap();

            assert_eq!(first_batch.len(), 1);
            for _ in 0..64 {
                random ^= random << 13;
                random ^= random >> 7;
                random ^= random << 17;

                let before = capability_ledger_snapshot(&ledger);
                let result = match random % 6 {
                    0 => ledger
                        .transfer_batch(
                            root,
                            &[CapabilityTransferRequest::new(nested, grandchild)],
                            resolve,
                        )
                        .map(|_| ()),
                    1 => ledger
                        .transfer_batch(
                            child,
                            &[
                                CapabilityTransferRequest::new(sibling_a, grandchild),
                                CapabilityTransferRequest::new(sibling_a, grandchild),
                            ],
                            resolve,
                        )
                        .map(|_| ()),
                    2 => ledger.consume(root, nested, resolve),
                    3 => ledger
                        .transfer_batch(
                            child,
                            &[
                                CapabilityTransferRequest::new(sibling_a, grandchild),
                                CapabilityTransferRequest::new(sibling_b, missing_invocation),
                            ],
                            resolve,
                        )
                        .map(|_| ()),
                    4 => ledger
                        .transfer_batch(
                            child,
                            &[CapabilityTransferRequest::new(sibling_a, child)],
                            resolve,
                        )
                        .map(|_| ()),
                    _ => ledger
                        .transfer_batch(
                            missing_invocation,
                            &[CapabilityTransferRequest::new(sibling_a, grandchild)],
                            resolve,
                        )
                        .map(|_| ()),
                };

                assert!(result.is_err(), "seed {seed}, step produced success");
                assert_eq!(
                    capability_ledger_snapshot(&ledger),
                    before,
                    "seed {seed}: rejected operation changed ledger state"
                );
                assert_eq!(ledger.validate_structure(), Ok(()));
            }
        }
    }

    #[derive(Clone, Copy)]
    struct OwnershipModel {
        owner: CapabilityOwnerId,
        state: CapabilityInstanceState,
        first_transfer: Option<TransferId>,
        first_state: Option<CapabilityTransferState>,
        second_transfer: Option<TransferId>,
        second_state: Option<CapabilityTransferState>,
    }

    fn assert_ownership_model(
        ledger: &CapabilityLedger,
        capability: CapabilityInstanceId,
        model: OwnershipModel,
    ) {
        let instance = ledger
            .instance(capability)
            .expect("modeled capability exists");
        assert_eq!(instance.owner(), model.owner);
        assert_eq!(instance.state(), model.state);

        if let Some(id) = model.first_transfer {
            let transfer = ledger.transfer(id).expect("first modeled transfer exists");
            assert_eq!(transfer.state(), model.first_state.unwrap());
            assert_eq!(transfer.parent_transfer(), None);
        }
        if let Some(id) = model.second_transfer {
            let transfer = ledger.transfer(id).expect("second modeled transfer exists");
            assert_eq!(transfer.state(), model.second_state.unwrap());
            assert_eq!(transfer.parent_transfer(), model.first_transfer);
        }
        assert_eq!(ledger.validate_structure(), Ok(()));
    }

    #[test]
    fn generated_ownership_sequences_match_independent_reference_model() {
        const SEEDS: [u64; 8] = [
            1, 7, 42, 0x5EED, 0xC0FFEE, 0xDEADBEEF, 0x12345678, 0xA5A5A5A5,
        ];

        let (root, child, grandchild, root_owner, child_owner, grandchild_owner) = ids_three();
        let resolve = |id| match id {
            id if id == root => Some((root_owner, InvocationState::Executing)),
            id if id == child => Some((child_owner, InvocationState::Executing)),
            id if id == grandchild => Some((grandchild_owner, InvocationState::Executing)),
            _ => None,
        };

        for seed in SEEDS {
            let mut random = seed;
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let outcome = random % 3;
            let mut ledger =
                CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
            let capability = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
            let mut model = OwnershipModel {
                owner: root_owner,
                state: CapabilityInstanceState::Available,
                first_transfer: None,
                first_state: None,
                second_transfer: None,
                second_state: None,
            };
            assert_ownership_model(&ledger, capability, model);

            let first = ledger
                .transfer_batch(
                    root,
                    &[CapabilityTransferRequest::new(capability, child)],
                    resolve,
                )
                .unwrap()[0];
            model.owner = child_owner;
            model.state = CapabilityInstanceState::InTransit { transfer: first };
            model.first_transfer = Some(first);
            model.first_state = Some(CapabilityTransferState::Active);
            assert_ownership_model(&ledger, capability, model);

            let version_before_rejection = ledger.version();
            let transfers_before_rejection = ledger.transfers.clone();
            assert!(
                ledger
                    .transfer_batch(
                        root,
                        &[CapabilityTransferRequest::new(capability, grandchild)],
                        resolve,
                    )
                    .is_err()
            );
            assert_eq!(ledger.version(), version_before_rejection);
            assert_eq!(ledger.transfers, transfers_before_rejection);
            assert_ownership_model(&ledger, capability, model);

            let second = ledger
                .transfer_batch(
                    child,
                    &[CapabilityTransferRequest::new(capability, grandchild)],
                    resolve,
                )
                .unwrap()[0];
            model.owner = grandchild_owner;
            model.state = CapabilityInstanceState::InTransit { transfer: second };
            model.second_transfer = Some(second);
            model.second_state = Some(CapabilityTransferState::Active);
            assert_ownership_model(&ledger, capability, model);

            match outcome {
                0 => {
                    ledger.consume(grandchild, capability, resolve).unwrap();
                    model.state = CapabilityInstanceState::Consumed;
                    model.second_state = Some(CapabilityTransferState::Consumed);
                    assert_ownership_model(&ledger, capability, model);

                    let grandchild_plan = ledger
                        .plan_termination(grandchild, |id| {
                            (id == grandchild).then_some(InvocationState::Executing)
                        })
                        .unwrap();
                    ledger
                        .commit_termination(&grandchild_plan, |id| {
                            (id == grandchild).then_some(InvocationState::Executing)
                        })
                        .unwrap();
                    let child_plan = ledger
                        .plan_termination(child, |id| {
                            (id == child).then_some(InvocationState::Executing)
                        })
                        .unwrap();
                    ledger
                        .commit_termination(&child_plan, |id| {
                            (id == child).then_some(InvocationState::Executing)
                        })
                        .unwrap();
                    model.first_state = Some(CapabilityTransferState::Consumed);
                    assert_ownership_model(&ledger, capability, model);
                }
                1 => {
                    let grandchild_plan = ledger
                        .plan_termination(grandchild, |id| {
                            (id == grandchild).then_some(InvocationState::Executing)
                        })
                        .unwrap();
                    ledger
                        .commit_termination(&grandchild_plan, |id| {
                            (id == grandchild).then_some(InvocationState::Executing)
                        })
                        .unwrap();
                    model.owner = child_owner;
                    model.state = CapabilityInstanceState::InTransit { transfer: first };
                    model.second_state = Some(CapabilityTransferState::Returned);
                    assert_ownership_model(&ledger, capability, model);

                    let child_plan = ledger
                        .plan_termination(child, |id| {
                            (id == child).then_some(InvocationState::Executing)
                        })
                        .unwrap();
                    ledger
                        .commit_termination(&child_plan, |id| {
                            (id == child).then_some(InvocationState::Executing)
                        })
                        .unwrap();
                    model.owner = root_owner;
                    model.state = CapabilityInstanceState::Available;
                    model.first_state = Some(CapabilityTransferState::Returned);
                    assert_ownership_model(&ledger, capability, model);
                }
                _ => {
                    let grandchild_plan = ledger
                        .plan_abandonment(grandchild, |id| {
                            (id == grandchild).then_some(InvocationState::Executing)
                        })
                        .unwrap();
                    ledger.commit_abandonment(&grandchild_plan).unwrap();
                    model.owner = child_owner;
                    model.state = CapabilityInstanceState::InTransit { transfer: first };
                    model.second_state = Some(CapabilityTransferState::Abandoned);
                    assert_ownership_model(&ledger, capability, model);

                    let child_plan = ledger
                        .plan_abandonment(child, |id| {
                            (id == child).then_some(InvocationState::Executing)
                        })
                        .unwrap();
                    ledger.commit_abandonment(&child_plan).unwrap();
                    model.owner = root_owner;
                    model.state = CapabilityInstanceState::Available;
                    model.first_state = Some(CapabilityTransferState::Abandoned);
                    assert_ownership_model(&ledger, capability, model);
                }
            }
        }
    }

    #[test]
    fn mixed_nested_consumption_return_and_abandonment_preserve_lineage() {
        let (root, child, grandchild, root_owner, child_owner, grandchild_owner) = ids_three();
        let mut ledger =
            CapabilityLedger::new(LedgerId::mint().expect("test ledger identity available"));
        let consumed = ledger.grant(root_owner, CapabilityId::ReadFile).unwrap();
        let returned_then_abandoned = ledger.grant(root_owner, CapabilityId::WriteFile).unwrap();

        let root_requests = [
            CapabilityTransferRequest::new(consumed, child),
            CapabilityTransferRequest::new(returned_then_abandoned, child),
        ];
        let root_transfers = ledger
            .transfer_batch(root, &root_requests, |id| match id {
                id if id == root => Some((root_owner, InvocationState::Executing)),
                id if id == child => Some((child_owner, InvocationState::Executing)),
                _ => None,
            })
            .unwrap();
        let consumed_parent_transfer = root_transfers[0];
        let abandoned_parent_transfer = root_transfers[1];

        let child_requests = [
            CapabilityTransferRequest::new(consumed, grandchild),
            CapabilityTransferRequest::new(returned_then_abandoned, grandchild),
        ];
        let child_transfers = ledger
            .transfer_batch(child, &child_requests, |id| match id {
                id if id == child => Some((child_owner, InvocationState::Executing)),
                id if id == grandchild => Some((grandchild_owner, InvocationState::Executing)),
                _ => None,
            })
            .unwrap();
        let consumed_child_transfer = child_transfers[0];
        let returned_child_transfer = child_transfers[1];

        assert_eq!(
            ledger
                .transfer(consumed_child_transfer)
                .unwrap()
                .parent_transfer(),
            Some(consumed_parent_transfer)
        );
        assert_eq!(
            ledger
                .transfer(returned_child_transfer)
                .unwrap()
                .parent_transfer(),
            Some(abandoned_parent_transfer)
        );

        ledger
            .consume(grandchild, consumed, |id| {
                (id == grandchild).then_some((grandchild_owner, InvocationState::Executing))
            })
            .unwrap();

        let grandchild_plan = ledger
            .plan_termination(grandchild, |id| {
                (id == grandchild).then_some(InvocationState::Executing)
            })
            .unwrap();
        ledger
            .commit_termination(&grandchild_plan, |id| {
                (id == grandchild).then_some(InvocationState::Executing)
            })
            .unwrap();

        assert_eq!(
            ledger.transfer(consumed_child_transfer).unwrap().state(),
            CapabilityTransferState::Consumed
        );
        assert_eq!(
            ledger.transfer(consumed_parent_transfer).unwrap().state(),
            CapabilityTransferState::Active
        );
        assert_eq!(
            ledger.instance(consumed).unwrap().state(),
            CapabilityInstanceState::Consumed
        );
        assert_eq!(
            ledger.transfer(returned_child_transfer).unwrap().state(),
            CapabilityTransferState::Returned
        );
        assert_eq!(
            ledger
                .transfer(returned_child_transfer)
                .unwrap()
                .returned_at(),
            Some(1)
        );
        assert_eq!(
            ledger.instance(returned_then_abandoned).unwrap().state(),
            CapabilityInstanceState::InTransit {
                transfer: abandoned_parent_transfer
            }
        );

        let return_sequence_after_grandchild = ledger.next_return_sequence;
        let child_plan = ledger
            .plan_abandonment(child, |id| {
                (id == child).then_some(InvocationState::Executing)
            })
            .unwrap();
        ledger.commit_abandonment(&child_plan).unwrap();

        assert_eq!(
            ledger.transfer(consumed_parent_transfer).unwrap().state(),
            CapabilityTransferState::Consumed
        );
        assert_eq!(
            ledger
                .transfer(consumed_parent_transfer)
                .unwrap()
                .returned_at(),
            None
        );
        assert_eq!(
            ledger.instance(consumed).unwrap().state(),
            CapabilityInstanceState::Consumed
        );
        assert_eq!(
            ledger.transfer(abandoned_parent_transfer).unwrap().state(),
            CapabilityTransferState::Abandoned
        );
        assert_eq!(
            ledger
                .transfer(abandoned_parent_transfer)
                .unwrap()
                .returned_at(),
            None
        );
        assert_eq!(
            ledger.transfer(returned_child_transfer).unwrap().state(),
            CapabilityTransferState::Returned
        );
        assert_eq!(
            ledger
                .transfer(returned_child_transfer)
                .unwrap()
                .returned_at(),
            Some(1)
        );
        assert_eq!(
            ledger.instance(returned_then_abandoned).unwrap().state(),
            CapabilityInstanceState::Available
        );
        assert_eq!(
            ledger.next_return_sequence,
            return_sequence_after_grandchild
        );
        assert_eq!(ledger.validate_structure(), Ok(()));
    }
}
