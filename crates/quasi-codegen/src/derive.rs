// SPDX-License-Identifier: GPL-3.0-or-later

//! `@derive` metaprogramming (docs/03-language-design.md §7).
//!
//! Compile-time codegen attributes: derived code expands into MIR and
//! inherits the source type's invariants and laws. FFI pair: `@ffi`
//! (inbound — bindings generated from a foreign C-ABI interface) and
//! `@export` (outbound — a function or service published under a stable
//! symbol). FFI boundaries carry an axiom: the foreign contract is taken as
//! given and registered (`quasi axioms`, docs/15-rust-bootstrap.md §5).

/// The `@derive` family (docs/03 §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Derive {
    /// `@derive(std.Json)`.
    Json,
    /// `@derive(Eq)`.
    Eq,
    /// `@derive(Show)`.
    Show,
    /// `@derive(Copy)` — bitwise copy, no ownership event at all
    /// (docs/03 §4).
    Copy,
    /// `@derive(cli.Command)` — CLI surface from one definition.
    CliCommand,
    /// `@derive(http.Api)` — router + client from one service definition,
    /// testable without sockets via `Http.App` + `Call.Loopback`.
    HttpApi,
    /// `@derive(sql.Row)`.
    SqlRow,
}

/// FFI direction (docs/03 §7, docs/15-rust-bootstrap.md §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FfiDirection {
    /// `@ffi` — bindings generated from a foreign C-ABI interface.
    Inbound,
    /// `@export` — a function or service published under a stable symbol.
    Outbound,
}

/// What a derive expands to: derived code inherits the source type's
/// invariants and laws (docs/03 §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Expansion {
    /// Derived code carries the source type's invariants.
    pub inherits_invariants: bool,
    /// Derived code carries the source type's laws.
    pub inherits_laws: bool,
}

/// Expand a derive at compile time.
///
/// Stage-0: every derive inherits the source type's invariants and laws; the
/// real expansion lands with the derivation pipeline
/// (docs/19-derivation-pipeline.md).
pub fn derive_expansion(_derive: Derive) -> Expansion {
    Expansion {
        inherits_invariants: true,
        inherits_laws: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_family_matches_the_spec() {
        // docs/03 §7: Json, Eq, Show, Copy, cli.Command, http.Api, sql.Row.
        let derives = [
            Derive::Json,
            Derive::Eq,
            Derive::Show,
            Derive::Copy,
            Derive::CliCommand,
            Derive::HttpApi,
            Derive::SqlRow,
        ];
        assert_eq!(derives.len(), 7);
    }

    #[test]
    fn ffi_pair_is_two_directional() {
        // @ffi inbound, @export outbound (docs/03 §7).
        assert_ne!(FfiDirection::Inbound, FfiDirection::Outbound);
    }

    #[test]
    fn derives_inherit_invariants_and_laws() {
        // docs/03 §7: derived code inherits the source type's invariants
        // and laws.
        for derive in [Derive::Json, Derive::HttpApi, Derive::SqlRow] {
            let expansion = derive_expansion(derive);
            assert!(expansion.inherits_invariants);
            assert!(expansion.inherits_laws);
        }
    }
}
