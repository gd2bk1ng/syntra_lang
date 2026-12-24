//! Shared iterative AST nesting preflight.
//!
//! This traversal deliberately uses an explicit heap-backed stack. It must
//! remain non-recursive because it protects later recursive compiler passes.

use crate::ast::*;
use crate::tokens::Span;

enum AstNode<'node, 'src> {
    Program(&'node Program<'src>),
    Declaration(&'node Declaration<'src>),
    Type(&'node TypeRef<'src>),
    Block(&'node Block<'src>),
    Statement(&'node Statement<'src>),
    Annotation(&'node Annotation<'src>),
    Expression(&'node Expression<'src>),
    IntentValue(&'node IntentValue<'src>),
    Goal(&'node Goal<'src>),
    GoalMember(&'node GoalMember<'src>),
    UncertaintyMember(&'node UncertaintyMember<'src>),
    Claim(&'node Claim<'src>),
    GovernanceMember(&'node GovernanceMember<'src>),
}

/// Return the first span whose recursive AST nesting exceeds the shared limit.
///
/// Only recursive syntax-bearing nodes (types, blocks, and expressions) add
/// to the depth. Container/metadata nodes are traversed without inflating the
/// syntax nesting count.
pub(crate) fn excessive_nesting_span<'src>(program: &Program<'src>) -> Option<Span> {
    let mut pending = vec![(AstNode::Program(program), 0usize)];

    while let Some((node, depth)) = pending.pop() {
        match node {
            AstNode::Program(program) => {
                for declaration in &program.declarations {
                    pending.push((AstNode::Declaration(declaration), depth));
                }
            }
            AstNode::Declaration(declaration) => match declaration {
                Declaration::Function(function) => {
                    for parameter in &function.params {
                        pending.push((AstNode::Type(&parameter.ty), depth + 1));
                    }
                    if let Some(return_type) = &function.return_type {
                        pending.push((AstNode::Type(return_type), depth + 1));
                    }
                    pending.push((AstNode::Block(&function.body), depth + 1));
                }
                Declaration::Rule(rule) => {
                    for parameter in &rule.params {
                        pending.push((AstNode::Type(&parameter.ty), depth + 1));
                    }
                    if let Some(return_type) = &rule.return_type {
                        pending.push((AstNode::Type(return_type), depth + 1));
                    }
                    pending.push((AstNode::Block(&rule.body), depth + 1));
                }
                Declaration::Intent(intent) => {
                    for member in &intent.members {
                        pending.push((AstNode::IntentValue(&member.value), depth));
                    }
                }
            },
            AstNode::Type(type_ref) => {
                if depth > MAX_AST_NESTING_DEPTH {
                    return Some(type_ref.span);
                }
                for argument in &type_ref.arguments {
                    pending.push((AstNode::Type(argument), depth + 1));
                }
            }
            AstNode::Block(block) => {
                if depth > MAX_AST_NESTING_DEPTH {
                    return Some(block.span);
                }
                for statement in &block.statements {
                    pending.push((AstNode::Statement(statement), depth));
                }
            }
            AstNode::Statement(statement) => match statement {
                Statement::Let { value, .. } => {
                    if let Some(value) = value {
                        pending.push((AstNode::Expression(value), depth + 1));
                    }
                }
                Statement::Return { value, .. } => {
                    pending.push((AstNode::Expression(value), depth + 1));
                }
                Statement::Expression { expression, .. } => {
                    pending.push((AstNode::Expression(expression), depth + 1));
                }
                Statement::Backtrack { body, .. } => {
                    pending.push((AstNode::Block(body), depth + 1));
                }
                Statement::Annotation(annotation) => {
                    pending.push((AstNode::Annotation(annotation), depth));
                }
            },
            AstNode::Annotation(annotation) => {
                for argument in &annotation.arguments {
                    pending.push((AstNode::Expression(argument), depth + 1));
                }
            }
            AstNode::Expression(expression) => {
                if depth > MAX_AST_NESTING_DEPTH {
                    let span = match expression {
                        Expression::Identifier(_, span)
                        | Expression::Literal(_, span)
                        | Expression::Call { span, .. }
                        | Expression::Unary { span, .. }
                        | Expression::Binary { span, .. }
                        | Expression::Symbolic { span, .. }
                        | Expression::SelfModify { span, .. } => *span,
                        Expression::Block(block) => block.span,
                    };
                    return Some(span);
                }
                match expression {
                    Expression::Call {
                        callee, arguments, ..
                    } => {
                        pending.push((AstNode::Expression(callee), depth + 1));
                        for argument in arguments {
                            pending.push((AstNode::Expression(argument), depth + 1));
                        }
                    }
                    Expression::Unary { operand, .. } => {
                        pending.push((AstNode::Expression(operand), depth + 1));
                    }
                    Expression::Binary { left, right, .. } => {
                        pending.push((AstNode::Expression(left), depth + 1));
                        pending.push((AstNode::Expression(right), depth + 1));
                    }
                    Expression::Block(block) => {
                        pending.push((AstNode::Block(block), depth + 1));
                    }
                    Expression::SelfModify { patch, .. } => {
                        pending.push((AstNode::Expression(patch), depth + 1));
                    }
                    Expression::Identifier(_, _)
                    | Expression::Literal(_, _)
                    | Expression::Symbolic { .. } => {}
                }
            }
            AstNode::IntentValue(value) => match value {
                IntentValue::Block(block) => {
                    pending.push((AstNode::Block(block), depth + 1));
                }
                IntentValue::Goal(goal) => pending.push((AstNode::Goal(goal), depth)),
                IntentValue::Uncertainty(uncertainty) => {
                    for member in &uncertainty.members {
                        pending.push((AstNode::UncertaintyMember(member), depth));
                    }
                }
                IntentValue::Governance(governance) => {
                    for member in &governance.members {
                        pending.push((AstNode::GovernanceMember(member), depth));
                    }
                }
                IntentValue::String(_) | IntentValue::Effects(_) => {}
            },
            AstNode::Goal(goal) => {
                for member in &goal.members {
                    pending.push((AstNode::GoalMember(member), depth));
                }
            }
            AstNode::GoalMember(member) => match member {
                GoalMember::Priority { value, .. }
                | GoalMember::Condition { value, .. }
                | GoalMember::Target { value, .. } => {
                    pending.push((AstNode::Expression(value), depth + 1));
                }
                GoalMember::Description { .. } => {}
            },
            AstNode::UncertaintyMember(member) => match member {
                UncertaintyMember::Confidence { value, .. }
                | UncertaintyMember::Evidence { value, .. } => {
                    pending.push((AstNode::Expression(value), depth + 1));
                }
                UncertaintyMember::Assumption { .. } | UncertaintyMember::Source { .. } => {}
                UncertaintyMember::Claim(claim) => pending.push((AstNode::Claim(claim), depth)),
            },
            AstNode::Claim(claim) => {
                pending.push((AstNode::Type(&claim.declared_type), depth + 1));
            }
            AstNode::GovernanceMember(member) => {
                if let GovernanceMember::Constraint { value, .. } = member {
                    pending.push((AstNode::Expression(value), depth + 1));
                }
            }
        }
    }

    None
}
