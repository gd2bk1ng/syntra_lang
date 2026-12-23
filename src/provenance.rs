//! Provider- and runtime-neutral provenance primitives.
//!
//! These types describe compiler artifact lineage. They are not evidence,
//! authentication credentials, capabilities, or authorization decisions.

use crate::tokens::Span;

/// Identifies one source/compilation provenance context.
///
/// The value is an identity label, whether explicitly supplied by a caller or
/// minted by the compiler. It is not a secret, cryptographic proof, or authority
/// credential.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProvenanceContextId(u64);

impl ProvenanceContextId {
    /// Creates an explicit provenance context identity.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Compiler-minted validation-context identities are process-unique.
///
/// This allocator carries identity only; it is not an authorization or security
/// boundary. Explicitly constructed context IDs remain caller-assigned labels.
static NEXT_COMPILER_CONTEXT_ID: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(1);

impl ProvenanceContextId {
    pub(crate) fn fresh_compiler_context() -> Option<Self> {
        use std::sync::atomic::Ordering;

        NEXT_COMPILER_CONTEXT_ID
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                current.checked_add(1)
            })
            .ok()
            .map(Self)
    }
}

/// The kind of AST artifact indexed at the validated-program boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AstArtifactKind {
    Program,
    Function,
    Intent,
    IntentMember,
    Goal,
    GoalMember,
    Effects,
    EffectItem,
    Uncertainty,
    UncertaintyMember,
    Claim,
    ClaimMember,
    Governance,
    GovernanceMember,
    Rule,
    Parameter,
    TypeRef,
    Block,
    Statement,
    Annotation,
    Expression,
}

/// Provenance for one source-bearing AST artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AstProvenanceRecord {
    kind: AstArtifactKind,
    node: ProvenanceNode,
}

impl AstProvenanceRecord {
    pub const fn kind(self) -> AstArtifactKind {
        self.kind
    }

    pub const fn node(self) -> ProvenanceNode {
        self.node
    }
}

/// Immutable provenance sidecar for a structurally validated AST.
///
/// P1.2 indexes every source-bearing AST node in deterministic preorder,
/// starting with the program root and descending through declarations,
/// members, signatures, blocks, statements, and expressions. IDs are local to
/// the newly minted compilation context. This index does not duplicate source
/// text or replace AST spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstProvenanceIndex {
    context: ProvenanceContextId,
    records: Vec<AstProvenanceRecord>,
}

impl AstProvenanceIndex {
    pub(crate) fn from_program(
        program: &crate::ast::Program<'_>,
        context: ProvenanceContextId,
    ) -> Self {
        let mut records = Vec::new();
        Self::index_record(
            &mut records,
            context,
            AstArtifactKind::Program,
            program.span,
        );

        for declaration in &program.declarations {
            Self::index_declaration(&mut records, context, declaration);
        }

        Self { context, records }
    }

    fn index_record(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        kind: AstArtifactKind,
        span: Span,
    ) -> ProvenanceId {
        let local = u64::try_from(records.len())
            .expect("an allocated provenance record vector must fit in u64");
        let id = ProvenanceId::new(context, local);
        records.push(AstProvenanceRecord {
            kind,
            node: ProvenanceNode::new(
                id,
                ProvenanceOrigin::new(context, span),
                ProvenanceTrust::asserted(),
            )
            .expect("AST provenance uses one context"),
        });
        id
    }

    fn index_declaration(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        declaration: &crate::ast::Declaration<'_>,
    ) {
        match declaration {
            crate::ast::Declaration::Function(function) => {
                Self::index_record(records, context, AstArtifactKind::Function, function.span);
                for parameter in &function.params {
                    Self::index_parameter(records, context, parameter);
                }
                if let Some(return_type) = &function.return_type {
                    Self::index_type_ref(records, context, return_type);
                }
                Self::index_block(records, context, &function.body);
            }
            crate::ast::Declaration::Intent(intent) => {
                Self::index_record(records, context, AstArtifactKind::Intent, intent.span);
                for member in &intent.members {
                    Self::index_intent_member(records, context, member);
                }
            }
            crate::ast::Declaration::Rule(rule) => {
                Self::index_record(records, context, AstArtifactKind::Rule, rule.span);
                for parameter in &rule.params {
                    Self::index_parameter(records, context, parameter);
                }
                if let Some(return_type) = &rule.return_type {
                    Self::index_type_ref(records, context, return_type);
                }
                Self::index_block(records, context, &rule.body);
            }
        }
    }

    fn index_parameter(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        parameter: &crate::ast::Parameter<'_>,
    ) {
        Self::index_record(records, context, AstArtifactKind::Parameter, parameter.span);
        Self::index_type_ref(records, context, &parameter.ty);
    }

    fn index_type_ref(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        type_ref: &crate::ast::TypeRef<'_>,
    ) {
        Self::index_record(records, context, AstArtifactKind::TypeRef, type_ref.span);
        for argument in &type_ref.arguments {
            Self::index_type_ref(records, context, argument);
        }
    }

    fn index_intent_member(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        member: &crate::ast::IntentMember<'_>,
    ) {
        Self::index_record(records, context, AstArtifactKind::IntentMember, member.span);
        Self::index_intent_value(records, context, &member.value);
    }

    fn index_intent_value(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        value: &crate::ast::IntentValue<'_>,
    ) {
        match value {
            crate::ast::IntentValue::String(_) => {}
            crate::ast::IntentValue::Block(block) => Self::index_block(records, context, block),
            crate::ast::IntentValue::Goal(goal) => Self::index_goal(records, context, goal),
            crate::ast::IntentValue::Effects(effects) => {
                Self::index_effects(records, context, effects)
            }
            crate::ast::IntentValue::Uncertainty(uncertainty) => {
                Self::index_uncertainty(records, context, uncertainty)
            }
            crate::ast::IntentValue::Governance(governance) => {
                Self::index_governance(records, context, governance)
            }
        }
    }

    fn index_goal(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        goal: &crate::ast::Goal<'_>,
    ) {
        Self::index_record(records, context, AstArtifactKind::Goal, goal.span);
        for member in &goal.members {
            let span = match member {
                crate::ast::GoalMember::Description { span, .. }
                | crate::ast::GoalMember::Priority { span, .. }
                | crate::ast::GoalMember::Condition { span, .. }
                | crate::ast::GoalMember::Target { span, .. } => *span,
            };
            Self::index_record(records, context, AstArtifactKind::GoalMember, span);
            match member {
                crate::ast::GoalMember::Description { .. } => {}
                crate::ast::GoalMember::Priority { value, .. }
                | crate::ast::GoalMember::Condition { value, .. }
                | crate::ast::GoalMember::Target { value, .. } => {
                    Self::index_expression(records, context, value)
                }
            }
        }
    }

    fn index_effects(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        effects: &crate::ast::Effects<'_>,
    ) {
        Self::index_record(records, context, AstArtifactKind::Effects, effects.span);
        for item in &effects.items {
            Self::index_record(records, context, AstArtifactKind::EffectItem, item.span);
        }
    }

    fn index_uncertainty(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        uncertainty: &crate::ast::Uncertainty<'_>,
    ) {
        Self::index_record(
            records,
            context,
            AstArtifactKind::Uncertainty,
            uncertainty.span,
        );
        for member in &uncertainty.members {
            let span = match member {
                crate::ast::UncertaintyMember::Confidence { span, .. }
                | crate::ast::UncertaintyMember::Assumption { span, .. }
                | crate::ast::UncertaintyMember::Evidence { span, .. }
                | crate::ast::UncertaintyMember::Source { span, .. } => *span,
                crate::ast::UncertaintyMember::Claim(claim) => claim.span,
            };
            Self::index_record(records, context, AstArtifactKind::UncertaintyMember, span);
            match member {
                crate::ast::UncertaintyMember::Confidence { value, .. }
                | crate::ast::UncertaintyMember::Evidence { value, .. } => {
                    Self::index_expression(records, context, value)
                }
                crate::ast::UncertaintyMember::Assumption { .. }
                | crate::ast::UncertaintyMember::Source { .. } => {}
                crate::ast::UncertaintyMember::Claim(claim) => {
                    Self::index_claim(records, context, claim)
                }
            }
        }
    }

    fn index_claim(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        claim: &crate::ast::Claim<'_>,
    ) {
        Self::index_record(records, context, AstArtifactKind::Claim, claim.span);
        Self::index_type_ref(records, context, &claim.declared_type);
        for member in &claim.members {
            let span = match member {
                crate::ast::ClaimMember::Confidence { span, .. }
                | crate::ast::ClaimMember::Evidence { span, .. }
                | crate::ast::ClaimMember::Source { span, .. } => *span,
            };
            Self::index_record(records, context, AstArtifactKind::ClaimMember, span);
        }
    }

    fn index_governance(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        governance: &crate::ast::Governance<'_>,
    ) {
        Self::index_record(
            records,
            context,
            AstArtifactKind::Governance,
            governance.span,
        );
        for member in &governance.members {
            let span = match member {
                crate::ast::GovernanceMember::Requires { span, .. }
                | crate::ast::GovernanceMember::Approval { span, .. }
                | crate::ast::GovernanceMember::Policy { span, .. }
                | crate::ast::GovernanceMember::Constraint { span, .. } => *span,
            };
            Self::index_record(records, context, AstArtifactKind::GovernanceMember, span);
            if let crate::ast::GovernanceMember::Constraint { value, .. } = member {
                Self::index_expression(records, context, value);
            }
        }
    }

    fn index_block(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        block: &crate::ast::Block<'_>,
    ) {
        Self::index_record(records, context, AstArtifactKind::Block, block.span);
        for statement in &block.statements {
            Self::index_statement(records, context, statement);
        }
    }

    fn index_statement(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        statement: &crate::ast::Statement<'_>,
    ) {
        let span = match statement {
            crate::ast::Statement::Let { span, .. }
            | crate::ast::Statement::Return { span, .. }
            | crate::ast::Statement::Expression { span, .. }
            | crate::ast::Statement::Backtrack { span, .. } => *span,
            crate::ast::Statement::Annotation(annotation) => annotation.span,
        };
        Self::index_record(records, context, AstArtifactKind::Statement, span);

        match statement {
            crate::ast::Statement::Let { value, .. } => {
                if let Some(value) = value {
                    Self::index_expression(records, context, value);
                }
            }
            crate::ast::Statement::Return { value, .. }
            | crate::ast::Statement::Expression {
                expression: value, ..
            } => Self::index_expression(records, context, value),
            crate::ast::Statement::Backtrack { body, .. } => {
                Self::index_block(records, context, body)
            }
            crate::ast::Statement::Annotation(annotation) => {
                Self::index_annotation(records, context, annotation)
            }
        }
    }

    fn index_annotation(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        annotation: &crate::ast::Annotation<'_>,
    ) {
        Self::index_record(
            records,
            context,
            AstArtifactKind::Annotation,
            annotation.span,
        );
        for argument in &annotation.arguments {
            Self::index_expression(records, context, argument);
        }
    }

    fn expression_span(expression: &crate::ast::Expression<'_>) -> Span {
        match expression {
            crate::ast::Expression::Identifier(_, span)
            | crate::ast::Expression::Literal(_, span)
            | crate::ast::Expression::Symbolic { span, .. }
            | crate::ast::Expression::SelfModify { span, .. }
            | crate::ast::Expression::Unary { span, .. }
            | crate::ast::Expression::Binary { span, .. }
            | crate::ast::Expression::Call { span, .. } => *span,
            crate::ast::Expression::Block(block) => block.span,
        }
    }

    fn index_expression(
        records: &mut Vec<AstProvenanceRecord>,
        context: ProvenanceContextId,
        expression: &crate::ast::Expression<'_>,
    ) {
        Self::index_record(
            records,
            context,
            AstArtifactKind::Expression,
            Self::expression_span(expression),
        );

        match expression {
            crate::ast::Expression::Identifier(_, _)
            | crate::ast::Expression::Literal(_, _)
            | crate::ast::Expression::Symbolic { .. } => {}
            crate::ast::Expression::Call {
                callee, arguments, ..
            } => {
                Self::index_expression(records, context, callee);
                for argument in arguments {
                    Self::index_expression(records, context, argument);
                }
            }
            crate::ast::Expression::Unary { operand, .. } => {
                Self::index_expression(records, context, operand);
            }
            crate::ast::Expression::Binary { left, right, .. } => {
                Self::index_expression(records, context, left);
                Self::index_expression(records, context, right);
            }
            crate::ast::Expression::Block(block) => Self::index_block(records, context, block),
            crate::ast::Expression::SelfModify { patch, .. } => {
                Self::index_expression(records, context, patch);
            }
        }
    }

    pub const fn context(&self) -> ProvenanceContextId {
        self.context
    }

    pub fn records(&self) -> &[AstProvenanceRecord] {
        &self.records
    }

    pub fn get(&self, id: ProvenanceId) -> Option<&AstProvenanceRecord> {
        if id.context() != self.context {
            return None;
        }
        self.records
            .get(usize::try_from(id.local()).ok()?)
            .filter(|record| record.node.id() == id)
    }

    /// Validates that both endpoints of a lineage edge resolve in this index.
    ///
    /// Constructing a same-context edge only checks its context labels. This
    /// method establishes that each referenced identity is an actual record
    /// owned by this immutable index.
    pub fn validate_edge(&self, edge: LineageEdge) -> Result<(), ProvenanceError> {
        for (id, is_source) in [(edge.source(), true), (edge.target(), false)] {
            if id.context() != self.context {
                return Err(ProvenanceError::ContextMismatch {
                    expected: self.context,
                    actual: id.context(),
                });
            }

            if self.get(id).is_none() {
                return Err(if is_source {
                    ProvenanceError::UnknownSource(id)
                } else {
                    ProvenanceError::UnknownTarget(id)
                });
            }
        }

        Ok(())
    }

    /// Returns the first ambiguous semantic lookup key, if any.
    ///
    /// The key mirrors `find`: artifact kind plus the complete source span.
    /// The validated-program boundary rejects an index containing duplicates,
    /// so semantic lowering can resolve each key unambiguously.
    pub(crate) fn duplicate_lookup_key(&self) -> Option<(AstArtifactKind, Span)> {
        let mut keys: Vec<_> = self
            .records
            .iter()
            .map(|record| (record.kind, record.node.origin().span()))
            .collect();
        keys.sort_unstable_by_key(|(kind, span)| {
            (*kind, span.start, span.end, span.line, span.column)
        });

        keys.windows(2)
            .find(|pair| pair[0] == pair[1])
            .map(|pair| pair[0])
    }

    /// Resolves one indexed AST artifact by its structural kind and source span.
    ///
    /// P2 semantic lowering uses this immutable sidecar lookup to carry the
    /// exact compiler-established record into the normalized semantic model.
    /// The validated-program boundary guarantees that each lookup key is unique.
    pub(crate) fn find(&self, kind: AstArtifactKind, span: Span) -> Option<AstProvenanceRecord> {
        self.records
            .iter()
            .find(|record| record.kind == kind && record.node.origin().span() == span)
            .copied()
    }
}

/// Identifies an artifact within one provenance context.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProvenanceId {
    context: ProvenanceContextId,
    local: u64,
}

impl ProvenanceId {
    /// Creates an artifact identity scoped to `context`.
    pub const fn new(context: ProvenanceContextId, local: u64) -> Self {
        Self { context, local }
    }

    pub const fn context(self) -> ProvenanceContextId {
        self.context
    }

    pub const fn local(self) -> u64 {
        self.local
    }
}

/// A caller-described source origin, identified by a context label and span.
///
/// Constructing an origin does not validate the span against source text or a
/// compiler-owned AST index. Compiler validation is represented by membership
/// in the immutable AstProvenanceIndex, not by this value alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvenanceOrigin {
    context: ProvenanceContextId,
    span: Span,
}

impl ProvenanceOrigin {
    /// Creates descriptive origin metadata without validating source ownership.
    pub const fn new(context: ProvenanceContextId, span: Span) -> Self {
        Self { context, span }
    }

    pub const fn context(self) -> ProvenanceContextId {
        self.context
    }

    pub const fn span(self) -> Span {
        self.span
    }
}

/// The trust classification observable for a provenance record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProvenanceTrustLevel {
    Asserted,
    Verified,
    Derived,
    Unknown,
}

/// Opaque trust state.
///
/// External callers may mark provenance as asserted or unknown. Verified and
/// derived states are reserved for crate-controlled verification and
/// transformation paths; metadata supplied by a caller cannot self-certify.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProvenanceTrust {
    level: ProvenanceTrustLevel,
}

impl ProvenanceTrust {
    pub const fn asserted() -> Self {
        Self {
            level: ProvenanceTrustLevel::Asserted,
        }
    }

    pub const fn unknown() -> Self {
        Self {
            level: ProvenanceTrustLevel::Unknown,
        }
    }

    pub const fn level(self) -> ProvenanceTrustLevel {
        self.level
    }
}

/// The meaning of a directed lineage relationship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineageRelation {
    DerivedFrom,
    Supports,
    TransformedFrom,
    ConstrainedBy,
    AuthorizedBy,
}

/// A directed relationship between two artifacts in the same context.
///
/// `source` is the subject of the relation and `target` is the artifact it
/// refers to. For example, `DerivedFrom` means the source artifact was derived
/// from the target artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LineageEdge {
    source: ProvenanceId,
    relation: LineageRelation,
    target: ProvenanceId,
}

impl LineageEdge {
    /// Creates a lineage edge, rejecting references across provenance contexts.
    pub fn new(
        source: ProvenanceId,
        relation: LineageRelation,
        target: ProvenanceId,
    ) -> Result<Self, ProvenanceError> {
        if source.context() != target.context() {
            return Err(ProvenanceError::ContextMismatch {
                expected: source.context(),
                actual: target.context(),
            });
        }

        Ok(Self {
            source,
            relation,
            target,
        })
    }

    pub const fn source(self) -> ProvenanceId {
        self.source
    }

    pub const fn relation(self) -> LineageRelation {
        self.relation
    }

    pub const fn target(self) -> ProvenanceId {
        self.target
    }
}

/// A provenance identity paired with its source origin and trust classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvenanceNode {
    id: ProvenanceId,
    origin: ProvenanceOrigin,
    trust: ProvenanceTrust,
}

impl ProvenanceNode {
    /// Creates a node only when its identity and origin share one context.
    ///
    /// This checks context-label consistency only. It does not authenticate the
    /// context, validate the span, or establish membership in a compiler index.
    pub fn new(
        id: ProvenanceId,
        origin: ProvenanceOrigin,
        trust: ProvenanceTrust,
    ) -> Result<Self, ProvenanceError> {
        if id.context() != origin.context() {
            return Err(ProvenanceError::ContextMismatch {
                expected: id.context(),
                actual: origin.context(),
            });
        }

        Ok(Self { id, origin, trust })
    }

    pub const fn id(self) -> ProvenanceId {
        self.id
    }

    pub const fn origin(self) -> ProvenanceOrigin {
        self.origin
    }

    pub const fn trust(self) -> ProvenanceTrust {
        self.trust
    }
}

/// Errors returned when provenance identities cross context boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvenanceError {
    ContextMismatch {
        expected: ProvenanceContextId,
        actual: ProvenanceContextId,
    },
    UnknownSource(ProvenanceId),
    UnknownTarget(ProvenanceId),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(start: usize, end: usize) -> Span {
        Span::new(start, end)
    }

    #[test]
    fn provenance_identity_is_scoped_to_its_context() {
        let context = ProvenanceContextId::new(7);
        let id = ProvenanceId::new(context, 11);

        assert_eq!(id.context(), context);
        assert_eq!(id.local(), 11);
    }

    #[test]
    fn node_rejects_origin_from_another_context() {
        let first = ProvenanceContextId::new(1);
        let second = ProvenanceContextId::new(2);
        let id = ProvenanceId::new(first, 1);
        let origin = ProvenanceOrigin::new(second, span(0, 4));

        assert_eq!(
            ProvenanceNode::new(id, origin, ProvenanceTrust::asserted()),
            Err(ProvenanceError::ContextMismatch {
                expected: first,
                actual: second,
            })
        );
    }

    #[test]
    fn lineage_edge_rejects_cross_context_references() {
        let first = ProvenanceId::new(ProvenanceContextId::new(1), 1);
        let second = ProvenanceId::new(ProvenanceContextId::new(2), 2);

        assert_eq!(
            LineageEdge::new(first, LineageRelation::DerivedFrom, second),
            Err(ProvenanceError::ContextMismatch {
                expected: first.context(),
                actual: second.context(),
            })
        );
    }

    #[test]
    fn same_context_lineage_preserves_direction_and_relation() {
        let context = ProvenanceContextId::new(9);
        let derived = ProvenanceId::new(context, 1);
        let origin = ProvenanceId::new(context, 2);
        let edge = LineageEdge::new(derived, LineageRelation::DerivedFrom, origin)
            .expect("same-context lineage should be valid");

        assert_eq!(edge.source(), derived);
        assert_eq!(edge.relation(), LineageRelation::DerivedFrom);
        assert_eq!(edge.target(), origin);
    }

    #[test]
    fn index_detects_duplicate_semantic_lookup_keys() {
        let verified = crate::compile_source("fn compute() -> Int { return 1; }")
            .expect("fixture should verify");
        let mut index = verified.validated_program().provenance().clone();
        let original = index.records[1];
        let duplicate_id = ProvenanceId::new(
            index.context(),
            u64::try_from(index.records.len()).expect("record count fits in u64"),
        );
        let duplicate_node = ProvenanceNode::new(
            duplicate_id,
            original.node().origin(),
            ProvenanceTrust::asserted(),
        )
        .expect("duplicate fixture uses the index context");
        index.records.push(AstProvenanceRecord {
            kind: original.kind(),
            node: duplicate_node,
        });

        assert_eq!(
            index.duplicate_lookup_key(),
            Some((original.kind(), original.node().origin().span()))
        );
    }

    #[test]
    fn index_validates_both_lineage_endpoints() {
        let verified = crate::compile_source("fn compute() -> Int { return 1; }")
            .expect("fixture should verify");
        let index = verified.validated_program().provenance();
        let records = index.records();
        let edge = LineageEdge::new(
            records[1].node().id(),
            LineageRelation::DerivedFrom,
            records[0].node().id(),
        )
        .expect("records share an index context");

        assert_eq!(index.validate_edge(edge), Ok(()));
    }

    #[test]
    fn index_rejects_fabricated_lineage_source_and_target_ids() {
        let verified = crate::compile_source("fn compute() -> Int { return 1; }")
            .expect("fixture should verify");
        let index = verified.validated_program().provenance();
        let context = index.context();
        let valid = index.records()[0].node().id();
        let missing = ProvenanceId::new(context, u64::MAX);

        let missing_source = LineageEdge::new(missing, LineageRelation::DerivedFrom, valid)
            .expect("edge context labels match");
        assert_eq!(
            index.validate_edge(missing_source),
            Err(ProvenanceError::UnknownSource(missing))
        );

        let missing_target = LineageEdge::new(valid, LineageRelation::DerivedFrom, missing)
            .expect("edge context labels match");
        assert_eq!(
            index.validate_edge(missing_target),
            Err(ProvenanceError::UnknownTarget(missing))
        );
    }

    #[test]
    fn index_rejects_lineage_from_another_compilation() {
        let first = crate::compile_source("fn first() -> Int { return 1; }")
            .expect("first fixture should verify");
        let second = crate::compile_source("fn second() -> Int { return 2; }")
            .expect("second fixture should verify");
        let first_index = first.validated_program().provenance();
        let second_index = second.validated_program().provenance();
        let foreign_source = second_index.records()[0].node().id();
        let foreign_target = second_index.records()[1].node().id();
        let edge = LineageEdge::new(foreign_source, LineageRelation::Supports, foreign_target)
            .expect("foreign endpoints share the second index context");

        assert_eq!(
            first_index.validate_edge(edge),
            Err(ProvenanceError::ContextMismatch {
                expected: first_index.context(),
                actual: second_index.context(),
            })
        );
    }

    #[test]
    fn failed_lineage_validation_does_not_mutate_index() {
        let verified = crate::compile_source("fn compute() -> Int { return 1; }")
            .expect("fixture should verify");
        let index = verified.validated_program().provenance();
        let before = index.clone();
        let missing = ProvenanceId::new(index.context(), u64::MAX);
        let edge = LineageEdge::new(
            index.records()[0].node().id(),
            LineageRelation::Supports,
            missing,
        )
        .expect("edge context labels match");

        assert_eq!(
            index.validate_edge(edge),
            Err(ProvenanceError::UnknownTarget(missing))
        );
        assert_eq!(*index, before);
    }

    #[test]
    fn caller_supplied_origin_is_not_compiler_validated() {
        let context = ProvenanceContextId::new(77);
        let id = ProvenanceId::new(context, u64::MAX);
        let origin = ProvenanceOrigin::new(context, span(usize::MAX, 0));
        let node = ProvenanceNode::new(id, origin, ProvenanceTrust::asserted())
            .expect("matching context labels are sufficient for descriptive metadata");

        assert_eq!(node.origin(), origin);
        assert_eq!(node.trust().level(), ProvenanceTrustLevel::Asserted);

        let verified = crate::compile_source("fn compute() -> Int { return 1; }")
            .expect("fixture should verify");
        let index = verified.validated_program().provenance();
        assert!(index.get(node.id()).is_none());
    }

    #[test]
    fn caller_can_only_construct_asserted_or_unknown_trust() {
        assert_eq!(
            ProvenanceTrust::asserted().level(),
            ProvenanceTrustLevel::Asserted
        );
        assert_eq!(
            ProvenanceTrust::unknown().level(),
            ProvenanceTrustLevel::Unknown
        );
    }
}
