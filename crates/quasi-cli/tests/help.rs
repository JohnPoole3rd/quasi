// SPDX-License-Identifier: GPL-3.0-or-later

//! `--help` integration tests: the per-verb help surface for check /
//! test / prove / bench must carry the spec vocabulary, the usage line,
//! arguments, flags, and an example (docs/06 §6 canonical registry;
//! verdict/help anatomy docs/05 §4).
//!
//! These drive the compiled `quasi` binary end-to-end via
//! `CARGO_BIN_EXE_quasi`.

mod common;

use common::quasi;

/// check --help: inner-loop vocabulary + obligation flags + optional
/// <path> positional.
#[test]
fn check_help_matches_spec_vocabulary() {
    let out = quasi(&["check", "--help"]);
    assert_eq!(out.code, 0, "check --help: {}", out.stderr);
    assert!(out.stdout.starts_with(
        "quasi check — types, effects, ownership, obligations"
    ));
    assert!(out.stdout.contains("Usage: quasi check [args...] [flags]"));
    // Arguments: the optional <path> positional (default: current package).
    assert!(out.stdout.contains("Arguments:"));
    assert!(out.stdout.contains("path"));
    assert!(out.stdout.contains("(optional)"));
    // Flag vocabulary from the registry (docs/06 §6).
    for flag in [
        "--grades",
        "--next",
        "--contract-delta",
        "--intent-drift",
        "--version-impact",
        "--docs",
    ] {
        assert!(out.stdout.contains(flag), "check --help missing {flag}");
    }
    assert!(out.stdout
        .contains("Global flags: --json, --format=tty|compact|json, --all-errors, --help, --version"));
    assert!(out.stdout.contains("Example: quasi check"));
}

/// test --help: selective-run vocabulary + the <filter> entry point.
#[test]
fn test_help_matches_spec_vocabulary() {
    let out = quasi(&["test", "--help"]);
    assert_eq!(out.code, 0, "test --help: {}", out.stderr);
    assert!(out.stdout.starts_with(
        "quasi test — only tests whose results can't have changed"
    ));
    assert!(out.stdout.contains("Usage: quasi test [args...] [flags]"));
    // The <filter> positional: substring or glob (docs/06 §6 test-iteration
    // entry point — combinable with --seed / --replay).
    assert!(out.stdout.contains("Arguments:"));
    assert!(out.stdout.contains("filter"));
    assert!(out.stdout.contains("substring or glob"));
    for flag in [
        "--seed",
        "--replay",
        "--fuzz",
        "--derive",
        "--examples",
        "--interleavings",
        "--shrink-interleavings",
    ] {
        assert!(out.stdout.contains(flag), "test --help missing {flag}");
    }
    assert!(out.stdout.contains("Example: quasi test"));
}

/// prove --help: goal-listing + async proof track vocabulary; prove takes
/// no positionals, so there is no Arguments section.
#[test]
fn prove_help_matches_spec_vocabulary() {
    let out = quasi(&["prove", "--help"]);
    assert_eq!(out.code, 0, "prove --help: {}", out.stderr);
    assert!(out.stdout.starts_with("quasi prove — open goals, one at a time"));
    assert!(out.stdout.contains("Usage: quasi prove [args...] [flags]"));
    assert!(out.stdout.contains("async proof track"));
    for flag in [
        "--goals",
        "--check",
        "--suggest",
        "--fleet",
        "--fleet-summary",
        "--workers",
    ] {
        assert!(out.stdout.contains(flag), "prove --help missing {flag}");
    }
    // No positionals in the registry → no Arguments section.
    assert!(!out.stdout.contains("Arguments:"));
    assert!(out.stdout.contains("Example: quasi prove"));
}

/// bench --help: measurement-not-a-gate vocabulary; --compare for
/// regressions; no positionals.
#[test]
fn bench_help_matches_spec_vocabulary() {
    let out = quasi(&["bench", "--help"]);
    assert_eq!(out.code, 0, "bench --help: {}", out.stderr);
    assert!(out
        .stdout
        .starts_with("quasi bench — measurement harness — not a gate"));
    assert!(out.stdout.contains("Usage: quasi bench [args...] [flags]"));
    assert!(out.stdout.contains("--compare"));
    // No positionals in the registry → no Arguments section.
    assert!(!out.stdout.contains("Arguments:"));
    assert!(out.stdout.contains("Example: quasi bench"));
}

/// Bare `quasi` prints the global help listing all five registry groups
/// and the inner-loop verbs (docs/06 §6).
#[test]
fn global_help_lists_the_registry() {
    let out = quasi(&[]);
    assert_eq!(out.code, 0, "global help: {}", out.stderr);
    assert!(out.stdout.starts_with("quasi — the Quasi toolchain"));
    assert!(out
        .stdout
        .contains("Usage: quasi <verb> [args...] [flags]"));
    for group in ["start/learn", "verify", "ship", "packages", "integration"] {
        assert!(out.stdout.contains(group), "global help missing group {group}");
    }
    for verb in ["check", "test", "prove", "bench"] {
        assert!(out.stdout.contains(verb), "global help missing verb {verb}");
    }
    assert!(out.stdout.contains("Global flags:"));
}

/// -h is the short form of --help, at verb and global level.
#[test]
fn short_help_flag_matches_long_form() {
    for verb in ["check", "test", "prove", "bench"] {
        assert_eq!(
            quasi(&[verb, "-h"]).stdout,
            quasi(&[verb, "--help"]).stdout,
            "{verb}: -h must equal --help"
        );
    }
    assert_eq!(quasi(&["-h"]).stdout, quasi(&["--help"]).stdout);
}

/// --version works with or without a verb and exits 0.
#[test]
fn version_flag() {
    let out = quasi(&["--version"]);
    assert_eq!(out.code, 0, "--version: {}", out.stderr);
    assert!(out.stdout.contains("(stage-0 scaffold)"));
    assert_eq!(
        quasi(&["bench", "--version"]).stdout,
        out.stdout,
        "--version must short-circuit identically with a verb"
    );
}
