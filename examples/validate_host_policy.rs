//! Minimal trusted-host policy-validation boundary.
//!
//! This example compiles source and validates an immutable policy snapshot.
//! It deliberately does not select a provider, execute a model, or perform a
//! host effect; those actions belong to the integrating application.

use syntra_lang::{
    EXECUTION_POLICY_SCHEMA_VERSION, VersionedExecutionPolicy, compile_cognitive_ir,
};

fn main() -> Result<(), String> {
    let source = r#"
        intent deployment {
            goal release {
                description "release the verified change"
            }
            effects { network }
        }
    "#;

    let ir = compile_cognitive_ir(source).map_err(|error| format!("compile failed: {error:?}"))?;

    // The declared network effect is semantic metadata, not permission.
    // CognitiveIrProgram.execution is mutable configuration. Snapshot and
    // validate it before passing policy to the trusted host.
    let validated =
        VersionedExecutionPolicy::new(EXECUTION_POLICY_SCHEMA_VERSION, ir.execution.clone())
            .validate()
            .map_err(|errors| format!("execution policy rejected: {errors:?}"))?;

    // This immutable snapshot is internally consistent, not an authorization
    // token and not proof that a host enforces its restrictions.
    let policy = validated.policy().policy();
    assert!(policy.constraints.local_only);
    assert!(!policy.constraints.allow_network);
    assert!(!policy.constraints.allow_paid_services);
    assert!(policy.constraints.require_audit_trail);
    assert_eq!(policy.resources.max_cost_units, Some(0));
    assert_eq!(policy.resources.max_cpu_percent, None);
    assert_eq!(policy.resources.max_memory_percent, None);

    println!(
        "Validated execution-policy schema {} (local-only, network-disabled, paid-services-disabled)",
        validated.schema_version()
    );
    Ok(())
}
