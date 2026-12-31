// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline boundary types — stage-0 standalone fallback.
//!
//! quasi-parse is the first pipeline stage (docs/06-compiler-architecture.md
//! §1): the input boundary is source text and the output boundary is
//! [`Program`] — nothing upstream to mirror. Downstream, quasi-hir mirrors
//! the program shape (AST → HIR lowering); a future real implementation
//! would delete that mirror and import `quasi-parse` in Cargo.toml instead.

use super::ast::Program;
use super::parse::{ParseError, parse};

/// The stage-0 source boundary: package name + Quasi source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceInput {
    /// Package name from the source header (the `package.quasi` skeleton,
    /// docs/10-pseudocode.md §1).
    pub package: String,
    /// The Quasi source text (regular syntax, docs/03-language-design.md §8).
    pub source: String,
}

impl SourceInput {
    /// Parse the source text into a [`Program`], stamping the package name.
    pub fn parse(&self) -> Result<Program, ParseError> {
        let mut program = parse(&self.source)?;
        program.name = self.package.clone();
        Ok(program)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_boundary_stamps_the_package_name() {
        // The boundary preserves the package name from the source header
        // (docs/10 §1 skeleton); the name flows down the pipeline.
        let input = SourceInput {
            package: "paginate".to_string(),
            source: "pub fn page_count(rows: u64) -> u64 { (rows + 24) / 25 }".to_string(),
        };
        let program = input.parse().expect("stage-0 parse accepts the source");
        assert_eq!(program.name, "paginate");
    }
}
