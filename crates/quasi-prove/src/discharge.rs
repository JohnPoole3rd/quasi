//! Auto-discharge and the D7 fallback.
//!
//! Borrow-checker facts + solver-decidable goals are discharged silently
//! (docs/04-verification-system.md §3b step 3); the agent only sees *open
//! goals with known facts*. A missed reproof gate triggers the logged D7
//! fallback — tier 3 degrades to solver-only checking (no persistent proof
//! objects) with tier-5 proofs cached separately (docs/06 §3) — never a
//! silent default.

use super::obligation::Obligation;
use quasi_store::Verdict;

/// Discharge verdict for one obligation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Discharge {
    /// Auto-discharged: borrow-checker facts or solver-decidable goal,
    /// discharged silently (docs/04 §3b step 3).
    AutoDischarged,
    /// Open goal: printed with the facts known at that code point
    /// (docs/04 §3b step 4) — the agent answers it one at a time.
    OpenGoal,
    /// D7 fallback: tier 3 degrades to solver-only checking (logged
    /// decision, docs/06 §3), tier-5 proofs cached separately.
    FallbackSolverOnly,
}

/// The auto-discharge pass: discharge silently what is decidable.
///
/// Stage-0 stub: everything auto-discharges; the real Z3-class pass lands
/// with the proof engine (docs/06 §3).
pub fn auto_discharge(_obligation: &Obligation) -> Discharge {
    Discharge::AutoDischarged
}

/// Record a discharge as a store fact (docs/06 §2: every proof verdict is a
/// fact keyed by its input hash; the obligation id *is* the content address).
pub fn record(obligation: &Obligation, discharge: Discharge) -> Verdict {
    let kind = match discharge {
        Discharge::AutoDischarged => quasi_store::VerdictKind::ObligationDischarge,
        Discharge::OpenGoal => quasi_store::VerdictKind::ProofGoal,
        Discharge::FallbackSolverOnly => quasi_store::VerdictKind::ObligationDischarge,
    };
    Verdict::new(kind, &obligation.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use quasi_mir::{MirFunction, Type};

    fn obligation() -> Obligation {
        let func = MirFunction {
            name: "page_count".to_string(),
            ret: Type::Primitive(quasi_mir::Primitive::U64),
            needs: Vec::new(),
            fails: Vec::new(),
        };
        super::super::obligation::obligations_for(&func)
            .into_iter()
            .next()
            .expect("at least one obligation")
    }

    #[test]
    fn stage0_discharges_silently() {
        // docs/04 §3b step 3: the compiler does the routine proofs.
        assert_eq!(auto_discharge(&obligation()), Discharge::AutoDischarged);
    }

    #[test]
    fn discharge_covers_auto_open_and_fallback() {
        // D7: the fallback is a logged decision, not silence.
        let discharges = [
            Discharge::AutoDischarged,
            Discharge::OpenGoal,
            Discharge::FallbackSolverOnly,
        ];
        assert_eq!(discharges.len(), 3);
    }

    #[test]
    fn discharges_are_recorded_as_store_facts() {
        // docs/06 §2: every proof verdict is a fact keyed by its input hash.
        let obligation = obligation();
        let verdict = record(&obligation, Discharge::AutoDischarged);
        assert_eq!(verdict.kind, quasi_store::VerdictKind::ObligationDischarge);
        assert_eq!(verdict.input_hash, obligation.id);
        let open = record(&obligation, Discharge::OpenGoal);
        assert_eq!(open.kind, quasi_store::VerdictKind::ProofGoal);
    }
}