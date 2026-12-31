// SPDX-License-Identifier: GPL-3.0-or-later

//! # quasi-cli
//!
//! The quasi binary: verb registry and pipeline orchestration
//! (orchestration — docs/06-compiler-architecture.md §6).
//!
//! The verb surface is aligned with the canonical CLI registry in
//! docs/06-compiler-architecture.md §6 (P0-4 SSOT):
//!
//! - **start/learn**: new, guide, show, map
//! - **verify**: check, test, prove, verify, axioms, laws, debt, log, docs, refine
//! - **ship**: build, run, bench, profile, lint, rewrite, hot
//! - **packages**: pkg, cache, toolchain, update
//! - **integration**: lsp, review
//!
//! Pipeline wiring (stage-0 standalone fallback): quasi-cli orchestrates the
//! pipeline roles — the verb mapping is docs/15-rust-bootstrap.md §4:
//! `check` → quasi-mir type/effect/ownership checkers; `test`/`verify` →
//! quasi-store + harness library; `prove` → quasi-prove (Z3 auto-discharge,
//! open-goal printer); `build`/`run` → quasi-codegen (LLVM, wasm); `lint`/
//! `bench` → quasi-cli passes over the store; `pkg` → quasi-cli pkg
//! subcommands; `lsp` → quasi-lsp. Stage-0 dispatch prints a stub verdict
//! per verb; the compiler crates are wired in as they land. Verbs never edit
//! files and the cache lives outside the project (~/.cache/quasi) —
//! docs/05-agent-workflow.md §3.
//!
//! Stage-0 scaffold — see docs/15-rust-bootstrap.md. Replace with the real
//! implementation; the vocabulary below is the alignment contract.

mod parse;
mod registry;
mod verdict;

use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdout = std::io::stdout();
    match run(&args, &mut stdout) {
        Ok(()) => {
            if let Err(err) = stdout.flush() {
                eprintln!("quasi: output failed: {err}");
                std::process::exit(1);
            }
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    }
}

/// Parse, validate, and dispatch one invocation.
///
/// `Ok(())` wrote a verdict/help line to `out` (exit 0). `Err` carries a
/// ready-to-print usage error (exit 2) — a JSON envelope when `--json` was
/// requested, tty lines otherwise (docs/05 §4: name the exact fix).
pub fn run(args: &[String], out: &mut impl Write) -> Result<(), String> {
    let inv = parse::parse(args);
    let json = inv.wants_json();

    // Resolve the verb (or note its absence).
    let spec: Option<&'static registry::VerbSpec> = match &inv.verb {
        Some(name) => match inv.verb_spec() {
            Some(spec) => Some(spec),
            None => {
                let mut fixes = vec!["quasi --help — the full verb registry".to_string()];
                if let Some(s) = registry::closest(name, registry::VERBS.iter().map(|v| v.name)) {
                    fixes.push(format!("did you mean: quasi {s}"));
                }
                return Err(verdict::usage_error(
                    json,
                    format!("unknown verb '{name}'"),
                    fixes,
                ));
            }
        },
        None => None,
    };

    // --version works with or without a verb.
    if inv.has("version") {
        writeln!(
            out,
            "quasi {} (stage-0 scaffold)",
            env!("CARGO_PKG_VERSION")
        )
        .map_err(|e| e.to_string())?;
        return Ok(());
    }

    // No verb: global help (exit 0).
    let Some(spec) = spec else {
        writeln!(out, "{}", verdict::help(None)).map_err(|e| e.to_string())?;
        return Ok(());
    };

    // Per-verb help.
    if inv.has("help") {
        writeln!(out, "{}", verdict::help(Some(spec))).map_err(|e| e.to_string())?;
        return Ok(());
    }

    // Format validation.
    let format = verdict::resolve_format(&inv).map_err(|message| {
        verdict::usage_error(
            json,
            message,
            vec!["use --format=tty | --format=compact | --format=json".to_string()],
        )
    })?;

    // Flag validation: known flags only; value-taking flags need values.
    for (name, value) in &inv.flags {
        let known = spec
            .flags
            .iter()
            .any(|f| f.name == *name)
            || registry::GLOBAL_FLAGS.iter().any(|f| f.name == *name);
        if !known {
            let candidates = spec
                .flags
                .iter()
                .map(|f| f.name)
                .chain(registry::GLOBAL_FLAGS.iter().map(|f| f.name));
            let mut fixes = vec![format!("quasi {} --help — flags for this verb", spec.name)];
            if let Some(s) = registry::closest(name, candidates) {
                fixes.push(format!("did you mean: --{s}"));
            }
            return Err(verdict::usage_error(
                json,
                format!("unknown flag '--{name}' for verb '{}'", spec.name),
                fixes,
            ));
        }
        if registry::takes_value(name) && value.is_none() {
            return Err(verdict::usage_error(
                json,
                format!("flag '--{name}' needs a value"),
                vec![format!(
                    "write --{name}=VALUE, e.g. quasi {} --{name}=<value>",
                    spec.name
                )],
            ));
        }
    }

    // Positional validation: count and operations.
    let required = spec.positionals.iter().filter(|p| p.required).count();
    if inv.positionals.len() < required {
        let missing: Vec<String> = spec
            .positionals
            .iter()
            .filter(|p| p.required)
            .map(|p| format!("<{}>", p.name))
            .collect();
        return Err(verdict::usage_error(
            json,
            format!("verb '{}' requires {}", spec.name, missing.join(", ")),
            vec![format!("quasi {} --help — arguments", spec.name)],
        ));
    }
    if inv.positionals.len() > spec.positionals.len() {
        let too_many = if spec.positionals.is_empty() {
            format!("verb '{}' takes no positional arguments", spec.name)
        } else {
            format!(
                "too many arguments for '{}': takes at most {}",
                spec.name,
                spec.positionals.len()
            )
        };
        return Err(verdict::usage_error(
            json,
            too_many,
            vec![format!("quasi {} --help — arguments", spec.name)],
        ));
    }
    if !spec.operations.is_empty() {
        if let Some(op) = inv.positionals.first() {
            if !spec.operations.iter().any(|o| o == op) {
                return Err(verdict::usage_error(
                    json,
                    format!("unknown operation '{op}' for verb '{}'", spec.name),
                    vec![format!("operations: {}", spec.operations.join(" | "))],
                ));
            }
        }
    }

    // Stage-0 dispatch: stub verdict (verbs never edit files; docs/05 §3).
    writeln!(out, "{}", verdict::verdict(spec, &inv, format)).map_err(|e| e.to_string())?;
    Ok(())
}

/// Stage-0 marker: what this crate is, in pipeline vocabulary.
pub fn scaffold() -> &'static str {
    "quasi-cli: the quasi binary — verb registry and pipeline orchestration (orchestration)"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_ok(args: &[&str]) -> String {
        let mut buf: Vec<u8> = vec![];
        run(
            &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            &mut buf,
        )
        .expect("expected ok");
        String::from_utf8(buf).unwrap()
    }

    fn run_err(args: &[&str]) -> String {
        let mut buf: Vec<u8> = vec![];
        match run(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>(), &mut buf) {
            Err(message) => message,
            Ok(()) => panic!("expected usage error for {args:?}, got ok"),
        }
    }

    #[test]
    fn no_args_prints_global_help() {
        let out = run_ok(&[]);
        assert!(out.contains("quasi — the Quasi toolchain"));
        assert!(out.contains("verify"));
        assert!(out.contains("check"));
    }

    #[test]
    fn core_verbs_dispatch_ok() {
        assert!(run_ok(&["check"]).contains("quasi check —"));
        assert!(run_ok(&["test", "pagination"]).contains("quasi test —"));
        assert!(run_ok(&["prove", "--goals"]).contains("quasi prove —"));
        assert!(run_ok(&["new", "paginate"]).contains("quasi new —"));
        assert!(run_ok(&["pkg", "lock"]).contains("quasi pkg —"));
    }

    #[test]
    fn json_mode_is_machine_readable() {
        let out = run_ok(&["--json", "check"]);
        assert!(out.starts_with("{\"kind\":\"check_verdict\""));
        let out = run_ok(&["test", "--format=json", "--seed", "42"]);
        assert!(out.starts_with("{\"kind\":\"test_verdict\""));
    }

    #[test]
    fn version_and_help_short_circuits() {
        let out = run_ok(&["--version"]);
        assert!(out.contains("quasi 0.1.0"));
        let out = run_ok(&["check", "--help"]);
        assert!(out.contains("Usage: quasi check"));
        assert!(out.contains("--grades"));
        let out = run_ok(&["-h"]);
        assert!(out.contains("quasi — the Quasi toolchain"));
    }

    #[test]
    fn unknown_verb_gets_suggestion() {
        let err = run_err(&["buil"]);
        assert!(err.contains("unknown verb 'buil'"));
        assert!(err.contains("did you mean: quasi build"));
    }

    #[test]
    fn unknown_flag_gets_suggestion() {
        let err = run_err(&["check", "--nope"]);
        assert!(err.contains("unknown flag '--nope'"));
        assert!(err.contains("fix:"));
    }

    #[test]
    fn missing_value_flag_is_error() {
        let err = run_err(&["test", "--seed"]);
        assert!(err.contains("flag '--seed' needs a value"));
    }

    #[test]
    fn pkg_operations_validated() {
        let err = run_err(&["pkg", "frobnicate"]);
        assert!(err.contains("unknown operation 'frobnicate'"));
        assert!(err.contains("add | remove"));
    }

    #[test]
    fn positional_validation() {
        let err = run_err(&["new"]);
        assert!(err.contains("verb 'new' requires <name>"));
        // check carries one optional <path> positional: two extras exceed it.
        let err = run_err(&["check", "a", "b"]);
        assert!(err.contains("too many arguments for 'check': takes at most 1"));
        // A verb with no positionals still rejects any argument.
        let err = run_err(&["prove", "stray"]);
        assert!(err.contains("verb 'prove' takes no positional arguments"));
    }

    #[test]
    fn check_accepts_optional_path_positional() {
        // No path: defaults to the current package; no args line.
        let out = run_ok(&["check"]);
        assert!(out.contains("quasi check —"));
        assert!(!out.contains("args:"));
        // With a path: echoed in the tty verdict (docs/05 §4 anatomy).
        let out = run_ok(&["check", "fixtures/monorepo"]);
        assert!(out.contains("quasi check —"));
        assert!(out.contains("args: fixtures/monorepo"));
        // Path combines with verb flags.
        let out = run_ok(&["check", "--grades", "core/ids"]);
        assert!(out.contains("args: core/ids"));
        // JSON verdict stays machine-readable and carries the path.
        let out = run_ok(&["--json", "check", "fixtures/monorepo"]);
        assert!(out.starts_with("{\"kind\":\"check_verdict\""));
        assert!(out.contains("\"args\":[\"fixtures/monorepo\"]"));
    }

    #[test]
    fn bad_format_is_usage_error() {
        let err = run_err(&["check", "--format=weird"]);
        assert!(err.contains("unknown --format value 'weird'"));
    }

    #[test]
    fn json_usage_error_envelope() {
        let err = run_err(&["--json", "buil"]);
        assert!(err.contains("\"kind\":\"usage_error\""));
        assert!(err.contains("unknown verb 'buil'"));
    }

    #[test]
    fn scaffold_marker_shares_the_pipeline_vocabulary() {
        // One vocabulary across the eight crates: `quasi-<name>: <role> —
        // <what it does> (<pipeline position>)`.
        let marker = scaffold();
        assert!(marker.starts_with("quasi-cli: "), "{marker}");
        assert!(marker.ends_with("(orchestration)"), "{marker}");
    }
}
