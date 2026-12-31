// SPDX-License-Identifier: GPL-3.0-or-later

//! # quasi-lsp
//!
//! Language server: the editor-protocol surface
//! (integration group — docs/06-compiler-architecture.md §6).
//!
//! Stage-0: a server speaking the same JSON protocol the Quasi-written LSP
//! will speak later; the editor matrix from day one: VS Code, Zed, Neovim,
//! Sublime (docs/15-rust-bootstrap.md §4). What the editor surfaces:
//! diagnostics, open goals, contract deltas, grade mix
//! (docs/04-verification-system.md cross-cutting; docs/06 §3 open-goal
//! printing).
//!
//! Pipeline wiring (stage-0 standalone fallback): upstream is quasi-mir —
//! diagnostics, open goals, and contract deltas are derived from MIR facts.
//! A future real implementation would import `quasi-mir` in Cargo.toml.
//!
//! Stage-0 scaffold — see docs/15-rust-bootstrap.md. Replace with the real
//! implementation; the vocabulary below is the alignment contract.

mod pipeline;
mod protocol;
mod server;

pub use pipeline::{CheckReport, Checker, MirInput, check};
pub use protocol::{PROTOCOL_VERSION, Envelope, envelope};
pub use server::{Editor, Feature, Server};

/// Stage-0 marker: what this crate is, in pipeline vocabulary.
pub fn scaffold() -> &'static str {
    "quasi-lsp: language server — editor-protocol surface (integration group)"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_marker_shares_the_pipeline_vocabulary() {
        // One vocabulary across the eight crates: `quasi-<name>: <role> —
        // <what it does> (<pipeline position>)`.
        let marker = scaffold();
        assert!(marker.starts_with("quasi-lsp: "), "{marker}");
        assert!(marker.ends_with("(integration group)"), "{marker}");
    }
}
