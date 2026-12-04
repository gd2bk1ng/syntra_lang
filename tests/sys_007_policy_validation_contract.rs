//! SYS-007 test-first contract for Cognitive IR execution-policy validation.
//!
//! This file intentionally targets the approved API contract before the
//! production API exists. It is expected not to compile until the production
//! implementation lands. Do not treat a compile failure here as a regression
//! in the current baseline: this is the red phase of the test-first sequence.
//!
//! Validation establishes internal consistency only. Authorization and actual
//! enforcement belong to the trusted integrating host. Syntra Kernel is one
//! such host, not a required dependency of SyntraLang.

use syntra_lang::{
    EXECUTION_POLICY_SCHEMA_VERSION, ExecutionConstraints, ExecutionMechanism, ExecutionPolicy,
    ModelCapability, ModelRequirements, ResourceBudget, VersionedExecutionPolicy,
};

fn policy_with(
    mechanisms: Vec<ExecutionMechanism>,
    preferred_mechanisms: Vec<ExecutionMechanism>,
    capabilities: Vec<ModelCapability>,
    resources: ResourceBudget,
    constraints: ExecutionConstraints,
    minimum_reliability_percent: Option<u8>,
) -> ExecutionPolicy {
    ExecutionPolicy {
        mechanisms,
        model: ModelRequirements {
            capabilities,
            preferred_mechanisms,
            minimum_reliability_percent,
        },
        resources,
        constraints,
    }
}

fn local_policy() -> ExecutionPolicy {
    ExecutionPolicy::default()
}

fn errors(policy: &ExecutionPolicy) -> Vec<syntra_lang::ExecutionPolicyValidationError> {
    policy.validate().expect_err("policy should be rejected")
}

#[test]
fn sys_007_accepts_inclusive_percentage_boundaries() {
    let policy = policy_with(
        vec![ExecutionMechanism::Deterministic],
        vec![ExecutionMechanism::Deterministic],
        vec![],
        ResourceBudget {
            max_cpu_percent: Some(0),
            max_memory_percent: Some(100),
            ..ResourceBudget::default()
        },
        ExecutionConstraints::default(),
        Some(0),
    );

    let validated = policy.validate().expect("0 and 100 are valid boundaries");
    assert_eq!(validated.policy().resources.max_cpu_percent, Some(0));
    assert_eq!(validated.policy().resources.max_memory_percent, Some(100));
    assert_eq!(
        validated.policy().model.minimum_reliability_percent,
        Some(0)
    );
}

#[test]
fn sys_007_rejects_percentages_above_one_hundred_with_field_specific_errors() {
    let policy = policy_with(
        vec![ExecutionMechanism::Deterministic],
        vec![ExecutionMechanism::Deterministic],
        vec![],
        ResourceBudget {
            max_cpu_percent: Some(101),
            max_memory_percent: Some(255),
            ..ResourceBudget::default()
        },
        ExecutionConstraints::default(),
        Some(101),
    );

    let errors = errors(&policy);
    assert!(errors.contains(
        &syntra_lang::ExecutionPolicyValidationError::InvalidPercentage {
            field: "max_cpu_percent",
            value: 101,
        }
    ));
    assert!(errors.contains(
        &syntra_lang::ExecutionPolicyValidationError::InvalidPercentage {
            field: "max_memory_percent",
            value: 255,
        }
    ));
    assert!(errors.contains(
        &syntra_lang::ExecutionPolicyValidationError::InvalidPercentage {
            field: "minimum_reliability_percent",
            value: 101,
        }
    ));
}

#[test]
fn sys_007_rejects_local_only_and_network_enabled_contradiction() {
    let mut policy = local_policy();
    policy.constraints.local_only = true;
    policy.constraints.allow_network = true;

    assert!(
        errors(&policy)
            .contains(&syntra_lang::ExecutionPolicyValidationError::LocalOnlyNetworkConflict)
    );
}

#[test]
fn sys_007_rejects_remote_mechanism_when_network_is_disabled() {
    let mut policy = local_policy();
    policy.mechanisms = vec![ExecutionMechanism::RemoteModel];
    policy.model.preferred_mechanisms = vec![ExecutionMechanism::RemoteModel];
    policy.constraints.local_only = false;
    policy.constraints.allow_network = false;

    assert!(
        errors(&policy)
            .contains(&syntra_lang::ExecutionPolicyValidationError::RemoteMechanismRequiresNetwork)
    );
}

#[test]
fn sys_007_allows_remote_mechanism_when_network_is_allowed_without_implying_paid_access() {
    let mut policy = local_policy();
    policy.mechanisms = vec![ExecutionMechanism::RemoteModel];
    policy.model.preferred_mechanisms = vec![ExecutionMechanism::RemoteModel];
    policy.constraints.local_only = false;
    policy.constraints.allow_network = true;
    policy.constraints.allow_paid_services = false;

    let validated = policy
        .validate()
        .expect("remote access and paid-service permission are independent");
    assert_eq!(
        validated.policy().mechanisms,
        vec![ExecutionMechanism::RemoteModel]
    );
    assert!(!validated.policy().constraints.allow_paid_services);
}

#[test]
fn sys_007_treats_hybrid_as_a_strategy_not_implicit_network_permission() {
    let mut policy = local_policy();
    policy.mechanisms = vec![ExecutionMechanism::Hybrid];
    policy.model.preferred_mechanisms = vec![ExecutionMechanism::Hybrid];

    let validated = policy
        .validate()
        .expect("Hybrid alone does not imply network access");
    assert_eq!(
        validated.policy().mechanisms,
        vec![ExecutionMechanism::Hybrid]
    );
    assert!(validated.policy().constraints.local_only);
    assert!(!validated.policy().constraints.allow_network);

    // The trusted host must still inspect the concrete hybrid plan and
    // enforce every component against the validated constraints.
}

#[test]
fn sys_007_rejects_preference_not_in_permitted_mechanisms() {
    let policy = policy_with(
        vec![
            ExecutionMechanism::Deterministic,
            ExecutionMechanism::LocalModel,
        ],
        vec![ExecutionMechanism::RemoteModel],
        vec![],
        ResourceBudget::default(),
        ExecutionConstraints::default(),
        None,
    );

    assert!(errors(&policy).contains(
        &syntra_lang::ExecutionPolicyValidationError::PreferredMechanismNotPermitted {
            mechanism: ExecutionMechanism::RemoteModel,
        }
    ));
}

#[test]
fn sys_007_preserves_order_of_valid_preferred_mechanisms() {
    let policy = policy_with(
        vec![
            ExecutionMechanism::Deterministic,
            ExecutionMechanism::LocalModel,
            ExecutionMechanism::Cache,
        ],
        vec![
            ExecutionMechanism::LocalModel,
            ExecutionMechanism::Cache,
            ExecutionMechanism::Deterministic,
        ],
        vec![],
        ResourceBudget::default(),
        ExecutionConstraints::default(),
        None,
    );

    let validated = policy.validate().expect("all preferences are permitted");
    assert_eq!(
        validated.policy().model.preferred_mechanisms,
        vec![
            ExecutionMechanism::LocalModel,
            ExecutionMechanism::Cache,
            ExecutionMechanism::Deterministic,
        ]
    );
}

#[test]
fn sys_007_rejects_duplicate_entries_in_set_valued_lists() {
    let policy = policy_with(
        vec![
            ExecutionMechanism::LocalModel,
            ExecutionMechanism::LocalModel,
        ],
        vec![
            ExecutionMechanism::LocalModel,
            ExecutionMechanism::LocalModel,
        ],
        vec![ModelCapability::Reasoning, ModelCapability::Reasoning],
        ResourceBudget::default(),
        ExecutionConstraints::default(),
        None,
    );

    let errors = errors(&policy);
    assert!(errors.contains(
        &syntra_lang::ExecutionPolicyValidationError::DuplicatePermittedMechanism {
            mechanism: ExecutionMechanism::LocalModel,
        }
    ));
    assert!(errors.contains(
        &syntra_lang::ExecutionPolicyValidationError::DuplicatePreferredMechanism {
            mechanism: ExecutionMechanism::LocalModel,
        }
    ));
    assert!(errors.contains(
        &syntra_lang::ExecutionPolicyValidationError::DuplicateCapability {
            capability: ModelCapability::Reasoning,
        }
    ));
}

#[test]
fn sys_007_rejects_remote_mechanism_under_local_only_even_if_network_is_allowed() {
    let mut policy = local_policy();
    policy.mechanisms = vec![ExecutionMechanism::RemoteModel];
    policy.model.preferred_mechanisms = vec![ExecutionMechanism::RemoteModel];
    policy.constraints.local_only = true;
    policy.constraints.allow_network = true;

    let errors = errors(&policy);
    assert!(errors.contains(
        &syntra_lang::ExecutionPolicyValidationError::LocalOnlyNetworkConflict
    ));
    assert!(errors.contains(
        &syntra_lang::ExecutionPolicyValidationError::RemoteMechanismIncompatibleWithLocalOnly
    ));
}

#[test]
fn sys_007_canonicalizes_set_valued_lists_but_preserves_preference_order() {
    let policy = policy_with(
        vec![
            ExecutionMechanism::LocalModel,
            ExecutionMechanism::Deterministic,
            ExecutionMechanism::Cache,
        ],
        vec![
            ExecutionMechanism::Cache,
            ExecutionMechanism::LocalModel,
            ExecutionMechanism::Deterministic,
        ],
        vec![ModelCapability::Vision, ModelCapability::Reasoning],
        ResourceBudget::default(),
        ExecutionConstraints::default(),
        None,
    );

    let validated = policy.validate().expect("policy should be consistent");
    assert_eq!(
        validated.policy().mechanisms,
        vec![
            ExecutionMechanism::Deterministic,
            ExecutionMechanism::Cache,
            ExecutionMechanism::LocalModel,
        ]
    );
    assert_eq!(
        validated.policy().model.capabilities,
        vec![ModelCapability::Reasoning, ModelCapability::Vision]
    );
    assert_eq!(
        validated.policy().model.preferred_mechanisms,
        vec![
            ExecutionMechanism::Cache,
            ExecutionMechanism::LocalModel,
            ExecutionMechanism::Deterministic,
        ]
    );
}

#[test]
fn sys_007_accepts_empty_permitted_set_as_explicit_no_execution() {
    let policy = policy_with(
        vec![],
        vec![],
        vec![],
        ResourceBudget::default(),
        ExecutionConstraints::default(),
        None,
    );

    let validated = policy
        .validate()
        .expect("an empty permitted set is restrictive, not contradictory");
    assert!(validated.policy().mechanisms.is_empty());
    assert!(validated.policy().model.preferred_mechanisms.is_empty());
}

#[test]
fn sys_007_preserves_unspecified_and_explicit_zero_resource_limits() {
    let mut policy = local_policy();
    policy.resources.max_cpu_percent = None;
    policy.resources.max_memory_percent = Some(0);
    policy.resources.max_latency_ms = Some(0);
    policy.resources.max_energy_milliwatt_hours = None;
    policy.resources.max_cost_units = Some(0);

    let validated = policy.validate().expect("zero limits are valid values");
    assert_eq!(validated.policy().resources.max_cpu_percent, None);
    assert_eq!(validated.policy().resources.max_memory_percent, Some(0));
    assert_eq!(validated.policy().resources.max_latency_ms, Some(0));
    assert_eq!(
        validated.policy().resources.max_energy_milliwatt_hours,
        None
    );
    assert_eq!(validated.policy().resources.max_cost_units, Some(0));
}

#[test]
fn sys_007_validated_policy_is_an_immutable_snapshot_of_mutable_configuration() {
    let mut policy = local_policy();
    policy.mechanisms = vec![ExecutionMechanism::LocalModel];
    policy.model.preferred_mechanisms = vec![ExecutionMechanism::LocalModel];

    let validated = policy.validate().expect("policy is internally consistent");
    policy.mechanisms = vec![ExecutionMechanism::RemoteModel];
    policy.constraints.local_only = false;
    policy.constraints.allow_network = true;

    assert_eq!(
        validated.policy().mechanisms,
        vec![ExecutionMechanism::LocalModel]
    );
    assert!(validated.policy().constraints.local_only);
    assert!(!validated.policy().constraints.allow_network);
}

#[test]
fn sys_007_accepts_current_versioned_policy_contract() {
    let versioned = VersionedExecutionPolicy::new(EXECUTION_POLICY_SCHEMA_VERSION, local_policy());
    let validated = versioned
        .validate()
        .expect("current schema version should validate");
    assert_eq!(validated.schema_version(), EXECUTION_POLICY_SCHEMA_VERSION);
}

#[test]
fn sys_007_rejects_unsupported_policy_schema_version() {
    let unsupported_version = EXECUTION_POLICY_SCHEMA_VERSION + 1;
    let versioned = VersionedExecutionPolicy::new(unsupported_version, local_policy());

    let errors = versioned
        .validate()
        .expect_err("unknown schema versions must fail closed");
    assert!(errors.contains(
        &syntra_lang::ExecutionPolicyValidationError::UnsupportedSchemaVersion {
            version: unsupported_version,
        }
    ));
}
