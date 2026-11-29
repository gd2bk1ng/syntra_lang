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

use crate::ast::{Expression, GoalMember, GovernanceMember, IntentValue, UncertaintyMember};
use crate::tokens::Span;
use crate::verify::VerifiedProgram;

/// A verified, normalized semantic view of a SyntraLang program.
#[derive(Debug, PartialEq)]
pub struct SemanticProgram<'src> {
    pub callables: Vec<SemanticCallable<'src>>,
    pub intents: Vec<SemanticIntent<'src>>,
}

impl<'src> SemanticProgram<'src> {
    /// Lower a verified program into the semantic model.
    ///
    /// This conversion is intentionally infallible: semantic verification has
    /// already established the admissibility of the source structure.
    pub fn from_verified(program: &VerifiedProgram<'src>) -> Self {
        let mut callables = Vec::new();
        let mut intents = Vec::new();

        for declaration in &program.program().declarations {
            match declaration {
                crate::ast::Declaration::Function(function) => {
                    callables.push(SemanticCallable {
                        name: function.name,
                        kind: CallableKind::Function,
                        parameters: function
                            .params
                            .iter()
                            .map(|parameter| SemanticParameter {
                                name: parameter.name,
                                type_name: parameter.ty.name,
                                span: parameter.span,
                            })
                            .collect(),
                        return_type: function.return_type.as_ref().map(|ty| ty.name),
                        span: function.span,
                    });
                }
                crate::ast::Declaration::Rule(rule) => {
                    callables.push(SemanticCallable {
                        name: rule.name,
                        kind: CallableKind::Rule,
                        parameters: rule
                            .params
                            .iter()
                            .map(|parameter| SemanticParameter {
                                name: parameter.name,
                                type_name: parameter.ty.name,
                                span: parameter.span,
                            })
                            .collect(),
                        return_type: rule.return_type.as_ref().map(|ty| ty.name),
                        span: rule.span,
                    });
                }
                crate::ast::Declaration::Intent(intent) => {
                    intents.push(SemanticIntent::from_ast(intent, program.source()));
                }
            }
        }

        Self { callables, intents }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallableKind {
    Function,
    Rule,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticCallable<'src> {
    pub name: &'src str,
    pub kind: CallableKind,
    pub parameters: Vec<SemanticParameter<'src>>,
    pub return_type: Option<&'src str>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticParameter<'src> {
    pub name: &'src str,
    pub type_name: &'src str,
    pub span: Span,
}

/// Semantic representation of an intent.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticIntent<'src> {
    pub name: &'src str,
    pub goals: Vec<SemanticGoal<'src>>,
    pub effects: Vec<SemanticEffect<'src>>,
    pub uncertainty: SemanticUncertainty<'src>,
    pub governance: SemanticGovernance<'src>,
    pub span: Span,
}

impl<'src> SemanticIntent<'src> {
    fn from_ast(intent: &crate::ast::Intent<'src>, source: &'src str) -> Self {
        let mut goals = Vec::new();
        let mut effects = Vec::new();
        let mut uncertainty = SemanticUncertainty::default();
        let mut governance = SemanticGovernance::default();

        for member in &intent.members {
            match &member.value {
                IntentValue::Goal(goal) => goals.push(SemanticGoal::from_ast(goal, source)),
                IntentValue::Effects(value) => {
                    effects.extend(value.items.iter().map(|item| SemanticEffect {
                        name: item.name,
                        span: item.span,
                    }));
                }
                IntentValue::Uncertainty(value) => {
                    uncertainty = SemanticUncertainty::from_ast(value, source);
                }
                IntentValue::Governance(value) => {
                    governance = SemanticGovernance::from_ast(value, source);
                }
                IntentValue::String(_) | IntentValue::Block(_) => {}
            }
        }

        Self {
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
    pub name: &'src str,
    pub description: Option<&'src str>,
    pub priority: Option<SemanticExpression<'src>>,
    pub condition: Option<SemanticExpression<'src>>,
    pub target: Option<SemanticExpression<'src>>,
    pub span: Span,
}

impl<'src> SemanticGoal<'src> {
    fn from_ast(goal: &crate::ast::Goal<'src>, source: &'src str) -> Self {
        let mut semantic = Self {
            name: goal.name,
            description: None,
            priority: None,
            condition: None,
            target: None,
            span: goal.span,
        };

        for member in &goal.members {
            match member {
                GoalMember::Description { value, .. } => semantic.description = Some(value),
                GoalMember::Priority { value, .. } => {
                    semantic.priority = Some(SemanticExpression::from_ast(value, source))
                }
                GoalMember::Condition { value, .. } => {
                    semantic.condition = Some(SemanticExpression::from_ast(value, source))
                }
                GoalMember::Target { value, .. } => {
                    semantic.target = Some(SemanticExpression::from_ast(value, source))
                }
            }
        }

        semantic
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticEffect<'src> {
    pub name: &'src str,
    pub span: Span,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SemanticUncertainty<'src> {
    pub confidence: Option<SemanticExpression<'src>>,
    pub assumptions: Vec<SemanticText<'src>>,
    pub evidence: Vec<SemanticExpression<'src>>,
    pub sources: Vec<SemanticText<'src>>,
}

impl<'src> SemanticUncertainty<'src> {
    fn from_ast(value: &crate::ast::Uncertainty<'src>, source: &'src str) -> Self {
        let mut result = Self::default();

        for member in &value.members {
            match member {
                UncertaintyMember::Confidence { value, .. } => {
                    result.confidence = Some(SemanticExpression::from_ast(value, source))
                }
                UncertaintyMember::Assumption { value, span } => {
                    result.assumptions.push(SemanticText { value, span: *span });
                }
                UncertaintyMember::Evidence { value, .. } => result
                    .evidence
                    .push(SemanticExpression::from_ast(value, source)),
                UncertaintyMember::Source { value, span } => {
                    result.sources.push(SemanticText { value, span: *span });
                }
            }
        }

        result
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SemanticGovernance<'src> {
    pub requires: Vec<SemanticText<'src>>,
    pub approvals: Vec<SemanticText<'src>>,
    pub policies: Vec<SemanticText<'src>>,
    pub constraints: Vec<SemanticExpression<'src>>,
}

impl<'src> SemanticGovernance<'src> {
    fn from_ast(value: &crate::ast::Governance<'src>, source: &'src str) -> Self {
        let mut result = Self::default();

        for member in &value.members {
            match member {
                GovernanceMember::Requires { value, span } => {
                    result.requires.push(SemanticText { value, span: *span });
                }
                GovernanceMember::Approval { value, span } => {
                    result.approvals.push(SemanticText { value, span: *span });
                }
                GovernanceMember::Policy { value, span } => {
                    result.policies.push(SemanticText { value, span: *span });
                }
                GovernanceMember::Constraint { value, .. } => {
                    result
                        .constraints
                        .push(SemanticExpression::from_ast(value, source));
                }
            }
        }

        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticExpression<'src> {
    pub source: &'src str,
    pub span: Span,
}

impl<'src> SemanticExpression<'src> {
    fn from_ast(expression: &Expression<'src>, source: &'src str) -> Self {
        let span = expression_span(expression);
        let expression_source = source.get(span.start..span.end).unwrap_or("");
        Self {
            source: expression_source,
            span,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticText<'src> {
    pub value: &'src str,
    pub span: Span,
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
            " governance { requires \"human\" approval \"operator\" policy \"release\" constraint risk <= 0.8 }",
            "}"
        );

        let verified = compile_source(source).expect("fixture should verify");
        let model = SemanticProgram::from_verified(&verified);

        assert_eq!(model.intents.len(), 1);
        let intent = &model.intents[0];
        assert_eq!(intent.name, "release");
        assert_eq!(intent.goals[0].description, Some("ship"));
        assert_eq!(intent.effects[0].name, "network");
        assert_eq!(intent.uncertainty.assumptions[0].value, "staging");
        assert_eq!(intent.governance.requires[0].value, "human");
        assert_eq!(intent.governance.approvals[0].value, "operator");
    }

    #[test]
    fn semantic_model_is_not_constructible_from_semantically_invalid_source() {
        let result = compile_source("fn compute() -> Int { return true; }");
        assert!(matches!(result, Err(PipelineError::Semantic(_))));
    }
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
