// SPDX-License-Identifier: GPL-3.0-or-later

//! Obligations: the unit the proof engine reasons over.
//!
//! Generation + identity per docs/06-compiler-architecture.md §3 and
//! docs/04-verification-system.md §3b.

use super::pipeline::MirFunctionInput;

/// Canonical obligation kinds (docs/04 §3b step 2, docs/06 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObligationKind {
    /// Caller-side: `requires { ... }`.
    Precondition,
    /// Callee-side: `ensures { ... }`; never runs.
    Postcondition,
    /// No overflow (operator obligation).
    OperatorOverflow,
    /// Nonzero divisor (operator obligation).
    DivByZero,
    /// In-range indices (operator obligation).
    IndexBounds,
    /// Fitting casts, incl. float→int: not NaN, in target range, fraction
    /// dropped (docs/03 §5).
    CastFit,
    /// Ghost-invariant / refinement-predicate preservation — every mutating
    /// path re-establishes ghost invariants (docs/03 §2/§4).
    InvariantPreservation,
    /// Trait-law satisfaction (docs/03 §2 traits with laws).
    LawSatisfaction,
    /// No blocking service calls while holding a lock (docs/03 §6,
    /// docs/06 §3) — lock levels alone don't prove deadlock freedom.
    NoBlockingWhileHoldingLock,
    /// Scheduler termination relative to the `std.tasks.Tasks.Deterministic`
    /// contract (docs/03 §6/§9).
    SchedulerTermination,
}

/// One obligation: statement + dependency set, keyed by structural hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Obligation {
    /// Stable identity: structural hash of statement + dependency set (P0-1).
    pub id: String,
    pub kind: ObligationKind,
    /// The obligation statement, in the spec language (Layer S,
    /// docs/04-verification-system.md §3a).
    pub statement: String,
    /// Dependency-set entries: MIR subgraph nodes, cited spec text, solver
    /// version + config (docs/04 §3b step 5).
    pub deps: Vec<String>,
}

/// Structural hash of an obligation statement + dependency set (P0-1):
/// cache keys include solver version/config, so a toolchain or solver
/// upgrade re-proves rather than reuses stale verdicts (docs/04 §3b step 5).
pub fn structural_hash(statement: &str, deps: &[String]) -> String {
    // Stage-0: deterministic join; the real hash lands with the obligation
    // cache (content-addressed facts, docs/06 §2).
    format!("{statement}|{}", deps.join(","))
}

/// Generate the canonical obligation set for one MIR function
/// ([`MirFunctionInput`], the stage-0 standalone mirror of
/// `quasi_mir::MirFunction`).
///
/// Stage-0: emits the six canonical per-function kinds — pre/postconditions
/// and the four operator obligations (docs/04 §3b step 2). The remaining
/// families (InvariantPreservation, LawSatisfaction,
/// NoBlockingWhileHoldingLock, SchedulerTermination) enter the same pipeline
/// step when the function's effects/derives call for them (docs/06 §3).
pub fn obligations_for(func: &MirFunctionInput) -> Vec<Obligation> {
    let kinds = [
        ObligationKind::Precondition,
        ObligationKind::Postcondition,
        ObligationKind::OperatorOverflow,
        ObligationKind::DivByZero,
        ObligationKind::IndexBounds,
        ObligationKind::CastFit,
    ];
    kinds
        .into_iter()
        .map(|kind| {
            let statement = format!("{kind:?} for {}", func.name);
            let deps = vec![func.name.clone()];
            let id = structural_hash(&statement, &deps);
            Obligation {
                id,
                kind,
                statement,
                deps,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::pipeline::MirFunctionInput;
    use super::*;

    fn sample() -> MirFunctionInput {
        MirFunctionInput {
            name: "page_count".to_string(),
            needs: Vec::new(),
            fails: Vec::new(),
        }
    }

    #[test]
    fn canonical_set_covers_pre_post_and_operators() {
        // docs/04 §3b step 2: preconditions (caller side), postconditions
        // (callee side), operator obligations (overflow/div/index/cast).
        let obligations = obligations_for(&sample());
        assert_eq!(obligations.len(), 6);
        let kinds: Vec<ObligationKind> = obligations.iter().map(|o| o.kind).collect();
        assert!(kinds.contains(&ObligationKind::Precondition));
        assert!(kinds.contains(&ObligationKind::Postcondition));
        assert!(kinds.contains(&ObligationKind::OperatorOverflow));
        assert!(kinds.contains(&ObligationKind::DivByZero));
        assert!(kinds.contains(&ObligationKind::IndexBounds));
        assert!(kinds.contains(&ObligationKind::CastFit));
    }

    #[test]
    fn obligation_id_is_a_structural_hash() {
        // P0-1: stable identity = structural hash of statement + dependency
        // set; the same statement + deps always produce the same id.
        let deps = vec!["page_count".to_string()];
        let id = structural_hash("ensures { result * 25 >= rows }", &deps);
        assert_eq!(id, structural_hash("ensures { result * 25 >= rows }", &deps));
        assert_ne!(id, structural_hash("ensures { result * 25 > rows }", &deps));
    }

    #[test]
    fn concurrency_families_exist() {
        // docs/06 §3: no-blocking-while-holding-a-lock + scheduler-termination
        // obligations for concurrent code.
        let kinds = [
            ObligationKind::NoBlockingWhileHoldingLock,
            ObligationKind::SchedulerTermination,
        ];
        assert_eq!(kinds.len(), 2);
    }
}
