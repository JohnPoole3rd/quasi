// SPDX-License-Identifier: GPL-3.0-or-later

//! The store: content-addressed verdict storage
//! (docs/06-compiler-architecture.md §2).
//!
//! Every check, test, proof, and build verdict is a fact keyed by its input
//! hash; edits invalidate only the affected subgraph (invalidation graph).
//! The cache lives outside projects (`~/.cache/quasi`), is prunable, and is
//! branch-aware (`--store-branch`).
//!
//! Stage-0 skeleton: an in-memory store. The real on-disk schema (JSON,
//! versioned) lands with the stage-0 compiler; the store schema and proof IR
//! stay plain data — host-independent by construction
//! (docs/15-rust-bootstrap.md §6 guardrail).

use std::collections::HashMap;

use super::verdict::Verdict;

/// An incremental verdict store.
#[derive(Debug, Clone, Default)]
pub struct Store {
    verdicts: HashMap<String, Verdict>,
}

impl Store {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a verdict, content-addressed by its key
    /// (`{kind}:{input_hash}` — docs/06 §2). Returns the key.
    pub fn insert(&mut self, verdict: Verdict) -> String {
        let key = verdict.key();
        self.verdicts.insert(key.clone(), verdict);
        key
    }

    /// Look up a fact by its content-address key.
    pub fn get(&self, key: &str) -> Option<&Verdict> {
        self.verdicts.get(key)
    }

    /// Number of stored facts.
    pub fn len(&self) -> usize {
        self.verdicts.len()
    }

    /// Whether the store holds no facts.
    pub fn is_empty(&self) -> bool {
        self.verdicts.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verdict::{Verdict, VerdictKind};

    #[test]
    fn insert_is_content_addressed() {
        // Every verdict is a fact keyed by its input hash (docs/06 §2).
        let mut store = Store::new();
        let key = store.insert(Verdict::new(VerdictKind::TypeCheck, "hash-1"));
        assert_eq!(key, "type_check:hash-1");
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn round_trip_preserves_the_fact() {
        let mut store = Store::new();
        store.insert(Verdict::new(VerdictKind::ModelCheck, "hash-2"));
        let verdict = store.get("model_check:hash-2").expect("fact stored");
        assert_eq!(verdict.kind, VerdictKind::ModelCheck);
        assert_eq!(verdict.schema_version, crate::schema::SCHEMA_VERSION);
    }

    #[test]
    fn re_inserting_the_same_key_is_idempotent() {
        // Same input hash → same key → one fact, not two.
        let mut store = Store::new();
        store.insert(Verdict::new(VerdictKind::TestResult, "hash-3"));
        store.insert(Verdict::new(VerdictKind::TestResult, "hash-3"));
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn new_store_is_empty() {
        let store = Store::new();
        assert!(store.is_empty());
    }
}
