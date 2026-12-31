// SPDX-License-Identifier: GPL-3.0-or-later

//! # quasi-codegen
//!
//! Code generation: MIR to executable / module artifacts
//! (pipeline stage 5 — docs/06-compiler-architecture.md §1, §4).
//!
//! Backends per the pipeline: native (Clang/LLVM first; own O3-class backend
//! later with the refinement theorem attached), wasm (wasm-ld; small
//! modules — 25–27% smaller than Rust gz), gpu (later: PTX / SPIR-V /
//! StableHLO — Rattle's accelerator matrix).
//!
//! `@derive` expands at compile time into MIR; derived code inherits the
//! source type's invariants and laws (docs/03-language-design.md §7). The
//! backend must **prove meaning preservation** (refinement theorem) before
//! proofs can be claimed to reach the executable (docs/06 §1 trust chain:
//! MIR → machine code is trusted-tested until a refinement proof exists).
//!
//! Pipeline wiring (stage-0 standalone fallback): upstream is quasi-mir —
//! codegen consumes MIR programs (and `@derive` expansions over them). A
//! future real implementation would import `quasi-mir` in Cargo.toml.
//!
//! Stage-0 scaffold — see docs/15-rust-bootstrap.md. Replace with the real
//! implementation; the vocabulary below is the alignment contract.

mod backend;
mod derive;
mod pipeline;

pub use pipeline::MirInput;
pub use backend::{BackendKind, CodeArtifact, backend_name, codegen};
pub use derive::{Derive, Expansion, FfiDirection, derive_expansion};

/// Stage-0 marker: what this crate is, in pipeline vocabulary.
pub fn scaffold() -> &'static str {
    "quasi-codegen: code generation — LLVM native + WASM backends, @derive expansion (pipeline stage 5)"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_marker_shares_the_pipeline_vocabulary() {
        // One vocabulary across the eight crates: `quasi-<name>: <role> —
        // <what it does> (<pipeline position>)`.
        let marker = scaffold();
        assert!(marker.starts_with("quasi-codegen: "), "{marker}");
        assert!(marker.ends_with("(pipeline stage 5)"), "{marker}");
    }
}
