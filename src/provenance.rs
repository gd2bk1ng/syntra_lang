//! Provider- and runtime-neutral provenance primitives.
//!
//! These types describe compiler artifact lineage. They are not evidence,
//! authentication credentials, capabilities, or authorization decisions.

use crate::tokens::Span;

/// Identifies one source/compilation provenance context.
///
/// The value is an identity label supplied by the caller. It is not a secret,
/// cryptographic proof, or authority credential.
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

/// The source origin of an artifact, anchored to a source context and span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvenanceOrigin {
    context: ProvenanceContextId,
    span: Span,
}

impl ProvenanceOrigin {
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
