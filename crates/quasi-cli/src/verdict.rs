// SPDX-License-Identifier: GPL-3.0-or-later

//! Stage-0 verdict rendering: one anatomy for every verb (docs/05 §4),
//! three output formats (tty / compact / json — docs/06 §6).
//!
//! Stage-0 contract: verbs never edit files and the cache lives outside the
//! project (~/.cache/quasi) — docs/05-agent-workflow.md §3. Until the
//! compiler crates are wired in, every verb prints its registry stub with
//! result "ok".

use crate::parse::Invocation;
use crate::registry::{self, VerbSpec, GROUPS};

/// Output format for a verdict (docs/06 §6: `--format=tty|compact|json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Tty,
    Compact,
    Json,
}

/// Resolve the requested format; invalid values are usage errors.
/// `--json` is equivalent to `--format=json` (docs/00 §design-principles).
pub fn resolve_format(inv: &Invocation) -> Result<Format, String> {
    match inv.value("format") {
        Some("tty") => Ok(Format::Tty),
        Some("compact") => Ok(Format::Compact),
        Some("json") => Ok(Format::Json),
        Some(other) => Err(format!(
            "unknown --format value '{other}': expected tty | compact | json"
        )),
        None if inv.has("json") => Ok(Format::Json),
        None => Ok(Format::Tty),
    }
}

/// Stage-0 verdict for a verb, rendered in the requested format.
pub fn verdict(verb: &VerbSpec, inv: &Invocation, format: Format) -> String {
    match format {
        Format::Json => {
            let mut out = format!(
                "{{\"kind\":\"{}_verdict\",\"verb\":\"{}\",\"result\":\"ok\",\"stage\":\"stage-0\",\"summary\":\"{}\",\"guide\":\"quasi guide {}\"",
                verb.name,
                verb.name,
                json_escape(&verb.stub),
                verb.name
            );
            // Positionals ride along so machine consumers see the scope
            // (e.g. `quasi check <path>`); omitted when none were given.
            if !inv.positionals.is_empty() {
                let args: Vec<String> = inv
                    .positionals
                    .iter()
                    .map(|a| format!("\"{}\"", json_escape(a)))
                    .collect();
                out.push_str(&format!(",\"args\":[{}]", args.join(",")));
            }
            out.push('}');
            out
        }
        Format::Compact => format!("{} ok — {}", verb.name, verb.stub),
        Format::Tty => {
            let mut out = format!(
                "quasi {} — {}\n  verdict: ok (stage-0 stub)\n  {}",
                verb.name, verb.summary, verb.stub
            );
            if !inv.positionals.is_empty() {
                out.push_str(&format!("\n  args: {}", inv.positionals.join(" ")));
            }
            out
        }
    }
}

/// Usage error in the requested shape: tty lines with fixes, or a JSON
/// envelope when `--json` was requested (docs/05 §4: diagnostics name the
/// exact fix, not just the fault).
pub fn usage_error(json: bool, message: String, fixes: Vec<String>) -> String {
    if json {
        let fixes: Vec<String> = fixes
            .into_iter()
            .map(|f| format!("\"{}\"", json_escape(&f)))
            .collect();
        format!(
            "{{\"kind\":\"usage_error\",\"message\":\"{}\",\"fixes\":[{}]}}",
            json_escape(&message),
            fixes.join(",")
        )
    } else {
        let mut out = format!("quasi: {message}");
        for fix in fixes {
            out.push_str(&format!("\n  fix: {fix}"));
        }
        out
    }
}

/// Global help (no verb) or per-verb help (`quasi <verb> --help`).
pub fn help(verb: Option<&VerbSpec>) -> String {
    match verb {
        None => global_help(),
        Some(v) => verb_help(v),
    }
}

fn global_help() -> String {
    let mut out = String::new();
    out.push_str("quasi — the Quasi toolchain (stage-0 scaffold)\n\n");
    out.push_str("Usage: quasi <verb> [args...] [flags]\n\n");
    out.push_str("The inner loop (docs/05 §3): edit → check → test → prove → fix → loop.\n");
    out.push_str("Ship gate: check && test && prove && lint; prove joins at tier 3+,\n");
    out.push_str("verify at tier 4+; debt --budget is an opt-in ceiling.\n\n");
    for group in GROUPS {
        out.push_str(&format!("{group}\n"));
        for verb in registry::VERBS.iter().filter(|v| v.group == *group) {
            out.push_str(&format!("  {:<9} {}\n", verb.name, verb.summary));
        }
        out.push('\n');
    }
    out.push_str("Global flags:\n");
    let width = registry::GLOBAL_FLAGS
        .iter()
        .map(|f| f.name.len())
        .max()
        .unwrap_or(0);
    for flag in registry::GLOBAL_FLAGS {
        out.push_str(&format!(
            "  --{:width$}  {}\n",
            flag.name, flag.meaning, width = width
        ));
    }
    out.push_str(
        "\nEvery verb accepts --json / --format; verdicts share one anatomy (docs/05 §4).\n",
    );
    out
}

fn verb_help(verb: &VerbSpec) -> String {
    let mut out = format!("quasi {} — {}\n\n", verb.name, verb.summary);
    out.push_str(&format!(
        "Usage: quasi {} [args...] [flags]\n\n",
        verb.name
    ));
    out.push_str(&format!("{}\n\n", verb.stub));
    if !verb.positionals.is_empty() {
        out.push_str("Arguments:\n");
        for pos in verb.positionals {
            let required = if pos.required { "" } else { " (optional)" };
            out.push_str(&format!(
                "  {:<11}{} {}\n",
                pos.name, required, pos.meaning
            ));
        }
        out.push('\n');
    }
    out.push_str("Flags:\n");
    let width = verb
        .flags
        .iter()
        .map(|f| f.name.len())
        .max()
        .unwrap_or(0);
    for flag in verb.flags {
        out.push_str(&format!(
            "  --{:width$}  {}\n",
            flag.name, flag.meaning, width = width
        ));
    }
    out.push_str(
        "\nGlobal flags: --json, --format=tty|compact|json, --all-errors, --help, --version\n",
    );
    let example = example_args(verb);
    out.push_str(&format!("\nExample: quasi {}{example}\n", verb.name));
    out
}

/// Example tail built from the verb's required positionals.
fn example_args(verb: &VerbSpec) -> String {
    let parts: Vec<String> = verb
        .positionals
        .iter()
        .filter(|p| p.required)
        .map(|p| format!("<{}>", p.name))
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!(" {}", parts.join(" "))
    }
}

/// Minimal JSON string escaping (stage-0 stubs carry no control characters).
fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::lookup;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn json_verdict_envelope() {
        let verb = lookup("check").unwrap();
        let inv = crate::parse::parse(&args(&["check", "--grades"]));
        let out = verdict(verb, &inv, Format::Json);
        assert!(out.starts_with("{\"kind\":\"check_verdict\""));
        assert!(out.contains("\"verb\":\"check\""));
        assert!(out.contains("\"result\":\"ok\""));
        assert!(out.contains("\"stage\":\"stage-0\""));
        assert!(out.contains("\"guide\":\"quasi guide check\""));
    }

    #[test]
    fn json_verdict_carries_positionals() {
        // With a path positional, the envelope reports it (docs/05 §4).
        let verb = lookup("check").unwrap();
        let inv = crate::parse::parse(&args(&["check", "fixtures/monorepo"]));
        let out = verdict(verb, &inv, Format::Json);
        assert!(out.starts_with("{\"kind\":\"check_verdict\""));
        assert!(out.contains("\"args\":[\"fixtures/monorepo\"]"));
        assert!(out.ends_with('}'));
        // Without positionals the args field is omitted (envelope unchanged).
        let inv = crate::parse::parse(&args(&["check"]));
        let out = verdict(verb, &inv, Format::Json);
        assert!(!out.contains("\"args\""));
    }

    #[test]
    fn compact_verdict_is_one_line() {
        let verb = lookup("prove").unwrap();
        let inv = crate::parse::parse(&args(&["prove"]));
        let out = verdict(verb, &inv, Format::Compact);
        assert!(out.starts_with("prove ok — "));
        assert!(!out.contains('\n'));
    }

    #[test]
    fn tty_verdict_echoes_args() {
        let verb = lookup("test").unwrap();
        let inv = crate::parse::parse(&args(&["test", "pagination"]));
        let out = verdict(verb, &inv, Format::Tty);
        assert!(out.contains("quasi test —"));
        assert!(out.contains("verdict: ok (stage-0 stub)"));
        assert!(out.contains("args: pagination"));
    }

    #[test]
    fn format_resolution() {
        for fmt in ["tty", "compact", "json"] {
            assert!(
                resolve_format(&crate::parse::parse(&args(&[
                    "check",
                    &format!("--format={fmt}")
                ])))
                .is_ok(),
                "--format={fmt} should resolve"
            );
        }
        assert!(
            resolve_format(&crate::parse::parse(&args(&["check", "--format=weird"]))).is_err()
        );
        assert_eq!(
            resolve_format(&crate::parse::parse(&args(&["--json", "check"]))).unwrap(),
            Format::Json
        );
        assert_eq!(
            resolve_format(&crate::parse::parse(&args(&["check"]))).unwrap(),
            Format::Tty
        );
    }

    #[test]
    fn usage_error_shapes() {
        let tty = usage_error(false, "unknown verb 'buil'".into(), vec!["quasi --help".into()]);
        assert!(tty.starts_with("quasi: unknown verb 'buil'"));
        assert!(tty.contains("fix: quasi --help"));

        let json = usage_error(true, "unknown verb 'buil'".into(), vec!["quasi --help".into()]);
        assert!(json.contains("\"kind\":\"usage_error\""));
        assert!(json.contains("\"message\":\"unknown verb 'buil'\""));
        assert!(json.contains("\"fixes\":[\"quasi --help\"]"));
    }

    #[test]
    fn json_escape_in_verdicts() {
        let verb = lookup("check").unwrap();
        let inv = crate::parse::parse(&args(&["check"]));
        let out = verdict(verb, &inv, Format::Json);
        // The stub must survive as valid JSON (no stray quotes).
        assert!(out.contains("\"summary\":\"check types, effects"));
    }

    #[test]
    fn global_help_lists_groups_and_verbs() {
        let help = help(None);
        for group in GROUPS {
            assert!(help.contains(group), "help missing group {group}");
        }
        for verb in registry::VERBS {
            assert!(
                help.contains(&format!("  {:<9}", verb.name)),
                "help missing verb row {}",
                verb.name
            );
        }
        assert!(help.contains("--json"));
        assert!(help.contains("--format"));
    }

    #[test]
    fn verb_help_documents_flags_and_arguments() {
        let check_help = help(Some(lookup("check").unwrap()));
        assert!(check_help.contains("Usage: quasi check"));
        assert!(check_help.contains("--grades"));
        assert!(check_help.contains("--next"));
        assert!(check_help.contains("Global flags:"));

        let new_help = help(Some(lookup("new").unwrap()));
        assert!(new_help.contains("<name>"));
        assert!(new_help.contains("--template"));
        assert!(new_help.contains("--dialect"));

        let pkg_help = help(Some(lookup("pkg").unwrap()));
        assert!(pkg_help.contains("add | remove"));
    }
}
