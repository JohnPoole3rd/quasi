// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline boundary types — stage-0 standalone fallback.
//!
//! The crate has no internal Cargo deps, so the upstream stage is mirrored
//! locally: [`HirInput`] stands in for `quasi_hir::HirProgram` (quasi-hir,
//! pipeline stage 2). A future real implementation would delete this mirror
//! and import `quasi-hir` in Cargo.toml instead.

/// Stage-0 mirror of the HIR program shape (upstream: quasi-hir — the
/// name-resolved, effects-and-ownership-carrying IR). The real MIR lowering
/// consumes effects, ownership facts, and signatures; the mirror carries
/// only what the boundary needs until the crates are wired with path deps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HirInput {
    /// Package name carried from HIR.
    pub name: String,
}
