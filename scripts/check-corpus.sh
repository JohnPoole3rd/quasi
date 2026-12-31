#!/bin/sh
# check-corpus.sh — Layer-S benchmark corpus gate for quasi.
#
# Validates corpus/layer-s/ against the frozen phase-0 conventions
# (docs/08-roadmap.md deliverable 2, docs/44 §5, docs/46 §4, docs/49 §5):
#
#   1. Layout: corpus/layer-s/ and corpus/layer-s/MANIFEST.md must exist.
#   2. File naming: every corpus file is NNN-<slug>.quasi — a 3-digit
#      number, a kebab-case slug, .quasi extension. MANIFEST.md is the
#      only non-numbered file allowed.
#   3. Numbering: numbers are unique; gaps are warned about (numbering
#      may be reserved, but silence is not).
#   4. Contract headers: the first non-empty line of each file is a
#      // comment carrying the file's NNN number, and the file carries
#      at least one contract clause (requires / ensures).
#   5. MANIFEST consistency: every corpus file is referenced by number
#      in MANIFEST.md, and every MANIFEST reference resolves to a file.
#      When MANIFEST spells out NNN-<slug> (inline or as a table row),
#      the slug must match the filename exactly. Each referencing
#      MANIFEST line should carry a decidability + discharge verdict
#      (warned, not fatal — the table shape may evolve).
#   6. Size gate: < 30 contracts is a warning (roadmap floor; a miss
#      is logged, not absorbed — docs/46 §4).
#
# Usage: scripts/check-corpus.sh [corpus-dir]   (default: corpus/layer-s
# relative to the repo root; an explicit dir may be absolute or cwd-relative)
# Options: -h, --help
# Exit: 0 when no errors (warnings allowed), 1 on any error, 2 usage error.
set -u

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2

dir=""
while [ $# -gt 0 ]; do
    case "$1" in
        -h|--help)
            cat <<'USAGE'
usage: scripts/check-corpus.sh [corpus-dir]

Layer-S benchmark corpus gate: file naming (NNN-<slug>.quasi), unique
numbering, contract headers (// comment + requires/ensures), MANIFEST.md
consistency, and the >= 30-contract size floor (warning only).

Options:
  corpus-dir   directory to check (default: corpus/layer-s relative to the
               repo root; may be absolute or relative to the cwd)
  -h, --help   show this help

Exit codes: 0 = pass (warnings allowed), 1 = errors found, 2 = usage error.
USAGE
            exit 0 ;;
        --)
            shift ;;
        -*)
            echo "check-corpus.sh: unknown option: $1 (try --help)" >&2
            exit 2 ;;
        *)
            if [ -n "$dir" ]; then
                echo "check-corpus.sh: unexpected extra argument: $1 (try --help)" >&2
                exit 2
            fi
            dir=$1
            shift ;;
    esac
done
if [ -z "$dir" ]; then
    dir="$ROOT/corpus/layer-s"
fi

manifest="$dir/MANIFEST.md"
errors=0
warnings=0

err() {
    echo "[FAIL] $*"
    errors=$((errors + 1))
}

warn() {
    echo "[warn] $*"
    warnings=$((warnings + 1))
}

# --- 1. layout ------------------------------------------------------------

if [ ! -d "$dir" ]; then
    err "corpus directory '$dir' not found (expected corpus/layer-s/ per docs/08)"
    exit 1
fi
if [ ! -f "$manifest" ]; then
    err "MANIFEST.md not found in '$dir' (per-contract decidability + discharge verdicts required)"
    exit 1
fi

# --- 2-4. per-file naming, numbering, contract headers ---------------------

tmp_files=$(mktemp) || exit 1
tmp_refs=$(mktemp) || exit 1
trap 'rm -f "$tmp_files" "$tmp_refs"' EXIT

found=0
for f in "$dir"/*.quasi; do
    [ -f "$f" ] || continue
    found=$((found + 1))
    base=${f##*/}
    num=${base%%-*}
    slug=${base%.quasi}
    slug=${slug#*-}

    # 2. file naming: NNN-<kebab-slug>.quasi
    if ! printf '%s' "$base" | grep -Eq '^[0-9]{3}-[a-z0-9]+(-[a-z0-9]+)*\.quasi$'; then
        err "$base: bad name — expected NNN-<slug>.quasi (3-digit number, kebab-case slug), e.g. 001-page-count-covers.quasi"
        continue
    fi

    # 4. contract header: first non-empty line is a // comment with the NNN
    first=$(grep -m1 '[^[:space:]]' "$f" || true)
    if [ -z "$first" ]; then
        err "$base: empty file — no contract header"
    else
        case "$first" in
            //*)
                if ! printf '%s' "$first" | grep -q -- "$num"; then
                    err "$base: header comment '$first' does not carry the file number $num"
                fi
                ;;
            *)
                err "$base: first non-empty line is not a // comment header: $first"
                ;;
        esac
    fi

    # 4. at least one contract clause (requires / ensures)
    if ! grep -Eqw 'requires|ensures' "$f"; then
        err "$base: no contract clause found (expected 'requires' and/or 'ensures')"
    fi

    printf '%s %s\n' "$num" "$slug" >> "$tmp_files"
done

if [ "$found" -eq 0 ]; then
    err "no *.quasi contract files in '$dir' (expected >= 30 per docs/46 §4)"
fi

# 3. numbering: uniqueness + gaps (warn)
if [ -s "$tmp_files" ]; then
    dups=$(cut -d' ' -f1 "$tmp_files" | sort | uniq -d)
    for n in $dups; do
        err "duplicate corpus number $n — each NNN must name exactly one contract file"
    done
    gaps=$(cut -d' ' -f1 "$tmp_files" | sort -un | awk '
        NR > 1 && $1 != prev + 1 { printf "%s%03d and %03d", sep, prev, $1; sep = ", " }
        { prev = $1 }')
    if [ -n "$gaps" ]; then
        warn "numbering gap in corpus ($gaps) — reserved numbers are fine, silence is not"
    fi
    firstnum=$(cut -d' ' -f1 "$tmp_files" | sort -u | head -n 1)
    if [ -n "$firstnum" ] && [ "$firstnum" != "001" ]; then
        warn "corpus numbering starts at $firstnum, not 001 — leading numbers unaccounted"
    fi
fi

# --- 5. MANIFEST consistency ------------------------------------------------

# Reference shapes recognised in MANIFEST.md (slug may be empty when the
# manifest carries number-only table rows):
#   a) inline token: 001-page-count-covers or 001-page (one word is a valid
#      slug); the token may sit anywhere on a line — after ordinary
#      punctuation, inside **bold**, or as a whole table cell
#   b) table row:    | 001 | page-count-covers | ... |  or  | 001 | page | ... |
#      or number-only: | 001 | ... |  (a slug cell that re-spells the number,
#      | 001 | 001-page-count-covers |, normalizes to the same slug)
{
    grep -oE '(^|[^[:alnum:]])[0-9]{3}-[a-z0-9]+(-[a-z0-9]+)*' "$manifest" |
        sed 's/^[^0-9]//' |
        sed 's/-/ /'
    grep -E '^\|[[:space:]]*[0-9]{3}([[:space:]]|\|)' "$manifest" |
        sed -E '
            s/^\|[[:space:]]*([0-9]{3})[[:space:]]*\|[[:space:]]*([0-9]{3}-)?([a-z0-9]+(-[a-z0-9]+)*)[[:space:]]*\|.*/\1 \3/
            t
            s/^\|[[:space:]]*([0-9]{3})[[:space:]]*\|.*/\1 /
        '
} | sort -u > "$tmp_refs"

if [ ! -s "$tmp_refs" ]; then
    err "MANIFEST.md references no corpus contracts (expected NNN-<slug> tokens or table rows keyed by NNN)"
else
    # every file referenced by number (slug consistency is checked in the
    # manifest->file pass below, keyed per number, to keep the report readable)
    while read -r fnum fslug; do
        if ! awk -v n="$fnum" '$1 == n { found = 1 } END { exit !found }' "$tmp_refs"; then
            err "$fnum-$fslug.quasi: not referenced in MANIFEST.md"
        fi
    done < "$tmp_files"

    # every MANIFEST reference resolves to a file, and spelled-out slugs match
    for mnum in $(cut -d' ' -f1 "$tmp_refs" | sort -u); do
        if ! awk -v n="$mnum" '$1 == n { found = 1 } END { exit !found }' "$tmp_files"; then
            err "MANIFEST.md references $mnum but no $mnum-<slug>.quasi file exists in '$dir'"
            continue
        fi
        fslug=$(awk -v n="$mnum" '$1 == n { print $2; exit }' "$tmp_files")
        slugs=$(awk -v n="$mnum" '$1 == n && $2 != "" { print $2 }' "$tmp_refs" | sort -u)
        n_slugs=$(printf '%s\n' $slugs | grep -c . || true)
        if [ "$n_slugs" -eq 0 ]; then
            continue  # number-only references: no slug constraint
        elif [ "$n_slugs" -gt 1 ]; then
            err "MANIFEST.md gives multiple different slugs for $mnum: $(printf '%s ' $slugs)— one kebab slug must ship"
        else
            if [ "$slugs" != "$fslug" ]; then
                err "MANIFEST.md references $mnum-$slugs but the file on disk is $mnum-$fslug.quasi"
            fi
        fi
    done

    # each referencing line carries a decidability + discharge verdict (warn)
    thin=$(grep -nE '[0-9]{3}-[a-z0-9]|^\|[[:space:]]*[0-9]{3}[[:space:]]*\|' "$manifest" |
        grep -viE 'decid|discharge|discharged|undischarged' |
        grep -vE '^[0-9]+:[[:space:]]*\|?[[:space:]]*:?-+' || true)
    if [ -n "$thin" ]; then
        warn "some MANIFEST.md contract lines lack a decidability/discharge verdict keyword (decid*, discharge*):"
        printf '%s\n' "$thin" | sed 's/^/    /'
    fi
fi

# --- 6. size gate (warning) ---------------------------------------------------

if [ "$found" -gt 0 ] && [ "$found" -lt 30 ]; then
    warn "corpus has $found contracts (< 30 roadmap floor, docs/46 §4) — add contracts before freeze"
fi

# --- summary -------------------------------------------------------------------

if [ "$found" -gt 0 ] && [ "$errors" -eq 0 ]; then
    echo "[ok] $dir: $found contract(s), naming/numbering/MANIFEST consistent"
fi
echo "summary: $errors error(s), $warnings warning(s)"
if [ "$errors" -gt 0 ]; then
    exit 1
fi
exit 0
