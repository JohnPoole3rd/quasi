// SPDX-License-Identifier: GPL-3.0-or-later

//! # quasi-mir
//!
//! Mid-level IR: the formal-semantics layer — pipeline stage 3, the
//! contract/proof substrate and the **trust hinge** of the compiler
//! (docs/06-compiler-architecture.md §1).
//!
//! Contracts become proof obligations *over MIR's formal semantics*, so the
//! spec→code guarantee is stated at a stable, documented layer. The MIR node
//! set is normative (docs/15-rust-bootstrap.md §6 decision ledger); the front
//! end (source→MIR) is trusted and tested — including its ownership facts
//! (VER-12).
//!
//! The `quasi check` verb maps to MIR's three checkers — type, effect,
//! ownership (docs/15-rust-bootstrap.md §4 CLI verb mapping).
//!
//! Pipeline wiring (stage-0 standalone fallback): upstream is quasi-hir
//! (effects + ownership facts lowered to MIR); downstream are quasi-prove
//! (obligations over MIR semantics), quasi-codegen (MIR → artifacts), and
//! quasi-lsp (MIR facts → editor surface). A future real implementation
//! would import `quasi-hir` in Cargo.toml.
//!
//! Stage-0 scaffold — see docs/15-rust-bootstrap.md. Replace with the real
//! implementation; the vocabulary below is the alignment contract.

mod check;
mod mir;
mod pipeline;

pub use pipeline::HirInput;
pub use check::{CheckReport, Checker, Verdict, check};
pub use mir::{MirFunction, MirProgram, Primitive, Refinement, Type, lower};

/// Stage-0 marker: what this crate is, in pipeline vocabulary.
pub fn scaffold() -> &'static str {
    "quasi-mir: mid-level IR — formal semantics, the trust hinge (pipeline stage 3)"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_marker_shares_the_pipeline_vocabulary() {
        // One vocabulary across the eight crates: `quasi-<name>: <role> —
        // <what it does> (<pipeline position>)`.
        let marker = scaffold();
        assert!(marker.starts_with("quasi-mir: "), "{marker}");
        assert!(marker.ends_with("(pipeline stage 3)"), "{marker}");
    }
}
