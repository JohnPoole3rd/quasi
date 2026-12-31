// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline boundary types — stage-0 standalone fallback.
//!
//! The crate has no internal Cargo deps, so the upstream stage is mirrored
//! locally: [`MirInput`] stands in for `quasi_mir::MirProgram` plus the
//! check surface the server serves (upstream: quasi-mir, pipeline stage 3 —
//! its type/effect/ownership checkers, docs/15-rust-bootstrap.md §4). A
//! future real implementation would delete these mirrors and import
//! `quasi-mir` in Cargo.toml instead.

/// Stage-0 mirror of a MIR program shape (upstream: quasi-mir — the
/// mid-level IR and the trust hinge). The server surfaces check results
/// derived from MIR facts; the mirror carries only what the LSP boundary
/// needs until the crates are wired with path deps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MirInput {
    /// Package name carried from MIR.
    pub name: String,
}

/// The checker behind each axis of `quasi check` (mirrors
/// `quasi_mir::Checker`, docs/15-rust-bootstrap.md §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checker {
    Type,
    Effect,
    Ownership,
}

/// Stage-0 mirror of a per-checker report (mirrors `quasi_mir::CheckReport`):
/// verdict + issues that name the fix (docs/04-verification-system.md
/// cross-cutting 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckReport {
    pub checker: Checker,
    pub verdict: &'static str,
    /// Issues, each naming a concrete repair option.
    pub issues: Vec<String>,
}

/// Stage-0 mirror of the MIR check surface the server serves: the three
/// checkers (type / effect / ownership), every checker passing at stage-0.
pub fn check(_program: &MirInput) -> Vec<CheckReport> {
    vec![
        CheckReport { checker: Checker::Type, verdict: "pass", issues: Vec::new() },
        CheckReport { checker: Checker::Effect, verdict: "pass", issues: Vec::new() },
        CheckReport { checker: Checker::Ownership, verdict: "pass", issues: Vec::new() },
    ]
}
