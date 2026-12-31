// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline boundary types — stage-0 standalone fallback.
//!
//! quasi-store is cross-cutting (docs/06-compiler-architecture.md §2): every
//! stage (parse/hir/mir, prove, codegen, lsp) writes and reads verdict facts
//! through it — nothing upstream to mirror; the boundary is the fact record
//! itself ([`super::verdict::Verdict`]), keyed by its content address. A
//! future real implementation keeps the store dependency-free (language-
//! neutral by construction, docs/15-rust-bootstrap.md §6 guardrail).

use super::verdict::{Verdict, VerdictKind};

/// The content-address key a stage records a fact under
/// (`{kind}:{input_hash}` — docs/06-compiler-architecture.md §2): the stage
/// boundary contract, without constructing a full store record.
pub fn fact_key(kind: VerdictKind, input_hash: &str) -> String {
    Verdict::new(kind, input_hash).key()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fact_keys_are_content_addresses() {
        // Every stage records facts under `{kind}:{input_hash}` (docs/06 §2).
        assert_eq!(fact_key(VerdictKind::TypeCheck, "hash-1"), "type_check:hash-1");
    }

    #[test]
    fn fact_keys_match_the_store_record() {
        // The boundary helper and the store record agree on the key.
        let verdict = Verdict::new(VerdictKind::ObligationDischarge, "hash-2");
        assert_eq!(fact_key(verdict.kind, &verdict.input_hash), verdict.key());
    }
}
