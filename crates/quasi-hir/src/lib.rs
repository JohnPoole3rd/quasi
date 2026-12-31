// SPDX-License-Identifier: GPL-3.0-or-later

//! # quasi-hir
//!
//! High-level IR: the semantic, name-resolved intermediate representation —
//! pipeline stage 2 (docs/06-compiler-architecture.md §1: source → parser →
//! HIR → MIR).
//!
//! HIR carries the two fact families the spec makes load-bearing:
//! - **effects** — `needs` / `fails` / `provide` service declarations
//!   (docs/03-language-design.md §3): services are capabilities, swappable
//!   at compile time; a fake must satisfy the same `requires`/`ensures` as
//!   the real service;
//! - **ownership facts** — linear-by-default ownership with call-site modes
//!   (docs/03 §4): shared / exclusive / transfer, scope-anchored borrows, no
//!   lifetime syntax anywhere.
//!
//! The HIR borrow/move analysis feeding MIR is *assumed sound* (VER-12,
//! docs/06 §1 trust chain): proofs over MIR inherit that assumption until
//! the ownership checker itself is independently verified — the assumption is
//! registered in the threat model, not hidden.
//!
//! Pipeline wiring (stage-0 standalone fallback): upstream is quasi-parse
//! (AST → HIR lowering); downstream is quasi-mir (HIR → MIR). A future real
//! implementation would import `quasi-parse` in Cargo.toml.
//!
//! Stage-0 scaffold — see docs/15-rust-bootstrap.md. Replace with the real
//! implementation; the vocabulary below is the alignment contract.

mod hir;
mod pipeline;
mod resolve;

pub use pipeline::ParsedProgram;
pub use hir::{
    CallSiteMode, Effects, ErrorRef, HirEnum, HirFn, HirField, HirItem, HirProgram, HirStruct,
    HirTrait, HirType, ServiceRef,
};
pub use resolve::{Diagnostic, lower, resolve};

/// Stage-0 marker: what this crate is, in pipeline vocabulary.
pub fn scaffold() -> &'static str {
    "quasi-hir: high-level IR — name-resolved effects + ownership facts (pipeline stage 2)"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_marker_shares_the_pipeline_vocabulary() {
        // One vocabulary across the eight crates: `quasi-<name>: <role> —
        // <what it does> (<pipeline position>)`.
        let marker = scaffold();
        assert!(marker.starts_with("quasi-hir: "), "{marker}");
        assert!(marker.ends_with("(pipeline stage 2)"), "{marker}");
    }
}
