// SPDX-License-Identifier: GPL-3.0-or-later

//! Token vocabulary for the Quasi surface.
//!
//! Canonical keywords are those frozen in docs/03-language-design.md §8 and
//! docs/10-pseudocode.md §2 — every syntax decision is an eval hypothesis
//! (docs/05-agent-workflow.md): the compiler may reject an unwanted form,
//! warn-and-normalize, or accept.

/// Lexical token kinds for the stage-0 parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// A canonical keyword (see [`DECLARATION_KEYWORDS`], [`CLAUSE_KEYWORDS`],
    /// [`SYNTAX_KEYWORDS`]).
    Keyword,
    /// An identifier: Unicode letters, digits, and `_`; may not start with a
    /// digit (docs/03-language-design.md §2, text & i18n).
    Identifier,
    /// A literal: integer, float, char, string, duration, size (docs/10 §3).
    Literal,
    /// Punctuation: braces, parens, dots, operators.
    Punctuation,
    /// End of file.
    Eof,
}

/// Canonical declaration keywords (docs/10-pseudocode.md §2 item kinds,
/// including the consolidation kinds of → 18 L3).
pub const DECLARATION_KEYWORDS: &[&str] = &[
    "fn", "struct", "enum", "trait", "impl", "type", "const", "axiom", "service", "test", "model",
    "layer", "macro", "policy", "embed", "refactor", "resource", "schedule", "env", "plugin",
    "tenant", "boundary",
];

/// Canonical `fn` clause keywords — the zoned clause set
/// (docs/03-language-design.md §10a).
pub const CLAUSE_KEYWORDS: &[&str] = &[
    "intend", "requires", "ensures", "schedule", "cache", "task", "needs", "fails", "on_fail",
];

/// Statement / syntax keywords (docs/03-language-design.md §8 syntax rules).
pub const SYNTAX_KEYWORDS: &[&str] = &[
    "let", "mut", "pub", "priv", "use", "ghost", "where", "laws", "defer", "errdefer", "unsafe",
    "race", "parallel", "fork", "timeout", "for", "in", "if", "else", "match", "is", "assert",
    "return",
];

/// Every canonical keyword in the language.
pub fn keywords() -> Vec<&'static str> {
    DECLARATION_KEYWORDS
        .iter()
        .chain(CLAUSE_KEYWORDS.iter())
        .chain(SYNTAX_KEYWORDS.iter())
        .copied()
        .collect()
}

/// Whether `text` is a canonical keyword.
pub fn is_keyword(text: &str) -> bool {
    keywords().iter().any(|keyword| *keyword == text)
}

/// One lexical token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub text: String,
    /// 1-based line, so diagnostics can name the fix
    /// (docs/04-verification-system.md cross-cutting 4).
    pub line: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_vocabulary_is_canonical() {
        assert!(is_keyword("intend"));
        assert!(is_keyword("fn"));
        assert!(is_keyword("on_fail"));
        // The eval harness rejects non-canonical spellings: `intent` as a
        // separate keyword is abolished; `intend` is the single goal keyword
        // (docs/03 §8).
        assert!(!is_keyword("intent"));
        assert!(!is_keyword("function"));
    }

    #[test]
    fn declaration_keywords_are_identifier_safe() {
        for keyword in DECLARATION_KEYWORDS {
            assert!(keyword
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_'));
        }
    }

    #[test]
    fn clause_keywords_match_the_zoned_clause_set() {
        // Every zoned clause (docs/03 §10a) has exactly one canonical
        // keyword spelling in the clause set.
        for clause in crate::ast::CLAUSES {
            assert!(
                CLAUSE_KEYWORDS.contains(&clause.keyword()),
                "clause {:?} keyword {} missing from the clause set",
                clause,
                clause.keyword()
            );
        }
    }
}
