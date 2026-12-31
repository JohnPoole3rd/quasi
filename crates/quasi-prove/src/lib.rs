// SPDX-License-Identifier: GPL-3.0-or-later

//! # quasi-prove
//!
//! Proof engine: obligation generation, Z3-class auto-discharge, and the
//! proof-object IR (pipeline stage 4 — docs/06-compiler-architecture.md §1, §3).
//!
//! Per function the engine generates obligations — pre/postconditions,
//! operator obligations (overflow, div-by-zero, index bounds, cast fit),
//! invariant preservation, trait laws, and for concurrent code
//! no-blocking-while-holding-a-lock + scheduler-termination
//! (docs/04-verification-system.md §3b). Every obligation has a stable
//! identity: a structural hash of the obligation statement plus its
//! dependency set (P0-1) — the invalidation graph re-proves only what
//! changed.
//!
//! SMT solver *answers* are models, not checkable proof terms, so every
//! discharged goal emits a proof object (P1-2): solver config captured
//! inside, re-checkable independently of the solver that produced it
//! (`quasi prove --check`). First-time deep proofs run on the async proof
//! track; a missed reproof gate triggers the logged D7 fallback, not
//! silence.
//!
//! Pipeline wiring (stage-0 standalone fallback): upstream is quasi-mir
//! (obligations are generated over MIR's formal semantics); verdicts are
//! recorded via quasi-store. A future real implementation would import
//! `quasi-mir` and `quasi-store` in Cargo.toml.
//!
//! Stage-0 scaffold — see docs/15-rust-bootstrap.md. Replace with the real
//! implementation; the vocabulary below is the alignment contract.

mod discharge;
mod obligation;
mod pipeline;
mod proof_object;

pub use pipeline::{MirFunctionInput, Verdict, VerdictKind};
pub use discharge::{Discharge, auto_discharge, record};
pub use obligation::{Obligation, ObligationKind, obligations_for, structural_hash};
pub use proof_object::{ProofNode, ProofObject, RecheckVerdict, SolverConfig, recheck};

/// Stage-0 marker: what this crate is, in pipeline vocabulary.
pub fn scaffold() -> &'static str {
    "quasi-prove: proof engine — obligations, Z3 auto-discharge, proof-object IR (pipeline stage 4)"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_marker_shares_the_pipeline_vocabulary() {
        // One vocabulary across the eight crates: `quasi-<name>: <role> —
        // <what it does> (<pipeline position>)`.
        let marker = scaffold();
        assert!(marker.starts_with("quasi-prove: "), "{marker}");
        assert!(marker.ends_with("(pipeline stage 4)"), "{marker}");
    }
}
