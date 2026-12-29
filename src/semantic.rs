//! Normalized semantic model for verified SyntraLang programs.
//!
//! The semantic model is deliberately provider- and runtime-neutral. It is
//! constructed only from VerifiedProgram, so malformed raw ASTs cannot enter
//! this layer through the public API.
//!
//! This first model covers the cognitive constructs that the current grammar
//! already represents: intents, goals, effects, uncertainty, governance, and
//! callable declarations. It does not invent syntax for concepts that are not
//! yet represented by the parser.

use crate::ast::{
    Claim, ClaimMember, Expression, GoalMember, GovernanceMember, IntentValue, TypeRef,
    UncertaintyMember,
};
use crate::provenance::{AstArtifactKind, AstProvenanceRecord};
use crate::tokens::Span;
use crate::verify::{SemanticVerificationProfile, VerifiedProgram};

/// A verified, normalized semantic view of a SyntraLang program.
///
/// External callers must not be able to mutate the semantic result after
/// verification:
///
/// ```compile_fail
/// use syntra_lang::{SemanticProgram, compile_source};
///
/// let verified = compile_source(
///     "intent release { goal deploy { description \"ship\" } }",
/// ).unwrap();
/// let mut semantic = SemanticProgram::from_verified(&verified);
/// semantic.intents.clear();
/// ```
///
/// Nor may callers construct a replacement proof-state value directly:
///
/// ```compile_fail
/// use syntra_lang::{SemanticProgram, compile_source};
///
/// let verified = compile_source(
///     "intent release { goal deploy { description \"ship\" } }",
/// ).unwrap();
/// let original = SemanticProgram::from_verified(&verified);
/// let forged = SemanticProgram {
///     provenance: original.provenance,
///     callables: Vec::new(),
///     intents: Vec::new(),
/// };
/// ```
#[derive(Debug, PartialEq)]
pub struct SemanticProgram<'src> {
    provenance: AstProvenanceRecord,
    callables: Vec<SemanticCallable<'src>>,
    intents: Vec<SemanticIntent<'src>>,
    verification_profile: SemanticVerificationProfile,
}

impl<'src> SemanticProgram<'src> {
    /// Provenance record for the verified program root.
    pub fn provenance(&self) -> &AstProvenanceRecord {
        &self.provenance
    }

    /// Read-only callable declarations derived from the verified program.
    pub fn callables(&self) -> &[SemanticCallable<'src>] {
        &self.callables
    }

    /// Read-only intents derived from the verified program.
    pub fn intents(&self) -> &[SemanticIntent<'src>] {
        &self.intents
    }

    /// Semantic verification profile recorded by the verified source pipeline.
    pub fn verification_profile(&self) -> SemanticVerificationProfile {
        self.verification_profile
    }

    /// Lower a verified program into the semantic model.
    ///
    /// This conversion is intentionally infallible: semantic verification has
    /// already established the admissibility of the source structure.
    pub fn from_verified(program: &VerifiedProgram<'src>) -> Self {
        let provenance = ast_provenance(
            program.validated_program().provenance(),
            AstArtifactKind::Program,
            program.program().span,
        );

        let mut callables = Vec::new();
        let mut intents = Vec::new();

        for declaration in &program.program().declarations {
            match declaration {
                crate::ast::Declaration::Function(function) => {
                    callables.push(SemanticCallable {
                        provenance: ast_provenance(
                            program.validated_program().provenance(),
                            AstArtifactKind::Function,
                            function.span,
                        ),
                        name: function.name,
                        kind: CallableKind::Function,
                        parameters: function
                            .params
                            .iter()
                            .map(|parameter| SemanticParameter {
                                provenance: ast_provenance(
                                    program.validated_program().provenance(),
                                    AstArtifactKind::Parameter,
                                    parameter.span,
                                ),
                                name: parameter.name,
                                type_name: parameter.ty.name,
                                span: parameter.span,
                            })
                            .collect(),
                        return_type: function.return_type.as_ref().map(|ty| ty.name),
                        return_type_provenance: function.return_type.as_ref().map(|ty| {
                            ast_provenance(
                                program.validated_program().provenance(),
                                AstArtifactKind::TypeRef,
                                ty.span,
                            )
                        }),
                        span: function.span,
                    });
                }
                crate::ast::Declaration::Rule(rule) => {
                    callables.push(SemanticCallable {
                        provenance: ast_provenance(
                            program.validated_program().provenance(),
                            AstArtifactKind::Rule,
                            rule.span,
                        ),
                        name: rule.name,
                        kind: CallableKind::Rule,
                        parameters: rule
                            .params
                            .iter()
                            .map(|parameter| SemanticParameter {
                                provenance: ast_provenance(
                                    program.validated_program().provenance(),
                                    AstArtifactKind::Parameter,
                                    parameter.span,
                                ),
                                name: parameter.name,
                                type_name: parameter.ty.name,
                                span: parameter.span,
                            })
                            .collect(),
                        return_type: rule.return_type.as_ref().map(|ty| ty.name),
                        return_type_provenance: rule.return_type.as_ref().map(|ty| {
                            ast_provenance(
                                program.validated_program().provenance(),
                                AstArtifactKind::TypeRef,
                                ty.span,
                            )
                        }),
                        span: rule.span,
                    });
                }
                crate::ast::Declaration::Intent(intent) => {
                    intents.push(SemanticIntent::from_ast(
                        intent,
                        program.source(),
                        program.validated_program().provenance(),
                    ));
                }
            }
        }

        Self {
            provenance,
            callables,
            intents,
            verification_profile: program.profile(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallableKind {
    Function,
    Rule,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticCallable<'src> {
    pub provenance: AstProvenanceRecord,
    pub name: &'src str,
    pub kind: CallableKind,
    pub parameters: Vec<SemanticParameter<'src>>,
    pub return_type: Option<&'src str>,
    pub return_type_provenance: Option<AstProvenanceRecord>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticParameter<'src> {
    pub provenance: AstProvenanceRecord,
    pub name: &'src str,
    pub type_name: &'src str,
    pub span: Span,
}

/// Semantic representation of an intent.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticIntent<'src> {
    pub provenance: AstProvenanceRecord,
    pub name: &'src str,
    pub goals: Vec<SemanticGoal<'src>>,
    pub effects: Vec<SemanticEffect<'src>>,
    pub uncertainty: SemanticUncertainty<'src>,
    pub governance: SemanticGovernance<'src>,
    pub span: Span,
}

impl<'src> SemanticIntent<'src> {
    fn from_ast(
        intent: &crate::ast::Intent<'src>,
        source: &'src str,
        provenance: &crate::provenance::AstProvenanceIndex,
    ) -> Self {
        let mut goals = Vec::new();
        let mut effects = Vec::new();
        let mut uncertainty = SemanticUncertainty::default();
        let mut governance = SemanticGovernance::default();

        for member in &intent.members {
            match &member.value {
                IntentValue::Goal(goal) => {
                    goals.push(SemanticGoal::from_ast(goal, source, provenance))
                }
                IntentValue::Effects(value) => {
                    effects.extend(value.items.iter().map(|item| SemanticEffect {
                        provenance: ast_provenance(
                            provenance,
                            AstArtifactKind::EffectItem,
                            item.span,
                        ),
                        name: item.name,
                        span: item.span,
                    }));
                }
                IntentValue::Uncertainty(value) => {
                    uncertainty.append_from_ast(value, source, provenance);
                }
                IntentValue::Governance(value) => {
                    governance.append_from_ast(value, source, provenance);
                }
                IntentValue::String(_) | IntentValue::Block(_) => {}
            }
        }

        Self {
            provenance: ast_provenance(provenance, AstArtifactKind::Intent, intent.span),
            name: intent.name,
            goals,
            effects,
            uncertainty,
            governance,
            span: intent.span,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SemanticGoal<'src> {
    pub provenance: AstProvenanceRecord,
    pub name: &'src str,
    pub description: Option<&'src str>,
    pub description_provenance: Option<AstProvenanceRecord>,
    pub priority: Option<SemanticExpression<'src>>,
    pub condition: Option<SemanticExpression<'src>>,
    pub target: Option<SemanticExpression<'src>>,
    pub span: Span,
}

impl<'src> SemanticGoal<'src> {
    fn from_ast(
        goal: &crate::ast::Goal<'src>,
        source: &'src str,
        provenance: &crate::provenance::AstProvenanceIndex,
    ) -> Self {
        let mut semantic = Self {
            provenance: ast_provenance(provenance, AstArtifactKind::Goal, goal.span),
            name: goal.name,
            description: None,
            description_provenance: None,
            priority: None,
            condition: None,
            target: None,
            span: goal.span,
        };

        for member in &goal.members {
            match member {
                GoalMember::Description { value, span } => {
                    semantic.description = Some(value);
                    semantic.description_provenance = Some(ast_provenance(
                        provenance,
                        AstArtifactKind::GoalMember,
                        *span,
                    ));
                }
                GoalMember::Priority { value, .. } => {
                    semantic.priority =
                        Some(SemanticExpression::from_ast(value, source, provenance))
                }
                GoalMember::Condition { value, .. } => {
                    semantic.condition =
                        Some(SemanticExpression::from_ast(value, source, provenance))
                }
                GoalMember::Target { value, .. } => {
                    semantic.target = Some(SemanticExpression::from_ast(value, source, provenance))
                }
            }
        }

        semantic
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticEffect<'src> {
    pub provenance: AstProvenanceRecord,
    pub name: &'src str,
    pub span: Span,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SemanticUncertainty<'src> {
    /// Provenance of the first source block of this kind, including an empty block.
    pub provenance: Option<AstProvenanceRecord>,
    pub confidence: Option<SemanticExpression<'src>>,
    pub assumptions: Vec<SemanticText<'src>>,
    pub evidence: Vec<SemanticExpression<'src>>,
    pub sources: Vec<SemanticText<'src>>,
    /// Named claims remain asserted metadata; this collection carries no trust proof.
    pub claims: Vec<SemanticClaim<'src>>,
}

impl<'src> SemanticUncertainty<'src> {
    fn append_from_ast(
        &mut self,
        value: &crate::ast::Uncertainty<'src>,
        source: &'src str,
        provenance: &crate::provenance::AstProvenanceIndex,
    ) {
        let record = ast_provenance(provenance, AstArtifactKind::Uncertainty, value.span);
        if self.provenance.is_none() {
            // Root provenance identifies the first source block, even if empty.
            // Every retained member carries its own exact provenance record.
            self.provenance = Some(record);
        }

        for member in &value.members {
            match member {
                UncertaintyMember::Confidence { value, .. } => {
                    // Verification guarantees at most one confidence per intent.
                    if self.confidence.is_none() {
                        self.confidence =
                            Some(SemanticExpression::from_ast(value, source, provenance));
                    }
                }
                UncertaintyMember::Assumption { value, span } => {
                    self.assumptions.push(SemanticText {
                        provenance: ast_provenance(
                            provenance,
                            AstArtifactKind::UncertaintyMember,
                            *span,
                        ),
                        value,
                        span: *span,
                    });
                }
                UncertaintyMember::Evidence { value, .. } => self
                    .evidence
                    .push(SemanticExpression::from_ast(value, source, provenance)),
                UncertaintyMember::Source { value, span } => {
                    self.sources.push(SemanticText {
                        provenance: ast_provenance(
                            provenance,
                            AstArtifactKind::UncertaintyMember,
                            *span,
                        ),
                        value,
                        span: *span,
                    });
                }
                UncertaintyMember::Claim(claim) => {
                    self.claims.push(SemanticClaim::from_ast(claim, provenance));
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SemanticGovernance<'src> {
    /// Provenance of the first source block of this kind, including an empty block.
    pub provenance: Option<AstProvenanceRecord>,
    pub requires: Vec<SemanticText<'src>>,
    pub approvals: Vec<SemanticText<'src>>,
    pub policies: Vec<SemanticText<'src>>,
    pub constraints: Vec<SemanticExpression<'src>>,
}

impl<'src> SemanticGovernance<'src> {
    fn append_from_ast(
        &mut self,
        value: &crate::ast::Governance<'src>,
        source: &'src str,
        provenance: &crate::provenance::AstProvenanceIndex,
    ) {
        let record = ast_provenance(provenance, AstArtifactKind::Governance, value.span);
        if self.provenance.is_none() {
            // Root provenance identifies the first source block, even if empty.
            // Every retained member carries its own exact provenance record.
            self.provenance = Some(record);
        }

        for member in &value.members {
            match member {
                GovernanceMember::Requires { value, span } => {
                    self.requires.push(SemanticText {
                        provenance: ast_provenance(
                            provenance,
                            AstArtifactKind::GovernanceMember,
                            *span,
                        ),
                        value,
                        span: *span,
                    });
                }
                GovernanceMember::Approval { value, span } => {
                    self.approvals.push(SemanticText {
                        provenance: ast_provenance(
                            provenance,
                            AstArtifactKind::GovernanceMember,
                            *span,
                        ),
                        value,
                        span: *span,
                    });
                }
                GovernanceMember::Policy { value, span } => {
                    self.policies.push(SemanticText {
                        provenance: ast_provenance(
                            provenance,
                            AstArtifactKind::GovernanceMember,
                            *span,
                        ),
                        value,
                        span: *span,
                    });
                }
                GovernanceMember::Constraint { value, .. } => self
                    .constraints
                    .push(SemanticExpression::from_ast(value, source, provenance)),
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticExpression<'src> {
    pub provenance: AstProvenanceRecord,
    pub source: &'src str,
    pub span: Span,
}

impl<'src> SemanticExpression<'src> {
    fn from_ast(
        expression: &Expression<'src>,
        source: &'src str,
        provenance: &crate::provenance::AstProvenanceIndex,
    ) -> Self {
        let span = expression_span(expression);
        let expression_source = source
            .get(span.start..span.end)
            .expect("validated AST expression span must be a valid source slice");
        Self {
            provenance: ast_provenance(provenance, AstArtifactKind::Expression, span),
            source: expression_source,
            span,
        }
    }
}

/// A verified-syntax claim retained in semantic IR without a trust transition.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticClaim<'src> {
    pub provenance: AstProvenanceRecord,
    pub name: &'src str,
    pub name_span: Span,
    pub declared_type: SemanticTypeRef<'src>,
    pub confidence: Option<f64>,
    pub confidence_provenance: Option<AstProvenanceRecord>,
    pub evidence: Vec<SemanticText<'src>>,
    pub sources: Vec<SemanticText<'src>>,
    pub span: Span,
}

impl<'src> SemanticClaim<'src> {
    fn from_ast(claim: &Claim<'src>, provenance: &crate::provenance::AstProvenanceIndex) -> Self {
        let mut confidence = None;
        let mut confidence_provenance = None;
        let mut evidence = Vec::new();
        let mut sources = Vec::new();
        for member in &claim.members {
            match member {
                ClaimMember::Confidence { value, span } => {
                    if confidence.is_none() {
                        confidence = Some(*value);
                        confidence_provenance = Some(ast_provenance(
                            provenance,
                            AstArtifactKind::ClaimMember,
                            *span,
                        ));
                    }
                }
                ClaimMember::Evidence { name, span } => evidence.push(SemanticText {
                    provenance: ast_provenance(provenance, AstArtifactKind::ClaimMember, *span),
                    value: name,
                    span: *span,
                }),
                ClaimMember::Source { value, span } => sources.push(SemanticText {
                    provenance: ast_provenance(provenance, AstArtifactKind::ClaimMember, *span),
                    value,
                    span: *span,
                }),
            }
        }
        Self {
            provenance: ast_provenance(provenance, AstArtifactKind::Claim, claim.span),
            name: claim.name,
            name_span: claim.name_span,
            declared_type: SemanticTypeRef::from_ast(&claim.declared_type, provenance),
            confidence,
            confidence_provenance,
            evidence,
            sources,
            span: claim.span,
        }
    }
}

/// Borrowed, provenance-preserving declared type syntax retained for a claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticTypeRef<'src> {
    pub provenance: AstProvenanceRecord,
    pub name: &'src str,
    pub arguments: Vec<SemanticTypeRef<'src>>,
    pub span: Span,
}

impl<'src> SemanticTypeRef<'src> {
    fn from_ast(
        type_ref: &TypeRef<'src>,
        provenance: &crate::provenance::AstProvenanceIndex,
    ) -> Self {
        Self {
            provenance: ast_provenance(provenance, AstArtifactKind::TypeRef, type_ref.span),
            name: type_ref.name,
            arguments: type_ref
                .arguments
                .iter()
                .map(|argument| Self::from_ast(argument, provenance))
                .collect(),
            span: type_ref.span,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticText<'src> {
    pub provenance: AstProvenanceRecord,
    pub value: &'src str,
    pub span: Span,
}

fn ast_provenance(
    index: &crate::provenance::AstProvenanceIndex,
    kind: AstArtifactKind,
    span: Span,
) -> AstProvenanceRecord {
    index
        .find(kind, span)
        .unwrap_or_else(|| panic!("validated AST provenance missing {kind:?} record at {span:?}"))
}

fn expression_span(expression: &Expression<'_>) -> Span {
    match expression {
        Expression::Identifier(_, span)
        | Expression::Literal(_, span)
        | Expression::Symbolic { span, .. }
        | Expression::SelfModify { span, .. }
        | Expression::Unary { span, .. }
        | Expression::Binary { span, .. }
        | Expression::Call { span, .. } => *span,
        Expression::Block(block) => block.span,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PipelineError, compile_source};

    #[test]
    fn semantic_model_can_only_be_built_from_verified_program() {
        let source = concat!(
            "intent release {",
            " goal deploy { description \"ship\" priority 1 target 1 }",
            " effects { network }",
            " uncertainty { confidence 0.8 assumption \"staging\" evidence 1 source \"telemetry\" }",
            " governance { requires human approval operator policy \"release\" constraint risk <= 0.8 }",
            "}"
        );

        let verified = compile_source(source).expect("fixture should verify");
        let model = SemanticProgram::from_verified(&verified);

        assert_eq!(model.intents().len(), 1);
        let intent = &model.intents()[0];
        assert_eq!(intent.name, "release");
        assert_eq!(intent.goals[0].description, Some("ship"));
        assert_eq!(intent.effects[0].name, "network");
        assert_eq!(intent.uncertainty.assumptions[0].value, "staging");
        assert_eq!(intent.governance.requires[0].value, "human");
        assert_eq!(intent.governance.approvals[0].value, "operator");
    }

    #[test]
    fn semantic_model_preserves_ast_provenance_for_representative_nodes() {
        let source = concat!(
            "fn compute(value: Int) -> Int { return value; }\n",
            "intent release {\n",
            " goal deploy { description \"ship\" priority 1 condition true target 1 }\n",
            " effects { network }\n",
            " uncertainty { confidence 0.8 assumption \"staging\" evidence 1 source \"telemetry\" }\n",
            " governance { requires human approval operator policy \"release\" constraint risk <= 0.8 }\n",
            "}\n"
        );

        let verified = compile_source(source).expect("fixture should verify");
        let model = SemanticProgram::from_verified(&verified);
        let context = verified.validated_program().provenance().context();

        assert_eq!(model.provenance().kind(), AstArtifactKind::Program);
        assert_eq!(model.provenance().node().origin().context(), context);
        assert_eq!(
            model.provenance().node().origin().span(),
            verified.program().span
        );

        let callable = &model.callables()[0];
        assert_eq!(callable.provenance.kind(), AstArtifactKind::Function);
        assert_eq!(callable.provenance.node().origin().span(), callable.span);
        assert_eq!(
            callable.parameters[0].provenance.kind(),
            AstArtifactKind::Parameter
        );
        assert_eq!(
            callable
                .return_type_provenance
                .expect("return type provenance")
                .kind(),
            AstArtifactKind::TypeRef
        );

        let intent = &model.intents()[0];
        assert_eq!(intent.provenance.kind(), AstArtifactKind::Intent);

        let goal = &intent.goals[0];
        assert_eq!(goal.provenance.kind(), AstArtifactKind::Goal);
        assert_eq!(
            goal.description_provenance
                .expect("goal description provenance")
                .kind(),
            AstArtifactKind::GoalMember
        );
        assert_eq!(
            goal.priority
                .as_ref()
                .expect("priority expression")
                .provenance
                .kind(),
            AstArtifactKind::Expression
        );
        assert_eq!(
            goal.condition
                .as_ref()
                .expect("condition expression")
                .provenance
                .kind(),
            AstArtifactKind::Expression
        );
        assert_eq!(
            goal.target
                .as_ref()
                .expect("target expression")
                .provenance
                .kind(),
            AstArtifactKind::Expression
        );

        assert_eq!(
            intent.effects[0].provenance.kind(),
            AstArtifactKind::EffectItem
        );

        let uncertainty = &intent.uncertainty;
        assert_eq!(
            uncertainty
                .provenance
                .expect("uncertainty provenance")
                .kind(),
            AstArtifactKind::Uncertainty
        );
        assert_eq!(
            uncertainty.assumptions[0].provenance.kind(),
            AstArtifactKind::UncertaintyMember
        );
        assert_eq!(
            uncertainty
                .confidence
                .as_ref()
                .expect("confidence expression")
                .provenance
                .kind(),
            AstArtifactKind::Expression
        );

        let governance = &intent.governance;
        assert_eq!(
            governance.provenance.expect("governance provenance").kind(),
            AstArtifactKind::Governance
        );
        assert_eq!(
            governance.requires[0].provenance.kind(),
            AstArtifactKind::GovernanceMember
        );
        assert_eq!(
            governance.constraints[0].provenance.kind(),
            AstArtifactKind::Expression
        );
        assert_eq!(
            governance.requires[0].provenance.node().origin().context(),
            context
        );
    }

    fn assert_record_matches(
        index: &crate::provenance::AstProvenanceIndex,
        record: AstProvenanceRecord,
        kind: AstArtifactKind,
        span: Span,
    ) {
        assert_eq!(record.kind(), kind);
        assert_eq!(record.node().origin().span(), span);
        assert_eq!(index.get(record.node().id()), Some(&record));
    }

    fn assert_expression_mapping(
        source: &str,
        index: &crate::provenance::AstProvenanceIndex,
        expression: &SemanticExpression<'_>,
    ) {
        assert_record_matches(
            index,
            expression.provenance,
            AstArtifactKind::Expression,
            expression.span,
        );
        assert_eq!(
            source.get(expression.span.start..expression.span.end),
            Some(expression.source)
        );
    }

    fn assert_text_mapping(
        source: &str,
        index: &crate::provenance::AstProvenanceIndex,
        value: &SemanticText<'_>,
        kind: AstArtifactKind,
    ) {
        assert_record_matches(index, value.provenance, kind, value.span);
        assert!(source.get(value.span.start..value.span.end).is_some());
    }

    #[test]
    fn semantic_lowering_preserves_exact_ast_records_and_source_slices() {
        let source = concat!(
            "fn compute(value: Int) -> Int { return value + 1; }\n",
            "intent release {\n",
            " goal deploy { description \"ship\" priority value + 1 condition true target 2 }\n",
            " effects { network }\n",
            " uncertainty { confidence 0.8 assumption \"staging\" evidence value + 1 source \"telemetry\" }\n",
            " governance { requires human approval operator policy \"release\" constraint risk <= 0.8 }\n",
            "}\n"
        );
        let verified = compile_source(source).expect("fixture should verify");
        let model = SemanticProgram::from_verified(&verified);
        let index = verified.validated_program().provenance();

        for (position, record) in index.records().iter().enumerate() {
            assert!(
                !index.records()[..position].iter().any(|previous| {
                    previous.kind() == record.kind()
                        && previous.node().origin().span() == record.node().origin().span()
                }),
                "semantic lookup key must be unique: {:?} at {:?}",
                record.kind(),
                record.node().origin().span()
            );
        }

        assert_record_matches(
            index,
            *model.provenance(),
            AstArtifactKind::Program,
            verified.program().span,
        );

        for callable in model.callables() {
            let callable_kind = match callable.kind {
                CallableKind::Function => AstArtifactKind::Function,
                CallableKind::Rule => AstArtifactKind::Rule,
            };
            assert_record_matches(index, callable.provenance, callable_kind, callable.span);
            for parameter in &callable.parameters {
                assert_record_matches(
                    index,
                    parameter.provenance,
                    AstArtifactKind::Parameter,
                    parameter.span,
                );
            }
            if let Some(return_type) = callable.return_type_provenance {
                assert_record_matches(
                    index,
                    return_type,
                    AstArtifactKind::TypeRef,
                    return_type.node().origin().span(),
                );
            }
        }

        for intent in model.intents() {
            assert_record_matches(
                index,
                intent.provenance,
                AstArtifactKind::Intent,
                intent.span,
            );
            for effect in &intent.effects {
                assert_record_matches(
                    index,
                    effect.provenance,
                    AstArtifactKind::EffectItem,
                    effect.span,
                );
            }
            for goal in &intent.goals {
                assert_record_matches(index, goal.provenance, AstArtifactKind::Goal, goal.span);
                if let Some(description) = goal.description_provenance {
                    assert_record_matches(
                        index,
                        description,
                        AstArtifactKind::GoalMember,
                        description.node().origin().span(),
                    );
                }
                for expression in [&goal.priority, &goal.condition, &goal.target]
                    .into_iter()
                    .flatten()
                {
                    assert_expression_mapping(source, index, expression);
                }
            }

            if let Some(record) = intent.uncertainty.provenance {
                assert_record_matches(
                    index,
                    record,
                    AstArtifactKind::Uncertainty,
                    record.node().origin().span(),
                );
            }
            if let Some(expression) = &intent.uncertainty.confidence {
                assert_expression_mapping(source, index, expression);
            }
            for expression in &intent.uncertainty.evidence {
                assert_expression_mapping(source, index, expression);
            }
            for value in intent
                .uncertainty
                .assumptions
                .iter()
                .chain(&intent.uncertainty.sources)
            {
                assert_text_mapping(source, index, value, AstArtifactKind::UncertaintyMember);
            }

            if let Some(record) = intent.governance.provenance {
                assert_record_matches(
                    index,
                    record,
                    AstArtifactKind::Governance,
                    record.node().origin().span(),
                );
            }
            for value in intent
                .governance
                .requires
                .iter()
                .chain(&intent.governance.approvals)
                .chain(&intent.governance.policies)
            {
                assert_text_mapping(source, index, value, AstArtifactKind::GovernanceMember);
            }
            for expression in &intent.governance.constraints {
                assert_expression_mapping(source, index, expression);
            }
        }
    }

    #[test]
    fn semantic_model_is_not_constructible_from_semantically_invalid_source() {
        let result = compile_source("fn compute() -> Int { return true; }");
        assert!(matches!(result, Err(PipelineError::Semantic(_))));
    }
}
