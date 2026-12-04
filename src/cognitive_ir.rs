//! Execution-neutral Cognitive IR contracts.
//!
//! This layer records what a verified cognitive program requires without
//! selecting a foundation model, provider, network service, or runtime.
//! Provider selection belongs to the trusted integrating host's execution planner.
//! Syntra Kernel is one such host, not a required SyntraLang dependency.

use std::collections::BTreeSet;

use crate::provenance::AstProvenanceRecord;
use crate::semantic::SemanticProgram;

/// Provider-neutral model capabilities that a cognitive operation may require.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModelCapability {
    TextGeneration,
    StructuredOutput,
    Reasoning,
    Vision,
    Audio,
    ToolCalling,
    LongContext,
}

/// Execution mechanisms available to a future runtime. Hybrid is a strategy;
/// its concrete components must still satisfy the trusted host's constraints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExecutionMechanism {
    Deterministic,
    Cache,
    Memory,
    LocalModel,
    LargeLocalModel,
    Hybrid,
    RemoteModel,
}

/// Resource limits expressed independently of a particular device.
///
/// None means the policy leaves the limit unspecified; the trusted host applies
/// its own defaults and limits. Some(0) is an explicit zero cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceBudget {
    pub max_cpu_percent: Option<u8>,
    pub max_memory_percent: Option<u8>,
    pub max_latency_ms: Option<u64>,
    pub max_energy_milliwatt_hours: Option<u64>,
    pub max_cost_units: Option<u32>,
}

impl Default for ResourceBudget {
    fn default() -> Self {
        Self {
            max_cpu_percent: None,
            max_memory_percent: None,
            max_latency_ms: None,
            max_energy_milliwatt_hours: None,
            max_cost_units: Some(0),
        }
    }
}

/// Privacy and network constraints for cognitive execution.
///
/// These are declarative requirements. A trusted integrating host must enforce
/// them; validation alone does not authorize or constrain external effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutionConstraints {
    pub local_only: bool,
    pub allow_network: bool,
    pub allow_paid_services: bool,
    pub require_audit_trail: bool,
}

impl Default for ExecutionConstraints {
    fn default() -> Self {
        Self {
            local_only: true,
            allow_network: false,
            allow_paid_services: false,
            require_audit_trail: true,
        }
    }
}

/// Model requirements expressed as capabilities rather than provider names.
///
/// Capabilities are set-valued requirements. Preferred mechanisms are ordered
/// preferences and must be a subset of the permitted mechanisms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRequirements {
    pub capabilities: Vec<ModelCapability>,
    pub preferred_mechanisms: Vec<ExecutionMechanism>,
    pub minimum_reliability_percent: Option<u8>,
}

impl Default for ModelRequirements {
    fn default() -> Self {
        Self {
            capabilities: Vec::new(),
            preferred_mechanisms: vec![
                ExecutionMechanism::Deterministic,
                ExecutionMechanism::Cache,
                ExecutionMechanism::Memory,
                ExecutionMechanism::LocalModel,
            ],
            minimum_reliability_percent: None,
        }
    }
}

/// Execution policy attached to a cognitive IR program.
///
/// This is a declarative contract, not an execution engine. A trusted host may
/// refine it using live hardware measurements and available capabilities.
/// Syntra Kernel is one possible trusted host; other integrations must supply
/// their own authorization and enforcement layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionPolicy {
    pub mechanisms: Vec<ExecutionMechanism>,
    pub model: ModelRequirements,
    pub resources: ResourceBudget,
    pub constraints: ExecutionConstraints,
}

impl Default for ExecutionPolicy {
    fn default() -> Self {
        Self {
            mechanisms: vec![
                ExecutionMechanism::Deterministic,
                ExecutionMechanism::Cache,
                ExecutionMechanism::Memory,
                ExecutionMechanism::LocalModel,
            ],
            model: ModelRequirements::default(),
            resources: ResourceBudget::default(),
            constraints: ExecutionConstraints::default(),
        }
    }
}


/// Current schema version for the versioned execution-policy envelope.
pub const EXECUTION_POLICY_SCHEMA_VERSION: u32 = 1;

/// A deterministic validation error for a declarative execution policy.
///
/// These errors describe internal policy consistency only. They do not
/// establish authorization or prove that a trusted host enforces the policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionPolicyValidationError {
    InvalidPercentage { field: &'static str, value: u8 },
    LocalOnlyNetworkConflict,
    RemoteMechanismRequiresNetwork,
    RemoteMechanismIncompatibleWithLocalOnly,
    PreferredMechanismNotPermitted { mechanism: ExecutionMechanism },
    DuplicatePermittedMechanism { mechanism: ExecutionMechanism },
    DuplicatePreferredMechanism { mechanism: ExecutionMechanism },
    DuplicateCapability { capability: ModelCapability },
    UnsupportedSchemaVersion { version: u32 },
}

/// An owned, internally consistent execution-policy snapshot.
///
/// Its fields are private and the only constructor is validation. The
/// read-only policy reference cannot be mutated, and later changes to the
/// original ExecutionPolicy cannot alter this snapshot.
///
/// This type is not an authorization token and does not prove real-world
/// enforcement. A trusted integrating host must independently authorize and
/// enforce resource, network, provider, storage, and residency constraints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedExecutionPolicy {
    policy: ExecutionPolicy,
}

impl ValidatedExecutionPolicy {
    /// Read-only access to the validated policy snapshot.
    pub fn policy(&self) -> &ExecutionPolicy {
        &self.policy
    }
}

impl ExecutionPolicy {
    /// Validate internal consistency and create an immutable owned snapshot.
    ///
    /// Set-valued lists are canonicalized into enum order in the snapshot;
    /// preferred mechanisms retain their caller-defined priority order.
    /// None remains distinct from Some(0).
    pub fn validate(
        &self,
    ) -> Result<ValidatedExecutionPolicy, Vec<ExecutionPolicyValidationError>> {
        let mut errors = Vec::new();

        for (field, value) in [
            ("max_cpu_percent", self.resources.max_cpu_percent),
            ("max_memory_percent", self.resources.max_memory_percent),
            ("minimum_reliability_percent", self.model.minimum_reliability_percent),
        ] {
            if let Some(value) = value {
                if value > 100 {
                    errors.push(ExecutionPolicyValidationError::InvalidPercentage {
                        field,
                        value,
                    });
                }
            }
        }

        if self.constraints.local_only && self.constraints.allow_network {
            errors.push(ExecutionPolicyValidationError::LocalOnlyNetworkConflict);
        }

        if self.mechanisms.contains(&ExecutionMechanism::RemoteModel) {
            if !self.constraints.allow_network {
                errors.push(ExecutionPolicyValidationError::RemoteMechanismRequiresNetwork);
            }
            if self.constraints.local_only {
                errors.push(
                    ExecutionPolicyValidationError::RemoteMechanismIncompatibleWithLocalOnly,
                );
            }
        }

        let mut permitted = BTreeSet::new();
        for mechanism in &self.mechanisms {
            if !permitted.insert(*mechanism) {
                let error = ExecutionPolicyValidationError::DuplicatePermittedMechanism {
                    mechanism: *mechanism,
                };
                if !errors.contains(&error) {
                    errors.push(error);
                }
            }
        }

        let mut preferred_seen = BTreeSet::new();
        for mechanism in &self.model.preferred_mechanisms {
            if !preferred_seen.insert(*mechanism) {
                let error = ExecutionPolicyValidationError::DuplicatePreferredMechanism {
                    mechanism: *mechanism,
                };
                if !errors.contains(&error) {
                    errors.push(error);
                }
            }
            if !permitted.contains(mechanism) {
                let error = ExecutionPolicyValidationError::PreferredMechanismNotPermitted {
                    mechanism: *mechanism,
                };
                if !errors.contains(&error) {
                    errors.push(error);
                }
            }
        }

        let mut capabilities_seen = BTreeSet::new();
        for capability in &self.model.capabilities {
            if !capabilities_seen.insert(*capability) {
                let error = ExecutionPolicyValidationError::DuplicateCapability {
                    capability: *capability,
                };
                if !errors.contains(&error) {
                    errors.push(error);
                }
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        let mut policy = self.clone();
        policy.mechanisms.sort_unstable();
        policy.model.capabilities.sort_unstable();

        Ok(ValidatedExecutionPolicy { policy })
    }
}

/// A versioned execution-policy envelope.
///
/// Versioning is explicit so consumers can reject unknown contracts instead
/// of guessing how to interpret them. This is not yet a permanent wire format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedExecutionPolicy {
    schema_version: u32,
    policy: ExecutionPolicy,
}

impl VersionedExecutionPolicy {
    /// Wrap a policy in an explicit schema version.
    pub fn new(schema_version: u32, policy: ExecutionPolicy) -> Self {
        Self { schema_version, policy }
    }

    /// Schema version carried by this envelope.
    pub fn schema_version(&self) -> u32 {
        self.schema_version
    }

    /// Read-only access to the unvalidated declarative policy.
    pub fn policy(&self) -> &ExecutionPolicy {
        &self.policy
    }

    /// Reject unsupported versions, then validate and snapshot the policy.
    pub fn validate(
        &self,
    ) -> Result<ValidatedVersionedExecutionPolicy, Vec<ExecutionPolicyValidationError>> {
        if self.schema_version != EXECUTION_POLICY_SCHEMA_VERSION {
            return Err(vec![
                ExecutionPolicyValidationError::UnsupportedSchemaVersion {
                    version: self.schema_version,
                },
            ]);
        }

        let policy = self.policy.validate()?;
        Ok(ValidatedVersionedExecutionPolicy {
            schema_version: self.schema_version,
            policy,
        })
    }
}

/// A validated immutable policy snapshot with its accepted schema version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedVersionedExecutionPolicy {
    schema_version: u32,
    policy: ValidatedExecutionPolicy,
}

impl ValidatedVersionedExecutionPolicy {
    /// Accepted schema version.
    pub fn schema_version(&self) -> u32 {
        self.schema_version
    }

    /// Read-only validated policy snapshot.
    pub fn policy(&self) -> &ValidatedExecutionPolicy {
        &self.policy
    }
}

/// A provider-neutral Cognitive IR program.
///
/// Its semantic input and matching provenance must remain one immutable
/// lowering result. External callers must not be able to replace either half:
///
/// ```compile_fail
/// use syntra_lang::{CognitiveIrProgram, SemanticProgram, compile_source};
///
/// let first = compile_source(
///     "intent first { goal deploy { description \"ship\" } }",
/// ).unwrap();
/// let second = compile_source(
///     "intent second { goal deploy { description \"release\" } }",
/// ).unwrap();
/// let semantic = SemanticProgram::from_verified(&first);
/// let replacement = SemanticProgram::from_verified(&second);
/// let mut ir = CognitiveIrProgram::from_semantic(semantic);
/// ir.semantic = replacement;
/// ```
///
/// The root provenance must not be independently replaceable either:
///
/// ```compile_fail
/// use syntra_lang::{CognitiveIrProgram, SemanticProgram, compile_source};
///
/// let first = compile_source(
///     "intent first { goal deploy { description \"ship\" } }",
/// ).unwrap();
/// let second = compile_source(
///     "intent second { goal deploy { description \"release\" } }",
/// ).unwrap();
/// let semantic = SemanticProgram::from_verified(&first);
/// let other = SemanticProgram::from_verified(&second);
/// let mut ir = CognitiveIrProgram::from_semantic(semantic);
/// ir.provenance = other.provenance;
/// ```
#[derive(Debug, PartialEq)]
pub struct CognitiveIrProgram<'src> {
    /// Provenance of the semantic program root carried into the IR boundary.
    ///
    /// This is copied from the existing semantic provenance record; it does not
    /// create a new provenance identity space or upgrade provenance trust.
    provenance: AstProvenanceRecord,
    semantic: SemanticProgram<'src>,
    pub execution: ExecutionPolicy,
}

impl<'src> CognitiveIrProgram<'src> {
    /// Provenance record copied from the verified semantic program root.
    pub fn provenance(&self) -> &AstProvenanceRecord {
        &self.provenance
    }

    /// Read-only semantic program produced by verified lowering.
    pub fn semantic(&self) -> &SemanticProgram<'src> {
        &self.semantic
    }

    /// Lower a verified program into execution-neutral Cognitive IR.
    ///
    /// No model, provider, network service, or paid API is selected here.
    pub fn from_semantic(semantic: SemanticProgram<'src>) -> Self {
        let provenance = *semantic.provenance();

        Self {
            provenance,
            semantic,
            execution: ExecutionPolicy::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SemanticProgram, compile_source};

    #[test]
    fn verified_source_can_lower_into_provider_neutral_ir() {
        let verified = compile_source(
            "intent release { goal deploy { description \"ship\" } effects { network } }",
        )
        .expect("source should verify");

        let semantic = SemanticProgram::from_verified(&verified);
        let ir = CognitiveIrProgram::from_semantic(semantic);

        assert_eq!(ir.semantic().intents().len(), 1);
        assert_eq!(ir.provenance(), ir.semantic().provenance());
        assert_eq!(
            ir.provenance().node().origin().context(),
            ir.semantic().provenance().node().origin().context()
        );
        assert!(ir.execution.constraints.local_only);
        assert!(!ir.execution.constraints.allow_paid_services);
        assert!(
            ir.execution
                .model
                .preferred_mechanisms
                .contains(&ExecutionMechanism::LocalModel)
        );
    }

    #[test]
    fn model_requirements_do_not_name_providers() {
        let requirements = ModelRequirements {
            capabilities: vec![
                ModelCapability::Reasoning,
                ModelCapability::StructuredOutput,
            ],
            ..Default::default()
        };

        assert_eq!(requirements.capabilities.len(), 2);
        assert!(
            requirements
                .preferred_mechanisms
                .contains(&ExecutionMechanism::LocalModel)
        );
    }

    #[test]
    fn paid_and_remote_execution_are_not_default_capabilities() {
        let policy = ExecutionPolicy::default();

        assert!(policy.constraints.local_only);
        assert!(!policy.constraints.allow_network);
        assert!(!policy.constraints.allow_paid_services);
        assert_eq!(policy.resources.max_cost_units, Some(0));
    }
}
