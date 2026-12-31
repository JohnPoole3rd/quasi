// SPDX-License-Identifier: GPL-3.0-or-later

//! # quasi-store
//!
//! Incremental store: content-addressed verdict facts — the memory of the
//! incremental pipeline (cross-cutting — docs/06-compiler-architecture.md §2).
//!
//! Every check, test, proof, and build verdict is a fact keyed by its input
//! hash; edits invalidate only the affected subgraph (invalidation graph).
//! Schema versioning from day one (P2-4): the store is shared across
//! toolchain versions (`~/.cache/quasi`), so every record carries a
//! `schema_version`; the schema is JSON-documented and versioned like any
//! published format. Migration policy: additive changes bump the minor
//! version and need no migration; breaking changes bump major and ship a
//! mechanical store migration — a stale-major record is invalidated, never
//! silently reinterpreted.
//!
//! The store stays language-neutral by construction (plain data, not Rust
//! types — docs/15-rust-bootstrap.md §6 guardrail), so self-hosting is never
//! blocked by the host.
//!
//! Pipeline wiring (stage-0 standalone fallback): quasi-store is
//! language-neutral and standalone — every stage (parse/hir/mir, prove,
//! codegen, lsp) writes and reads verdict facts through it. A future real
//! implementation needs no internal crate deps.
//!
//! Stage-0 scaffold — see docs/15-rust-bootstrap.md. Replace with the real
//! implementation; the vocabulary below is the alignment contract.

mod pipeline;
mod schema;
mod store;
mod verdict;

pub use pipeline::fact_key;
pub use schema::{MigrationPolicy, SCHEMA_VERSION, is_current_schema};
pub use store::Store;
pub use verdict::{Verdict, VerdictKind, kind_name};

/// Stage-0 marker: what this crate is, in pipeline vocabulary.
pub fn scaffold() -> &'static str {
    "quasi-store: incremental store — content-addressed verdict facts (cross-cutting)"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_marker_shares_the_pipeline_vocabulary() {
        // One vocabulary across the eight crates: `quasi-<name>: <role> —
        // <what it does> (<pipeline position>)`.
        let marker = scaffold();
        assert!(marker.starts_with("quasi-store: "), "{marker}");
        assert!(marker.ends_with("(cross-cutting)"), "{marker}");
    }
}
