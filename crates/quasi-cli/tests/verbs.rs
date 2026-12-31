// SPDX-License-Identifier: GPL-3.0-or-later

//! Verb-dispatch integration tests for the inner loop: check / test /
//! prove / bench.
//!
//! Spec vocabulary under test (SSOTs):
//! - docs/00-overview.md — the loop diagram: check "types, effects,
//!   ownership, obligations" → test "only tests whose results can't have
//!   changed" → prove "open goals … async proof track";
//! - docs/05-agent-workflow.md §3 — verb meanings; bench is "a measurement
//!   tool, not a gate"; verdicts never edit files;
//! - docs/06-compiler-architecture.md §6 — the canonical CLI registry
//!   (verbs, flags, positionals asserted here).
//!
//! These drive the compiled `quasi` binary end-to-end via
//! `CARGO_BIN_EXE_quasi`; the unit tests in `src/main.rs` exercise
//! `run()` in-process.

mod common;

use common::{quasi, quasi_in};

/// tty verdict anatomy (docs/05 §4): `quasi <verb> — <summary>`, the
/// verdict line, and the stage-0 stub line.
#[test]
fn check_verdict_carries_spec_vocabulary() {
    let out = quasi(&["check"]);
    assert_eq!(out.code, 0, "check should succeed: {}", out.stderr);
    assert!(out
        .stdout
        .starts_with("quasi check — types, effects, ownership, obligations"));
    assert!(out.stdout.contains("verdict: ok (stage-0 stub)"));
    // The stub names the four obligation kinds and the < 1 s budget
    // (docs/00 loop diagram, docs/05 §3).
    assert!(out
        .stdout
        .contains("check types, effects, ownership, and obligations"));
    assert!(out.stdout.contains("< 1 s per edit"));
    // No positional given → no args echo line.
    assert!(!out.stdout.contains("args:"));
}

#[test]
fn test_verdict_carries_spec_vocabulary() {
    let out = quasi(&["test", "pagination"]);
    assert_eq!(out.code, 0, "test should succeed: {}", out.stderr);
    assert!(out.stdout
        .starts_with("quasi test — only tests whose results can't have changed"));
    assert!(out.stdout.contains("selective"));
    // `quasi test <filter>` is the cheap iteration entry point
    // (docs/06 §6): the filter rides along in the tty verdict.
    assert!(out.stdout.contains("verdict: ok (stage-0 stub)"));
    assert!(out.stdout.contains("args: pagination"));
}

#[test]
fn prove_verdict_carries_spec_vocabulary() {
    let out = quasi(&["prove", "--goals"]);
    assert_eq!(out.code, 0, "prove should succeed: {}", out.stderr);
    assert!(out
        .stdout
        .starts_with("quasi prove — open goals, one at a time"));
    assert!(out.stdout.contains("cached per obligation"));
    assert!(out.stdout.contains("async proof track"));
    assert!(out.stdout.contains("verdict: ok (stage-0 stub)"));
}

#[test]
fn bench_verdict_carries_spec_vocabulary() {
    let out = quasi(&["bench", "--compare", "baseline"]);
    assert_eq!(out.code, 0, "bench should succeed: {}", out.stderr);
    assert!(out
        .stdout
        .starts_with("quasi bench — measurement harness — not a gate"));
    assert!(out.stdout.contains("--compare for regressions"));
    assert!(out.stdout.contains("verdict: ok (stage-0 stub)"));
}

/// Every verb accepts `--json` (docs/00 design principle 1): a stable
/// machine-readable envelope — agents never scrape prose.
#[test]
fn json_verdicts_for_the_four_verbs() {
    for verb in ["check", "test", "prove", "bench"] {
        let out = quasi(&["--json", verb]);
        assert_eq!(out.code, 0, "{verb} --json should succeed: {}", out.stderr);
        assert!(
            out.stdout
                .starts_with(&format!("{{\"kind\":\"{verb}_verdict\"")),
            "{verb} json envelope: {}",
            out.stdout
        );
        assert!(out.stdout.contains(&format!("\"verb\":\"{verb}\"")));
        assert!(out.stdout.contains("\"result\":\"ok\""));
        assert!(out.stdout.contains("\"stage\":\"stage-0\""));
        assert!(out
            .stdout
            .contains(&format!("\"guide\":\"quasi guide {verb}\"")));
        assert!(out.stdout.ends_with("}\n"), "{verb} json envelope closes");
    }
    // --format=json is equivalent to --json (docs/00 principle 1).
    let out = quasi(&["prove", "--format=json"]);
    assert_eq!(out.code, 0);
    assert!(out.stdout.starts_with("{\"kind\":\"prove_verdict\""));
}

/// `--format=compact`: exactly one line per verdict (docs/06 §6 formats).
#[test]
fn compact_verdicts_are_one_line() {
    for verb in ["check", "test", "prove", "bench"] {
        let out = quasi(&[verb, "--format=compact"]);
        assert_eq!(out.code, 0);
        let trimmed = out.stdout.trim_end();
        assert!(
            !trimmed.contains('\n'),
            "{verb} compact verdict must be one line: {trimmed}"
        );
        assert!(
            trimmed.starts_with(&format!("{verb} ok — ")),
            "{verb} compact shape: {trimmed}"
        );
    }
}

/// The spec flag vocabulary per verb (docs/06 §6 registry) is accepted —
/// in both `--flag value` and `--flag=value` forms.
#[test]
fn spec_flags_are_accepted() {
    // check: obligation + coverage flags from the registry.
    assert_eq!(
        quasi(&[
            "check",
            "--grades",
            "--next",
            "--contract-delta",
            "--intent-drift",
            "--version-impact",
            "--docs"
        ])
        .code,
        0
    );
    // test: selective + replay + fuzz vocabulary.
    assert_eq!(
        quasi(&["test", "--seed", "42", "--fuzz", "30s", "--derive", "--examples"]).code,
        0
    );
    // prove: goal listing + fleet vocabulary.
    assert_eq!(
        quasi(&[
            "prove",
            "--goals",
            "--check",
            "--suggest",
            "--fleet",
            "--fleet-summary",
            "--workers",
            "4"
        ])
        .code,
        0
    );
    // bench: regression comparison, equals form.
    assert_eq!(quasi(&["bench", "--compare=last-run"]).code, 0);
}

/// Positionals ride along in the json envelope so machine consumers see
/// the scope (docs/05 §4).
#[test]
fn json_verdict_carries_positionals() {
    let out = quasi(&["--json", "check", "fixtures/monorepo"]);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("\"args\":[\"fixtures/monorepo\"]"));
}

/// Usage errors exit 2 and name the exact fix, not just the fault
/// (docs/05 §4 diagnostics vocabulary).
#[test]
fn usage_errors_exit_2_with_named_fixes() {
    // prove takes no positionals (registry).
    let out = quasi(&["prove", "stray"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("takes no positional arguments"));
    assert!(out.stderr.contains("fix:"));

    // Unknown flags get a did-you-mean from the verb's flag set.
    let out = quasi(&["check", "--nope"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("unknown flag '--nope'"));
    assert!(out.stderr.contains("fix:"));

    // Value-taking flags must carry a value.
    let out = quasi(&["test", "--seed"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("flag '--seed' needs a value"));

    // Unknown verbs get a did-you-mean.
    let out = quasi(&["chek"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("unknown verb 'chek'"));
    assert!(out.stderr.contains("did you mean: quasi check"));
}

/// `--json` also shapes usage errors as machine-readable envelopes.
#[test]
fn json_usage_error_envelope() {
    let out = quasi(&["--json", "prove", "stray"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.starts_with("{\"kind\":\"usage_error\""));
    assert!(out.stderr.contains("takes no positional arguments"));
    assert!(out.stderr.contains("\"fixes\":["));
}

/// Stage-0 contract: verbs never edit files and leave no local data behind
/// (docs/05 §3 — verdicts go to stdout; the cache lives outside the
/// project at ~/.cache/quasi). Run each verb in a fresh directory and
/// assert the directory stays empty.
#[test]
fn verbs_leave_no_files_behind() {
    let dir = std::env::temp_dir().join(format!(
        "quasi-cli-it-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("temp working dir");
    for verb in ["check", "test", "prove", "bench"] {
        let out = quasi_in(&dir, &[verb]);
        assert_eq!(out.code, 0, "{verb} should succeed: {}", out.stderr);
        let entries: Vec<_> = std::fs::read_dir(&dir)
            .expect("read working dir")
            .collect();
        assert!(
            entries.is_empty(),
            "{verb} wrote {:?} into the working dir — verbs never edit files",
            entries
        );
    }
    std::fs::remove_dir_all(&dir).ok();
}
