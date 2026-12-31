#!/usr/bin/env bash
#
# scripts/new-package.sh — idempotent quasi package scaffold.
#
# Writes the canonical phase-0 package skeleton (guides/05-packages.md,
# docs/10-pseudocode.md §15, docs/20-test-and-lifecycle.md §1b):
#
#   <name>/
#   ├── package.quasi        manifest: name, version, toolchain pin, license,
#   │                        [deps], [project], [template]
#   └── src/
#       ├── main.quasi       binary entry stub (wiring only)
#       ├── lib.quasi        public-surface stub (`use <name>` exposes it)
#       ├── contracts.quasi  contract stub: tier-3 requires/ensures sample +
#       │                    the passing `test "it runs"` (docs/10 §15)
#       └── core/
#           └── mod.quasi    module-surface stub (types + pure core)
#
# Idempotent by construction: content is deterministic (no clock, no RNG, no
# filesystem-order dependence) and existing files are kept by default —
# re-running fills in only what is missing, so a second run produces no
# diff. `--force` overwrites the scaffold-owned stubs.
#
# Usage:
#   scripts/new-package.sh [options] <name>
#
# Options:
#   -C, --root DIR     parent directory for the new package (default: .)
#   -k, --kind KIND    lib | bin | workspace            (default: lib)
#   -d, --dialect DIA  quick | contracted | proved      (default: contracted)
#   -V, --version VER  package version                  (default: 0.1.0)
#   -P, --pin VER      toolchain pin, quasi = "..."     (default: 1.2)
#   -L, --license LIC  SPDX license id                  (default: GPL-3.0-or-later)
#   -f, --force        overwrite existing scaffold files (default: keep them)
#   -n, --dry-run      report what would be written, touch nothing
#   -h, --help         show this help
#
# Options may appear before or after <name>; exactly one positional <name>
# is required.
#
# <name> is kebab-case lowercase (e.g. `paginate`, `cli-service`); the module
# path form swaps hyphens for underscores (`cli_service`, per the
# examples/cli-service lib.quasi convention).
#
# Exit codes: 0 success · 2 usage/validation error.
#
set -euo pipefail

die() { printf 'new-package: %s\n' "$*" >&2; exit 2; }

usage() {
    # Print the header comment block (lines 2..N while they start with '#').
    awk 'NR >= 2 {
        if ($0 ~ /^#/) { sub(/^# ?/, ""); print }
        else if (NF)   { exit }
    }' "$0" | sed '/./,$!d'
}

# ---------------------------------------------------------------- defaults
name=""
root="."
kind="lib"
dialect="contracted"
version="0.1.0"
pin="1.2"
license="GPL-3.0-or-later"
force=0
dry_run=0

# ---------------------------------------------------------------- arg parsing
while [ $# -gt 0 ]; do
    case "$1" in
        -C|--root)
            [ $# -ge 2 ] || die "option $1 needs a value"
            root="$2"; shift 2 ;;
        -k|--kind)
            [ $# -ge 2 ] || die "option $1 needs a value"
            kind="$2"; shift 2 ;;
        -d|--dialect)
            [ $# -ge 2 ] || die "option $1 needs a value"
            dialect="$2"; shift 2 ;;
        -V|--version)
            [ $# -ge 2 ] || die "option $1 needs a value"
            version="$2"; shift 2 ;;
        -P|--pin)
            [ $# -ge 2 ] || die "option $1 needs a value"
            pin="$2"; shift 2 ;;
        -L|--license)
            [ $# -ge 2 ] || die "option $1 needs a value"
            license="$2"; shift 2 ;;
        -f|--force)   force=1; shift ;;
        -n|--dry-run) dry_run=1; shift ;;
        -h|--help)    usage; exit 0 ;;
        --)           shift ;;
        -*)           die "unknown option: $1 (see --help)" ;;
        *)
            if [ -n "$name" ]; then die "unexpected extra arguments: $*"; fi
            name="$1"; shift ;;
    esac
done

# ---------------------------------------------------------------- validation
[ -n "$name" ] || { usage >&2; die "missing package name"; }

[[ "$name" =~ ^[a-z][a-z0-9]*(-[a-z0-9]+)*$ ]] \
    || die "package name '$name' must be kebab-case lowercase (e.g. 'paginate', 'cli-service')"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] \
    || die "version '$version' must be X.Y.Z (e.g. 0.1.0)"
[[ "$pin" =~ ^[0-9]+(\.[0-9]+)*$ ]] \
    || die "toolchain pin '$pin' must be version-shaped (e.g. 1.2)"
[ -n "$root" ] || die "--root must not be empty"

case "$kind" in
    lib|bin|workspace) ;;
    *) die "kind '$kind' must be lib | bin | workspace" ;;
esac
case "$dialect" in
    quick|contracted|proved) ;;
    *) die "dialect '$dialect' must be quick | contracted | proved (docs/03 §9)" ;;
esac

# Module-path form of the name: hyphens → underscores (examples/cli-service).
modname="${name//-/_}"
target="$root/$name"

# Comment-column padding for the manifest: trailing `#` comments line up at
# column 27 — the same column the root package.quasi uses — regardless of the
# chosen kind/dialect/pin lengths. Minimum one space before `#`.
pad_spaces() { # $1 = count (clamped ≥ 1) → a run of that many spaces
    local n="$1"; [ "$n" -lt 1 ] && n=1
    printf '%*s' "$n" ''
}
kindpad="$(pad_spaces "$((15 - ${#kind} ))")"
dialectpad="$(pad_spaces "$((15 - ${#dialect}))")"
pinpad="$(pad_spaces "$((15 - ${#pin}))")"

# ---------------------------------------------------------------- emit helper
# emit <relative-path> — writes the stdin content through placeholder
# substitution (__NAME__, __MODNAME__, __VERSION__, __PIN__, __LICENSE__,
# __KIND__, __DIALECT__), keeping existing files unless --force.
n_create=0; n_update=0; n_skip=0
emit() {
    rel="$1"
    dest="$target/$rel"
    if [ -e "$dest" ] && [ "$force" -eq 0 ]; then
        printf 'skip    %s\n' "$rel"
        n_skip=$((n_skip + 1))
        return 0
    fi
    if [ -e "$dest" ]; then
        printf 'update  %s\n' "$rel"
        n_update=$((n_update + 1))
    else
        printf 'create  %s\n' "$rel"
        n_create=$((n_create + 1))
    fi
    [ "$dry_run" -eq 1 ] && return 0
    content="$(cat)"
    out="${content//__NAME__/$name}"
    out="${out//__MODNAME__/$modname}"
    out="${out//__VERSION__/$version}"
    out="${out//__PIN__/$pin}"
    out="${out//__LICENSE__/$license}"
    out="${out//__KIND__/$kind}"
    out="${out//__DIALECT__/$dialect}"
    out="${out//__KINDPAD__/$kindpad}"
    out="${out//__DIALECTPAD__/$dialectpad}"
    out="${out//__PINPAD__/$pinpad}"
    mkdir -p "$(dirname "$dest")"
    printf '%s\n' "$out" > "$dest"
}

# ---------------------------------------------------------------- plan banner
if [ "$dry_run" -eq 1 ]; then
    printf 'would scaffold package '"'%s'"' into %s (kind=%s, dialect=%s)\n' \
        "$name" "$target" "$kind" "$dialect"
else
    printf 'scaffolding package '"'%s'"' into %s (kind=%s, dialect=%s)\n' \
        "$name" "$target" "$kind" "$dialect"
fi

# ---------------------------------------------------------------- manifest
emit package.quasi <<'EOF'
# package.quasi — the __NAME__ package manifest (see docs/10-pseudocode.md §15)
#
# Scaffolded by scripts/new-package.sh — re-running the scaffold is
# idempotent: existing files are kept, only what is missing is filled in.
name    = "__NAME__"
version = "__VERSION__"
quasi   = "__PIN__"__PINPAD__# toolchain pin — phase-0 language freeze; matches examples/
license = "__LICENSE__"

[deps]
std     = "__PIN__"__PINPAD__# std ships with the toolchain; pinned like any dep

[project]
kind    = "__KIND__"__KINDPAD__# lib | bin | workspace (docs/20-test-and-lifecycle.md §1b)
dialect = "__DIALECT__"__DIALECTPAD__# default dialect for new files (docs/03 §9: quick → contracted → proved)
surface = "lib.quasi"      # conventional package surface (docs/10 §2 skeleton)

[template]                 # re-scaffolding is reproducible + diffable (docs/20 §1b)
base       = "__KIND__"
options    = ["name", "dialect"]
invariants = ["manifest", "surface", "test_layer"]
EOF

# ---------------------------------------------------------------- module stubs
emit src/main.quasi <<'EOF'
// src/main.quasi — __NAME__ binary entry point (see docs/10-pseudocode.md §1).
// Wiring only: pick the real layer, hand it to the core surface.
#![dialect(__DIALECT__)]

pub fn main() -> void
    needs { std.sys.Stdio }
    fails { std.sys.IoError }
{
    let greeting = core.greet(name: "world")     // TODO: replace with the real wiring
    std.sys.Stdio.println(greeting.message)
}
EOF

emit src/lib.quasi <<'EOF'
// src/lib.quasi — the __NAME__ package's public surface
// (see docs/10-pseudocode.md §1).
// `use __MODNAME__` exposes this module's public items.
pub use core
pub use contracts
EOF

emit src/core/mod.quasi <<'EOF'
// src/core/mod.quasi — the module surface for `core` (what `use __MODNAME__.core`
// exposes): types + the pure core. The contract stub lives in the sibling
// `contracts` module (see docs/10-pseudocode.md §1).
#![dialect(__DIALECT__)]

/// The package's first public type — replace with the real domain model.
@derive(std.Json, Eq, Show)
pub struct Greeting {
    message: str,
}

/// The core entry: build a greeting. Tier 2 `#[total]`: terminates, never
/// panics; tier 3: the contracts are proofs, they never run (docs/10 §6).
#[total]
pub fn greet(name: str) -> Greeting
    intend { goal: "a non-empty greeting for any non-empty name" }
    requires { name.len() > 0 }
    ensures  { result.message.len() > 0 }
{
    Greeting { message: "hello, ${name}" }       // TODO: real body
}
EOF

# ---------------------------------------------------------------- contract stub
emit src/contracts.quasi <<'EOF'
// src/contracts.quasi — the contract stub for __NAME__ (tier 3;
// docs/04-verification-system.md §3a, docs/10 §6). Every public fn carries
// requires/ensures before `pkg publish` (QUASI7002: tier-3 contracts
// present). In `contracted`/`proved` dialects the contracts below are proof
// obligations — they never run (docs/03 §9).
#![dialect(__DIALECT__)]

/// Sample obligation: a bounded counter. Replace with the real contracts.
#[total]
pub fn bounded_count(steps: u64) -> u64
    intend { goal: "the count stays within the declared window" }
    requires { 1 <= steps && steps <= 100 }      // caller proves
    ensures  { 1 <= result && result <= 100 }    // callee proves
{
    steps                                        // obligation: trivially in range
}

// `quasi new` owes a passing `test "it runs"` (docs/10 §15); property tests
// may add `(seed: u64, mut random: std.rand.Tape)` (docs/20-test-and-lifecycle.md §1a).
test "it runs" {
    let g = core.greet(name: "quasi")
    assert g.message.len() > 0
    assert bounded_count(steps: 42) == 42
}
EOF

# ---------------------------------------------------------------- summary
if [ "$dry_run" -eq 1 ]; then
    printf 'dry run: %s would get %d file(s); nothing was written\n' "$target" \
        $((n_create + n_update + n_skip))
else
    printf 'scaffolded %s: %d create, %d update, %d keep\n' \
        "$target" "$n_create" "$n_update" "$n_skip"
    printf 'next: fill in src/core/mod.quasi + src/contracts.quasi, then run\n'
    printf '  quasi check / quasi test once the stage-0 toolchain is wired\n'
fi
