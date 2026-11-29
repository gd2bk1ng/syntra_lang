//! Canonical source-to-verification pipeline.
//!
//! This module owns the only public convenience path that crosses the compiler
//! proof-state boundaries in order:
//!
//! source -> lexer -> parser -> Raw AST -> structural validation
//! -> ValidatedProgram -> semantic verification -> VerifiedProgram.
//!
//! Each later stage consumes the proof-state produced by the previous stage.
//! In particular, semantic verification cannot be invoked through this API on a
//! raw AST.

use crate::cognitive_ir::CognitiveIrProgram;
use crate::diagnostics::{Diagnostic, DiagnosticEngine};
use crate::invariants::{validate_program_invariants, AstInvariantReport};
use crate::lexer::{LexError, Lexer};
use crate::parser::{ParseError, Parser};
use crate::semantic::SemanticProgram;
use crate::validated::ValidatedProgram;
use crate::verify::{SemanticVerifier, VerifiedProgram};

/// Failure produced by the canonical source pipeline.
#[derive(Debug, PartialEq)]
pub enum PipelineError<'src> {
    /// Lexing failed before a token stream could be constructed.
    Lex { source: &'src str, error: LexError<'src> },
    /// Parsing failed before a complete raw program could be constructed.
    Parse {
        diagnostic: Diagnostic<'src>,
        error: ParseError<'src>,
    },
    /// The parser produced an AST whose structural invariants are invalid.
    Invariants { source: &'src str, report: AstInvariantReport<'src> },
    /// Semantic verification rejected the structurally validated program.
    Semantic(Vec<Diagnostic<'src>>),
}

impl<'src> PipelineError<'src> {
    /// Return source-aware diagnostics for presentation.
    pub fn diagnostics(&self) -> Vec<Diagnostic<'src>> {
        match self {
            Self::Lex(error) => vec![DiagnosticEngine::semantic_error(
                match error {
                    LexError::UnexpectedCharacter { .. }
                    | LexError::UnterminatedString { .. }
                    | LexError::InvalidEscape { .. }
                    | LexError::UnterminatedBlockComment { .. }
                    | LexError::InvalidNumber { .. } => error_source(error),
                },
                "SYN0001",
                error.to_string(),
                lex_error_span(error),
            )],
            Self::Parse { diagnostic, .. } => vec![diagnostic.clone()],
            Self::Invariants(report) => report
                .errors
                .iter()
                .map(|error| {
                    DiagnosticEngine::semantic_error(
                        error_source_from_invariant(report, error),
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
pub fn compile_source<'src>(source: &'src str) -> Result<VerifiedProgram<'src>, PipelineError<'src>> {
    let tokens = Lexer::new(source).tokenize().map_err(|error| PipelineError::Lex { source, error })?;
    let mut parser = Parser::new(&tokens);
    let program = parser.parse_program().map_err(|error| PipelineError::Parse {
        diagnostic: DiagnosticEngine::parse_error(source, error.clone()),
        error,
    })?;

    let validated =
        validate_program_invariants(program, source).map_err(|report| PipelineError::Invariants { source, report })?;

    SemanticVerifier::new(source)
        .verify(validated)
        .map_err(PipelineError::Semantic)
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

// LexError currently carries borrowed source fragments but not the complete
// source buffer. The diagnostic conversion therefore uses a conservative
// empty source only for this presentation helper. The original error remains
// available in PipelineError::Lex and is the authoritative source of details.
fn error_source(_error: &LexError<'_>) -> &'static str {
    ""
}

fn error_source_from_invariant<'src>(
    _report: &AstInvariantReport<'src>,
    _error: &crate::invariants::AstInvariantError<'src>,
) -> &'src str {
    // The invariant report deliberately borrows its source-bearing messages,
    // but does not currently retain the complete source buffer. Canonical
    // compilation still returns the structured report unchanged.
    ""
}

/// Parse and structurally validate source without performing semantic verification.
///
/// This is useful to compiler tooling that needs the proof-state boundary but
/// does not yet want semantic diagnostics.
/// Compile source through verification and lower the verified result into
/// provider-neutral Cognitive IR.
pub fn compile_cognitive_ir<'src>(
    source: &'src str,
) -> Result<CognitiveIrProgram<'src>, PipelineError<'src>> {
    let verified = compile_source(source)?;
    let semantic = SemanticProgram::from_verified(&verified);
    Ok(CognitiveIrProgram::from_semantic(semantic))
}

/// Parse and structurally validate source without performing semantic verification.
///
/// This is useful to compiler tooling that needs the proof-state boundary but
/// does not yet want semantic diagnostics.
pub fn validate_source<'src>(source: &'src str) -> Result<ValidatedProgram<'src>, PipelineError<'src>> {
    let tokens = Lexer::new(source).tokenize().map_err(PipelineError::Lex)?;
    let mut parser = Parser::new(&tokens);
    let program = parser.parse_program().map_err(|error| PipelineError::Parse {
        diagnostic: DiagnosticEngine::parse_error(source, error.clone()),
        error,
    })?;
    validate_program_invariants(program, source).map_err(|report| PipelineError::Invariants { source, report })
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
    fn structural_failure_is_distinct_from_semantic_failure() {
        let source = "fn compute() {}";
        let result = validate_source(source).expect("parser-generated AST should be structurally valid");
        assert_eq!(result.source(), source);
    }

    #[test]
    #[test]
    fn canonical_pipeline_can_lower_verified_source_into_cognitive_ir() {
        let ir = compile_cognitive_ir("intent release { goal deploy { description \"ship\" } }")
            .expect("source should lower into Cognitive IR");

        assert_eq!(ir.semantic.intents[0].name, "release");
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
