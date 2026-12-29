//! Semantic verification for the borrowed SyntraLang AST.
//!
//! This module is intentionally separate from parsing. The parser answers
//! "what source structure was written?"; this pass answers "is that structure
//! semantically admissible under the currently implemented verifier rules?".
//!
//! The current AST does not yet encode probabilistic variable declarations or
//! function-local effect/capability clauses. The verifier therefore implements
//! the strongest checks expressible today and exposes explicit capability and
//! epistemic state types for the next syntax/IR expansion.

use crate::ast::*;
use crate::diagnostics::{Diagnostic, DiagnosticEngine};
use crate::epistemic::{EpistemicBinding, EpistemicEnvironment, EpistemicState};
use crate::tokens::Span;
use crate::validated::ValidatedProgram;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

const CODE_EPISTEMIC_RANGE: &str = "SYN2001";
const CODE_EPISTEMIC_GATE: &str = "SYN2002";
const CODE_EPISTEMIC_BINDING_DUPLICATE: &str = "SYN2003";
const CODE_EPISTEMIC_CONFIDENCE_DUPLICATE: &str = "SYN2004";
const CODE_EFFECT_DUPLICATE: &str = "SYN2101";
const CODE_EFFECT_REQUIRED: &str = "SYN2102";
const CODE_CAPABILITY_LEAK: &str = "SYN2103";
const CODE_GOVERNANCE_CONTRADICTION: &str = "SYN2201";
const CODE_GOVERNANCE_EMPTY: &str = "SYN2202";
const CODE_GOAL_DUPLICATE: &str = "SYN2203";
const CODE_GOAL_MEMBER_DUPLICATE: &str = "SYN2204";
const CODE_CLAIM_DUPLICATE: &str = "SYN2205";
const CODE_CLAIM_EVIDENCE_UNKNOWN: &str = "SYN2206";
const CODE_CLAIM_CONFIDENCE_DUPLICATE: &str = "SYN2207";
const CODE_CLAIM_SHADOW_BINDING: &str = "SYN2208";
const CODE_CLAIM_GRAPH_LIMIT: &str = "SYN2209";
const CODE_CLAIM_REFERENCE_CYCLE: &str = "SYN2210";
const CODE_TYPE_MISMATCH: &str = "SYN2301";

const CLAIM_REFERENCE_CYCLE_MESSAGE_PREFIX: &str =
    "claim-reference-graph-v1 found a reference cycle in intent '";
const CLAIM_REFERENCE_CYCLE_MESSAGE_SEPARATOR: &str = "': ";
const CLAIM_REFERENCE_NAME_SEPARATOR: &str = ", ";

const MAX_CLAIM_GRAPH_DECLARATIONS: usize = 1_024;
const MAX_CLAIM_GRAPH_REFERENCES: usize = 4_096;
const MAX_CLAIM_GRAPH_WORKSPACE_BYTES: usize = 1_048_576;

/// Selects a versioned semantic-verification contract.
///
/// The default verifier remains BaselineV1; graph validation requires an
/// explicit opt-in to ClaimReferenceGraphV1.
/// Stable identifier for a semantic-verifier acceptance contract.
///
/// The enum is non-exhaustive so future profiles can be added without requiring
/// downstream users to match every known profile variant.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticVerificationProfile {
    /// Pre-GraphV1 acceptance behavior, retained as the default profile.
    BaselineV1,
    /// Baseline checks plus bounded claim-reference cycle validation.
    ClaimReferenceGraphV1,
}

impl SemanticVerificationProfile {
    /// Returns the stable identifier intended for audit records and persistence.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BaselineV1 => "baseline-v1",
            Self::ClaimReferenceGraphV1 => "claim-reference-graph-v1",
        }
    }
}

#[derive(Debug)]
struct ClaimReferenceEdge {
    target_index: usize,
    span: Span,
}

#[derive(Debug)]
struct ClaimReferenceCycle {
    first_edge_span: Span,
    member_indices: Vec<usize>,
}
const CODE_CALLABLE_DUPLICATE: &str = "SYN2401";
const CODE_CALL_ARITY: &str = "SYN2402";
const CODE_CALL_ARGUMENT_TYPE: &str = "SYN2403";
const CODE_RETURN_TYPE_MISMATCH: &str = "SYN2501";
const CODE_MISSING_RETURN: &str = "SYN2502";

fn collect_block_bindings<'src>(block: &Block<'src>, names: &mut BTreeSet<&'src str>) {
    for statement in &block.statements {
        match statement {
            Statement::Let { name, value, .. } => {
                names.insert(name);
                if let Some(value) = value {
                    collect_expression_bindings(value, names);
                }
            }
            Statement::Return { value, .. }
            | Statement::Expression {
                expression: value, ..
            } => {
                collect_expression_bindings(value, names);
            }
            Statement::Backtrack { body, .. } => collect_block_bindings(body, names),
            Statement::Annotation(annotation) => {
                for argument in &annotation.arguments {
                    collect_expression_bindings(argument, names);
                }
            }
        }
    }
}

fn collect_intent_value_bindings<'src>(value: &IntentValue<'src>, names: &mut BTreeSet<&'src str>) {
    match value {
        IntentValue::Block(block) => collect_block_bindings(block, names),
        IntentValue::Goal(goal) => {
            for member in &goal.members {
                match member {
                    GoalMember::Priority { value, .. }
                    | GoalMember::Condition { value, .. }
                    | GoalMember::Target { value, .. } => collect_expression_bindings(value, names),
                    GoalMember::Description { .. } => {}
                }
            }
        }
        IntentValue::Uncertainty(uncertainty) => {
            for member in &uncertainty.members {
                match member {
                    UncertaintyMember::Confidence { value, .. }
                    | UncertaintyMember::Evidence { value, .. } => {
                        collect_expression_bindings(value, names);
                    }
                    UncertaintyMember::Assumption { .. }
                    | UncertaintyMember::Source { .. }
                    | UncertaintyMember::Claim(_) => {}
                }
            }
        }
        IntentValue::Governance(governance) => {
            for member in &governance.members {
                if let GovernanceMember::Constraint { value, .. } = member {
                    collect_expression_bindings(value, names);
                }
            }
        }
        IntentValue::String(_) | IntentValue::Effects(_) => {}
    }
}

fn collect_expression_bindings<'src>(
    expression: &Expression<'src>,
    names: &mut BTreeSet<&'src str>,
) {
    match expression {
        Expression::Block(block) => collect_block_bindings(block, names),
        Expression::Call {
            callee, arguments, ..
        } => {
            collect_expression_bindings(callee, names);
            for argument in arguments {
                collect_expression_bindings(argument, names);
            }
        }
        Expression::Unary { operand, .. } => collect_expression_bindings(operand, names),
        Expression::Binary { left, right, .. } => {
            collect_expression_bindings(left, names);
            collect_expression_bindings(right, names);
        }
        Expression::SelfModify { patch, .. } => collect_expression_bindings(patch, names),
        Expression::Identifier(_, _) | Expression::Literal(_, _) | Expression::Symbolic { .. } => {}
    }
}

/// The semantic confidence attached to a value.
#[derive(Debug, Clone, Copy, PartialEq)]
enum ConfidenceState {
    Deterministic,
    Probabilistic { confidence: f64 },
    Unknown,
}

/// Semantic types used by the first verifier layer.
///
/// Probabilistic is deliberately distinct from its underlying value type so
/// deterministic consumers cannot silently erase epistemic provenance.
#[derive(Debug, Clone, PartialEq)]
pub enum SemanticType<'a> {
    Unknown,
    Boolean,
    Integer,
    Float,
    String,
    Probabilistic {
        value: Box<SemanticType<'a>>,
        confidence: f64,
    },
    Capability(&'a str),
    Unit,
}

/// A capability/effect declaration visible to the current verification scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Capability<'a> {
    pub name: &'a str,
}

/// Tracks affine capability state. The current AST does not yet expose
/// capability-token declarations, so this ledger is an explicit foundation
/// for the upcoming capability-aware syntax/IR.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CapabilityLedger<'a> {
    available: BTreeSet<&'a str>,
    consumed: BTreeSet<&'a str>,
}

impl<'a> CapabilityLedger<'a> {
    pub fn grant(&mut self, capability: Capability<'a>) -> bool {
        self.available.insert(capability.name)
    }

    pub fn consume(&mut self, capability: Capability<'a>) -> Result<(), CapabilityError<'a>> {
        if !self.available.remove(capability.name) {
            if self.consumed.contains(capability.name) {
                return Err(CapabilityError::AlreadyConsumed(capability.name));
            }
            return Err(CapabilityError::Unavailable(capability.name));
        }
        self.consumed.insert(capability.name);
        Ok(())
    }

    pub fn available(&self, name: &str) -> bool {
        self.available.contains(name)
    }

    pub fn consumed(&self, name: &str) -> bool {
        self.consumed.contains(name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityError<'a> {
    Unavailable(&'a str),
    AlreadyConsumed(&'a str),
}

/// Result of semantic verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticReport<'a> {
    pub diagnostics: Vec<Diagnostic<'a>>,
}

impl<'a> SemanticReport<'a> {
    pub fn is_success(&self) -> bool {
        self.diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != crate::diagnostics::DiagnosticSeverity::Error)
    }

    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic<'a>> {
        self.diagnostics.iter().filter(|diagnostic| {
            diagnostic.severity == crate::diagnostics::DiagnosticSeverity::Error
        })
    }
}

/// A semantically verified SyntraLang program.
///
/// The contained AST can only enter this wrapper through SemanticVerifier::verify,
/// which requires a ValidatedProgram first. The wrapper exposes no mutable AST
/// or public constructor.
#[derive(Debug)]
pub struct VerifiedProgram<'src> {
    validated: ValidatedProgram<'src>,
    report: SemanticReport<'src>,
    profile: SemanticVerificationProfile,
    max_claim_graph_workspace_bytes: usize,
}

impl<'src> VerifiedProgram<'src> {
    pub fn validated_program(&self) -> &ValidatedProgram<'src> {
        &self.validated
    }

    pub fn program(&self) -> &Program<'src> {
        self.validated.program()
    }

    pub fn source(&self) -> &'src str {
        self.validated.source()
    }

    pub fn report(&self) -> &SemanticReport<'src> {
        &self.report
    }

    /// Semantic acceptance profile used to verify this program.
    pub fn profile(&self) -> SemanticVerificationProfile {
        self.profile
    }

    /// Peak measured capacity of graph-owned vector buffers and cycle diagnostic
    /// messages for this run.
    ///
    /// This is zero for the Current profile and excludes allocator metadata.
    pub fn max_claim_graph_workspace_bytes(&self) -> usize {
        self.max_claim_graph_workspace_bytes
    }
}

#[derive(Debug, Clone)]
struct CallableParameter<'src> {
    name: &'src str,
    type_name: &'src str,
    span: Span,
}

#[derive(Debug, Clone)]
struct CallableSignature<'src> {
    name: &'src str,
    parameters: Vec<CallableParameter<'src>>,
    return_type: Option<&'src str>,
    declaration_span: Span,
    declaration_kind: &'static str,
}

#[derive(Debug, Default)]
struct CallableRegistry<'src> {
    signatures: BTreeMap<&'src str, CallableSignature<'src>>,
}

impl<'src> CallableRegistry<'src> {
    fn register(&mut self, signature: CallableSignature<'src>) -> bool {
        use std::collections::btree_map::Entry;

        match self.signatures.entry(signature.name) {
            Entry::Vacant(entry) => {
                entry.insert(signature);
                true
            }
            Entry::Occupied(_) => false,
        }
    }

    fn get(&self, name: &str) -> Option<&CallableSignature<'src>> {
        self.signatures.get(name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum NumericValue {
    Integer(i64),
    Float(f64),
}

impl NumericValue {
    fn compare(self, other: Self) -> Ordering {
        match (self, other) {
            (Self::Integer(left), Self::Integer(right)) => left.cmp(&right),
            (Self::Float(left), Self::Float(right)) => {
                left.partial_cmp(&right).unwrap_or(Ordering::Equal)
            }
            (Self::Integer(integer), Self::Float(float)) => {
                compare_integer_to_float(integer, float)
            }
            (Self::Float(float), Self::Integer(integer)) => {
                compare_integer_to_float(integer, float).reverse()
            }
        }
    }

    fn negate(self) -> Option<Self> {
        match self {
            Self::Integer(value) => value.checked_neg().map(Self::Integer),
            Self::Float(value) => Some(Self::Float(-value)),
        }
    }

    fn is_within_unit_interval(self) -> bool {
        self.compare(Self::Integer(0)) != Ordering::Less
            && self.compare(Self::Integer(1)) != Ordering::Greater
    }
}

impl std::fmt::Display for NumericValue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Integer(value) => write!(formatter, "{value}"),
            Self::Float(value) => write!(formatter, "{value}"),
        }
    }
}

fn compare_integer_to_float(integer: i64, float: f64) -> Ordering {
    // The exclusive upper bound is exactly representable. Values below it
    // can be safely truncated to i64; values at/above it exceed every i64.
    const I64_MIN_F64: f64 = -9_223_372_036_854_775_808.0;
    const I64_UPPER_EXCLUSIVE_F64: f64 = 9_223_372_036_854_775_808.0;

    if float >= I64_UPPER_EXCLUSIVE_F64 {
        return Ordering::Less;
    }
    if float < I64_MIN_F64 {
        return Ordering::Greater;
    }

    let truncated = float.trunc() as i64;
    match integer.cmp(&truncated) {
        Ordering::Equal if float.fract() > 0.0 => Ordering::Less,
        Ordering::Equal if float.fract() < 0.0 => Ordering::Greater,
        ordering => ordering,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct NumericBound {
    value: NumericValue,
    inclusive: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct NumericConstraint {
    lower: Option<NumericBound>,
    upper: Option<NumericBound>,
}

/// Semantic verifier over a borrowed SyntraLang program.
#[derive(Debug)]
pub struct SemanticVerifier<'src> {
    source: &'src str,
    profile: SemanticVerificationProfile,
    max_claim_graph_workspace_bytes: usize,
    diagnostics: Vec<Diagnostic<'src>>,
    declared_effects: BTreeSet<&'src str>,
    epistemic_environment: EpistemicEnvironment<'src>,
    callable_registry: CallableRegistry<'src>,
    expected_return_type: Option<SemanticType<'src>>,
}

impl<'src> SemanticVerifier<'src> {
    /// Construct the existing semantic verifier without claim-cycle rejection.
    pub fn new(source: &'src str) -> Self {
        Self::with_profile(source, SemanticVerificationProfile::BaselineV1)
    }

    /// Construct a verifier under an explicitly selected semantic profile.
    pub fn with_profile(source: &'src str, profile: SemanticVerificationProfile) -> Self {
        Self {
            source,
            profile,
            max_claim_graph_workspace_bytes: 0,
            diagnostics: Vec::new(),
            declared_effects: BTreeSet::new(),
            epistemic_environment: EpistemicEnvironment::new(),
            callable_registry: CallableRegistry::default(),
            expected_return_type: None,
        }
    }

    pub fn profile(&self) -> SemanticVerificationProfile {
        self.profile
    }

    /// Verify a structurally validated program in an isolated semantic run.
    pub fn verify(
        &self,
        program: ValidatedProgram<'src>,
    ) -> Result<VerifiedProgram<'src>, Vec<Diagnostic<'src>>> {
        let mut run = SemanticVerifier::with_profile(program.source(), self.profile);
        let report = run.verify_validated_program(&program);

        if report.is_success() {
            Ok(VerifiedProgram {
                validated: program,
                report,
                profile: self.profile,
                max_claim_graph_workspace_bytes: run.max_claim_graph_workspace_bytes,
            })
        } else {
            Err(report.diagnostics)
        }
    }

    fn verify_validated_program(
        &mut self,
        program: &ValidatedProgram<'src>,
    ) -> SemanticReport<'src> {
        // Pass 1: collect every top-level callable before checking any body.
        // This makes call resolution independent of source declaration order.
        self.collect_callable_declarations(program.program());

        // Pass 2: verify declaration bodies against the completed registry.
        for declaration in &program.program().declarations {
            match declaration {
                Declaration::Function(function) => self.verify_function(function),
                Declaration::Intent(intent) => self.verify_intent(intent),
                Declaration::Rule(rule) => self.verify_rule(rule),
            }
        }

        SemanticReport {
            diagnostics: std::mem::take(&mut self.diagnostics),
        }
    }

    #[deprecated(note = "use validate_program_invariants followed by SemanticVerifier::verify")]
    pub fn verify_program(mut self, program: &Program<'src>) -> SemanticReport<'src> {
        // Legacy compatibility only. This method intentionally does not create
        // a VerifiedProgram and therefore is not the canonical verification API.
        // It still accepts caller-constructed ASTs, so it must enforce the same
        // iterative depth boundary before any recursive verifier traversal.
        if let Some(span) = crate::nesting::excessive_nesting_span(program) {
            return SemanticReport {
                diagnostics: vec![DiagnosticEngine::semantic_error(
                    self.source,
                    "SYN1003",
                    format!(
                        "maximum AST nesting depth of {} was exceeded",
                        crate::ast::MAX_AST_NESTING_DEPTH
                    ),
                    span,
                )],
            };
        }

        self.collect_callable_declarations(program);

        for declaration in &program.declarations {
            match declaration {
                Declaration::Function(function) => self.verify_function(function),
                Declaration::Intent(intent) => self.verify_intent(intent),
                Declaration::Rule(rule) => self.verify_rule(rule),
            }
        }

        SemanticReport {
            diagnostics: self.diagnostics,
        }
    }

    pub fn diagnostics(&self) -> &[Diagnostic<'src>] {
        &self.diagnostics
    }

    fn collect_callable_declarations(&mut self, program: &Program<'src>) {
        for declaration in &program.declarations {
            let signature = match declaration {
                Declaration::Function(function) => Some(CallableSignature {
                    name: function.name,
                    parameters: function
                        .params
                        .iter()
                        .map(|parameter| CallableParameter {
                            name: parameter.name,
                            type_name: parameter.ty.name,
                            span: parameter.span,
                        })
                        .collect(),
                    return_type: function.return_type.as_ref().map(|ty| ty.name),
                    declaration_span: function.span,
                    declaration_kind: "function",
                }),
                Declaration::Rule(rule) => Some(CallableSignature {
                    name: rule.name,
                    parameters: rule
                        .params
                        .iter()
                        .map(|parameter| CallableParameter {
                            name: parameter.name,
                            type_name: parameter.ty.name,
                            span: parameter.span,
                        })
                        .collect(),
                    return_type: rule.return_type.as_ref().map(|ty| ty.name),
                    declaration_span: rule.span,
                    declaration_kind: "rule",
                }),
                Declaration::Intent(_) => None,
            };

            if let Some(signature) = signature {
                let name = signature.name;
                let kind = signature.declaration_kind;
                let span = signature.declaration_span;
                if !self.callable_registry.register(signature) {
                    self.error(
                        CODE_CALLABLE_DUPLICATE,
                        format!("callable '{name}' is declared more than once; functions and rules share one top-level namespace (duplicate {kind})"),
                        span,
                    );
                }
            }
        }
    }

    fn verify_function(&mut self, function: &Function<'src>) {
        self.declared_effects.clear();
        self.epistemic_environment = EpistemicEnvironment::new();

        let previous_return_type = self.expected_return_type.take();
        self.expected_return_type = function
            .return_type
            .as_ref()
            .map(|type_ref| semantic_type_from_name(type_ref.name));

        for parameter in &function.params {
            self.register_parameter(parameter);
        }
        self.verify_block(&function.body);

        if let Some(expected_type) = function
            .return_type
            .as_ref()
            .map(|type_ref| semantic_type_from_name(type_ref.name))
            .filter(requires_explicit_return)
            && analyze_block_flow(&function.body) == FlowOutcome::FallsThrough
        {
            self.error(
                CODE_MISSING_RETURN,
                format!(
                    "callable declared to return {expected_type:?} but may fall through without a return"
                ),
                function.body.span,
            );
        }

        self.expected_return_type = previous_return_type;
        self.epistemic_environment = EpistemicEnvironment::new();
    }

    fn verify_rule(&mut self, rule: &Rule<'src>) {
        self.declared_effects.clear();
        self.epistemic_environment = EpistemicEnvironment::new();

        let previous_return_type = self.expected_return_type.take();
        self.expected_return_type = rule
            .return_type
            .as_ref()
            .map(|type_ref| semantic_type_from_name(type_ref.name));

        for parameter in &rule.params {
            self.register_parameter(parameter);
        }
        self.verify_block(&rule.body);

        if let Some(expected_type) = rule
            .return_type
            .as_ref()
            .map(|type_ref| semantic_type_from_name(type_ref.name))
            .filter(requires_explicit_return)
            && analyze_block_flow(&rule.body) == FlowOutcome::FallsThrough
        {
            self.error(
                CODE_MISSING_RETURN,
                format!(
                    "callable declared to return {expected_type:?} but may fall through without a return"
                ),
                rule.body.span,
            );
        }

        self.expected_return_type = previous_return_type;
        self.epistemic_environment = EpistemicEnvironment::new();
    }

    fn register_parameter(&mut self, parameter: &Parameter<'src>) {
        let binding = EpistemicBinding::new(
            parameter.name,
            parameter.ty.name,
            EpistemicState::Uncertain,
            parameter.span,
        );

        if self
            .epistemic_environment
            .declare(parameter.name, binding)
            .is_err()
        {
            self.error(
                CODE_EPISTEMIC_BINDING_DUPLICATE,
                format!(
                    "parameter '{}' is already declared in this function or rule scope",
                    parameter.name
                ),
                parameter.span,
            );
        }
    }

    fn verify_intent(&mut self, intent: &Intent<'src>) {
        let previous_effects = std::mem::take(&mut self.declared_effects);
        let mut goal_names = BTreeSet::new();

        // Effects and goal names are intent-wide declarations, even when the
        // source distributes them across multiple blocks.
        for member in &intent.members {
            match &member.value {
                IntentValue::Effects(effects) => {
                    for item in &effects.items {
                        if !self.declared_effects.insert(item.name) {
                            self.error(
                                CODE_EFFECT_DUPLICATE,
                                format!("effect '{}' is declared more than once", item.name),
                                item.span,
                            );
                        }
                    }
                }
                IntentValue::Goal(goal) if !goal_names.insert(goal.name) => {
                    self.error(
                        CODE_GOAL_DUPLICATE,
                        format!(
                            "goal '{}' is declared more than once in this intent",
                            goal.name
                        ),
                        goal.span,
                    );
                }
                _ => {}
            }
        }

        // Claim identities are collected across the complete intent before
        // references are checked, allowing forward references but never
        // cross-intent lookup. Claim names also cannot shadow intent-local lets.
        let mut claim_names = BTreeSet::new();
        let mut local_bindings = BTreeSet::new();
        for member in &intent.members {
            collect_intent_value_bindings(&member.value, &mut local_bindings);
            if let IntentValue::Uncertainty(uncertainty) = &member.value {
                for item in &uncertainty.members {
                    if let UncertaintyMember::Claim(claim) = item
                        && !claim_names.insert(claim.name)
                    {
                        self.error(
                            CODE_CLAIM_DUPLICATE,
                            format!(
                                "claim '{}' is declared more than once in this intent",
                                claim.name
                            ),
                            claim.span,
                        );
                    }
                }
            }
        }
        for name in &claim_names {
            if local_bindings.contains(name)
                && let Some(claim) = intent.members.iter().find_map(|member| {
                    let IntentValue::Uncertainty(uncertainty) = &member.value else {
                        return None;
                    };
                    uncertainty.members.iter().find_map(|item| match item {
                        UncertaintyMember::Claim(claim) if claim.name == *name => Some(claim),
                        _ => None,
                    })
                })
            {
                self.error(
                    CODE_CLAIM_SHADOW_BINDING,
                    format!("claim '{}' cannot shadow an intent-local binding", name),
                    claim.span,
                );
            }
        }

        // Epistemic facts are checked before consumers, regardless of source
        // order. Legacy confidence remains a single intent-wide scalar.
        let mut confidence_seen = false;
        for member in &intent.members {
            if let IntentValue::Uncertainty(uncertainty) = &member.value {
                self.verify_uncertainty(uncertainty, &mut confidence_seen, &claim_names);
            }
        }

        if self.profile == SemanticVerificationProfile::ClaimReferenceGraphV1 {
            self.verify_claim_reference_graph(intent);
        }

        // Numeric governance constraints form one conjunction across every
        // governance block in this intent.
        let mut governance_constraints: BTreeMap<&'src str, NumericConstraint> = BTreeMap::new();
        for member in &intent.members {
            match &member.value {
                IntentValue::Goal(goal) => self.verify_goal(goal),
                IntentValue::Effects(_) | IntentValue::Uncertainty(_) => {}
                IntentValue::Governance(governance) => {
                    self.verify_governance(governance, &mut governance_constraints)
                }
                IntentValue::Block(block) => {
                    // Intent-owned blocks form their own lexical scope while
                    // inheriting the intent's declared effects.
                    self.epistemic_environment.enter_scope();
                    self.verify_block(block);
                    self.epistemic_environment.exit_scope();
                }
                IntentValue::String(_) => {}
            }
        }

        self.declared_effects = previous_effects;
    }

    /// Validate intent-local claim references as a bounded directed graph.
    ///
    /// The initial count pass runs before any graph adjacency allocation. Existing
    /// duplicate/unknown-reference diagnostics remain authoritative; ambiguous
    /// graphs are not normalized into a cycle-free result.
    fn verify_claim_reference_graph(&mut self, intent: &Intent<'src>) {
        let mut claim_count = 0usize;
        let mut reference_count = 0usize;

        for member in &intent.members {
            let IntentValue::Uncertainty(uncertainty) = &member.value else {
                continue;
            };
            for item in &uncertainty.members {
                let UncertaintyMember::Claim(claim) = item else {
                    continue;
                };
                if claim_count == MAX_CLAIM_GRAPH_DECLARATIONS {
                    self.error(
                        CODE_CLAIM_GRAPH_LIMIT,
                        format!(
                            "claim-reference-graph-v1 permits at most {MAX_CLAIM_GRAPH_DECLARATIONS} claim declarations per intent"
                        ),
                        claim.span,
                    );
                    return;
                }
                claim_count += 1;

                for claim_member in &claim.members {
                    if let ClaimMember::Evidence { span, .. } = claim_member {
                        if reference_count == MAX_CLAIM_GRAPH_REFERENCES {
                            self.error(
                                CODE_CLAIM_GRAPH_LIMIT,
                                format!(
                                    "claim-reference-graph-v1 permits at most {MAX_CLAIM_GRAPH_REFERENCES} evidence references per intent"
                                ),
                                *span,
                            );
                            return;
                        }
                        reference_count += 1;
                    }
                }
            }
        }

        if claim_count == 0 {
            return;
        }

        let mut claims: Vec<&Claim<'src>> = Vec::with_capacity(claim_count);
        for member in &intent.members {
            let IntentValue::Uncertainty(uncertainty) = &member.value else {
                continue;
            };
            for item in &uncertainty.members {
                if let UncertaintyMember::Claim(claim) = item {
                    claims.push(claim);
                }
            }
        }

        // A sorted, source-borrowed index provides deterministic O(log V)
        // lookup without cloning names or relying on allocator-specific hash
        // table bucket accounting. Graph traversal remains independent of sort order.
        let mut name_index: Vec<(&'src str, usize)> = Vec::with_capacity(claim_count);
        for (index, claim) in claims.iter().enumerate() {
            name_index.push((claim.name, index));
        }
        name_index.sort_unstable_by(|left, right| left.0.cmp(right.0));

        // A duplicate name is already reported by the ordinary verifier. Do not
        // choose one duplicate as a graph target.
        if name_index.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return;
        }

        let mut out_degrees = vec![0usize; claim_count];
        let mut in_degrees = vec![0usize; claim_count];

        // Resolve every edge before constructing adjacency. Unknown references
        // are already reported by verify_claim; an ambiguous graph is not analyzed.
        for (source_index, claim) in claims.iter().enumerate() {
            for claim_member in &claim.members {
                if let ClaimMember::Evidence { name, .. } = claim_member {
                    let Ok(position) = name_index.binary_search_by(|entry| entry.0.cmp(name))
                    else {
                        // Unknown references are already diagnosed by the ordinary
                        // verifier. Do not analyze an incomplete graph.
                        return;
                    };
                    let target_index = name_index[position].1;
                    out_degrees[source_index] += 1;
                    in_degrees[target_index] += 1;
                }
            }
        }

        let mut forward: Vec<Vec<ClaimReferenceEdge>> = Vec::with_capacity(claim_count);
        let mut reverse: Vec<Vec<usize>> = Vec::with_capacity(claim_count);
        for index in 0..claim_count {
            forward.push(Vec::with_capacity(out_degrees[index]));
            reverse.push(Vec::with_capacity(in_degrees[index]));
        }

        for (source_index, claim) in claims.iter().enumerate() {
            for claim_member in &claim.members {
                if let ClaimMember::Evidence { name, span } = claim_member {
                    let position = name_index
                        .binary_search_by(|entry| entry.0.cmp(name))
                        .expect("all evidence references were resolved in the preflight pass");
                    let target_index = name_index[position].1;
                    forward[source_index].push(ClaimReferenceEdge {
                        target_index,
                        span: *span,
                    });
                    reverse[target_index].push(source_index);
                }
            }
        }

        // First Kosaraju pass: iterative DFS over forward edges.
        let mut visited = vec![0u8; claim_count];
        let mut finish_order = Vec::with_capacity(claim_count);
        let mut dfs_stack = Vec::with_capacity(claim_count);
        for start in 0..claim_count {
            if visited[start] != 0 {
                continue;
            }
            visited[start] = 1;
            dfs_stack.push((start, 0usize));

            while let Some((vertex, next_edge)) = dfs_stack.pop() {
                if next_edge < forward[vertex].len() {
                    dfs_stack.push((vertex, next_edge + 1));
                    let target = forward[vertex][next_edge].target_index;
                    if visited[target] == 0 {
                        visited[target] = 1;
                        dfs_stack.push((target, 0));
                    }
                } else {
                    finish_order.push(vertex);
                }
            }
        }

        // Second pass: iterative DFS over reverse edges. Component IDs let us
        // test edge membership in O(1) and collect names later in declaration order.
        let mut assigned = vec![0u8; claim_count];
        let mut component_ids = vec![usize::MAX; claim_count];
        let mut cycle_index_by_component: Vec<Option<usize>> = Vec::with_capacity(claim_count);
        let mut component_stack = Vec::with_capacity(claim_count);
        let mut component = Vec::with_capacity(claim_count);
        let mut cycles = Vec::with_capacity(claim_count / 2);
        let mut next_component_id = 0usize;

        for start in finish_order.iter().rev().copied() {
            if assigned[start] != 0 {
                continue;
            }
            assigned[start] = 1;
            component_stack.push(start);
            component.clear();

            while let Some(vertex) = component_stack.pop() {
                component.push(vertex);
                for target in reverse[vertex].iter().rev().copied() {
                    if assigned[target] == 0 {
                        assigned[target] = 1;
                        component_stack.push(target);
                    }
                }
            }

            for vertex in &component {
                component_ids[*vertex] = next_component_id;
            }

            let cyclic = component.len() > 1
                || forward[component[0]]
                    .iter()
                    .any(|edge| edge.target_index == component[0]);
            if cyclic {
                let mut first_edge_span: Option<Span> = None;
                for source in &component {
                    for edge in &forward[*source] {
                        if component_ids[edge.target_index] == next_component_id
                            && first_edge_span.is_none_or(|current| edge.span.start < current.start)
                        {
                            first_edge_span = Some(edge.span);
                        }
                    }
                }

                if let Some(first_edge_span) = first_edge_span {
                    let cycle_index = cycles.len();
                    cycles.push(ClaimReferenceCycle {
                        first_edge_span,
                        member_indices: Vec::new(),
                    });
                    cycle_index_by_component.push(Some(cycle_index));
                } else {
                    cycle_index_by_component.push(None);
                }
            } else {
                cycle_index_by_component.push(None);
            }
            next_component_id += 1;
        }

        // One declaration-order scan produces stable member names for each cycle.
        for (vertex, component_id) in component_ids.iter().copied().enumerate() {
            if let Some(cycle_index) = cycle_index_by_component[component_id] {
                cycles[cycle_index].member_indices.push(vertex);
            }
        }
        // Component discovery order is an implementation detail; diagnostics
        // are emitted in source order for a stable user-facing result.
        cycles.sort_unstable_by_key(|cycle| cycle.first_edge_span.start);

        // Account for all graph-owned Vec buffers at their actual capacities.
        // Names/source stay borrowed in graph indexes and edges; only bounded final
        // cycle diagnostics copy names, and those message buffers are counted below.
        // Allocator metadata is excluded.
        let mut workspace_bytes = claims
            .capacity()
            .saturating_mul(std::mem::size_of::<&Claim<'src>>());
        workspace_bytes = workspace_bytes.saturating_add(
            name_index
                .capacity()
                .saturating_mul(std::mem::size_of::<(&'src str, usize)>()),
        );
        workspace_bytes = workspace_bytes.saturating_add(
            out_degrees
                .capacity()
                .saturating_mul(std::mem::size_of::<usize>()),
        );
        workspace_bytes = workspace_bytes.saturating_add(
            in_degrees
                .capacity()
                .saturating_mul(std::mem::size_of::<usize>()),
        );
        workspace_bytes = workspace_bytes.saturating_add(
            forward
                .capacity()
                .saturating_mul(std::mem::size_of::<Vec<ClaimReferenceEdge>>()),
        );
        workspace_bytes = workspace_bytes.saturating_add(
            forward
                .iter()
                .map(|edges| {
                    edges
                        .capacity()
                        .saturating_mul(std::mem::size_of::<ClaimReferenceEdge>())
                })
                .sum::<usize>(),
        );
        workspace_bytes = workspace_bytes.saturating_add(
            reverse
                .capacity()
                .saturating_mul(std::mem::size_of::<Vec<usize>>()),
        );
        workspace_bytes = workspace_bytes.saturating_add(
            reverse
                .iter()
                .map(|edges| {
                    edges
                        .capacity()
                        .saturating_mul(std::mem::size_of::<usize>())
                })
                .sum::<usize>(),
        );
        workspace_bytes = workspace_bytes
            .saturating_add(visited.capacity())
            .saturating_add(assigned.capacity())
            .saturating_add(
                component_ids
                    .capacity()
                    .saturating_mul(std::mem::size_of::<usize>()),
            )
            .saturating_add(
                cycle_index_by_component
                    .capacity()
                    .saturating_mul(std::mem::size_of::<Option<usize>>()),
            )
            .saturating_add(
                finish_order
                    .capacity()
                    .saturating_mul(std::mem::size_of::<usize>()),
            )
            .saturating_add(
                dfs_stack
                    .capacity()
                    .saturating_mul(std::mem::size_of::<(usize, usize)>()),
            )
            .saturating_add(
                component_stack
                    .capacity()
                    .saturating_mul(std::mem::size_of::<usize>()),
            )
            .saturating_add(
                component
                    .capacity()
                    .saturating_mul(std::mem::size_of::<usize>()),
            )
            .saturating_add(
                cycles
                    .capacity()
                    .saturating_mul(std::mem::size_of::<ClaimReferenceCycle>()),
            );
        workspace_bytes = workspace_bytes.saturating_add(
            cycles
                .iter()
                .map(|cycle| {
                    cycle
                        .member_indices
                        .capacity()
                        .saturating_mul(std::mem::size_of::<usize>())
                })
                .sum::<usize>(),
        );

        // Preflight the complete diagnostic payload before allocating any
        // per-cycle strings. Claim identifiers borrow the source and are not
        // individually length-limited, so diagnostic text must consume the same
        // per-intent workspace budget as the graph's adjacency and traversal data.
        let diagnostic_message_bytes = cycles.iter().fold(0usize, |total, cycle| {
            let names_bytes = cycle
                .member_indices
                .iter()
                .map(|index| claims[*index].name.len())
                .fold(0usize, usize::saturating_add);
            let separators_bytes = cycle
                .member_indices
                .len()
                .saturating_sub(1)
                .saturating_mul(CLAIM_REFERENCE_NAME_SEPARATOR.len());
            let message_bytes = CLAIM_REFERENCE_CYCLE_MESSAGE_PREFIX
                .len()
                .saturating_add(intent.name.len())
                .saturating_add(CLAIM_REFERENCE_CYCLE_MESSAGE_SEPARATOR.len())
                .saturating_add(names_bytes)
                .saturating_add(separators_bytes);
            total.saturating_add(message_bytes)
        });
        // Reserve the destination diagnostic slots before constructing their
        // messages. Include the actual growth of the verifier's Vec capacity,
        // not only the number of records that will be appended. One extra slot
        // keeps the bounded resource-limit diagnostic from triggering another
        // allocation if the preflight rejects this graph.
        let diagnostics_capacity_before = self.diagnostics.capacity();
        if !cycles.is_empty() {
            self.diagnostics.reserve(cycles.len().saturating_add(1));
        }
        let diagnostics_capacity_added = self
            .diagnostics
            .capacity()
            .saturating_sub(diagnostics_capacity_before);
        let diagnostic_record_bytes = cycles
            .len()
            .saturating_mul(std::mem::size_of::<Diagnostic<'src>>());
        let diagnostic_capacity_bytes = diagnostics_capacity_added
            .saturating_mul(std::mem::size_of::<Diagnostic<'src>>());
        let diagnostic_record_storage_bytes =
            diagnostic_record_bytes.max(diagnostic_capacity_bytes);
        let diagnostic_buffer_bytes = cycles
            .len()
            .saturating_mul(std::mem::size_of::<(Span, String)>());

        let minimum_workspace_bytes = workspace_bytes
            .saturating_add(diagnostic_record_storage_bytes)
            .saturating_add(diagnostic_buffer_bytes)
            .saturating_add(diagnostic_message_bytes);
        self.max_claim_graph_workspace_bytes = self
            .max_claim_graph_workspace_bytes
            .max(minimum_workspace_bytes);
        if minimum_workspace_bytes > MAX_CLAIM_GRAPH_WORKSPACE_BYTES {
            self.error(
                CODE_CLAIM_GRAPH_LIMIT,
                format!(
                    "claim-reference-graph-v1 graph workspace including cycle diagnostics would require at least {minimum_workspace_bytes} bytes, exceeding the {MAX_CLAIM_GRAPH_WORKSPACE_BYTES}-byte limit"
                ),
                intent.span,
            );
            return;
        }

        // Construct each final diagnostic in one String allocation; do not
        // build a second temporary names buffer or an additional format! result.
        let mut cycle_diagnostics: Vec<(Span, String)> = Vec::with_capacity(cycles.len());
        for cycle in cycles {
            let names_bytes = cycle
                .member_indices
                .iter()
                .map(|index| claims[*index].name.len())
                .fold(0usize, usize::saturating_add);
            let separators_bytes = cycle
                .member_indices
                .len()
                .saturating_sub(1)
                .saturating_mul(CLAIM_REFERENCE_NAME_SEPARATOR.len());
            let message_bytes = CLAIM_REFERENCE_CYCLE_MESSAGE_PREFIX
                .len()
                .saturating_add(intent.name.len())
                .saturating_add(CLAIM_REFERENCE_CYCLE_MESSAGE_SEPARATOR.len())
                .saturating_add(names_bytes)
                .saturating_add(separators_bytes);
            let mut message = String::with_capacity(message_bytes);
            message.push_str(CLAIM_REFERENCE_CYCLE_MESSAGE_PREFIX);
            message.push_str(intent.name);
            message.push_str(CLAIM_REFERENCE_CYCLE_MESSAGE_SEPARATOR);
            for (position, index) in cycle.member_indices.into_iter().enumerate() {
                if position > 0 {
                    message.push_str(CLAIM_REFERENCE_NAME_SEPARATOR);
                }
                message.push_str(claims[index].name);
            }
            cycle_diagnostics.push((cycle.first_edge_span, message));
        }

        // Include actual String/temporary-Vec capacities and the destination
        // diagnostic-vector capacity growth. The preflight above prevents
        // unbounded names from being allocated before the budget decision.
        let actual_diagnostic_bytes = cycle_diagnostics
            .iter()
            .map(|(_, message)| message.capacity())
            .fold(0usize, usize::saturating_add);
        let actual_buffer_bytes = cycle_diagnostics
            .capacity()
            .saturating_mul(std::mem::size_of::<(Span, String)>());
        let actual_workspace_bytes = workspace_bytes
            .saturating_add(diagnostic_record_storage_bytes)
            .saturating_add(actual_buffer_bytes)
            .saturating_add(actual_diagnostic_bytes);
        self.max_claim_graph_workspace_bytes = self
            .max_claim_graph_workspace_bytes
            .max(actual_workspace_bytes);
        if actual_workspace_bytes > MAX_CLAIM_GRAPH_WORKSPACE_BYTES {
            self.error(
                CODE_CLAIM_GRAPH_LIMIT,
                format!(
                    "claim-reference-graph-v1 graph workspace including allocated cycle diagnostics used {actual_workspace_bytes} bytes, exceeding the {MAX_CLAIM_GRAPH_WORKSPACE_BYTES}-byte limit"
                ),
                intent.span,
            );
            return;
        }

        for (span, message) in cycle_diagnostics {
            self.error(CODE_CLAIM_REFERENCE_CYCLE, message, span);
        }
    }

    fn verify_goal(&mut self, goal: &Goal<'src>) {
        let mut description_seen = false;
        let mut priority_seen = false;
        let mut condition_seen = false;
        let mut target_seen = false;

        for member in &goal.members {
            match member {
                GoalMember::Description { value, span } => {
                    if description_seen {
                        self.error(
                            CODE_GOAL_MEMBER_DUPLICATE,
                            "goal description may be declared only once",
                            *span,
                        );
                    }
                    description_seen = true;
                    if value.trim().is_empty() {
                        self.error(
                            CODE_GOVERNANCE_EMPTY,
                            "goal description cannot be empty",
                            *span,
                        );
                    }
                }
                GoalMember::Priority { value, span } => {
                    if priority_seen {
                        self.error(
                            CODE_GOAL_MEMBER_DUPLICATE,
                            "goal priority may be declared only once",
                            *span,
                        );
                    }
                    priority_seen = true;
                    self.validate_expression_types(value);
                    let _ = self.infer_expression(value);
                }
                GoalMember::Condition { value, span } => {
                    if condition_seen {
                        self.error(
                            CODE_GOAL_MEMBER_DUPLICATE,
                            "goal condition may be declared only once",
                            *span,
                        );
                    }
                    condition_seen = true;
                    self.validate_expression_types(value);
                    let state = self.infer_expression(value);
                    self.verify_deterministic_gate(state, *span);
                }
                GoalMember::Target { value, span } => {
                    if target_seen {
                        self.error(
                            CODE_GOAL_MEMBER_DUPLICATE,
                            "goal target may be declared only once",
                            *span,
                        );
                    }
                    target_seen = true;
                    self.validate_expression_types(value);
                    let state = self.infer_expression(value);
                    self.verify_deterministic_gate(state, *span);
                }
            }
        }
    }

    fn verify_uncertainty(
        &mut self,
        uncertainty: &Uncertainty<'src>,
        confidence_seen: &mut bool,
        claim_names: &BTreeSet<&'src str>,
    ) {
        for member in &uncertainty.members {
            match member {
                UncertaintyMember::Confidence { value, span } => {
                    if *confidence_seen {
                        self.error(
                            CODE_EPISTEMIC_CONFIDENCE_DUPLICATE,
                            "confidence may be declared only once across all uncertainty blocks in an intent",
                            *span,
                        );
                    } else {
                        *confidence_seen = true;
                    }
                    match self.literal_number(value) {
                        Some(confidence) if confidence.is_within_unit_interval() => {
                            // The current syntax has no binding name on a confidence
                            // member. Validate it, but do not copy it into unrelated
                            // bindings or retain it as verifier-global state.
                            let _ = confidence;
                        }
                        Some(confidence) => self.error(
                            CODE_EPISTEMIC_RANGE,
                            format!("confidence must be within [0, 1], found {confidence}"),
                            *span,
                        ),
                        None => {
                            self.error(
                                CODE_EPISTEMIC_RANGE,
                                "confidence must be statically evaluable to a numeric literal",
                                *span,
                            );
                        }
                    }
                }
                UncertaintyMember::Assumption { value, span }
                | UncertaintyMember::Source { value, span } => {
                    if value.trim().is_empty() {
                        self.error(
                            CODE_GOVERNANCE_EMPTY,
                            "uncertainty metadata cannot be empty",
                            *span,
                        );
                    }
                }
                UncertaintyMember::Evidence { value, .. } => {
                    self.validate_expression_types(value);
                    let _ = self.infer_expression(value);
                }
                UncertaintyMember::Claim(claim) => self.verify_claim(claim, claim_names),
            }
        }
    }

    fn verify_claim(&mut self, claim: &Claim<'src>, claim_names: &BTreeSet<&'src str>) {
        let mut confidence_seen = false;
        for member in &claim.members {
            match member {
                ClaimMember::Confidence { value, span } => {
                    if confidence_seen {
                        self.error(
                            CODE_CLAIM_CONFIDENCE_DUPLICATE,
                            format!("claim '{}' may declare confidence only once", claim.name),
                            *span,
                        );
                    }
                    confidence_seen = true;
                    if !value.is_finite() || !(0.0..=1.0).contains(value) {
                        self.error(
                            CODE_EPISTEMIC_RANGE,
                            format!("claim confidence must be within [0, 1], found {value}"),
                            *span,
                        );
                    }
                }
                ClaimMember::Evidence { name, span } => {
                    if !claim_names.contains(name) {
                        self.error(
                            CODE_CLAIM_EVIDENCE_UNKNOWN,
                            format!(
                                "claim '{}' references unknown claim evidence '{}'",
                                claim.name, name
                            ),
                            *span,
                        );
                    }
                }
                ClaimMember::Source { value, span } => {
                    if value.trim().is_empty() {
                        self.error(
                            CODE_GOVERNANCE_EMPTY,
                            "claim source label cannot be empty",
                            *span,
                        );
                    }
                }
            }
        }
    }

    fn verify_governance(
        &mut self,
        governance: &Governance<'src>,
        constraints: &mut BTreeMap<&'src str, NumericConstraint>,
    ) {
        for member in &governance.members {
            match member {
                GovernanceMember::Requires { value, span } => {
                    if value.trim().is_empty() {
                        self.error(
                            CODE_GOVERNANCE_EMPTY,
                            "governance requires value cannot be empty",
                            *span,
                        );
                    }
                }
                GovernanceMember::Approval { value, span } => {
                    if value.trim().is_empty() {
                        self.error(
                            CODE_GOVERNANCE_EMPTY,
                            "governance approval value cannot be empty",
                            *span,
                        );
                    }
                }
                GovernanceMember::Policy { value, span } => {
                    if value.trim().is_empty() {
                        self.error(
                            CODE_GOVERNANCE_EMPTY,
                            "governance policy cannot be empty",
                            *span,
                        );
                    }
                }
                GovernanceMember::Constraint { value, span } => {
                    self.validate_expression_types(value);
                    if let Some((name, constraint)) = self.numeric_constraint(value) {
                        let entry = constraints.entry(name).or_insert(NumericConstraint {
                            lower: None,
                            upper: None,
                        });
                        entry.lower = merge_lower_bound(entry.lower, constraint.lower);
                        entry.upper = merge_upper_bound(entry.upper, constraint.upper);

                        if let (Some(lower), Some(upper)) = (entry.lower, entry.upper) {
                            let bound_order = lower.value.compare(upper.value);
                            let contradictory = bound_order == Ordering::Greater
                                || (bound_order == Ordering::Equal
                                    && (!lower.inclusive || !upper.inclusive));

                            if contradictory {
                                self.error(
                                    CODE_GOVERNANCE_CONTRADICTION,
                                    format!("governance constraints on '{name}' are contradictory"),
                                    *span,
                                );
                            }
                        }
                    } else {
                        let _ = self.infer_expression(value);
                    }
                }
            }
        }
    }

    fn verify_block(&mut self, block: &Block<'src>) {
        for statement in &block.statements {
            match statement {
                Statement::Let { name, value, span } => {
                    // Initializers are checked before declaration, so the new
                    // binding cannot resolve to itself during initialization.
                    let inferred_type = value
                        .as_ref()
                        .map(|expression| self.infer_expression_type(expression))
                        .unwrap_or(SemanticType::Unknown);

                    if let Some(value) = value {
                        self.validate_expression_types(value);
                        let _ = self.infer_expression(value);
                    }

                    self.register_local_binding(name, inferred_type, *span);
                }
                Statement::Return { value, .. } => {
                    self.validate_expression_types(value);
                    self.validate_return_type(value);
                    let _ = self.infer_expression(value);
                }
                Statement::Expression {
                    expression: value, ..
                } => {
                    self.validate_expression_types(value);
                    let _ = self.infer_expression(value);
                }
                Statement::Backtrack { body, .. } => {
                    self.epistemic_environment.enter_scope();
                    self.verify_block(body);
                    self.epistemic_environment.exit_scope();
                }
                Statement::Annotation(annotation) => {
                    for argument in &annotation.arguments {
                        self.validate_expression_types(argument);
                        let _ = self.infer_expression(argument);
                    }
                }
            }
        }
    }

    fn validate_return_type(&mut self, value: &Expression<'src>) {
        let Some(expected_type) = self.expected_return_type.clone() else {
            // A callable without a declared return type has no return contract
            // to enforce. The existing expression semantics remain unchanged.
            return;
        };

        let actual_type = self.infer_expression_type(value);

        // Unknown or unsupported types cannot establish a mismatch. Preserve
        // the verifier's existing cascade-suppression contract.
        if actual_type == SemanticType::Unknown || expected_type == SemanticType::Unknown {
            return;
        }

        if !semantic_types_compatible(&expected_type, &actual_type) {
            self.error(
                CODE_RETURN_TYPE_MISMATCH,
                format!("return expression has type {actual_type:?}; expected {expected_type:?}"),
                expression_span(value),
            );
        }
    }

    fn register_local_binding(
        &mut self,
        name: &'src str,
        inferred_type: SemanticType<'src>,
        span: Span,
    ) {
        let binding = EpistemicBinding::new(
            name,
            semantic_type_name(&inferred_type),
            EpistemicState::Uncertain,
            span,
        );

        if self.epistemic_environment.declare(name, binding).is_err() {
            self.error(
                CODE_EPISTEMIC_BINDING_DUPLICATE,
                format!("local binding '{name}' is already declared in this scope"),
                span,
            );
        }
    }

    fn infer_expression(&mut self, expression: &Expression<'src>) -> ConfidenceState {
        match expression {
            Expression::Identifier(name, _) => {
                let Some(binding) = self.epistemic_environment.lookup(name) else {
                    return ConfidenceState::Unknown;
                };

                match binding.confidence() {
                    Some(confidence) => ConfidenceState::Probabilistic { confidence },
                    None => match binding.epistemic_state {
                        EpistemicState::Known | EpistemicState::Resolved => {
                            ConfidenceState::Deterministic
                        }
                        _ => ConfidenceState::Unknown,
                    },
                }
            }
            Expression::Literal(_, _) => ConfidenceState::Deterministic,
            Expression::Call {
                callee,
                arguments,
                span,
            } => {
                let callee_name = match callee.as_ref() {
                    Expression::Identifier(name, _) => Some(*name),
                    _ => None,
                };

                let mut argument_state = None;
                for argument in arguments {
                    let state = self.infer_expression(argument);
                    argument_state = Some(match argument_state {
                        Some(previous) => combine_epistemic(previous, state),
                        None => state,
                    });
                }

                if let Some(name) = callee_name {
                    self.verify_effect_for_operation(name, *span);

                    if is_resolution_operation(name) {
                        // A syntax marker cannot prove that an unknown or
                        // probabilistic value has been resolved. Preserve the
                        // argument state until evidence-backed resolution is
                        // represented by the language and verifier.
                        return argument_state.unwrap_or(ConfidenceState::Unknown);
                    }

                    if is_deterministic_gate(name) {
                        self.verify_deterministic_gate(
                            argument_state.unwrap_or(ConfidenceState::Unknown),
                            *span,
                        );
                        return ConfidenceState::Deterministic;
                    }
                }

                argument_state.unwrap_or(ConfidenceState::Unknown)
            }
            Expression::Unary { operand, .. } => self.infer_expression(operand),
            Expression::Binary { left, right, .. } => {
                let left_state = self.infer_expression(left);
                let right_state = self.infer_expression(right);
                combine_epistemic(left_state, right_state)
            }
            Expression::Block(block) => {
                self.epistemic_environment.enter_scope();
                self.verify_block(block);
                self.epistemic_environment.exit_scope();
                ConfidenceState::Unknown
            }
            Expression::Symbolic { .. } => ConfidenceState::Unknown,
            Expression::SelfModify {
                target,
                patch,
                span,
            } => {
                let _ = self.infer_expression(patch);
                self.verify_effect_for_operation("SelfModify", *span);
                if !self.declared_effects.contains("SelfModify") {
                    self.error(
                        CODE_CAPABILITY_LEAK,
                        format!("self-modification of '{target}' requires the declared SelfModify effect"),
                        *span,
                    );
                }
                ConfidenceState::Unknown
            }
        }
    }

    /// Infer the ordinary value type of an expression without changing
    /// confidence or epistemic state.
    ///
    /// This pass is intentionally conservative: unsupported constructs and
    /// unknown identifiers produce `SemanticType::Unknown`.
    fn infer_expression_type(&self, expression: &Expression<'src>) -> SemanticType<'src> {
        match expression {
            Expression::Literal(literal, _) => match literal {
                Literal::Integer(_) => SemanticType::Integer,
                Literal::Float(_) => SemanticType::Float,
                Literal::String(_) => SemanticType::String,
                Literal::Boolean(_) => SemanticType::Boolean,
            },
            Expression::Identifier(name, _) => self
                .epistemic_environment
                .lookup(name)
                .map(|binding| semantic_type_from_name(binding.ty.type_name))
                .unwrap_or(SemanticType::Unknown),
            Expression::Unary {
                operator, operand, ..
            } => {
                let operand_type = self.infer_expression_type(operand);
                match operator {
                    UnaryOp::Negate => match operand_type {
                        SemanticType::Integer => SemanticType::Integer,
                        SemanticType::Float => SemanticType::Float,
                        _ => SemanticType::Unknown,
                    },
                    UnaryOp::Not => SemanticType::Boolean,
                }
            }
            Expression::Binary {
                left,
                operator,
                right,
                ..
            } => {
                let left_type = self.infer_expression_type(left);
                let right_type = self.infer_expression_type(right);

                match operator {
                    BinaryOp::Equal
                    | BinaryOp::NotEqual
                    | BinaryOp::Less
                    | BinaryOp::LessEqual
                    | BinaryOp::Greater
                    | BinaryOp::GreaterEqual
                    | BinaryOp::And
                    | BinaryOp::Or => SemanticType::Boolean,
                    BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply | BinaryOp::Divide => {
                        match (left_type, right_type) {
                            (SemanticType::Integer, SemanticType::Integer) => SemanticType::Integer,
                            (SemanticType::Integer, SemanticType::Float)
                            | (SemanticType::Float, SemanticType::Integer)
                            | (SemanticType::Float, SemanticType::Float) => SemanticType::Float,
                            _ => SemanticType::Unknown,
                        }
                    }
                }
            }
            Expression::Call { callee, .. } => {
                let Expression::Identifier(name, _) = callee.as_ref() else {
                    return SemanticType::Unknown;
                };

                self.callable_registry
                    .get(name)
                    .and_then(|signature| signature.return_type)
                    .map(semantic_type_from_name)
                    .unwrap_or(SemanticType::Unknown)
            }
            Expression::Block(_) | Expression::Symbolic { .. } | Expression::SelfModify { .. } => {
                SemanticType::Unknown
            }
        }
    }

    /// Validate operator operand compatibility without changing inferred types,
    /// confidence, or epistemic binding state.
    fn validate_expression_types(&mut self, expression: &Expression<'src>) {
        match expression {
            Expression::Unary {
                operator,
                operand,
                span,
            } => {
                self.validate_expression_types(operand);
                let operand_type = self.infer_expression_type(operand);
                if operand_type == SemanticType::Unknown {
                    return;
                }

                let compatible = match operator {
                    UnaryOp::Negate => is_numeric_type(&operand_type),
                    UnaryOp::Not => operand_type == SemanticType::Boolean,
                };

                if !compatible {
                    let operator_name = match operator {
                        UnaryOp::Negate => "-",
                        UnaryOp::Not => "!",
                    };
                    self.error(
                        CODE_TYPE_MISMATCH,
                        format!(
                            "operator '{operator_name}' is not compatible with operand type {operand_type:?}"
                        ),
                        *span,
                    );
                }
            }
            Expression::Binary {
                left,
                operator,
                right,
                span,
            } => {
                self.validate_expression_types(left);
                self.validate_expression_types(right);

                let left_type = self.infer_expression_type(left);
                let right_type = self.infer_expression_type(right);

                // Unknown means compatibility cannot yet be established. Do not
                // emit a secondary diagnostic for an unresolved operand.
                if left_type == SemanticType::Unknown || right_type == SemanticType::Unknown {
                    return;
                }

                let compatible = match operator {
                    BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply | BinaryOp::Divide => {
                        is_numeric_type(&left_type) && is_numeric_type(&right_type)
                    }
                    BinaryOp::And | BinaryOp::Or => {
                        left_type == SemanticType::Boolean && right_type == SemanticType::Boolean
                    }
                    BinaryOp::Equal | BinaryOp::NotEqual => {
                        left_type == right_type
                            || (is_numeric_type(&left_type) && is_numeric_type(&right_type))
                    }
                    BinaryOp::Less
                    | BinaryOp::LessEqual
                    | BinaryOp::Greater
                    | BinaryOp::GreaterEqual => {
                        is_numeric_type(&left_type) && is_numeric_type(&right_type)
                    }
                };

                if !compatible {
                    self.error(
                        CODE_TYPE_MISMATCH,
                        format!(
                            "operator '{}' is not compatible with operand types {left_type:?} and {right_type:?}",
                            binary_operator_name(*operator)
                        ),
                        *span,
                    );
                }
            }
            Expression::Call {
                callee,
                arguments,
                span,
            } => {
                self.validate_expression_types(callee);
                for argument in arguments {
                    self.validate_expression_types(argument);
                }

                let Expression::Identifier(name, _) = callee.as_ref() else {
                    return;
                };
                let Some(signature) = self.callable_registry.get(name).cloned() else {
                    // Unregistered and computed callees retain the existing
                    // permissive behavior; built-ins are handled separately
                    // by the confidence/effect verifier.
                    return;
                };

                if arguments.len() != signature.parameters.len() {
                    self.error(
                        CODE_CALL_ARITY,
                        format!(
                            "call to '{}' supplies {} argument(s), but its {} declaration at {}:{} requires {}",
                            signature.name,
                            arguments.len(),
                            signature.declaration_kind,
                            signature.declaration_span.line,
                            signature.declaration_span.column,
                            signature.parameters.len()
                        ),
                        *span,
                    );
                }

                for (argument, parameter) in arguments.iter().zip(&signature.parameters) {
                    let actual_type = self.infer_expression_type(argument);
                    let expected_type = semantic_type_from_name(parameter.type_name);

                    // Unknown or unsupported types do not produce speculative
                    // argument diagnostics or cascades.
                    if actual_type == SemanticType::Unknown
                        || expected_type == SemanticType::Unknown
                    {
                        continue;
                    }

                    if !semantic_types_compatible(&expected_type, &actual_type) {
                        self.error(
                            CODE_CALL_ARGUMENT_TYPE,
                            format!(
                                "argument for parameter '{}' (declared at {}:{}) in call to '{}' has type {actual_type:?}; expected {expected_type:?}",
                                parameter.name,
                                parameter.span.line,
                                parameter.span.column,
                                signature.name
                            ),
                            expression_span(argument),
                        );
                    }
                }
            }
            Expression::SelfModify { patch, .. } => {
                self.validate_expression_types(patch);
            }
            // Expression blocks are visited by infer_expression(), which
            // enters their lexical scope and invokes verify_block(). That
            // block traversal performs this validation for each contained
            // statement without duplicating scope registration or diagnostics.
            Expression::Block(_) => {}
            Expression::Identifier(_, _)
            | Expression::Literal(_, _)
            | Expression::Symbolic { .. } => {}
        }
    }

    fn verify_effect_for_operation(&mut self, operation: &str, span: Span) {
        let required = match operation {
            "allocate_memory" => Some("AllocateMemory"),
            "dispatch_network_command" => Some("DispatchNetworkCommand"),
            "write_file" => Some("WriteFile"),
            "read_file" => Some("ReadFile"),
            "spawn_process" => Some("SpawnProcess"),
            "SelfModify" => Some("SelfModify"),
            _ => None,
        };

        let Some(required) = required else {
            return;
        };

        if !self.declared_effects.contains(required) {
            self.error(
                CODE_EFFECT_REQUIRED,
                format!(
                    "operation '{operation}' requires effect '{required}', but that effect is not declared in the current semantic scope"
                ),
                span,
            );
        }
    }

    fn verify_deterministic_gate(&mut self, state: ConfidenceState, span: Span) {
        match state {
            ConfidenceState::Probabilistic { confidence } => {
                self.error(
                    CODE_EPISTEMIC_GATE,
                    format!(
                        "probabilistic value with confidence {confidence:.3} cannot enter a deterministic gate without a trusted resolution"
                    ),
                    span,
                );
            }
            ConfidenceState::Unknown => {
                self.error(
                    CODE_EPISTEMIC_GATE,
                    "value with unknown epistemic state cannot enter a deterministic gate",
                    span,
                );
            }
            ConfidenceState::Deterministic => {}
        }
    }

    fn literal_number(&self, expression: &Expression<'src>) -> Option<NumericValue> {
        match expression {
            Expression::Literal(Literal::Integer(value), _) => Some(NumericValue::Integer(*value)),
            Expression::Literal(Literal::Float(value), _) if !value.is_nan() => {
                Some(NumericValue::Float(*value))
            }
            Expression::Unary {
                operator: UnaryOp::Negate,
                operand,
                ..
            } => self.literal_number(operand)?.negate(),
            _ => None,
        }
    }

    fn numeric_constraint(
        &self,
        expression: &Expression<'src>,
    ) -> Option<(&'src str, NumericConstraint)> {
        let Expression::Binary {
            left,
            operator,
            right,
            ..
        } = expression
        else {
            return None;
        };

        // Normalize both identifier-left and literal-left comparisons to
        // the same identifier-relative bound. Reversing operands also
        // reverses the ordering operator; equality is symmetric.
        let (name, value, operator) = match (left.as_ref(), right.as_ref()) {
            (Expression::Identifier(name, _), value) => {
                (*name, self.literal_number(value)?, *operator)
            }
            (value, Expression::Identifier(name, _)) => {
                let value = self.literal_number(value)?;
                let operator = match operator {
                    BinaryOp::Greater => BinaryOp::Less,
                    BinaryOp::GreaterEqual => BinaryOp::LessEqual,
                    BinaryOp::Less => BinaryOp::Greater,
                    BinaryOp::LessEqual => BinaryOp::GreaterEqual,
                    BinaryOp::Equal => BinaryOp::Equal,
                    _ => return None,
                };
                (*name, value, operator)
            }
            _ => return None,
        };

        match operator {
            BinaryOp::Greater => Some((
                name,
                NumericConstraint {
                    lower: Some(NumericBound {
                        value,
                        inclusive: false,
                    }),
                    upper: None,
                },
            )),
            BinaryOp::GreaterEqual => Some((
                name,
                NumericConstraint {
                    lower: Some(NumericBound {
                        value,
                        inclusive: true,
                    }),
                    upper: None,
                },
            )),
            BinaryOp::Less => Some((
                name,
                NumericConstraint {
                    lower: None,
                    upper: Some(NumericBound {
                        value,
                        inclusive: false,
                    }),
                },
            )),
            BinaryOp::LessEqual => Some((
                name,
                NumericConstraint {
                    lower: None,
                    upper: Some(NumericBound {
                        value,
                        inclusive: true,
                    }),
                },
            )),
            BinaryOp::Equal => Some((
                name,
                NumericConstraint {
                    lower: Some(NumericBound {
                        value,
                        inclusive: true,
                    }),
                    upper: Some(NumericBound {
                        value,
                        inclusive: true,
                    }),
                },
            )),
            _ => None,
        }
    }

    fn error(&mut self, code: &'static str, message: impl Into<String>, span: Span) {
        self.diagnostics.push(DiagnosticEngine::semantic_error(
            self.source,
            code,
            message,
            span,
        ));
    }
}

fn merge_lower_bound(
    current: Option<NumericBound>,
    incoming: Option<NumericBound>,
) -> Option<NumericBound> {
    match (current, incoming) {
        (None, bound) | (bound, None) => bound,
        (Some(current), Some(incoming)) => match incoming.value.compare(current.value) {
            Ordering::Greater => Some(incoming),
            Ordering::Less => Some(current),
            Ordering::Equal => Some(NumericBound {
                value: current.value,
                inclusive: current.inclusive && incoming.inclusive,
            }),
        },
    }
}

fn merge_upper_bound(
    current: Option<NumericBound>,
    incoming: Option<NumericBound>,
) -> Option<NumericBound> {
    match (current, incoming) {
        (None, bound) | (bound, None) => bound,
        (Some(current), Some(incoming)) => match incoming.value.compare(current.value) {
            Ordering::Less => Some(incoming),
            Ordering::Greater => Some(current),
            Ordering::Equal => Some(NumericBound {
                value: current.value,
                inclusive: current.inclusive && incoming.inclusive,
            }),
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FlowOutcome {
    FallsThrough,
    Returns,
}

/// Analyze sequential block flow without mutating verifier state.
/// Backtrack is deliberately conservative: its body cannot guarantee that
/// the enclosing sequence returns because its execution semantics are not
/// yet specified as unconditional.
fn analyze_block_flow(block: &Block<'_>) -> FlowOutcome {
    for statement in &block.statements {
        if analyze_statement_flow(statement) == FlowOutcome::Returns {
            return FlowOutcome::Returns;
        }
    }

    FlowOutcome::FallsThrough
}

fn analyze_statement_flow(statement: &Statement<'_>) -> FlowOutcome {
    match statement {
        Statement::Return { .. } => FlowOutcome::Returns,
        Statement::Let {
            value: Some(expression),
            ..
        }
        | Statement::Expression { expression, .. } => analyze_expression_flow(expression),
        Statement::Let { value: None, .. }
        | Statement::Backtrack { .. }
        | Statement::Annotation(_) => FlowOutcome::FallsThrough,
    }
}

/// Expression blocks propagate nonlocal returns through their containing
/// expression. Other expression children are visited in evaluation order.
fn analyze_expression_flow(expression: &Expression<'_>) -> FlowOutcome {
    match expression {
        Expression::Block(block) => analyze_block_flow(block),
        Expression::Call {
            callee, arguments, ..
        } => {
            if analyze_expression_flow(callee) == FlowOutcome::Returns {
                return FlowOutcome::Returns;
            }
            for argument in arguments {
                if analyze_expression_flow(argument) == FlowOutcome::Returns {
                    return FlowOutcome::Returns;
                }
            }
            FlowOutcome::FallsThrough
        }
        Expression::Unary { operand, .. } => analyze_expression_flow(operand),
        Expression::Binary {
            left,
            operator,
            right,
            ..
        } => {
            if analyze_expression_flow(left) == FlowOutcome::Returns {
                return FlowOutcome::Returns;
            }

            match operator {
                // The RHS of a short-circuit operator is conditional, so a
                // return occurring only there cannot guarantee callable return.
                BinaryOp::And | BinaryOp::Or => FlowOutcome::FallsThrough,
                _ => analyze_expression_flow(right),
            }
        }
        Expression::SelfModify { patch, .. } => analyze_expression_flow(patch),
        Expression::Identifier(_, _) | Expression::Literal(_, _) | Expression::Symbolic { .. } => {
            FlowOutcome::FallsThrough
        }
    }
}

fn requires_explicit_return(ty: &SemanticType<'_>) -> bool {
    matches!(
        ty,
        SemanticType::Integer | SemanticType::Float | SemanticType::Boolean | SemanticType::String
    )
}

fn combine_epistemic(left: ConfidenceState, right: ConfidenceState) -> ConfidenceState {
    match (left, right) {
        (
            ConfidenceState::Probabilistic { confidence: left },
            ConfidenceState::Probabilistic { confidence: right },
        ) => ConfidenceState::Probabilistic {
            confidence: left.min(right),
        },
        (ConfidenceState::Probabilistic { confidence }, ConfidenceState::Deterministic)
        | (ConfidenceState::Deterministic, ConfidenceState::Probabilistic { confidence }) => {
            ConfidenceState::Probabilistic { confidence }
        }
        (ConfidenceState::Unknown, _) | (_, ConfidenceState::Unknown) => ConfidenceState::Unknown,
        _ => ConfidenceState::Deterministic,
    }
}

fn semantic_types_compatible(expected: &SemanticType<'_>, actual: &SemanticType<'_>) -> bool {
    expected == actual || (is_numeric_type(expected) && is_numeric_type(actual))
}

fn expression_span(expression: &Expression<'_>) -> Span {
    match expression {
        Expression::Identifier(_, span)
        | Expression::Literal(_, span)
        | Expression::Call { span, .. }
        | Expression::Unary { span, .. }
        | Expression::Binary { span, .. }
        | Expression::Symbolic { span, .. }
        | Expression::SelfModify { span, .. } => *span,
        Expression::Block(block) => block.span,
    }
}

fn is_numeric_type(semantic_type: &SemanticType<'_>) -> bool {
    matches!(semantic_type, SemanticType::Integer | SemanticType::Float)
}

fn binary_operator_name(operator: BinaryOp) -> &'static str {
    match operator {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Equal => "==",
        BinaryOp::NotEqual => "!=",
        BinaryOp::Less => "<",
        BinaryOp::LessEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterEqual => ">=",
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
    }
}

fn is_resolution_operation(name: &str) -> bool {
    matches!(name, "resolve" | "resolve_confidence")
}

fn is_deterministic_gate(name: &str) -> bool {
    matches!(
        name,
        "deterministic_gate" | "control_gate" | "assert" | "assert_confidence"
    )
}

/// Translate an inferred semantic type into the epistemic binding type-name
/// vocabulary. Complex or unsupported inferred types remain unknown.
fn semantic_type_name<'src>(semantic_type: &SemanticType<'src>) -> &'src str {
    match semantic_type {
        SemanticType::Boolean => "Boolean",
        SemanticType::Integer => "Integer",
        SemanticType::Float => "Float",
        SemanticType::String => "String",
        SemanticType::Capability(name) => name,
        SemanticType::Unit => "Unit",
        SemanticType::Unknown | SemanticType::Probabilistic { .. } => "Unknown",
    }
}

/// Translate a declared binding type into the verifier's currently supported
/// value-type vocabulary. User-defined or unsupported names remain unknown.
fn semantic_type_from_name(type_name: &str) -> SemanticType<'_> {
    match type_name {
        "Integer" | "Int" | "i8" | "i16" | "i32" | "i64" | "i128" | "isize" => {
            SemanticType::Integer
        }
        "Float" | "f32" | "f64" | "Double" => SemanticType::Float,
        "String" | "str" => SemanticType::String,
        "Boolean" | "Bool" | "bool" => SemanticType::Boolean,
        "Unit" | "()" => SemanticType::Unit,
        _ => SemanticType::Unknown,
    }
}

#[cfg(test)]
mod expression_type_tests {
    use super::*;

    fn verifier() -> SemanticVerifier<'static> {
        SemanticVerifier::new("")
    }

    fn span() -> Span {
        Span::new(0, 0)
    }

    #[test]
    fn literal_expression_types_are_inferred_without_environment_mutation() {
        let verifier = verifier();
        assert_eq!(
            verifier.infer_expression_type(&Expression::Literal(Literal::Integer(7), span())),
            SemanticType::Integer
        );
        assert_eq!(
            verifier.infer_expression_type(&Expression::Literal(Literal::Float(1.5), span())),
            SemanticType::Float
        );
        assert_eq!(
            verifier.infer_expression_type(&Expression::Literal(Literal::String("x"), span())),
            SemanticType::String
        );
        assert_eq!(
            verifier.infer_expression_type(&Expression::Literal(Literal::Boolean(true), span())),
            SemanticType::Boolean
        );
        assert!(verifier.epistemic_environment.lookup("x").is_none());
    }

    #[test]
    fn identifier_types_come_from_existing_binding_metadata() {
        let mut verifier = verifier();
        let binding = EpistemicBinding::new("count", "Integer", EpistemicState::Uncertain, span());
        verifier
            .epistemic_environment
            .declare("count", binding)
            .expect("test binding declaration succeeds");

        assert_eq!(
            verifier.infer_expression_type(&Expression::Identifier("count", span())),
            SemanticType::Integer
        );
        assert_eq!(
            verifier
                .epistemic_environment
                .lookup("count")
                .expect("binding remains present")
                .epistemic_state,
            EpistemicState::Uncertain
        );
        assert_eq!(
            verifier.infer_expression_type(&Expression::Identifier("missing", span())),
            SemanticType::Unknown
        );
    }

    #[test]
    fn arithmetic_and_operator_types_are_derived_conservatively() {
        let verifier = verifier();
        let integer = Expression::Literal(Literal::Integer(1), span());
        let float = Expression::Literal(Literal::Float(2.0), span());
        let boolean = Expression::Literal(Literal::Boolean(true), span());

        let integer_plus_integer = Expression::Binary {
            left: Box::new(integer),
            operator: BinaryOp::Add,
            right: Box::new(Expression::Literal(Literal::Integer(2), span())),
            span: span(),
        };
        assert_eq!(
            verifier.infer_expression_type(&integer_plus_integer),
            SemanticType::Integer
        );

        let integer_plus_float = Expression::Binary {
            left: Box::new(Expression::Literal(Literal::Integer(1), span())),
            operator: BinaryOp::Add,
            right: Box::new(float),
            span: span(),
        };
        assert_eq!(
            verifier.infer_expression_type(&integer_plus_float),
            SemanticType::Float
        );

        let comparison = Expression::Binary {
            left: Box::new(Expression::Literal(Literal::Integer(1), span())),
            operator: BinaryOp::Less,
            right: Box::new(Expression::Literal(Literal::Integer(2), span())),
            span: span(),
        };
        assert_eq!(
            verifier.infer_expression_type(&comparison),
            SemanticType::Boolean
        );

        let logical_not = Expression::Unary {
            operator: UnaryOp::Not,
            operand: Box::new(boolean),
            span: span(),
        };
        assert_eq!(
            verifier.infer_expression_type(&logical_not),
            SemanticType::Boolean
        );
    }

    #[test]
    fn unsupported_expression_types_remain_unknown() {
        let verifier = verifier();
        let call = Expression::Call {
            callee: Box::new(Expression::Identifier("compute", span())),
            arguments: Vec::new(),
            span: span(),
        };
        assert_eq!(verifier.infer_expression_type(&call), SemanticType::Unknown);
        assert_eq!(
            semantic_type_from_name("CustomRecord"),
            SemanticType::Unknown
        );
    }

    #[test]
    fn let_binding_registration_propagates_inferred_type() {
        let mut verifier = verifier();
        let block = Block {
            statements: vec![Statement::Let {
                name: "count",
                value: Some(Expression::Literal(Literal::Integer(7), span())),
                span: span(),
            }],
            span: span(),
        };

        verifier.verify_block(&block);

        let binding = verifier
            .epistemic_environment
            .lookup("count")
            .expect("local binding is registered");
        assert_eq!(binding.ty.type_name, "Integer");
        assert_eq!(binding.epistemic_state, EpistemicState::Uncertain);
    }

    #[test]
    fn unsupported_local_binding_type_remains_unknown() {
        let mut verifier = verifier();

        verifier.register_local_binding("value", SemanticType::Unknown, span());

        assert_eq!(
            verifier
                .epistemic_environment
                .lookup("value")
                .expect("local binding is registered")
                .ty
                .type_name,
            "Unknown"
        );
    }
}

#[cfg(test)]
mod adversarial_type_propagation_tests {
    use super::*;

    fn sample_verifier() -> SemanticVerifier<'static> {
        SemanticVerifier::new("")
    }

    fn span() -> Span {
        Span::new(0, 0)
    }

    #[test]
    fn adversarial_literal_and_unknown_propagation() {
        let v = sample_verifier();

        assert_eq!(
            v.infer_expression_type(&Expression::Literal(Literal::Integer(10), span())),
            SemanticType::Integer
        );
        assert_eq!(
            v.infer_expression_type(&Expression::Literal(Literal::Float(123.456), span())),
            SemanticType::Float
        );
        assert_eq!(
            v.infer_expression_type(&Expression::Literal(Literal::String("test"), span())),
            SemanticType::String
        );
        assert_eq!(
            v.infer_expression_type(&Expression::Literal(Literal::Boolean(true), span())),
            SemanticType::Boolean
        );

        assert_eq!(
            v.infer_expression_type(&Expression::Identifier("unknown", span())),
            SemanticType::Unknown
        );
        assert_eq!(
            v.infer_expression_type(&Expression::Symbolic {
                identifier: "sym",
                span: span(),
            }),
            SemanticType::Unknown
        );
    }

    #[test]
    fn adversarial_nested_and_incompatible_arithmetic() {
        let v = sample_verifier();

        let mixed_add = Expression::Binary {
            left: Box::new(Expression::Literal(Literal::Integer(1), span())),
            operator: BinaryOp::Add,
            right: Box::new(Expression::Literal(Literal::Float(2.5), span())),
            span: span(),
        };
        assert_eq!(v.infer_expression_type(&mixed_add), SemanticType::Float);

        let incompatible = Expression::Binary {
            left: Box::new(Expression::Literal(Literal::Integer(1), span())),
            operator: BinaryOp::Add,
            right: Box::new(Expression::Literal(Literal::String("text"), span())),
            span: span(),
        };
        assert_eq!(
            v.infer_expression_type(&incompatible),
            SemanticType::Unknown
        );

        let logical_not = Expression::Unary {
            operator: UnaryOp::Not,
            operand: Box::new(Expression::Identifier("unknown", span())),
            span: span(),
        };
        assert_eq!(v.infer_expression_type(&logical_not), SemanticType::Boolean);
    }

    #[test]
    fn adversarial_epistemic_independence_and_shadowing() {
        let mut v = sample_verifier();

        v.register_local_binding("x", SemanticType::Integer, span());
        let binding = v
            .epistemic_environment
            .lookup("x")
            .expect("outer binding is registered");

        assert_eq!(binding.ty.type_name, "Integer");
        assert_eq!(binding.ty.state, EpistemicState::Uncertain);
        assert_eq!(binding.epistemic_state, EpistemicState::Uncertain);

        v.epistemic_environment.enter_scope();
        v.register_local_binding("x", SemanticType::Float, span());
        assert_eq!(
            v.epistemic_environment
                .lookup("x")
                .expect("inner binding is registered")
                .ty
                .type_name,
            "Float"
        );

        v.epistemic_environment.exit_scope();
        assert_eq!(
            v.epistemic_environment
                .lookup("x")
                .expect("outer binding remains visible")
                .ty
                .type_name,
            "Integer"
        );
        assert_eq!(
            v.epistemic_environment
                .lookup("x")
                .expect("outer binding state remains unchanged")
                .epistemic_state,
            EpistemicState::Uncertain
        );
    }
}

#[cfg(test)]
mod deterministic_gate_tests {
    use super::*;

    #[test]
    fn deterministic_gate_rejects_unknown_and_all_probabilistic_states() {
        let mut verifier = SemanticVerifier::new("value");
        let span = Span::new(0, 5);

        verifier.verify_deterministic_gate(ConfidenceState::Unknown, span);
        assert_eq!(verifier.diagnostics.len(), 1);
        assert_eq!(verifier.diagnostics[0].code, CODE_EPISTEMIC_GATE);
        assert!(
            verifier.diagnostics[0]
                .message
                .contains("unknown epistemic state")
        );

        verifier
            .verify_deterministic_gate(ConfidenceState::Probabilistic { confidence: 0.95 }, span);
        assert_eq!(verifier.diagnostics.len(), 2);
        assert!(verifier.diagnostics[1].message.contains("0.950"));

        verifier
            .verify_deterministic_gate(ConfidenceState::Probabilistic { confidence: 1.0 }, span);
        assert_eq!(verifier.diagnostics.len(), 3);
        assert!(verifier.diagnostics[2].message.contains("1.000"));

        verifier.verify_deterministic_gate(ConfidenceState::Deterministic, span);
        assert_eq!(verifier.diagnostics.len(), 3);
    }
}
