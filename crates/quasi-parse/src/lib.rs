//! # quasi-parse
//!
//! Parser: Quasi source text to AST — pipeline stage 1
//! (docs/06-compiler-architecture.md §1).
//!
//! The surface it parses is the canonical form frozen in
//! docs/03-language-design.md §8 and docs/10-pseudocode.md §2: regular syntax
//! (one statement per line; `//` and `///` comments only, no `/* */`),
//! attributes always precede the declaration keyword, `intend` as the single
//! goal-declaration keyword, and zoned `fn` clauses (→ [`ast::ClauseZone`]).
//!
//! Dialects are a parse-level concern: `quick`, `contracted`, `proved`
//! (docs/03 §9) — dialects call each other freely; upgrade is per function.
//!
//! Pipeline wiring (stage-0 standalone fallback): quasi-parse is the first
//! stage — nothing upstream. A future real implementation would be imported
//! by quasi-hir (AST → HIR lowering).
//!
//! Stage-0 scaffold — see docs/15-rust-bootstrap.md. Replace with the real
//! implementation; the vocabulary below is the alignment contract.

mod ast;
mod parse;
mod token;

pub use ast::{CLAUSES, Clause, ClauseZone, Dialect, Item, ItemKind, Program, Visibility};
pub use parse::{ParseError, parse};
pub use token::{
    Token, TokenKind, CLAUSE_KEYWORDS, DECLARATION_KEYWORDS, SYNTAX_KEYWORDS, is_keyword,
};

/// Stage-0 marker: what this crate is, in pipeline vocabulary.
pub fn scaffold() -> &'static str {
    "quasi-parse: parser — Quasi source text to AST (pipeline stage 1)"
}