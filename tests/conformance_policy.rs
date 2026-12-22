//! Public-policy conformance for explicit limits and immutable snapshots.

use syntra_lang::{
    EXECUTION_POLICY_SCHEMA_VERSION, ExecutionConstraints, ExecutionMechanism, ExecutionPolicy,
    ExecutionPolicyValidationError, ModelCapability, ModelRequirements, ResourceBudget,
    VersionedExecutionPolicy,
};

#[test]
fn sl_con_ir_003_public_validation_distinguishes_unspecified_from_explicit_zero() {
    let unspecified = ExecutionPolicy {
        resources: ResourceBudget {
            max_cpu_percent: None,
            max_memory_percent: None,
            max_latency_ms: None,
            max_energy_milliwatt_hours: None,
            max_cost_units: None,
        },
        model: ModelRequirements {
            minimum_reliability_percent: None,
            ..ModelRequirements::default()
        },
        ..ExecutionPolicy::default()
    };

    let validated_unspecified = unspecified
        .validate()
        .expect("None leaves each resource/reliability field unspecified");
    assert_eq!(
        validated_unspecified.policy().resources,
        ResourceBudget {
            max_cpu_percent: None,
            max_memory_percent: None,
            max_latency_ms: None,
            max_energy_milliwatt_hours: None,
            max_cost_units: None,
        }
    );
    assert_eq!(
        validated_unspecified
            .policy()
            .model
            .minimum_reliability_percent,
        None
    );

    let explicit_zero = ExecutionPolicy {
        resources: ResourceBudget {
            max_cpu_percent: Some(0),
            max_memory_percent: Some(0),
            max_latency_ms: Some(0),
            max_energy_milliwatt_hours: Some(0),
            max_cost_units: Some(0),
        },
        model: ModelRequirements {
            minimum_reliability_percent: Some(0),
            ..ModelRequirements::default()
        },
        ..ExecutionPolicy::default()
    };

    let validated_zero = explicit_zero
        .validate()
        .expect("explicit zero values are valid restrictive values");
    assert_eq!(
        validated_zero.policy().resources,
        ResourceBudget {
            max_cpu_percent: Some(0),
            max_memory_percent: Some(0),
            max_latency_ms: Some(0),
            max_energy_milliwatt_hours: Some(0),
            max_cost_units: Some(0),
        }
    );
    assert_eq!(
        validated_zero.policy().model.minimum_reliability_percent,
        Some(0)
    );

    assert_ne!(
        validated_unspecified.policy().resources,
        validated_zero.policy().resources
    );
}

#[test]
fn sl_con_ir_004_public_validation_snapshots_every_mutable_policy_field() {
    let mut policy = ExecutionPolicy {
        mechanisms: vec![
            ExecutionMechanism::LocalModel,
            ExecutionMechanism::Deterministic,
            ExecutionMechanism::Cache,
        ],
        model: ModelRequirements {
            capabilities: vec![ModelCapability::Vision, ModelCapability::Reasoning],
            preferred_mechanisms: vec![ExecutionMechanism::LocalModel, ExecutionMechanism::Cache],
            minimum_reliability_percent: Some(87),
        },
        resources: ResourceBudget {
            max_cpu_percent: Some(42),
            max_memory_percent: Some(64),
            max_latency_ms: Some(900),
            max_energy_milliwatt_hours: Some(1200),
            max_cost_units: Some(7),
        },
        constraints: ExecutionConstraints {
            local_only: false,
            allow_network: true,
            allow_paid_services: true,
            require_audit_trail: true,
        },
    };

    let validated = policy
        .validate()
        .expect("all configured fields form an internally consistent policy");

    // Set-valued fields are canonicalized; preference order remains caller-defined.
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
        vec![ExecutionMechanism::LocalModel, ExecutionMechanism::Cache]
    );

    policy.mechanisms = vec![ExecutionMechanism::RemoteModel];
    policy.model = ModelRequirements {
        capabilities: vec![ModelCapability::Audio],
        preferred_mechanisms: vec![ExecutionMechanism::RemoteModel],
        minimum_reliability_percent: Some(1),
    };
    policy.resources = ResourceBudget {
        max_cpu_percent: None,
        max_memory_percent: Some(0),
        max_latency_ms: None,
        max_energy_milliwatt_hours: Some(0),
        max_cost_units: None,
    };
    policy.constraints = ExecutionConstraints {
        local_only: true,
        allow_network: false,
        allow_paid_services: false,
        require_audit_trail: false,
    };

    assert_eq!(
        validated.policy().mechanisms,
        vec![
            ExecutionMechanism::Deterministic,
            ExecutionMechanism::Cache,
            ExecutionMechanism::LocalModel,
        ]
    );
    assert_eq!(
        validated.policy().resources,
        ResourceBudget {
            max_cpu_percent: Some(42),
            max_memory_percent: Some(64),
            max_latency_ms: Some(900),
            max_energy_milliwatt_hours: Some(1200),
            max_cost_units: Some(7),
        }
    );
    assert_eq!(
        validated.policy().constraints,
        ExecutionConstraints {
            local_only: false,
            allow_network: true,
            allow_paid_services: true,
            require_audit_trail: true,
        }
    );
    assert_eq!(
        validated.policy().model.minimum_reliability_percent,
        Some(87)
    );
    assert_eq!(
        validated.policy().model.capabilities,
        vec![ModelCapability::Reasoning, ModelCapability::Vision]
    );
    assert_eq!(
        validated.policy().model.preferred_mechanisms,
        vec![ExecutionMechanism::LocalModel, ExecutionMechanism::Cache]
    );
}

#[test]
fn sl_con_ir_001_public_version_validation_rejects_unknown_schema_before_policy_content() {
    let mut invalid_policy = ExecutionPolicy::default();
    invalid_policy.constraints.local_only = true;
    invalid_policy.constraints.allow_network = true;
    invalid_policy.resources.max_cpu_percent = Some(101);

    let unsupported_version = EXECUTION_POLICY_SCHEMA_VERSION + 1;
    let envelope = VersionedExecutionPolicy::new(unsupported_version, invalid_policy);
    let errors = envelope
        .validate()
        .expect_err("an unsupported schema must fail closed");

    assert_eq!(
        errors,
        vec![ExecutionPolicyValidationError::UnsupportedSchemaVersion {
            version: unsupported_version
        }]
    );
}

#[test]
fn sl_con_ir_002_public_validation_aggregates_independent_errors_deterministically() {
    let policy = ExecutionPolicy {
        mechanisms: vec![
            ExecutionMechanism::RemoteModel,
            ExecutionMechanism::RemoteModel,
        ],
        model: ModelRequirements {
            capabilities: vec![ModelCapability::Reasoning, ModelCapability::Reasoning],
            preferred_mechanisms: vec![ExecutionMechanism::Cache, ExecutionMechanism::Cache],
            minimum_reliability_percent: Some(101),
        },
        resources: ResourceBudget {
            max_cpu_percent: Some(101),
            max_memory_percent: Some(102),
            ..ResourceBudget::default()
        },
        constraints: ExecutionConstraints {
            local_only: true,
            allow_network: true,
            ..ExecutionConstraints::default()
        },
    };

    let expected = [
        ExecutionPolicyValidationError::InvalidPercentage {
            field: "max_cpu_percent",
            value: 101,
        },
        ExecutionPolicyValidationError::InvalidPercentage {
            field: "max_memory_percent",
            value: 102,
        },
        ExecutionPolicyValidationError::InvalidPercentage {
            field: "minimum_reliability_percent",
            value: 101,
        },
        ExecutionPolicyValidationError::LocalOnlyNetworkConflict,
        ExecutionPolicyValidationError::RemoteMechanismIncompatibleWithLocalOnly,
        ExecutionPolicyValidationError::DuplicatePermittedMechanism {
            mechanism: ExecutionMechanism::RemoteModel,
        },
        ExecutionPolicyValidationError::PreferredMechanismNotPermitted {
            mechanism: ExecutionMechanism::Cache,
        },
        ExecutionPolicyValidationError::DuplicatePreferredMechanism {
            mechanism: ExecutionMechanism::Cache,
        },
        ExecutionPolicyValidationError::DuplicateCapability {
            capability: ModelCapability::Reasoning,
        },
    ];

    let first = policy
        .validate()
        .expect_err("all independent policy inconsistencies must be reported");
    let second = policy
        .validate()
        .expect_err("repeated validation must report the same error set");

    assert_eq!(first, second, "error ordering must be deterministic");
    assert_eq!(first.len(), expected.len());
    for error in expected {
        assert!(
            first.contains(&error),
            "missing expected validation error: {error:?}"
        );
    }
    for (index, error) in first.iter().enumerate() {
        assert!(
            !first[..index].contains(error),
            "duplicate validation error: {error:?}"
        );
    }

    let versioned = VersionedExecutionPolicy::new(EXECUTION_POLICY_SCHEMA_VERSION, policy);
    assert_eq!(
        versioned
            .validate()
            .expect_err("same-version envelope delegates to policy validation"),
        first
    );
}
