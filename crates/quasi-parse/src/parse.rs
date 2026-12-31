// SPDX-License-Identifier: GPL-3.0-or-later

//! Stage-0 parse entry point.
//!
//! The real parser lands with the stage-0 compiler (docs/15-rust-bootstrap.md
//! §3); the entry point and error vocabulary below are the alignment contract
//! for that work: every refusal names the obligation, the known facts, and
//! 1–3 concrete repair options
//! (docs/04-verification-system.md cross-cutting 4).

use super::ast::Program;

/// A parse refusal that names the fix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// Something was found where canonical syntax expected something else.
    Unexpected { found: String, expected: String },
    /// Input ended mid-declaration.
    Eof { expected: String },
}

impl ParseError {
    /// The concrete repair option (docs/04 cross-cutting 4: failure messages
    /// name the fix, because the reader is usually an agent in a loop).
    pub fn fix(&self) -> String {
        match self {
            ParseError::Unexpected { expected, .. } => format!(
                "expected {expected}; see docs/10-pseudocode.md §2 for the \
                 declaration slot pattern (attributes → keyword → name → \
                 clauses → body)"
            ),
            ParseError::Eof { expected } => format!(
                "input ended before {expected}; finish the declaration \
                 ({expected} ... {{ body }})"
            ),
        }
    }
}

/// Parse Quasi source text into an AST.
///
/// Stage-0 stub: returns an empty [`Program`]. The real grammar work is the
/// stage-0 compiler's first milestone — the parser golden-tests the three
/// reference apps' token/AST shape against `qtc0` (docs/15 §4 porting order).
pub fn parse(_source: &str) -> Result<Program, ParseError> {
    Ok(Program::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage0_parse_returns_a_program() {
        let source = "pub fn page_count(rows: u64) -> u64 { (rows + 24) / 25 }";
        assert!(parse(source).is_ok());
    }

    #[test]
    fn parse_error_names_the_fix() {
        let err = ParseError::Unexpected {
            found: "intent".to_string(),
            expected: "intend { ... }".to_string(),
        };
        // Diagnostics name the fix, not just the problem (docs/04
        // cross-cutting 4).
        assert!(err.fix().contains("intend { ... }"));
        assert!(err.fix().contains("docs/10-pseudocode.md"));
    }

    #[test]
    fn eof_error_names_the_completion() {
        let err = ParseError::Eof {
            expected: "a declaration body".to_string(),
        };
        assert!(err.fix().contains("a declaration body"));
    }
}
