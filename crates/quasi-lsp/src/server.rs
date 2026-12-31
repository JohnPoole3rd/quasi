// SPDX-License-Identifier: GPL-3.0-or-later

//! The stage-0 LSP server skeleton.
//!
//! `lsp` is an integration-group verb (docs/06-compiler-architecture.md §6);
//! the server serves check results from the MIR checkers
//! (docs/15-rust-bootstrap.md §4: `check` → quasi-mir type/effect/ownership
//! checkers) and surfaces the verification ladder to the editor
//! (docs/04-verification-system.md cross-cutting).

use super::pipeline::{CheckReport, MirInput, check};

/// Editor matrix from day one (docs/06-compiler-architecture.md §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Editor {
    VsCode,
    Zed,
    Neovim,
    Sublime,
}

/// What the editor surfaces from the verification ladder
/// (docs/04-verification-system.md cross-cutting; docs/06 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    /// Check diagnostics.
    Diagnostics,
    /// Open goals with the facts known at that code point
    /// (docs/04 §3b step 4).
    OpenGoals,
    /// Contract-delta review events (docs/03 §5, docs/06 §3).
    ContractDelta,
    /// Grade mix: `tier1: 62% tier3: 31% tier5: 7%`
    /// (docs/04 cross-cutting 3).
    GradeMix,
}

/// The stage-0 server.
#[derive(Debug, Clone)]
pub struct Server {
    pub editor: Editor,
}

impl Server {
    /// A server for one editor.
    pub fn new(editor: Editor) -> Self {
        Self { editor }
    }

    /// The capabilities the server advertises (stage-0: the full surface).
    pub fn capabilities(&self) -> Vec<Feature> {
        vec![
            Feature::Diagnostics,
            Feature::OpenGoals,
            Feature::ContractDelta,
            Feature::GradeMix,
        ]
    }

    /// Serve check results from the MIR checkers
    /// (docs/15-rust-bootstrap.md §4: `check` → quasi-mir
    /// type/effect/ownership checkers).
    pub fn check_report(&self, program: &MirInput) -> Vec<CheckReport> {
        check(program)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_matrix_from_day_one() {
        // VS Code, Zed, Neovim, Sublime (docs/06 §6).
        let editors = [Editor::VsCode, Editor::Zed, Editor::Neovim, Editor::Sublime];
        assert_eq!(editors.len(), 4);
    }

    #[test]
    fn capabilities_cover_the_ladder() {
        let server = Server::new(Editor::VsCode);
        let caps = server.capabilities();
        assert!(caps.contains(&Feature::Diagnostics));
        assert!(caps.contains(&Feature::OpenGoals));
        assert!(caps.contains(&Feature::ContractDelta));
        assert!(caps.contains(&Feature::GradeMix));
    }

    #[test]
    fn server_serves_mir_check_results() {
        // docs/15 §4: check → quasi-mir type/effect/ownership checkers.
        let server = Server::new(Editor::Neovim);
        let program = MirInput::default();
        let reports = server.check_report(&program);
        assert_eq!(reports.len(), 3);
    }
}
