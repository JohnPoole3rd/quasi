// SPDX-License-Identifier: GPL-3.0-or-later

//! Verb registry — the quasi-cli surface, aligned with the phase-0 spec.
//!
//! Canonical source: docs/06-compiler-architecture.md §6 ("Toolchain surface
//! (one binary) — canonical CLI registry", the P0-4 SSOT). Verb names,
//! groups, and flag vocabulary mirror that registry; the docs-as-data CI
//! cross-check fails the build when a note, signature file, or guide card
//! drifts from it.
//!
//! Stage-0 policy: the registry is pure data. Dispatch prints a stub verdict
//! per verb until the compiler crates (quasi-parse … quasi-codegen) are
//! wired in. Verbs never edit files and the cache lives outside the project
//! (~/.cache/quasi) — docs/05-agent-workflow.md §3.

/// One flag accepted by a verb or globally.
pub struct FlagSpec {
    /// Flag name without the leading `--` (e.g. "grades").
    pub name: &'static str,
    /// Whether the flag consumes a value (`--seed N`); booleans use `false`.
    pub takes_value: bool,
    /// One-line meaning used in `quasi <verb> --help`.
    pub meaning: &'static str,
}

/// One positional argument of a verb.
pub struct Positional {
    /// Argument name used in help (e.g. "filter").
    pub name: &'static str,
    /// Whether the verb requires this argument (stage-0 usage validation).
    pub required: bool,
    /// One-line meaning used in `quasi <verb> --help`.
    pub meaning: &'static str,
}

/// One verb of the registry (docs/06 §6).
pub struct VerbSpec {
    pub name: &'static str,
    /// Registry group: start/learn, verify, ship, packages, integration.
    pub group: &'static str,
    /// Spec-vocabulary one-liner shown in `quasi --help`.
    pub summary: &'static str,
    /// Stage-0 verdict stub: what the verb means in the inner loop.
    pub stub: &'static str,
    /// Allowed subcommands for the verb; empty when it takes none.
    pub operations: &'static [&'static str],
    pub flags: &'static [FlagSpec],
    pub positionals: &'static [Positional],
}

/// Registry groups, in help order (docs/06 §6).
pub const GROUPS: &[&str] = &[
    "start/learn",
    "verify",
    "ship",
    "packages",
    "integration",
];

/// Flags every verb accepts (docs/06 §6 global flags, stage-0 subset).
pub const GLOBAL_FLAGS: &[FlagSpec] = &[
    f("json", false, "machine-readable verdict (implies --format=json)"),
    f(
        "format",
        true,
        "output format: tty | compact | json",
    ),
    f(
        "all-errors",
        false,
        "show the full cascade instead of one-at-a-time",
    ),
    f("help", false, "show usage and flags for this verb"),
    f("version", false, "print the version and exit"),
];

const fn f(name: &'static str, takes_value: bool, meaning: &'static str) -> FlagSpec {
    FlagSpec {
        name,
        takes_value,
        meaning,
    }
}

const fn p(name: &'static str, required: bool, meaning: &'static str) -> Positional {
    Positional {
        name,
        required,
        meaning,
    }
}

/// The canonical verb registry (docs/06 §6), grouped by surface.
pub const VERBS: &[VerbSpec] = &[
    // ── start/learn ────────────────────────────────────────────────────────
    VerbSpec {
        name: "new",
        group: "start/learn",
        summary: "scaffold a package: deterministic skeleton, template + dialect options",
        stub: "scaffold a package skeleton — quasi new paginate writes package.quasi, the src/ skeleton, and a starter contract",
        operations: &[],
        flags: &[
            f(
                "template",
                true,
                "registered template to instantiate — versioned package, recorded in the manifest",
            ),
            f(
                "dialect",
                true,
                "starting dialect: quick | contracted | proved",
            ),
        ],
        positionals: &[p("name", true, "package name, e.g. paginate")],
    },
    VerbSpec {
        name: "guide",
        group: "start/learn",
        summary: "one-screen cards — language, ownership, effects, …, proofs; no network, no guessing",
        stub: "print a one-screen guide card — quasi guide <topic>; quasi guide std for everyday std signatures",
        operations: &[],
        flags: &[],
        positionals: &[p(
            "topic",
            false,
            "card topic: language, ownership, effects, bytes, packages, concurrency, testing, ui, perf, ffi, style, naming, traps, upgrading, proofs; or std",
        )],
    },
    VerbSpec {
        name: "show",
        group: "start/learn",
        summary: "one definition, its docs, and who calls it",
        stub: "show one definition, its docs, and its callers",
        operations: &[],
        flags: &[
            f("docs", false, "include doc comments"),
            f("callers", true, "symbol whose callers to list"),
        ],
        positionals: &[p("symbol", true, "symbol name, e.g. PageApi.page")],
    },
    VerbSpec {
        name: "map",
        group: "start/learn",
        summary: "structure / signature map of a file or project",
        stub: "map the structure or signatures of a file or project",
        operations: &[],
        flags: &[
            f(
                "sig",
                true,
                "signature pattern, e.g. 'std.*page*' across std + loaded packages",
            ),
            f("outline", false, "print structure outline"),
            f(
                "kind",
                true,
                "filter outline: fn | type | trait | impl | test",
            ),
        ],
        positionals: &[p(
            "path",
            false,
            "file or project path (default: current package)",
        )],
    },
    // ── verify (the inner loop) ────────────────────────────────────────────
    VerbSpec {
        name: "check",
        group: "verify",
        summary: "types, effects, ownership, obligations — incremental, < 1 s per edit",
        stub: "check types, effects, ownership, and obligations — incremental; < 1 s per edit at every tier",
        operations: &[],
        flags: &[
            f(
                "grades",
                false,
                "tier mix per package — verification coverage, e.g. tier1: 62%, tier3: 31%, tier5: 7%",
            ),
            f(
                "next",
                false,
                "suggest the cheapest rung that would close a named gap — debt-aware",
            ),
            f(
                "contract-delta",
                false,
                "what changed: contract edits and new axioms since baseline (review events)",
            ),
            f(
                "intent-drift",
                false,
                "what diverged: contract changed but anchor didn't",
            ),
            f(
                "version-impact",
                false,
                "semver impact of contract/axiom changes",
            ),
            f(
                "docs",
                false,
                "living-example gate: fenced blocks compile and run",
            ),
            f("tasks", false, "concurrency task-model check"),
            f(
                "examples",
                false,
                "extract and check every fenced example block",
            ),
            f(
                "derive",
                false,
                "draft derivation candidates from contracts",
            ),
            f(
                "policies",
                false,
                "check declared policies (governance)",
            ),
        ],
        positionals: &[p(
            "path",
            false,
            "file or project path (default: current package)",
        )],
    },
    VerbSpec {
        name: "test",
        group: "verify",
        summary:
            "only tests whose results can't have changed — selective; deterministic replay",
        stub: "run only tests whose results can't have changed — selective; counterexamples shrink and replay deterministically",
        operations: &[],
        flags: &[
            f("seed", true, "deterministic seed for property runs"),
            f("replay", true, "replay a stored counterexample token (rt-…)"),
            f("fuzz", true, "fuzz budget: N iterations or Ns duration"),
            f(
                "derive",
                false,
                "draft candidate tests from contracts (covers clauses)",
            ),
            f("examples", false, "run examples extracted from docs"),
            f(
                "interleavings",
                true,
                "concurrency: interleave budget per test",
            ),
            f(
                "shrink-interleavings",
                true,
                "concurrency: shrink interleaving counterexamples",
            ),
        ],
        positionals: &[p(
            "filter",
            false,
            "substring or glob — runs only matching tests",
        )],
    },
    VerbSpec {
        name: "prove",
        group: "verify",
        summary:
            "open goals, one at a time; cached per obligation; deep first-proofs run on the async proof track",
        stub: "discharge proof obligations one at a time — cached per obligation; deep first-proofs run on the async proof track",
        operations: &[],
        flags: &[
            f(
                "goals",
                false,
                "list open proof obligations with known facts at that point in the code",
            ),
            f(
                "check",
                false,
                "re-verify stored proof objects (kernel re-derives ensures from MIR facts)",
            ),
            f(
                "suggest",
                false,
                "auto-discharge candidates for simple contracts",
            ),
            f(
                "fleet",
                false,
                "distribute goals across the store work queue",
            ),
            f(
                "fleet-summary",
                false,
                "machine-readable fleet summary (--json)",
            ),
            f("workers", true, "fleet: worker count"),
        ],
        positionals: &[],
    },
    VerbSpec {
        name: "verify",
        group: "verify",
        summary: "model-check services — opt-in per dialect (tier 4+)",
        stub: "model-check services — opt-in per dialect; joins the ship gate at tier 4+ (verified dialect)",
        operations: &[],
        flags: &[
            f(
                "interleavings",
                true,
                "interleave budget per model run",
            ),
            f(
                "shrink-interleavings",
                true,
                "shrink interleaving counterexamples",
            ),
            f("seed", true, "deterministic seed"),
            f("replay", true, "replay a stored counterexample token"),
        ],
        positionals: &[],
    },
    VerbSpec {
        name: "axioms",
        group: "verify",
        summary: "every assumption accepted — pub axiom …; additions are review events",
        stub: "list every axiom accepted by the package — pub axiom Name : <proposition>; each addition is flagged for review",
        operations: &[],
        flags: &[f("package", true, "restrict to one package")],
        positionals: &[],
    },
    VerbSpec {
        name: "laws",
        group: "verify",
        summary: "trait laws (e.g. quasi laws --trait Ord)",
        stub: "list declared trait laws and their discharge state",
        operations: &[],
        flags: &[f("trait", true, "law trait to inspect, e.g. Ord")],
        positionals: &[],
    },
    VerbSpec {
        name: "debt",
        group: "verify",
        summary: "verification-debt score, trend, named gaps with prices",
        stub: "score verification debt — trend, named gaps, and prices; opt-in ceiling gates CI",
        operations: &[],
        flags: &[
            f(
                "budget",
                true,
                "debt ceiling, e.g. 20% — set one and it gates CI (default off)",
            ),
            f("areas", true, "restrict scoring to areas, e.g. cli,ffi"),
        ],
        positionals: &[],
    },
    VerbSpec {
        name: "log",
        group: "verify",
        summary: "decision + attempt log from the store",
        stub: "print the decision + attempt log from the store",
        operations: &[],
        flags: &[
            f("since", true, "session or timestamp to log from"),
            f("about", true, "filter: item or area"),
            f("block", true, "filter: block"),
            f("handoffs", false, "include collaboration handoffs"),
            f("audit", false, "include audit records"),
            f("approve", false, "include approval records"),
        ],
        positionals: &[],
    },
    VerbSpec {
        name: "docs",
        group: "verify",
        summary: "living examples — fenced blocks compiled and run; docs gate",
        stub: "build the living-examples docs — every fenced block compiled and run",
        operations: &[],
        flags: &[f("emit", true, "emit artifacts, e.g. signature files")],
        positionals: &[],
    },
    VerbSpec {
        name: "refine",
        group: "verify",
        summary: "contract refinement — derived signatures and candidates",
        stub: "propose contract refinements — derived signatures from usage and tests",
        operations: &[],
        flags: &[],
        positionals: &[],
    },
    // ── ship ───────────────────────────────────────────────────────────────
    VerbSpec {
        name: "build",
        group: "ship",
        summary: "build the package — native/wasm/gpu backends",
        stub: "build the package — declare targets in package.quasi; ad-hoc builds synthesize a default target",
        operations: &[],
        flags: &[
            f(
                "env",
                true,
                "constrained env target (edge-constrained profile)",
            ),
            f(
                "profile",
                true,
                "build profile from [profiles] in the manifest",
            ),
            f("emit", true, "emit artifacts, e.g. signature files"),
            f("offline", false, "no registry/catalog network access"),
            f(
                "compare",
                true,
                "compare against a previous build (regression check)",
            ),
            f("dry-run", false, "print the build plan without building"),
            f("rollback", false, "restore the previous build verdict"),
        ],
        positionals: &[],
    },
    VerbSpec {
        name: "run",
        group: "ship",
        summary: "run under the default-deny needs { … } sandbox",
        stub: "run the package — default-deny sandbox: a program does no IO unless its needs { … } names the service",
        operations: &[],
        flags: &[
            f(
                "sandbox",
                true,
                "tighten or loosen grants, e.g. net=deny, fs=ro:./tmp",
            ),
            f(
                "profile",
                true,
                "run profile from [profiles] in the manifest",
            ),
            f("compare", true, "compare against a previous run"),
            f("dry-run", false, "print the run plan without executing"),
            f("rollback", false, "restore the previous run verdict"),
        ],
        positionals: &[],
    },
    VerbSpec {
        name: "bench",
        group: "ship",
        summary: "measurement harness — not a gate; --compare for regressions",
        stub: "run the benchmark harness — measurement tool, not a gate",
        operations: &[],
        flags: &[f(
            "compare",
            true,
            "compare against a previous bench run (regression check in CI)",
        )],
        positionals: &[],
    },
    VerbSpec {
        name: "profile",
        group: "ship",
        summary: "profiling with the same CLI vocabulary",
        stub: "profile the package — same verbs and verdict shapes as build/run",
        operations: &[],
        flags: &[],
        positionals: &[],
    },
    VerbSpec {
        name: "lint",
        group: "ship",
        summary: "style/naming/dead code — --fix for mechanical repairs",
        stub: "lint style, naming, and dead code — diagnostics name the exact fix",
        operations: &[],
        flags: &[
            f(
                "fix",
                false,
                "apply mechanical repairs (lint and rewrite may edit files)",
            ),
            f("policies", true, "governance policies to check against"),
        ],
        positionals: &[],
    },
    VerbSpec {
        name: "rewrite",
        group: "ship",
        summary: "mechanical rewrites — edits files",
        stub: "apply mechanical rewrites across the package (edits files)",
        operations: &[],
        flags: &[f(
            "dry-run",
            false,
            "print the rewrite plan without editing",
        )],
        positionals: &[],
    },
    VerbSpec {
        name: "hot",
        group: "ship",
        summary:
            "swap the change into a running program without a restart — state migrates in place",
        stub: "hot-swap the change into a running program — state migrates in place, no restart",
        operations: &[],
        flags: &[],
        positionals: &[],
    },
    // ── packages ───────────────────────────────────────────────────────────
    VerbSpec {
        name: "pkg",
        group: "packages",
        summary:
            "package lifecycle: add|remove|update|lock|fetch|why|info|search|publish|refresh|yank",
        stub: "manage packages — lockfile pins the full transitive closure; publish is same-repo-only in v1",
        operations: &[
            "add",
            "remove",
            "update",
            "lock",
            "fetch",
            "why",
            "info",
            "search",
            "publish",
            "refresh",
            "yank",
        ],
        flags: &[
            f("offline", false, "no registry/catalog network access"),
            f("frozen", false, "fail if the lockfile would change"),
            f(
                "version",
                true,
                "version constraint, e.g. pkg add lib@^1.2",
            ),
        ],
        positionals: &[
            p(
                "operation",
                true,
                "add | remove | update | lock | fetch | why | info | search | publish | refresh | yank",
            ),
            p(
                "name",
                false,
                "package name (or keyword for search)",
            ),
        ],
    },
    VerbSpec {
        name: "cache",
        group: "packages",
        summary:
            "prune the out-of-project cache (~/.cache/quasi) — no usage data, no auto-update",
        stub: "prune the cache outside the project — sandbox-safe",
        operations: &["prune"],
        flags: &[f("max-gb", true, "keep the cache under N GB after pruning")],
        positionals: &[p("operation", true, "prune")],
    },
    VerbSpec {
        name: "toolchain",
        group: "packages",
        summary: "toolchain install|list|default|use",
        stub: "manage the quasi toolchain",
        operations: &["install", "list", "default", "use"],
        flags: &[],
        positionals: &[
            p(
                "operation",
                true,
                "install | list | default | use",
            ),
            p("name", false, "toolchain name/version"),
        ],
    },
    VerbSpec {
        name: "update",
        group: "packages",
        summary: "update the toolchain",
        stub: "update the quasi toolchain",
        operations: &[],
        flags: &[],
        positionals: &[],
    },
    // ── integration ────────────────────────────────────────────────────────
    VerbSpec {
        name: "lsp",
        group: "integration",
        summary: "language server — VS Code, Zed, Neovim, Sublime",
        stub: "run the language server on stdio (editor matrix: VS Code, Zed, Neovim, Sublime)",
        operations: &[],
        flags: &[],
        positionals: &[],
    },
    VerbSpec {
        name: "review",
        group: "integration",
        summary: "review --pr — gate decisions and audit trail",
        stub: "review a pull request against the gate verdicts and audit trail",
        operations: &[],
        flags: &[
            f("pr", true, "PR identifier to review"),
            f("audit", false, "include audit records"),
            f("approve", false, "record an approval"),
        ],
        positionals: &[],
    },
];

/// Look up a verb by exact name.
pub fn lookup(name: &str) -> Option<&'static VerbSpec> {
    VERBS.iter().find(|v| v.name == name)
}

/// Whether a flag name consumes a value anywhere in the registry. The parser
/// must decide value-consumption before the verb is resolved, so this scans
/// every verb plus the global flags.
pub fn takes_value(name: &str) -> bool {
    GLOBAL_FLAGS
        .iter()
        .chain(VERBS.iter().flat_map(|v| v.flags))
        .any(|f| f.name == name && f.takes_value)
}

/// Closest known name (edit distance ≤ 3), for "did you mean" diagnostics.
pub fn closest<'a>(
    name: &str,
    candidates: impl Iterator<Item = &'a str>,
) -> Option<&'a str> {
    candidates
        .map(|c| (c, distance(name, c)))
        .filter(|(_, d)| *d <= 3)
        .min_by_key(|(_, d)| *d)
        .map(|(c, _)| c)
}

/// Levenshtein distance (small inputs: verb/flag names).
fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            curr[j + 1] = if ca == cb {
                prev[j]
            } else {
                prev[j].min(prev[j + 1]).min(curr[j]) + 1
            };
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verb_names_are_unique() {
        let mut names: Vec<&str> = VERBS.iter().map(|v| v.name).collect();
        let before = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), before, "duplicate verb names in registry");
    }

    #[test]
    fn every_verb_is_well_formed() {
        for verb in VERBS {
            assert!(
                GROUPS.contains(&verb.group),
                "verb {} has unknown group '{}'",
                verb.name,
                verb.group
            );
            assert!(!verb.summary.is_empty(), "verb {} has no summary", verb.name);
            assert!(!verb.stub.is_empty(), "verb {} has no stub", verb.name);
            let mut flag_names: Vec<&str> = verb.flags.iter().map(|f| f.name).collect();
            let before = flag_names.len();
            flag_names.sort_unstable();
            flag_names.dedup();
            assert_eq!(
                flag_names.len(),
                before,
                "duplicate flags on verb {}",
                verb.name
            );
            if !verb.operations.is_empty() {
                // Operations are expressed as the first positional.
                assert!(
                    verb.positionals
                        .first()
                        .is_some_and(|p| p.name == "operation" && p.required),
                    "verb {} has operations but no required <operation> positional",
                    verb.name
                );
            }
        }
    }

    #[test]
    fn canonical_phase0_verbs_present() {
        for verb in [
            "new",
            "guide",
            "show",
            "map",
            "check",
            "test",
            "prove",
            "verify",
            "axioms",
            "laws",
            "debt",
            "log",
            "docs",
            "refine",
            "build",
            "run",
            "bench",
            "profile",
            "lint",
            "rewrite",
            "hot",
            "pkg",
            "cache",
            "toolchain",
            "update",
            "lsp",
            "review",
        ] {
            assert!(lookup(verb).is_some(), "missing canonical verb: {verb}");
        }
    }

    #[test]
    fn check_test_prove_carry_spec_vocabulary() {
        // Phase-0 spec vocabulary (docs/00 loop diagram, docs/05 §3).
        let check = lookup("check").unwrap();
        assert!(check.summary.contains("types, effects, ownership, obligations"));
        let test = lookup("test").unwrap();
        assert!(test.summary.contains("can't have changed"));
        let prove = lookup("prove").unwrap();
        assert!(prove.summary.contains("open goals"));
        assert!(prove.summary.contains("async proof track"));
    }

    #[test]
    fn takes_value_scans_whole_registry() {
        assert!(takes_value("format"));
        assert!(takes_value("seed"));
        assert!(takes_value("template"));
        assert!(!takes_value("json"));
        assert!(!takes_value("grades"));
        assert!(!takes_value("nonexistent-flag"));
    }

    #[test]
    fn closest_suggests_near_names() {
        let names = || VERBS.iter().map(|v| v.name);
        assert_eq!(closest("buil", names()), Some("build"));
        assert_eq!(closest("tes", names()), Some("test"));
        assert_eq!(closest("xyzzy", names()), None);
    }

    #[test]
    fn levenshtein_small() {
        assert_eq!(distance("", "abc"), 3);
        assert_eq!(distance("abc", ""), 3);
        assert_eq!(distance("kitten", "sitting"), 3);
        assert_eq!(distance("quasi", "quasi"), 0);
    }
}
