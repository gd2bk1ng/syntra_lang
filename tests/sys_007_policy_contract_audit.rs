//! SYS-007 characterization tests for the current declarative IR policy surface.
//!
//! These tests intentionally document states that the current public data
//! structures can represent. They do not claim those states are validated or
//! enforced. The production validation contract is a separate, not-yet-
//! implemented step. A trusted host environment remains responsible for
//! authorization and real-world enforcement; Syntra Kernel is one possible
//! host, not a SyntraLang dependency.

use syntra_lang::{
    CognitiveIrProgram, ExecutionConstraints, ExecutionMechanism, ExecutionPolicy,
    ModelRequirements, ResourceBudget, SemanticProgram, compile_source,
};

fn policy_with(
    mechanisms: Vec<ExecutionMechanism>,
    preferred_mechanisms: Vec<ExecutionMechanism>,
    resources: ResourceBudget,
    constraints: ExecutionConstraints,
    minimum_reliability_percent: Option<u8>,
) -> ExecutionPolicy {
    ExecutionPolicy {
        mechanisms,
        model: ModelRequirements {
            preferred_mechanisms,
            minimum_reliability_percent,
            ..ModelRequirements::default()
        },
        resources,
        constraints,
    }
}

#[test]
fn sys_007_reproduces_out_of_range_percentages_as_constructible() {
    let policy = policy_with(
        vec![ExecutionMechanism::LocalModel],
        vec![ExecutionMechanism::LocalModel],
        ResourceBudget {
            max_cpu_percent: Some(101),
            max_memory_percent: Some(255),
            ..ResourceBudget::default()
        },
        ExecutionConstraints::default(),
        Some(255),
    );

    // Characterizes the current API: u8 storage alone does not enforce 0..=100.
    assert_eq!(policy.resources.max_cpu_percent, Some(101));
    assert_eq!(policy.resources.max_memory_percent, Some(255));
    assert_eq!(policy.model.minimum_reliability_percent, Some(255));
}

#[test]
fn sys_007_reproduces_contradictory_local_network_and_paid_flags() {
    let policy = policy_with(
        vec![ExecutionMechanism::LocalModel],
        vec![ExecutionMechanism::LocalModel],
        ResourceBudget::default(),
        ExecutionConstraints {
            local_only: true,
            allow_network: true,
            allow_paid_services: true,
            require_audit_trail: true,
        },
        None,
    );

    // Characterizes representability, not an authorized or executable policy.
    assert!(policy.constraints.local_only);
    assert!(policy.constraints.allow_network);
    assert!(policy.constraints.allow_paid_services);
}

#[test]
fn sys_007_reproduces_preferred_mechanism_outside_permitted_mechanisms() {
    let policy = policy_with(
        vec![
            ExecutionMechanism::Deterministic,
            ExecutionMechanism::LocalModel,
        ],
        vec![ExecutionMechanism::RemoteModel],
        ResourceBudget::default(),
        ExecutionConstraints::default(),
        None,
    );

    // The two lists currently have no enforced relationship.
    assert!(!policy.mechanisms.contains(&ExecutionMechanism::RemoteModel));
    assert_eq!(
        policy.model.preferred_mechanisms,
        vec![ExecutionMechanism::RemoteModel]
    );
}

#[test]
fn sys_007_preserves_distinction_between_unspecified_and_zero_limits() {
    let unspecified = ResourceBudget {
        max_cpu_percent: None,
        max_memory_percent: None,
        max_latency_ms: None,
        max_energy_milliwatt_hours: None,
        max_cost_units: None,
    };
    let explicit_zero = ResourceBudget {
        max_cpu_percent: Some(0),
        max_memory_percent: Some(0),
        max_latency_ms: Some(0),
        max_energy_milliwatt_hours: Some(0),
        max_cost_units: Some(0),
    };

    // The data model distinguishes these states; SYS-007 assigns their
    // normative semantics in the validation contract.
    assert_ne!(unspecified, explicit_zero);
    assert_eq!(ResourceBudget::default().max_cost_units, Some(0));
}

#[test]
fn sys_007_confirms_ir_execution_policy_is_mutable_configuration() {
    let verified = compile_source("intent release { goal deploy { description \"ship\" } }")
        .expect("fixture should verify");
    let semantic = SemanticProgram::from_verified(&verified);
    let mut ir = CognitiveIrProgram::from_semantic(semantic);

    ir.execution.constraints.local_only = false;
    ir.execution.constraints.allow_network = true;
    ir.execution.mechanisms = vec![ExecutionMechanism::RemoteModel];

    // Execution policy is intentionally configurable. A later validated
    // policy boundary must account for mutation and must not treat this
    // declarative value as host authorization or proof-state.
    assert!(!ir.execution.constraints.local_only);
    assert!(ir.execution.constraints.allow_network);
    assert_eq!(
        ir.execution.mechanisms,
        vec![ExecutionMechanism::RemoteModel]
    );
}
