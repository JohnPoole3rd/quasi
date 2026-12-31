// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline boundary types — stage-0 standalone fallback.
//!
//! The crate has no internal Cargo deps, so the upstream stages are mirrored
//! locally:
//! - [`MirFunctionInput`] stands in for `quasi_mir::MirFunction` (quasi-mir,
//!   pipeline stage 3) — obligations are generated over MIR functions;
//! - [`Verdict`] / [`VerdictKind`] stand in for quasi-store's fact record —
//!   discharges are recorded as content-addressed store facts.
//!
//! A future real implementation would delete these mirrors and import
//! `quasi-mir` and `quasi-store` in Cargo.toml instead.

/// Stage-0 mirror of a MIR function shape (upstream: quasi-mir — formal
/// semantics, the trust hinge). The real obligation generator consumes the
/// full MIR function (ret type, effects); the mirror carries only what the
/// boundary needs until the crates are wired with path deps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MirFunctionInput {
    pub name: String,
    /// `needs { services }` carried from HIR (docs/03 §3).
    pub needs: Vec<String>,
    /// `fails { errors }` carried from HIR.
    pub fails: Vec<String>,
}

/// Stage-0 mirror of a store verdict kind (upstream: quasi-store —
/// content-addressed verdict facts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictKind {
    ObligationDischarge,
    ProofGoal,
}

/// Stage-0 mirror of a store verdict: fact keyed by its input hash
/// (docs/06-compiler-architecture.md §2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub kind: VerdictKind,
    /// The obligation id *is* the content address (docs/06 §2).
    pub input_hash: String,
}

impl Verdict {
    /// Record a verdict as a store fact keyed by its input hash.
    pub fn new(kind: VerdictKind, input_hash: &str) -> Self {
        Self {
            kind,
            input_hash: input_hash.to_string(),
        }
    }
}
