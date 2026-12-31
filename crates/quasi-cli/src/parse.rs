// SPDX-License-Identifier: GPL-3.0-or-later

//! Argument parsing for the quasi verb registry.
//!
//! Total by design: unknown verbs/flags are kept as written, so validation
//! (and the spec's "name the exact fix" usage errors) lives in `main::run`.
//! The verb is the first bare token; everything else is a positional or a
//! flag. Value-taking flags (`--seed N`) consume the next token unless
//! written `--seed=N`.

use crate::registry;

/// A parsed invocation: verb + positionals + flags, all as written.
pub struct Invocation {
    /// Verb token as written (None when only global flags were given).
    pub verb: Option<String>,
    /// Positional arguments after the verb, in order.
    pub positionals: Vec<String>,
    /// Flags in order of appearance: (name without `--`, value if any).
    pub flags: Vec<(String, Option<String>)>,
}

impl Invocation {
    /// Resolve the verb against the registry (None when unknown or absent).
    pub fn verb_spec(&self) -> Option<&'static registry::VerbSpec> {
        self.verb.as_deref().and_then(registry::lookup)
    }

    /// Whether the flag was given (value irrelevant).
    pub fn has(&self, name: &str) -> bool {
        self.flags.iter().any(|(n, _)| n == name)
    }

    /// Value of the last occurrence of a flag.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.flags
            .iter()
            .rev()
            .find(|(n, _)| n == name)
            .and_then(|(_, v)| v.as_deref())
    }

    /// Machine-readable verdict requested (`--json` or `--format=json`).
    pub fn wants_json(&self) -> bool {
        self.has("json") || self.value("format") == Some("json")
    }
}

/// Parse argv (without the program name) into an [`Invocation`].
pub fn parse(args: &[String]) -> Invocation {
    let mut inv = Invocation {
        verb: None,
        positionals: vec![],
        flags: vec![],
    };
    let mut i = 0;
    while i < args.len() {
        let tok = args[i].as_str();
        if let Some(rest) = tok.strip_prefix("--") {
            if rest.is_empty() {
                // "--" end-of-flags marker: ignored at stage 0; bare tokens
                // after it still become the verb / positionals.
                i += 1;
                continue;
            }
            let (name, value) = match rest.split_once('=') {
                Some((name, value)) => (name.to_string(), Some(value.to_string())),
                None => {
                    let name = rest.to_string();
                    if registry::takes_value(&name)
                        && i + 1 < args.len()
                        && !args[i + 1].starts_with('-')
                    {
                        // "--flag value" form: consume the next token.
                        i += 1;
                        (name, Some(args[i].clone()))
                    } else {
                        (name, None)
                    }
                }
            };
            inv.flags.push((name, value));
        } else if tok.len() > 1 && tok.starts_with('-') {
            // Short flags: -h / -V normalize to their long names.
            let name = match tok {
                "-h" => "help".to_string(),
                "-V" => "version".to_string(),
                other => other.trim_start_matches('-').to_string(),
            };
            inv.flags.push((name, None));
        } else {
            // Bare token: the first one is the verb, the rest are positionals.
            if inv.verb.is_none() {
                inv.verb = Some(tok.to_string());
            } else {
                inv.positionals.push(tok.to_string());
            }
        }
        i += 1;
    }
    inv
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn verb_and_positionals() {
        let inv = parse(&args(&["check"]));
        assert_eq!(inv.verb.as_deref(), Some("check"));
        assert!(inv.positionals.is_empty());
        assert!(inv.flags.is_empty());

        let inv = parse(&args(&["test", "pagination", "--seed", "42"]));
        assert_eq!(inv.verb.as_deref(), Some("test"));
        assert_eq!(inv.positionals, vec!["pagination".to_string()]);
        assert_eq!(inv.value("seed"), Some("42"));
    }

    #[test]
    fn verb_resolves_against_registry() {
        let inv = parse(&args(&["check"]));
        assert_eq!(inv.verb_spec().map(|v| v.name), Some("check"));
        let inv = parse(&args(&["buil"]));
        assert_eq!(inv.verb.as_deref(), Some("buil"));
        assert!(inv.verb_spec().is_none(), "unknown verb kept as written");
    }

    #[test]
    fn flag_value_forms() {
        let inv = parse(&args(&["check", "--grades", "--next"]));
        assert!(inv.has("grades") && inv.has("next"));
        assert_eq!(inv.value("grades"), None);

        let inv = parse(&args(&["--format=json", "prove"]));
        assert_eq!(inv.value("format"), Some("json"));
        assert!(inv.wants_json());

        let inv = parse(&args(&["-h"]));
        assert!(inv.has("help"));

        let inv = parse(&args(&["-V"]));
        assert!(inv.has("version"));
    }

    #[test]
    fn json_request_detection() {
        assert!(parse(&args(&["--json", "check"])).wants_json());
        assert!(parse(&args(&["check", "--format=json"])).wants_json());
        assert!(!parse(&args(&["check", "--format=tty"])).wants_json());
        assert!(!parse(&args(&["check"])).wants_json());
    }

    #[test]
    fn value_flag_without_value_stays_none() {
        let inv = parse(&args(&["test", "--seed"]));
        assert!(inv.has("seed"));
        assert_eq!(inv.value("seed"), None);
    }

    #[test]
    fn value_flags_consume_next_bare_token_only() {
        let inv = parse(&args(&["test", "--fuzz", "30s"]));
        assert_eq!(inv.value("fuzz"), Some("30s"));
        assert!(inv.positionals.is_empty());

        let inv = parse(&args(&["test", "--derive", "pagination"]));
        assert!(inv.has("derive"));
        assert_eq!(inv.positionals, vec!["pagination".to_string()]);

        // A value flag followed by another flag keeps no value.
        let inv = parse(&args(&["test", "--seed", "--grades"]));
        assert_eq!(inv.value("seed"), None);
        assert!(inv.has("grades"));
    }

    #[test]
    fn end_of_flags_marker_ignored() {
        let inv = parse(&args(&["--", "check"]));
        assert_eq!(inv.verb.as_deref(), Some("check"));
        assert!(inv.flags.is_empty());
    }
}
