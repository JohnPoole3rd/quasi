// SPDX-License-Identifier: GPL-3.0-or-later

//! AST vocabulary: the canonical declaration forms of the Quasi surface.
//!
//! Item kinds and the zoned `fn` clause order are frozen in
//! docs/10-pseudocode.md §2 and docs/03-language-design.md §10a.

/// Adoption dialects (docs/03-language-design.md §9). Dialects call each
/// other freely; upgrade is per function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    /// Prototypes, scripts, agent throwaways: types + effects + ownership;
    /// operator violations trap at runtime; panics allowed.
    Quick,
    /// Normal production code: + totality + `requires`/`ensures`
    /// (auto-discharged); operator violations are proof obligations —
    /// unproven ones fail `quasi check` at the ship gate.
    Contracted,
    /// Critical modules: + ghost invariants, laws, full proofs, axioms
    /// registered.
    Proved,
}

/// `pub` exports an item; `priv` keeps it inside the package
/// (docs/10-pseudocode.md §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Pub,
    Priv,
}

/// One canonical `fn` clause (docs/03-language-design.md §10a). Clauses slot
/// into zones; the relative order of what is present never varies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clause {
    /// INTENT — why this exists (goal / rationale / rejects / anchor).
    Intend,
    /// PROMISE — what it guarantees: caller proves.
    Requires,
    /// PROMISE — what it guarantees: callee proves; never runs.
    Ensures,
    /// CONCERN — when / trigger / how often.
    Schedule,
    /// CONCERN — result reuse: key/fresh/invalidate.
    Cache,
    /// CONCERN — concurrency lifecycle.
    Task,
    /// EFFECT — services used (empty = pure).
    Needs,
    /// EFFECT — errors raised.
    Fails,
    /// RECOVERY — compensation; `recover` folds in here as a slot
    /// (docs/36-recovery-resilience.md).
    OnFail,
}

impl Clause {
    /// The canonical keyword spelling (docs/03 §8: `intend` is the single
    /// goal-declaration keyword; `intent` as a separate keyword is
    /// abolished).
    pub fn keyword(self) -> &'static str {
        match self {
            Clause::Intend => "intend",
            Clause::Requires => "requires",
            Clause::Ensures => "ensures",
            Clause::Schedule => "schedule",
            Clause::Cache => "cache",
            Clause::Task => "task",
            Clause::Needs => "needs",
            Clause::Fails => "fails",
            Clause::OnFail => "on_fail",
        }
    }

    /// The zone this clause slots into (docs/03 §10a).
    pub fn zone(self) -> ClauseZone {
        match self {
            Clause::Intend => ClauseZone::Intent,
            Clause::Requires | Clause::Ensures => ClauseZone::Promise,
            Clause::Schedule | Clause::Cache | Clause::Task => ClauseZone::Concern,
            Clause::Needs | Clause::Fails => ClauseZone::Effect,
            Clause::OnFail => ClauseZone::Recovery,
        }
    }
}

/// The five canonical clause zones, in fixed order
/// (docs/03-language-design.md §10a): INTENT → PROMISE → CONCERN → EFFECT →
/// RECOVERY.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ClauseZone {
    /// INTENT — why this exists.
    Intent,
    /// PROMISE — what it guarantees.
    Promise,
    /// CONCERN — operational how (trigger / reuse / lifecycle).
    Concern,
    /// EFFECT — what it touches.
    Effect,
    /// RECOVERY — how failure is handled.
    Recovery,
}

/// The zoned clause set in canonical order (docs/03 §10a): the relative
/// order of what is present never varies.
pub const CLAUSES: &[Clause] = &[
    Clause::Intend,
    Clause::Requires,
    Clause::Ensures,
    Clause::Schedule,
    Clause::Cache,
    Clause::Task,
    Clause::Needs,
    Clause::Fails,
    Clause::OnFail,
];

/// Declaration item kinds (docs/10-pseudocode.md §2, including the
/// consolidation kinds of → 18 L3: macro, policy, embed, refactor, resource,
/// schedule, env; support forms plugin, tenant, boundary).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Fn,
    Struct,
    Enum,
    Trait,
    Impl,
    Type,
    Const,
    Axiom,
    Service,
    Test,
    Model,
    Layer,
    Macro,
    Policy,
    Embed,
    Refactor,
    Resource,
    Schedule,
    Env,
    Plugin,
    Tenant,
    Boundary,
}

impl ItemKind {
    /// The canonical keyword spelling (docs/10 §2 slot pattern).
    pub fn keyword(self) -> &'static str {
        match self {
            ItemKind::Fn => "fn",
            ItemKind::Struct => "struct",
            ItemKind::Enum => "enum",
            ItemKind::Trait => "trait",
            ItemKind::Impl => "impl",
            ItemKind::Type => "type",
            ItemKind::Const => "const",
            ItemKind::Axiom => "axiom",
            ItemKind::Service => "service",
            ItemKind::Test => "test",
            ItemKind::Model => "model",
            ItemKind::Layer => "layer",
            ItemKind::Macro => "macro",
            ItemKind::Policy => "policy",
            ItemKind::Embed => "embed",
            ItemKind::Refactor => "refactor",
            ItemKind::Resource => "resource",
            ItemKind::Schedule => "schedule",
            ItemKind::Env => "env",
            ItemKind::Plugin => "plugin",
            ItemKind::Tenant => "tenant",
            ItemKind::Boundary => "boundary",
        }
    }
}

/// One parsed declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub kind: ItemKind,
    pub name: String,
    pub visibility: Visibility,
}

/// A parsed Quasi program: the package's top-level items
/// (docs/10-pseudocode.md §1 skeleton: `package.quasi` + `src/` modules).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Program {
    /// Package name from the source header (the `package.quasi` skeleton,
    /// docs/10 §1); the name flows down the pipeline (HIR, MIR).
    pub name: String,
    pub items: Vec<Item>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clause_zones_are_fixed_order() {
        // The relative order of zones never varies (docs/03 §10a): walking
        // the canonical clause set, zones are non-decreasing.
        let zones: Vec<ClauseZone> = CLAUSES.iter().map(|clause| clause.zone()).collect();
        for pair in zones.windows(2) {
            assert!(
                pair[0] <= pair[1],
                "zone order violated: {:?} before {:?}",
                pair[0],
                pair[1]
            );
        }
        assert_eq!(zones.first(), Some(&ClauseZone::Intent));
        assert_eq!(zones.last(), Some(&ClauseZone::Recovery));
    }

    #[test]
    fn every_clause_has_a_zone_and_keyword() {
        for clause in CLAUSES {
            assert!(!clause.keyword().is_empty());
            // Intent → Promise → Concern → Effect → Recovery, all five
            // zones are exercised by the canonical set.
            let _ = clause.zone();
        }
    }

    #[test]
    fn item_kinds_cover_the_canonical_forms() {
        // Base kinds (docs/10 §2) plus consolidation kinds (→ 18 L3).
        let kinds = [
            ItemKind::Fn,
            ItemKind::Struct,
            ItemKind::Enum,
            ItemKind::Trait,
            ItemKind::Impl,
            ItemKind::Type,
            ItemKind::Const,
            ItemKind::Axiom,
            ItemKind::Service,
            ItemKind::Test,
            ItemKind::Model,
            ItemKind::Layer,
            ItemKind::Macro,
            ItemKind::Policy,
            ItemKind::Embed,
            ItemKind::Refactor,
            ItemKind::Resource,
            ItemKind::Schedule,
            ItemKind::Env,
            ItemKind::Plugin,
            ItemKind::Tenant,
            ItemKind::Boundary,
        ];
        assert_eq!(kinds.len(), 22);
        for kind in kinds {
            assert!(crate::token::DECLARATION_KEYWORDS.contains(&kind.keyword()));
        }
    }

    #[test]
    fn dialects_match_the_adoption_path() {
        // quick / contracted / proved (docs/03 §9).
        let dialects = [Dialect::Quick, Dialect::Contracted, Dialect::Proved];
        assert_eq!(dialects.len(), 3);
    }

    #[test]
    fn program_defaults_to_empty() {
        let program = Program::default();
        assert!(program.items.is_empty());
        assert!(program.name.is_empty());
    }
}
