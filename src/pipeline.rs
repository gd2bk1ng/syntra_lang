//! Canonical source-to-verification and Cognitive IR pipeline.
//!
//! The public compilation path is deliberately ordered:
//!
//! source -> lexer -> parser -> Raw AST -> structural validation
//! -> ValidatedProgram -> semantic verification -> VerifiedProgram
//! -> SemanticProgram -> CognitiveIrProgram.
//!
//! Each later stage consumes the proof-state produced by the previous stage.

use crate::cognitive_ir::CognitiveIrProgram;
use crate::diagnostics::{Diagnostic, DiagnosticEngine};
use crate::invariants::{AstInvariantReport, validate_program_invariants};
use crate::lexer::{LexError, Lexer};
use crate::parser::{ParseError, Parser};
use crate::semantic::SemanticProgram;
use crate::validated::ValidatedProgram;
use crate::verify::{SemanticVerificationProfile, SemanticVerifier, VerifiedProgram};

/// Failure produced by the canonical source pipeline.
#[derive(Debug, PartialEq)]
pub enum PipelineError<'src> {
    /// Lexing failed before a token stream could be constructed.
    Lex {
        source: &'src str,
        error: LexError<'src>,
    },
    /// Parsing failed before a complete raw program could be constructed.
    Parse {
        diagnostic: Diagnostic<'src>,
        error: Box<ParseError<'src>>,
    },
    /// The parser produced an AST whose structural invariants are invalid.
    Invariants {
        source: &'src str,
        report: AstInvariantReport<'src>,
    },
    /// Semantic verification rejected the structurally validated program.
    Semantic(Vec<Diagnostic<'src>>),
}

impl<'src> PipelineError<'src> {
    /// Return source-aware diagnostics for presentation.
    pub fn diagnostics(&self) -> Vec<Diagnostic<'src>> {
        match self {
            Self::Lex { source, error } => vec![DiagnosticEngine::semantic_error(
                source,
                "SYN0001",
                error.to_string(),
                lex_error_span(error),
            )],
            Self::Parse { diagnostic, .. } => vec![diagnostic.clone()],
            Self::Invariants { source, report } => report
                .errors
                .iter()
                .map(|error| {
                    DiagnosticEngine::semantic_error(
                        source,
                        "SYN1101",
                        error.message.clone(),
                        error.span,
                    )
                })
                .collect(),
            Self::Semantic(diagnostics) => diagnostics.clone(),
        }
    }
}

/// Parse, structurally validate, and semantically verify source.
///
/// This is the canonical high-level API for compiler clients. It never exposes
/// an unvalidated AST as an intermediate result.
pub fn compile_source<'src>(
    source: &'src str,
) -> Result<VerifiedProgram<'src>, PipelineError<'src>> {
    compile_source_with_profile(source, SemanticVerificationProfile::BaselineV1)
}

/// Compile source using an explicitly selected semantic-verification profile.
///
/// The selected profile is retained in the resulting VerifiedProgram and
/// downstream SemanticProgram. Existing callers should continue using
/// compile_source unless they intentionally opt into a versioned profile.
pub fn compile_source_with_profile<'src>(
    source: &'src str,
    profile: SemanticVerificationProfile,
) -> Result<VerifiedProgram<'src>, PipelineError<'src>> {
    let tokens = Lexer::new(source)
        .tokenize()
        .map_err(|error| PipelineError::Lex { source, error })?;

    let mut parser = Parser::new(&tokens);
    let program = parser
        .parse_program()
        .map_err(|error| PipelineError::Parse {
            diagnostic: DiagnosticEngine::parse_error(source, error.clone()),
            error: Box::new(error),
        })?;

    let validated = validate_program_invariants(program, source)
        .map_err(|report| PipelineError::Invariants { source, report })?;

    SemanticVerifier::with_profile(source, profile)
        .verify(validated)
        .map_err(PipelineError::Semantic)
}

/// Compile source through verification and lower the verified result into
/// provider-neutral Cognitive IR.
///
/// No model, provider, network service, or paid API is selected here.
pub fn compile_cognitive_ir<'src>(
    source: &'src str,
) -> Result<CognitiveIrProgram<'src>, PipelineError<'src>> {
    compile_cognitive_ir_with_profile(source, SemanticVerificationProfile::BaselineV1)
}

/// Compile and lower source with an explicitly selected semantic profile.
pub fn compile_cognitive_ir_with_profile<'src>(
    source: &'src str,
    profile: SemanticVerificationProfile,
) -> Result<CognitiveIrProgram<'src>, PipelineError<'src>> {
    let verified = compile_source_with_profile(source, profile)?;
    let semantic = SemanticProgram::from_verified(&verified);
    Ok(CognitiveIrProgram::from_semantic(semantic))
}

/// Parse and structurally validate source without semantic verification.
///
/// This is useful to compiler tooling that needs the proof-state boundary but
/// does not yet want semantic diagnostics.
pub fn validate_source<'src>(
    source: &'src str,
) -> Result<ValidatedProgram<'src>, PipelineError<'src>> {
    let tokens = Lexer::new(source)
        .tokenize()
        .map_err(|error| PipelineError::Lex { source, error })?;

    let mut parser = Parser::new(&tokens);
    let program = parser
        .parse_program()
        .map_err(|error| PipelineError::Parse {
            diagnostic: DiagnosticEngine::parse_error(source, error.clone()),
            error: Box::new(error),
        })?;

    validate_program_invariants(program, source)
        .map_err(|report| PipelineError::Invariants { source, report })
}

fn lex_error_span(error: &LexError<'_>) -> crate::tokens::Span {
    match error {
        LexError::UnexpectedCharacter { span, .. }
        | LexError::UnterminatedString { span }
        | LexError::InvalidEscape { span, .. }
        | LexError::UnterminatedBlockComment { span }
        | LexError::InvalidNumber { span, .. } => *span,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_pipeline_returns_verified_program() {
        let verified = compile_source("fn compute() -> Int { return 42; }")
            .expect("canonical source pipeline should succeed");

        assert_eq!(verified.source(), "fn compute() -> Int { return 42; }");
        assert!(verified.report().is_success());
    }

    #[test]
    fn semantic_failure_stops_before_verified_state() {
        let error = compile_source("fn compute() -> Int { return true; }")
            .expect_err("type mismatch must fail the canonical pipeline");

        assert!(matches!(error, PipelineError::Semantic(_)));
    }

    #[test]
    fn structural_validation_remains_distinct_from_semantic_failure() {
        let source = "fn compute() {}";
        let result =
            validate_source(source).expect("parser-generated AST should be structurally valid");
        assert_eq!(result.source(), source);
    }

    #[test]
    fn canonical_pipeline_can_lower_verified_source_into_cognitive_ir() {
        let ir = compile_cognitive_ir("intent release { goal deploy { description \"ship\" } }")
            .expect("source should lower into Cognitive IR");

        assert_eq!(ir.semantic().intents()[0].name, "release");
        assert!(ir.execution.constraints.local_only);
        assert!(!ir.execution.constraints.allow_network);
    }

    #[test]
    fn malformed_source_reports_parse_stage() {
        let error = compile_source("fn compute( {")
            .expect_err("malformed source must fail before semantic verification");

        assert!(matches!(error, PipelineError::Parse { .. }));
    }
}
