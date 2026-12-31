// SPDX-License-Identifier: GPL-3.0-or-later

//! The three checkers behind `quasi check`
//! (docs/15-rust-bootstrap.md §4 CLI verb mapping).
//!
//! `check` → quasi-mir type/effect/ownership checkers; the verdict schema is
//! data, portable (docs/15 §4). Tier-1 recheck budget: < 100 ms per changed
//! function (docs/04-verification-system.md cross-cutting 2).

use super::mir::MirProgram;

/// The checker behind each axis of `quasi check` (docs/15 §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checker {
    /// Type checker.
    Type,
    /// Effect checker: `needs`/`fails` service declarations
    /// (docs/03-language-design.md §3).
    Effect,
    /// Ownership checker: linear-by-default ownership facts
    /// (docs/03 §4).
    Ownership,
}

/// Per-checker verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
}

/// One checker's report: verdict + issues that name the fix
/// (docs/04-verification-system.md cross-cutting 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckReport {
    pub checker: Checker,
    pub verdict: Verdict,
    /// Issues, each naming a concrete repair option.
    pub issues: Vec<String>,
}

/// Run the three checkers over a MIR program.
///
/// Stage-0 stub: every checker passes; the real checker logic lands with the
/// stage-0 compiler (tiers 1–3 live on `qtc0`, docs/15 §3).
pub fn check(_program: &MirProgram) -> Vec<CheckReport> {
    vec![
        CheckReport {
            checker: Checker::Type,
            verdict: Verdict::Pass,
            issues: Vec::new(),
        },
        CheckReport {
            checker: Checker::Effect,
            verdict: Verdict::Pass,
            issues: Vec::new(),
        },
        CheckReport {
            checker: Checker::Ownership,
            verdict: Verdict::Pass,
            issues: Vec::new(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_maps_to_three_checkers() {
        // type / effect / ownership (docs/15 §4).
        let checkers = [Checker::Type, Checker::Effect, Checker::Ownership];
        assert_eq!(checkers.len(), 3);
    }

    #[test]
    fn stage0_check_passes_every_checker() {
        let program = MirProgram::default();
        let reports = check(&program);
        assert_eq!(reports.len(), 3);
        for report in &reports {
            assert_eq!(report.verdict, Verdict::Pass);
        }
    }

    #[test]
    fn verdicts_cover_pass_and_fail() {
        assert_ne!(Verdict::Pass, Verdict::Fail);
    }
}
