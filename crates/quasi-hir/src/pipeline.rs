// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline boundary types — stage-0 standalone fallback.
//!
//! The crate has no internal Cargo deps, so the upstream stage is mirrored
//! locally: [`ParsedProgram`] stands in for `quasi_parse::ast::Program`
//! (quasi-parse, pipeline stage 1). A future real implementation would
//! delete this mirror and import `quasi-parse` in Cargo.toml instead — the
//! field set below is the contract the lowering consumes.

/// Stage-0 mirror of the parse stage's program shape (upstream:
/// quasi-parse — Quasi source text to AST). The real lowering consumes the
/// full AST; the mirror carries only what the HIR boundary needs until the
/// crates are wired with path deps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedProgram {
    /// Package name from the parsed source.
    pub name: String,
}
