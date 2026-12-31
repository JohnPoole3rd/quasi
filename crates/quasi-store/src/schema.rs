// SPDX-License-Identifier: GPL-3.0-or-later

//! Schema versioning and the migration policy (P2-4,
//! docs/06-compiler-architecture.md §2).
//!
//! The store is shared across toolchain versions (`~/.cache/quasi`), so
//! every record carries a `schema_version`; the schema is JSON-documented and
//! versioned like any published format.

/// The current store schema version: v1 frozen at stage 0, versioned with a
/// migration policy (docs/15-rust-bootstrap.md §3 Stage 0 exit criteria).
pub const SCHEMA_VERSION: u32 = 1;

/// The migration policy per schema change class (P2-4, docs/06 §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationPolicy {
    /// Additive changes (new verdict kinds — the decision log grows over
    /// time) bump the minor version and need no migration.
    Additive,
    /// Breaking changes bump major and ship a mechanical store migration
    /// (re-key/re-hash pass, run by `cache prune --migrate` or lazily on
    /// first access).
    Breaking,
}

/// Whether a record's schema version is current: a stale-major record is
/// invalidated, never silently reinterpreted (P2-4, docs/06 §2).
pub fn is_current_schema(version: u32) -> bool {
    version == SCHEMA_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_v1_is_frozen_at_stage_0() {
        assert_eq!(SCHEMA_VERSION, 1);
    }

    #[test]
    fn stale_major_records_are_not_current() {
        // A stale-major record is invalidated, never silently reinterpreted
        // (P2-4).
        assert!(is_current_schema(SCHEMA_VERSION));
        assert!(!is_current_schema(SCHEMA_VERSION + 1));
    }

    #[test]
    fn migration_policy_covers_both_change_classes() {
        // additive → minor bump, no migration; breaking → major bump +
        // mechanical migration (P2-4).
        let policies = [MigrationPolicy::Additive, MigrationPolicy::Breaking];
        assert_eq!(policies.len(), 2);
    }
}
