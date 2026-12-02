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

                    // A terminal transfer is historical state. The capability
                    // may legitimately have been transferred or consumed again
                    // after this return/abandonment. Therefore validation of a
                    // terminal record must not require the current instance
                    // state to still be the post-termination state of this
                    // particular transfer.
                    if matches!(
                        instance.state,
                        CapabilityInstanceState::InTransit { transfer: current }
                            if current == *id
                    ) {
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
                                    if instance.state
                                        != (CapabilityInstanceState::InTransit {
                                            transfer: parent_id,
                                        })
                                        || instance.owner != parent.destination_owner
                                    {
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
                        None => {