//! A deterministic, provider-neutral reference integration for agent governance.
//!
//! This example demonstrates language verification, declarative policy
//! validation, host-controlled capability provisioning, and observational
//! runtime audit. It does not execute an agent, invoke a model, or perform
//! filesystem/network effects.

use syntra_lang::engine::identity::CapabilityId;
use syntra_lang::engine::{RuntimeAuditEventKind, RuntimeCoordinator};
use syntra_lang::{CognitiveIrProgram, ExecutionPolicy, SemanticProgram, compile_source};

const SOURCE: &str =
    "intent release { goal deploy { description \"ship\" } }";

fn main() {
    // 1. Compile source through the canonical verified pipeline.
    let verified = compile_source(SOURCE).expect("reference source must verify");
    let semantic = SemanticProgram::from_verified(&verified);
    let mut program = CognitiveIrProgram::from_semantic(semantic);

    // 2. Validate the declarative policy. This checks internal consistency;
    // it does not enforce restrictions on an external host.
    program
        .execution
        .validate()
        .expect("default execution policy must be internally consistent");

    // 3. Show fail-closed rejection of a contradictory local/network policy.
    let mut contradictory = program.execution.clone();
    contradictory.constraints.local_only = true;
    contradictory.constraints.allow_network = true;
    assert!(contradictory.validate().is_err());
    println!("Contradictory local/network policy: rejected");

    // 4. Bind the verified program's provenance to a fresh runtime coordinator.
    let (mut runtime, host_authority) =
        RuntimeCoordinator::new_with_host_provision_manager()
            .expect("runtime coordinator must initialize");
    let binding = runtime
        .bind_cognitive_ir(&program)
        .expect("fresh runtime must accept one program binding");

    // 5. Drive the explicit invocation lifecycle.
    let invocation = runtime.prepare_root().expect("root must prepare");
    runtime.commit(invocation).expect("root must commit");
    runtime
        .begin_execution(invocation)
        .expect("committed root must begin execution");

    // 6. Only the host-held authority can provision this capability.
    let capability = runtime
        .grant_capability(&host_authority, invocation, CapabilityId::ReadFile)
        .expect("bound host authority must provision the capability");

    // 7. End the simulated invocation and validate retained audit observations.
    runtime
        .return_invocation(invocation)
        .expect("invocation must return");

    for event in runtime.audit_events() {
        binding
            .validate_event(*event)
            .expect("event must match the bound provenance and identity domains");
        runtime
            .validate_audit_event_state(*event)
            .expect("event must be consistent with retained runtime state");
        println!("Audit observation: {:?}", event.kind());
    }

    println!("Capability instance: {:?}", capability);
    println!("Audit observations retained: {}", runtime.audit_events().len());
    println!("Reference integration completed; no external effect was performed.");

    // Keep the policy type visible as part of the minimal public integration
    // surface demonstrated by this example.
    let _: ExecutionPolicy = program.execution.clone();
}
