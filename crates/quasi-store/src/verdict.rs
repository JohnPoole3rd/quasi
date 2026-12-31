// SPDX-License-Identifier: GPL-3.0-or-later

//! Verdict facts: the currency of the store
//! (docs/06-compiler-architecture.md §2).
//!
//! Every check, test, proof, and build verdict is a fact keyed by its input
//! hash. Naming: JSON `kind` is snake_case, prose is kebab-case
//! (docs/18-consolidation-ledger.md L6).

use super::schema::SCHEMA_VERSION;

/// Verdict kinds (docs/06 §2): the base set every stage-0 pipeline emits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictKind {
    /// Type-check verdict.
    TypeCheck,
    /// Effect-check verdict.
    EffectCheck,
    /// Ownership verdict.
    Ownership,
    /// Obligation-discharge verdict.
    ObligationDischarge,
    /// Proof-goal verdict (open goals).
    ProofGoal,
    /// Test-result verdict.
    TestResult,
    /// Model-check verdict.
    ModelCheck,
    /// Build-artifact verdict.
    BuildArtifact,
}

/// The snake_case JSON spelling of a verdict kind (docs/06 §2 / → 18 L6).
pub fn kind_name(kind: VerdictKind) -> &'static str {
    match kind {
        VerdictKind::TypeCheck => "type_check",
        VerdictKind::EffectCheck => "effect_check",
        VerdictKind::Ownership => "ownership",
        VerdictKind::ObligationDischarge => "obligation_discharge",
        VerdictKind::ProofGoal => "proof_goal",
        VerdictKind::TestResult => "test_result",
        VerdictKind::ModelCheck => "model_check",
        VerdictKind::BuildArtifact => "build_artifact",
    }
}

/// One store fact: a verdict keyed by its input hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub kind: VerdictKind,
    /// Input hash — the content-address the fact is keyed by (docs/06 §2).
    pub input_hash: String,
    /// Schema version stamped on every record (P2-4).
    pub schema_version: u32,
}

impl Verdict {
    /// Construct a verdict stamped with the current schema version (P2-4:
    /// schema versioning from day one).
    pub fn new(kind: VerdictKind, input_hash: &str) -> Self {
        Self {
            kind,
            input_hash: input_hash.to_string(),
            schema_version: SCHEMA_VERSION,
        }
    }

    /// The content-address key: `{kind}:{input_hash}` — deterministic, so an
    /// edit invalidates only the affected subgraph (docs/06 §2).
    pub fn key(&self) -> String {
        format!("{}:{}", kind_name(self.kind), self.input_hash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdict_kinds_cover_the_base_set() {
        // docs/06 §2: type-check, effect-check, ownership,
        // obligation-discharge, proof-goal, test-result, model-check,
        // build-artifact.
        let kinds = [
            VerdictKind::TypeCheck,
            VerdictKind::EffectCheck,
            VerdictKind::Ownership,
            VerdictKind::ObligationDischarge,
            VerdictKind::ProofGoal,
            VerdictKind::TestResult,
            VerdictKind::ModelCheck,
            VerdictKind::BuildArtifact,
        ];
        assert_eq!(kinds.len(), 8);
        for kind in kinds {
            // JSON kind is snake_case (→ 18 L6).
            assert!(kind_name(kind).chars().all(|c| c.is_lowercase() || c == '_'));
        }
    }

    #[test]
    fn verdicts_are_stamped_with_the_schema_version() {
        let verdict = Verdict::new(VerdictKind::TypeCheck, "abc123");
        assert_eq!(verdict.schema_version, SCHEMA_VERSION);
    }

    #[test]
    fn keys_are_deterministic_content_addresses() {
        let a = Verdict::new(VerdictKind::ObligationDischarge, "hash-a");
        let b = Verdict::new(VerdictKind::ObligationDischarge, "hash-a");
        assert_eq!(a.key(), b.key());
        assert_eq!(a.key(), "obligation_discharge:hash-a");
    }
}
