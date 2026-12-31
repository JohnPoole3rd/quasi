#!/usr/bin/env bash
#
# fixtures/generate.sh — regenerate the Phase-0 synthetic dogfood monorepo.
#
# Deterministic + idempotent by construction: every run deletes the output
# tree and rebuilds it byte-for-byte from fixed vocabulary tables and integer
# arithmetic only. No clock, no $RANDOM, no filesystem-order dependence —
# re-running twice produces no diff.
#
# Output: fixtures/monorepo/ — a ~100k-line synthetic Quasi monorepo used as
# the standing benchmark corpus for the "< 1 s check+test" gates (docs/08
# Phase 0, P1-8). Layout follows docs/10-pseudocode.md §1 (skeleton), §2
# (declaration slots), §6 (totality attributes), §15 (packages); the tier
# ladder is docs/03-language-design.md (tiers 1-5).
#
# Knobs (edit here, then re-run):
#   - REPO_GROUPS / *_PKGS tables: group + package names.
#   - tier formula per group (gen_package): verification-tier mix.
#   - mods / items formulas: volume control toward the ~100k-line target.
#
# Usage:
#   ./fixtures/generate.sh            # clean rebuild of fixtures/monorepo
#   MONOREPO_OUT=/tmp/x ./fixtures/generate.sh   # override output root
#
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
out="${MONOREPO_OUT:-$here/monorepo}"

rm -rf "$out"
mkdir -p "$out"

# ---------------------------------------------------------------- vocabulary
# All selection is deterministic arithmetic over (group index, package index,
# module index, item index) — nothing here may use a clock or an RNG.

VERBS=(compute parse validate transform merge split filter index encode decode aggregate normalize)
FN_NOUNS=(item entry record batch token shard cursor window payload event summary snapshot)
STRUCT_NOUNS=(Item Entry Record Batch Token Shard Cursor Window Payload Event Summary Snapshot)
ENUM_NOUNS=(Status Kind Mode State Level Class Shape Outcome)
TYPE_NOUNS=(Ref Key Set Map View Bag List Pair Group Tag)
USES=(std.text std.json std.collections std.time std.units)
FIELDS=("id: u64" "name: str" "count: u64" "total: u64" "label: str" "active: bool" "created: u64" "parent_id: u64" "tags: Vec<str>" "note: Option<str>")
ERRORS=(Malformed NotFound Conflict Unavailable Invalid Timeout Denied Corrupt)
SERVICES=(std.sys.Fs std.sys.Net std.sys.Clock std.rand std.log std.cache std.queue std.store)
MOD_NAMES=(core surface pipeline storage views rules policy steps flow engine)

REPO_GROUPS=(core services domain verified apps edge)
CORE_PKGS=(ids text collections time money units geometry encoding hashing ordering compare validation)
SVC_PKGS=(http filesys clock random logging cache queue mail storage metrics tracing config)
DOM_PKGS=(catalog orders invoices shipping accounts pricing inventory returns discounts taxes fulfillment subscriptions)
VER_PKGS=(pagination search ledger authz quota scheduling routing dedup limits retries batching consistency)
APP_PKGS=(dashboard gateway batch relay report admin ingest export notify monitor pipeline worker)
EDGE_PKGS=(iot fieldkit sync tenant sensor beacon kiosk device mesh outpost depot courier)

group_pkgs() { # $1 = group name; prints one package name per line, in order
    case "$1" in
        core)     printf '%s\n' "${CORE_PKGS[@]}" ;;
        services) printf '%s\n' "${SVC_PKGS[@]}" ;;
        domain)   printf '%s\n' "${DOM_PKGS[@]}" ;;
        verified) printf '%s\n' "${VER_PKGS[@]}" ;;
        apps)     printf '%s\n' "${APP_PKGS[@]}" ;;
        edge)     printf '%s\n' "${EDGE_PKGS[@]}" ;;
        *)        echo "unknown group: $1" >&2; return 1 ;;
    esac
}

# ---------------------------------------------------------------- helpers

write_manifest() { # $1 dir  $2 group  $3 pkg  $4 group-index  $5 pkg-index  $6 tier
    local dir="$1" g="$2" p="$3" gi="$4" pi="$5" tier="$6"
    mkdir -p "$dir"
    {
        printf '# package.quasi — %s (%s group, tier %s)\n' "$p" "$g" "$tier"
        printf '# Synthetic dogfood package; regenerate with fixtures/generate.sh.\n'
        printf 'name    = "%s"\n' "$p"
        printf 'version = "0.%s.%s"\n' "$gi" "$pi"
        printf 'quasi   = "1.0"            # toolchain pin — the language version targeted\n'
        printf '\n'
        printf '[deps]\n'
        printf 'std     = "1.0"            # std ships with the toolchain; pinned like any dep\n'
        # Domain-level packages lean on core packages (deterministic pick).
        case "$g" in
            domain|verified|apps|edge)
                local core
                core="${CORE_PKGS[$(( (gi + pi) % ${#CORE_PKGS[@]} ))]}"
                printf '%-9s= "0.0.%s"\n' "$core" "$gi"
                ;;
        esac
    } > "$dir/package.quasi"
}

write_lib() { # $1 dir  $2 pkg  $3.. module names
    local dir="$1" p="$2"
    shift 2
    mkdir -p "$dir/src"
    {
        printf '// src/lib.quasi — the %s package'"'"'s public surface (re-exports)\n' "$p"
        printf '//\n'
        printf '// Generated dogfood module tree; syntax per docs/10-pseudocode.md.\n'
        local m
        for m in "$@"; do
            printf 'pub use %s.%s\n' "$p" "$m"
        done
    } > "$dir/src/lib.quasi"
}

write_main() { # $1 dir  $2 pkg
    local dir="$1" p="$2"
    mkdir -p "$dir/src"
    {
        printf '// src/main.quasi — binary entry point\n'
        printf 'pub fn main() -> void\n'
        printf '    needs { std.sys.Stdio }\n'
        printf '{\n'
        printf '    std.sys.Stdio.println("%s: ready")\n' "$p"
        printf '}\n'
    } > "$dir/src/main.quasi"
}

write_mod_surface() { # $1 dir  $2 pkg  $3.. module names
    local dir="$1" p="$2"
    shift 2
    mkdir -p "$dir/src"
    {
        printf '// src/%s/mod.quasi — module surface for %s (what `use %s` exposes)\n' "$p" "$p" "$p"
        local m
        for m in "$@"; do
            printf 'use %s.%s\n' "$p" "$m"
        done
    } > "$dir/src/mod.quasi"
}

# write_module <dir> <pkg> <PascalPkg> <module> <group-index> <pkg-index> <mod-index> <tier>
write_module() {
    local dir="$1" p="$2" pc="$3" m="$4" gi="$5" pi="$6" mi="$7" tier="$8"
    local f="$dir/src/$p/$m.quasi"
    local n_items=$(( 17 + pi % 6 + tier ))   # volume knob: items per module
    local h fc=0 t
    mkdir -p "$dir/src/$p"
    {
        printf '// src/%s/%s.quasi — %s\n' "$p" "$m" "$m"
        printf '//\n'
        printf '// Generated dogfood module (fixtures/generate.sh); tier %s package.\n' "$tier"
        printf '\n'
        printf 'use %s\n' "${USES[$(( (mi + pi) % ${#USES[@]} ))]}"
        printf 'use %s\n' "${USES[$(( (mi + pi + 2) % ${#USES[@]} ))]}"
        printf '\n'
        printf 'pub const DEFAULT_%s: u64 = %s\n' "$(printf '%s' "$m" | tr 'a-z' 'A-Z')" "$(( 8 + (mi + pi) % 24 ))"
        printf 'pub const MAX_%s: u64 = %s\n' "$(printf '%s' "$m" | tr 'a-z' 'A-Z')" "$(( 64 + (mi + pi) % 192 ))"

        # Tier-5 packages: a law-carrying trait in the first module.
        if [ "$tier" -ge 5 ] && [ "$mi" -eq 0 ]; then
            printf '\n'
            printf 'pub trait %sOrdering: Ord {\n' "$pc"
            printf '    fn rank(self, other: Self) -> u64\n'
            printf '    laws { reflexive, antisymmetric, transitive }   // proved at tier 5\n'
            printf '}\n'
        fi

        local i kind fn_name verb noun sig svc err prop
        for (( i = 0; i < n_items; i++ )); do
            kind=$(( i % 7 ))
            case "$kind" in
                0) # struct
                    h=$(( (i * 37 + mi * 11 + 3) % 100 ))
                    printf '\n'
                    printf 'pub struct %s%s {\n' "$pc" "${STRUCT_NOUNS[$(( i % ${#STRUCT_NOUNS[@]} ))]}"
                    local nf=$(( 3 + h % 3 )) k
                    for (( k = 0; k < nf; k++ )); do
                        printf '    %s,\n' "${FIELDS[$(( (i + k) % ${#FIELDS[@]} ))]}"
                    done
                    if [ "$tier" -ge 5 ]; then
                        printf '    ghost bounded: { count >= 0 }        // vanishes at runtime\n'
                    fi
                    printf '}\n'
                    ;;
                1) # enum
                    h=$(( (i * 17 + mi * 7 + 5) % 100 ))
                    printf '\n'
                    printf 'pub enum %s%s {\n' "$pc" "${ENUM_NOUNS[$(( i % ${#ENUM_NOUNS[@]} ))]}"
                    case $(( h % 4 )) in
                        0) printf '    Active,\n    Paused,\n    Closed\n' ;;
                        1) printf '    Pending,\n    Shipped,\n    Delivered,\n    Cancelled\n' ;;
                        2) printf '    Low,\n    Medium,\n    High,\n    Critical\n' ;;
                        *) printf '    Local,\n    Remote,\n    Hybrid\n' ;;
                    esac
                    printf '}\n'
                    ;;
                2) # type — newtype or refinement
                    h=$(( (i * 23 + mi * 5 + 1) % 100 ))
                    printf '\n'
                    if [ $(( h % 2 )) -eq 0 ]; then
                        printf 'pub type %s%s : u64\n' "$pc" "${TYPE_NOUNS[$(( i % ${#TYPE_NOUNS[@]} ))]}"
                    else
                        printf 'pub type %s%s : u64 where 1..=999\n' "$pc" "${TYPE_NOUNS[$(( i % ${#TYPE_NOUNS[@]} ))]}"
                    fi
                    ;;
                *) # fn — four per seven slots; signature cycles through five templates
                    fc=$(( fc + 1 ))
                    verb="${VERBS[$(( fc % ${#VERBS[@]} ))]}"
                    noun="${FN_NOUNS[$(( (fc + fc / 12) % ${#FN_NOUNS[@]} ))]}"
                    fn_name="${verb}_${noun}"
                    sig=$(( fc % 5 ))
                    h=$(( (fc * 29 + mi * 13 + 11) % 100 ))
                    printf '\n'
                    # Tier >= 2: totality attribute (cheapest rung, docs/03 §tiers).
                    if [ "$tier" -ge 2 ]; then
                        if [ $(( h % 3 )) -eq 0 ]; then
                            printf '#[never_panics]\n'
                        else
                            printf '#[total]\n'
                        fi
                        if [ "$tier" -ge 2 ] && [ $sig -ge 1 ] && [ $(( h % 3 )) -eq 1 ]; then
                            printf '#[unconfined]   // may perform IO; termination still required\n'
                        fi
                    fi
                    printf 'pub fn %s' "$fn_name"
                    case "$sig" in
                        0) printf '(count: u64) -> u64\n' ;;
                        1) printf '(items: Vec<%s%s>) -> Vec<%s%s>\n' "$pc" "${STRUCT_NOUNS[1]}" "$pc" "${STRUCT_NOUNS[1]}" ;;
                        2) printf '(input: str) -> Result<%s%s, %s>\n' "$pc" "${STRUCT_NOUNS[10]}" "${ERRORS[$(( h % ${#ERRORS[@]} ))]}"
                           printf '    fails { %s }\n' "${ERRORS[$(( h % ${#ERRORS[@]} ))]}" ;;
                        3) svc="${SERVICES[$(( h % ${#SERVICES[@]} ))]}"
                           printf '(req: %s%s) -> Result<%s%s, %s>\n' "$pc" "${STRUCT_NOUNS[8]}" "$pc" "${STRUCT_NOUNS[1]}" "${ERRORS[$(( (h + 3) % ${#ERRORS[@]} ))]}"
                           printf '    needs { %s }\n' "$svc"
                           printf '    fails { %s }\n' "${ERRORS[$(( (h + 3) % ${#ERRORS[@]} ))]}" ;;
                        *) printf '(flags: Vec<str>) -> bool\n' ;;
                    esac
                    # Tier >= 3: intent + contract (Layer S props, docs/04 §3a).
                    if [ "$tier" -ge 3 ]; then
                        if [ $(( h % 2 )) -eq 0 ]; then
                            printf '    intend { goal: "%s the %s for %s" }\n' "$verb" "$noun" "$p"
                        fi
                        case "$sig" in
                            0) printf '    requires { count > 0 }\n    ensures  { result * 2 >= count }\n' ;;
                            1) printf '    requires { !items.is_empty() }\n    ensures  { result.len() <= items.len() }\n' ;;
                            2) printf '    requires { !input.is_empty() }\n    ensures  { result.ok().is_some() }\n' ;;
                            3) printf '    requires { req.id > 0 }\n    ensures  { result.ok().is_some() }\n' ;;
                            *) printf '    requires { !flags.is_empty() }\n    ensures  { result || flags.is_empty() }\n' ;;
                        esac
                    fi
                    # Body — straight-line, or labeled act sequence (docs/10 §0 rule 2).
                    printf '{\n'
                    if [ $(( h % 2 )) -eq 0 ]; then
                        case "$sig" in
                            0)
                                printf '    let scaled = count * 4\n'
                                printf '    scaled + 1\n' ;;
                            1)
                                printf '    act prepare {\n'
                                printf '        let prepared = items\n'
                                printf '    }\n'
                                printf '    act finalize {\n'
                                printf '        let polished = prepared\n'
                                printf '    }\n'
                                printf '    polished\n' ;;
                            2)
                                printf '    let trimmed = std.text.trim(input)\n'
                                printf '    Ok(%s%s { label: trimmed })\n' "$pc" "${STRUCT_NOUNS[10]}" ;;
                            3)
                                printf '    let served = std.sys.Net.send(req)?\n'
                                printf '    Ok(served)\n' ;;
                            *)
                                printf '    flags.len() > 0\n' ;;
                        esac
                    else
                        case "$sig" in
                            0)
                                printf '    mut acc: u64 = 0\n'
                                printf '    mut i: u64 = 0\n'
                                printf '    while i < count {\n'
                                printf '        acc += i\n'
                                printf '        i += 1\n'
                                printf '    }\n'
                                printf '    acc\n'
                                ;;
                            *)
                                printf '    let prepared = %s(count)\n' "$verb"
                                printf '    prepared\n' ;;
                        esac
                    fi
                    printf '}\n'
                    ;;
            esac
        done

        # Tier >= 3: property tests with generated inputs (tier-3/4 rung).
        if [ "$tier" -ge 3 ]; then
            t=$(( 1 + (mi + tier) % 2 ))
            local tt=0
            for (( tt = 0; tt < t; tt++ )); do
                h=$(( (tt * 41 + mi * 19 + pi * 7 + 3) % 100 ))
                printf '\n'
                if [ "$tier" -ge 4 ]; then
                    printf '// model: bounded inputs 1..=64 — tier-4 model-check seam\n'
                fi
                printf 'test "it round-trips the %s" (seed: u64, mut random: std.rand.Tape) {\n' "${FN_NOUNS[$(( (mi + tt) % 8 ))]}"
                printf '    let sample = random.pick(1..=64)\n'
                printf '    let out = %s_%s(sample)\n' "${VERBS[$(( (mi + tt) % 8 ))]}" "${FN_NOUNS[$(( (mi + tt) % 8 ))]}"
                case $(( h % 4 )) in
                    0) printf '    assert out >= 0\n' ;;
                    1) printf '    assert out <= 64 * 64\n' ;;
                    2) printf '    assert out == out\n' ;;
                    *) printf '    assert out >= sample\n' ;;
                esac
                printf '}\n'
            done
        fi
    } > "$f"
}

# ---------------------------------------------------------------- monorepo

# Root workspace manifest + generated README.
gen_root() {
    local g p members=""
    for g in "${REPO_GROUPS[@]}"; do
        while read -r p; do
            local entry="    \"$g/$p\""
            if [ -z "$members" ]; then
                members="$entry"
            else
                members="$members,
$entry"
            fi
        done <<< "$(group_pkgs "$g")"
    done
    {
        printf '# workspace.quasi — the dogfood monorepo (generated by fixtures/generate.sh)\n'
        printf 'members = [\n'
        printf '%s\n' "$members"
        printf ']\n'
    } > "$out/workspace.quasi"

    cat > "$out/README.md" <<'EOF'
# Dogfood monorepo (generated)

Synthetic ~100k-line Quasi monorepo — the standing benchmark corpus for the
Phase 0–2 "< 1 s check+test" gates (docs/08 roadmap, P1-8). Do not edit by
hand: regenerate with `fixtures/generate.sh` (idempotent, deterministic).

## Shape

- 6 groups × 12 packages = 72 packages: `core/`, `services/`, `domain/`,
  `verified/`, `apps/`, `edge/`.
- Mixed verification tiers (docs/03-language-design.md):
  - `core`, `services` — tiers 1–2 (types/effects; totality attributes)
  - `domain` — tiers 2–3 (+ contracts)
  - `verified` — tiers 3–5 (contracts, property tests, ghosts + laws)
  - `apps` — tiers 1–3 (binary entry points with effects)
  - `edge` — tiers 2–3 (constrained-target flavor)
- Every package follows the docs/10 §1 skeleton: `package.quasi` manifest +
  `src/lib.quasi` (+ `src/main.quasi` for apps) + a `src/<pkg>/` module tree.

## Measuring

`quasi check --grades` against this tree should report a tier mix covering
the ladder, and a one-line edit must re-check + test in under 1 s (the
Phase 1–2 gate this fixture exists to measure).
EOF
}

# ---------------------------------------------------------------- driver

gen_root

gi=0
for g in "${REPO_GROUPS[@]}"; do
    pi=0
    while read -r p; do
        # Tier mix per group (docs/03 ladder); deterministic per package.
        case "$g" in
            core)     tier=$(( 1 + pi % 2 )) ;;          # 1..2
            services) tier=$(( 1 + pi % 2 )) ;;          # 1..2
            domain)   tier=$(( 2 + pi % 2 )) ;;          # 2..3
            verified) tier=$(( 3 + pi % 3 )) ;;          # 3..5
            apps)     tier=$(( 1 + pi % 3 )) ;;          # 1..3
            edge)     tier=$(( 2 + pi % 3 )) ;;          # 2..4
        esac
        pc="${p^}"                                        # PascalCase for type names
        dir="$out/$g/$p"

        # Module plan: 6..10 modules per package, names cycled with offset.
        mods=$(( 6 + pi % 5 ))
        mod_names=()
        m_idx=0
        while [ "$m_idx" -lt "$mods" ]; do
            mod_names+=("${MOD_NAMES[$(( (m_idx + pi) % ${#MOD_NAMES[@]} ))]}")
            m_idx=$(( m_idx + 1 ))
        done

        write_manifest "$dir" "$g" "$p" "$gi" "$pi" "$tier"
        write_lib "$dir" "$p" "${mod_names[@]}"
        write_mod_surface "$dir" "$p" "${mod_names[@]}"
        [ "$g" = "apps" ] && write_main "$dir" "$p"

        mi=0
        while [ "$mi" -lt "$mods" ]; do
            write_module "$dir" "$p" "$pc" "${mod_names[$mi]}" "$gi" "$pi" "$mi" "$tier"
            mi=$(( mi + 1 ))
        done
        pi=$(( pi + 1 ))
    done <<< "$(group_pkgs "$g")"
    gi=$(( gi + 1 ))
done

# Report: line count + package count, so the ~100k-line target is verifiable.
lines=$(find "$out" -type f -exec cat {} + | wc -l)
pkgs=$(find "$out" -name package.quasi | wc -l)
printf 'generated %s packages, %s lines under %s\n' "$pkgs" "$lines" "$out"
