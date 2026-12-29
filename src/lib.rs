//! SyntraLang library.

//!
//! The public library surface exposes the lexical foundation independently
//! from the compiler, runtime, AI tooling, and Syntra Kernel layers.

pub mod ast;
pub mod cognitive_ir;
pub mod diagnostics;
pub mod engine;
pub mod epistemic;
pub mod invariants;
pub mod lexer;
pub(crate) mod nesting;
pub mod parser;
pub mod pipeline;
pub mod provenance;
pub mod semantic;
pub mod tokens;
pub mod validated;
pub mod verify;

// The lexer and token model now form the borrowed source boundary. Parser and
// AST modules should build on these lifetime contracts rather than introduce
// a second owned token representation.

pub use ast::*;
pub use cognitive_ir::{
    CognitiveIrProgram, EXECUTION_POLICY_SCHEMA_VERSION, ExecutionConstraints, ExecutionMechanism,
    ExecutionPolicy, ExecutionPolicyValidationError, ModelCapability, ModelRequirements,
    ResourceBudget, ValidatedExecutionPolicy, ValidatedVersionedExecutionPolicy,
    VersionedExecutionPolicy,
};
pub use diagnostics::{Diagnostic, DiagnosticEngine, DiagnosticSeverity};
pub use engine::identity::{CapabilityId, CapabilityOwnerId};
pub use epistemic::*;
pub use invariants::*;
pub use lexer::{LexError, Lexer};
pub use parser::{ParseError, ParseReport, Parser, TokenCursor};
pub use pipeline::{
    PipelineError, compile_cognitive_ir, compile_cognitive_ir_with_profile, compile_source,
    compile_source_with_profile, validate_source,
};
pub use provenance::{
    AstArtifactKind, AstProvenanceIndex, AstProvenanceRecord, LineageEdge, LineageRelation,
    ProvenanceContextId, ProvenanceError, ProvenanceId, ProvenanceNode, ProvenanceOrigin,
    ProvenanceTrust, ProvenanceTrustLevel,
};
pub use semantic::{
    CallableKind, SemanticCallable, SemanticClaim, SemanticEffect, SemanticExpression,
    SemanticGoal, SemanticGovernance, SemanticIntent, SemanticParameter, SemanticProgram,
    SemanticText, SemanticTypeRef, SemanticUncertainty,
};
pub use tokens::{Span, Token, TokenKind};
pub use validated::ValidatedProgram;
pub use verify::{
    Capability, CapabilityError, CapabilityLedger, SemanticReport, SemanticType,
    SemanticVerificationProfile, SemanticVerifier, VerifiedProgram,
};
