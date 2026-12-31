// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline boundary types — stage-0 standalone fallback.
//!
//! The crate has no internal Cargo deps, so the upstream stage is mirrored
//! locally: [`MirInput`] stands in for `quasi_mir::MirProgram` (quasi-mir,
//! pipeline stage 3) — codegen consumes MIR programs. A future real
//! implementation would delete this mirror and import `quasi-mir` in
//! Cargo.toml instead.

/// Stage-0 mirror of a MIR program shape (upstream: quasi-mir — formal
/// semantics, the trust hinge). The real backends consume the full MIR
/// program; the mirror carries only what the codegen boundary needs until
/// the crates are wired with path deps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MirInput {
    /// Package name carried from MIR.
    pub name: String,
}
