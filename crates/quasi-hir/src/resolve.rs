// SPDX-License-Identifier: GPL-3.0-or-later

//! Name resolution: the HIR lowering boundary.
//!
//! `lower` turns a parsed program ([`super::pipeline::ParsedProgram`], the
//! stage-0 mirror of `quasi_parse::ast::Program`) into name-resolved HIR;
//! `resolve` reports what could not be resolved. Diagnostics name the
//! fix (docs/04-verification-system.md cross-cutting 4), because the reader
//! is usually an agent in a loop.

use super::hir::HirProgram;
use super::pipeline::ParsedProgram;

/// A resolution diagnostic that names the fix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    /// The concrete repair option — diagnostics name the fix, never just the
    /// problem (docs/04 cross-cutting 4).
    pub fix: String,
}

/// Lower a parsed program into name-resolved HIR.
///
/// Stage-0 stub: returns an HIR program carrying only the package name. The
/// real lowering lands with the stage-0 compiler; the Stage-2 equivalence
/// criterion is that both compilers emit the *same* MIR (incl. ownership
/// facts and obligation inputs) for the reference apps (docs/15 §4 porting
/// order).
pub fn lower(program: &ParsedProgram) -> HirProgram {
    HirProgram {
        name: program.name.clone(),
        items: Vec::new(),
    }
}

/// Resolve names in a HIR program; returns diagnostics for anything that
/// could not be resolved.
///
/// Stage-0 stub: no diagnostics (everything resolves); the real resolver
/// lands with the stage-0 compiler.
pub fn resolve(_program: &mut HirProgram) -> Vec<Diagnostic> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lower_produces_a_hir_program() {
        // The package name flows from the parse stage down the pipeline
        // (quasi-parse, pipeline stage 1 → HIR).
        let program = ParsedProgram {
            name: "paginate".to_string(),
        };
        let hir = lower(&program);
        assert!(hir.items.is_empty());
        assert_eq!(hir.name, "paginate");
    }

    #[test]
    fn resolve_reports_nothing_when_names_resolve() {
        let mut hir = HirProgram::default();
        let diagnostics = resolve(&mut hir);
        assert!(diagnostics.is_empty());
    }

    #[test]
    fn diagnostics_carry_a_fix() {
        // Every diagnostic names a concrete repair option (docs/04
        // cross-cutting 4).
        let diagnostic = Diagnostic {
            message: "unresolved service 'Fs'".to_string(),
            fix: "declare it in needs { std.sys.Fs }".to_string(),
        };
        assert!(!diagnostic.fix.is_empty());
    }
}
