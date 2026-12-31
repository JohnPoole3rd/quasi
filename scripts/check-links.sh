#!/bin/sh
# check-links.sh — markdown cross-link CI gate for quasi.
#
# Validates every markdown cross-link in docs/, guides/, and the repo-root
# *.md files:
#
#   1. Inline links [label](target) and images ![alt](target):
#      - external targets (scheme:... URLs, protocol-relative //...) are skipped
#      - local targets resolve relative to the file's directory (or from the
#        repo root when written /...); the path must exist on disk
#      - optional "titles" and <angle-bracket> targets are supported
#      - a %20 fallback is tried when the literal path does not resolve
#   2. Reference-style links [label][ref], [label][] (collapsed), [label]
#      (shortcut):
#      - every used ref must have a [ref]: definition in the same file
#        (undefined full/collapsed refs are errors, undefined shortcut refs
#        are warnings — they render as literal text but may be intentional)
#      - every definition's target must resolve (same rules as inline)
#      - definitions that are never used are warnings
#   3. Anchors (#fragment):
#      - the file part must exist; the fragment is validated against the
#        target file's headings — ATX and setext headings (GitHub-style
#        slug: lowercase, punctuation stripped, spaces -> hyphens) and
#        explicit <a name/id="..."> anchors
#      - fragment-only links (#...) are validated against the source file
#
# Fence-aware: link syntax inside fenced code blocks is illustrative and is
# skipped, as are inline `code` spans (including multi-line ones) and
# task-list checkboxes — same convention as the other gates. Undefined
# reference names are reported once per file to keep the report readable.
#
# Usage: scripts/check-links.sh [--report PATH] [--log PATH] [-q]
#   --report PATH  machine-readable report (default:
#                  target/quasi/link-check/report.txt, git-ignored via /target)
#   --log PATH     append a one-line run record to PATH (by convention a
#                  *.link-check.log file; ad-hoc scratch may go to scripts/out/)
#   -q, --quiet    stdout shows warnings/failures/summary only
#
# Exit 0 = pass, 1 = broken links found, 2 = usage error.
# CI wiring: run alongside the cargo baseline, e.g.
#   cargo build && cargo test && scripts/check-docs-as-data.sh && scripts/check-links.sh

set -u

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2

REPORT="$ROOT/target/quasi/link-check/report.txt"
LOG=""
QUIET=0

while [ $# -gt 0 ]; do
  case "$1" in
    --report)
      if [ $# -lt 2 ] || [ -z "$2" ]; then
        echo "usage: --report needs a path (try --help)" >&2; exit 2
      fi
      REPORT=$2; shift 2 ;;
    --log)
      if [ $# -lt 2 ] || [ -z "$2" ]; then
        echo "usage: --log needs a path (try --help)" >&2; exit 2
      fi
      LOG=$2; shift 2 ;;
    -q|--quiet) QUIET=1; shift ;;
    -h|--help)
      cat <<USAGE
usage: scripts/check-links.sh [options]

Markdown cross-link gate over docs/, guides/, and repo-root *.md files:
inline/reference/image links must resolve, #anchors must match headings.

Options:
  --report PATH   machine-readable report (default:
                  target/quasi/link-check/report.txt, git-ignored via /target)
  --log PATH      append a one-line run record to PATH
  -q, --quiet     stdout shows warnings/failures/summary only
  -h, --help      show this help

Exit codes: 0 = pass (warnings allowed), 1 = broken links found,
2 = usage error.
USAGE
      exit 0 ;;
    *) echo "unknown option: $1 (try --help)" >&2; exit 2 ;;
  esac
done

errors=0
warnings=0
REPORT_TMP=$(mktemp)
trap 'rm -f "$REPORT_TMP"' EXIT

emit() { # emit LEVEL message — recorded in the report; quiet hides ok-lines on stdout
  if [ -n "$1" ]; then line="[$1] $2"; else line="$2"; fi
  printf '%s\n' "$line" >> "$REPORT_TMP"
  if [ "$QUIET" -eq 0 ] || [ "$1" != "ok" ]; then
    printf '%s\n' "$line"
  fi
  return 0
}
ok()   { emit ok "$1"; }
warn() { warnings=$((warnings + 1)); emit warn "$1"; }
err()  { errors=$((errors + 1)); emit FAIL "$1"; }

# ---------------------------------------------------------------- awk programs

# Per-file link scanner. Fence-aware (fenced code blocks are illustrative and
# skipped); inline `code` spans are stripped before matching. Emits:
#   INLINE|<line>|<target>          [label](target) and ![alt](target)
#   REFDEF|<line>|<name>|<target>   [name]: target
#   REFUSE|<line>|<refname>|<kind>  [label][ref] / [label][] / [label]
#   COUNTS|<inline>|<refdef>|<refuse>
LINKSCAN_AWK='
BEGIN { fence = 0; incode = 0; ninline = 0; nrefdef = 0; nrefuse = 0 }

function strip_title(t,   q) {
  sub(/[ \t]+"[^"]*"[ \t]*$/, "", t)
  q = sprintf("%c", 39)
  sub("[ \t]" q "[^" q "]*" q "[ \t]*$", "", t)
  return t
}

{
  line = $0
  sub(/\r$/, "", line)
  if (line ~ /^ *(```|~~~)/) { fence = !fence; next }
  if (fence) next

  # multi-line inline code span: if the previous line left a span open,
  # resume scanning after this line'"'"'s closing backtick
  if (incode) {
    p = index(line, "`")
    if (p == 0) next              # whole line is still inside the code span
    line = substr(line, p + 1)    # close the span here; scan the rest
    incode = 0
  }

  # reference definition line: [ref]: target
  if (line ~ /^[ \t]*\[[^][]+\]:/) {
    name = line
    sub(/^[ \t]*\[/, "", name)
    sub(/\]:.*$/, "", name)
    if (substr(name, 1, 1) == "^") next   # footnote [^n]: definition - not a link ref
    tgt = line
    sub(/^[ \t]*\[[^][]+\]:[ \t]*/, "", tgt)
    tgt = strip_title(tgt)
    sub(/^</, "", tgt)
    sub(/>$/, "", tgt)
    sub(/^[ \t]+/, "", tgt)
    sub(/[ \t]+$/, "", tgt)
    printf "REFDEF|%d|%s|%s\n", NR, name, tgt
    nrefdef++
    next
  }

  # headings: a bare [label] there is decorative, not a shortcut ref
  isheading = (line ~ /^ {0,3}#{1,6}([ \t]|$)/) ? 1 : 0

  # char scan for bracket constructs; backticks open inline code spans
  n = length(line)
  i = 1
  while (i <= n) {
    c = substr(line, i, 1)
    if (c == "`") {
      # skip to the closing backtick of the span; unclosed -> the rest of
      # the line is code and the span continues on the next line
      p = i + 1
      while (p <= n && substr(line, p, 1) != "`") p++
      if (p > n) { incode = 1; break }
      i = p + 1
      continue
    }
    if (c != "[") { i++; continue }
    # find the matching ] (labels may nest)
    j = i + 1; depth = 1
    while (j <= n && depth > 0) {
      d = substr(line, j, 1)
      if (d == "[") depth++
      else if (d == "]") depth--
      j++
    }
    if (depth > 0) { i++; continue }   # unbalanced [ — ignore
    label = substr(line, i + 1, j - i - 2)
    nxt = (j <= n) ? substr(line, j, 1) : ""
    if (nxt == "(") {
      # inline link / image: target = balanced-paren text after ](
      k = j + 1; pdepth = 1; p = k
      while (p <= n && pdepth > 0) {
        d = substr(line, p, 1)
        if (d == "(") pdepth++
        else if (d == ")") pdepth--
        p++
      }
      if (pdepth > 0) { i++; continue }   # unbalanced ( — ignore
      tgt = substr(line, k, p - k - 1)
      tgt = strip_title(tgt)
      sub(/^</, "", tgt)
      sub(/>$/, "", tgt)
      sub(/^[ \t]+/, "", tgt)
      sub(/[ \t]+$/, "", tgt)
      printf "INLINE|%d|%s\n", NR, tgt
      ninline++
      i = p
      continue
    }
    if (nxt == "[") {
      # full or collapsed reference: [label][ref] / [label][]
      k = j + 1; rdepth = 1; q = k
      while (q <= n && rdepth > 0) {
        d = substr(line, q, 1)
        if (d == "[") rdepth++
        else if (d == "]") rdepth--
        q++
      }
      if (rdepth > 0) { i++; continue }   # unbalanced ] — ignore
      reftxt = substr(line, k, q - k - 1)
      if (reftxt == "") reftxt = label
      kind = "full"
      if (reftxt == label) kind = "collapsed"
      printf "REFUSE|%d|%s|%s\n", NR, reftxt, kind
      nrefuse++
      i = q
      continue
    }
    # shortcut reference [label]; skip footnote-style [^1], task-list
    # checkboxes ([ ], [x], [X]), empty labels, and heading lines
    if (!isheading && label !~ /^\^/ && label ~ /[^ \t]/ && label !~ /^[xX]$/) {
      printf "REFUSE|%d|%s|shortcut\n", NR, label
      nrefuse++
    }
    i = j
  }
}

END {
  printf "COUNTS|%d|%d|%d\n", ninline, nrefdef, nrefuse
}
'

# Anchor extractor for one file. Fence-aware. Emits one bare anchor
# candidate per line: the GitHub-style slug and the lowercased raw text,
# so both shapes can be matched against a link fragment.
ANCHORS_AWK='
BEGIN { fence = 0; prev = "" }

function slugify(t,   s) {
  s = tolower(t)
  gsub(/[^a-z0-9 _-]/, "", s)
  gsub(/ +/, "-", s)
  return s
}

{
  line = $0
  sub(/\r$/, "", line)
  if (line ~ /^ *(```|~~~)/) { fence = !fence; next }
  if (fence) { prev = ""; next }

  # setext heading: text line followed by === or --- underline
  if (prev != "" && line ~ /^ {0,3}(=+|-+)[ \t]*$/) {
    t = prev
    sub(/^ *#+[ \t]*/, "", t)
    sub(/[ \t]*$/, "", t)
    if (t != "") {
      printf "%s\n", slugify(t)
      printf "%s\n", tolower(t)
    }
    prev = ""
    next
  }

  if (line ~ /^ {0,3}#{1,6}([ \t]|$)/) {
    t = line
    sub(/^ *#+[ \t]*/, "", t)
    sub(/[ \t]+#+[ \t]*$/, "", t)
    sub(/[ \t]*$/, "", t)
    if (t != "") {
      printf "%s\n", slugify(t)
      printf "%s\n", tolower(t)
    }
    prev = ""
    next
  }

  # explicit HTML anchors
  if (line ~ /<a[ \t]/) {
    if (match(line, /(name|id)="[^"]+"/)) {
      v = substr(line, RSTART, RLENGTH)
      sub(/^[^"]*"/, "", v)
      sub(/"$/, "", v)
      if (v != "") {
        printf "%s\n", slugify(v)
        printf "%s\n", tolower(v)
      }
    }
  }

  prev = (line ~ /[^ \t]/) ? line : ""
}
'

# ------------------------------------------------------------------- helpers

# check_target REL LINE TARGET ABS_SOURCE SELF_ANCHORS
# Resolve one link target: skip externals, check existence (with a %20
# fallback), and validate #fragments against the target file's headings.
check_target() {
  rel=$1; line=$2; t=$3; src=$4; self_anchors=$5

  # strip fragment, then query
  frag=""
  case "$t" in
    *'#'*) frag=${t#*'#'}; t=${t%%'#'*} ;;
  esac
  path=${t%%'?'*}

  if [ -z "$path" ]; then
    if [ -n "$frag" ]; then
      # fragment-only link: anchor inside the source file itself
      want=$(printf '%s' "$frag" | tr 'A-Z' 'a-z')
      if ! printf '%s\n' "$self_anchors" | grep -qxF -- "$want"; then
        err "$rel:$line: anchor #$frag not found in this file"
      fi
    else
      err "$rel:$line: empty link target"
    fi
    return
  fi

  # external schemes (http:, mailto:, ...) and protocol-relative //host are skipped
  case "$path" in
    //*|[A-Za-z][A-Za-z0-9+.-]*:*) return ;;
  esac

  # local path: relative to the file's directory, or root-relative when /-led
  d=$(dirname -- "$src")
  if [ "${path#/}" = "$path" ]; then
    resolved="$d/$path"
  else
    resolved="$ROOT/$path"
  fi

  # %20 fallback: percent-encoded spaces are common in hand-written links
  if [ ! -e "$resolved" ] && printf '%s' "$path" | grep -q '%'; then
    decoded=$(printf '%s' "$path" | sed 's/%20/ /g')
    if [ "${path#/}" = "$path" ]; then
      alt="$d/$decoded"
    else
      alt="$ROOT/$decoded"
    fi
    [ -e "$alt" ] && resolved="$alt"
  fi

  if [ -e "$resolved" ]; then
    # anchor check when the target is markdown and carries a fragment
    if [ -n "$frag" ] && printf '%s' "$path" | grep -q '\.md$'; then
      tgt_anchors=$(awk "$ANCHORS_AWK" "$resolved")
      want=$(printf '%s' "$frag" | tr 'A-Z' 'a-z')
      if ! printf '%s\n' "$tgt_anchors" | grep -qxF -- "$want"; then
        err "$rel:$line: anchor #$frag not found in $path"
      fi
    fi
  else
    err "$rel:$line: link target does not resolve: $t"
  fi
}

# ---------------------------------------------------------------------- main

emit "" "== markdown cross-links: docs/, guides/, repo root =="

missing=0
for d in docs guides; do
  if [ ! -d "$ROOT/$d" ]; then
    err "missing directory: $d/ (markdown cross-links cannot be checked there)"
    missing=1
  fi
done

mdfiles=$(
  { find "$ROOT/docs" -type f -name '*.md' -not -path '*/target/*' 2>/dev/null
    find "$ROOT/guides" -type f -name '*.md' 2>/dev/null
    find "$ROOT" -maxdepth 1 -type f -name '*.md' 2>/dev/null
  } | sort -u
)

if [ -z "$mdfiles" ]; then
  err "no markdown files found in docs/, guides/, or the repo root"
else
  nfiles=$(printf '%s\n' "$mdfiles" | wc -l | tr -d ' ')
  ninline=0; nrefdef=0; nrefuse=0

  while IFS= read -r f; do
    [ -n "$f" ] || continue
    rel=${f#"$ROOT"/}
    tmp=$(mktemp)
    awk "$LINKSCAN_AWK" "$f" > "$tmp"
    self_anchors=$(awk "$ANCHORS_AWK" "$f")

    counts=$(awk -F'|' '$1 == "COUNTS" { print $2 "|" $3 "|" $4 }' "$tmp" | head -n 1)
    if [ -n "$counts" ]; then
      ninline=$((ninline + $(printf '%s' "$counts" | cut -d'|' -f1)))
      nrefdef=$((nrefdef + $(printf '%s' "$counts" | cut -d'|' -f2)))
      nrefuse=$((nrefuse + $(printf '%s' "$counts" | cut -d'|' -f3)))
    fi

    # phase 1: inline links + images
    while IFS= read -r rec; do
      [ -n "$rec" ] || continue
      case "$rec" in
        INLINE\|*)
          rest=${rec#INLINE|}
          ln=${rest%%|*}
          tgt=${rest#*|}
          check_target "$rel" "$ln" "$tgt" "$f" "$self_anchors"
          ;;
      esac
    done <<RECS
$(grep '^INLINE|' "$tmp" || true)
RECS

    # phase 2: reference definitions (targets) + usage checks
    defnames=$(awk -F'|' '$1 == "REFDEF" { print $3 }' "$tmp")
    while IFS= read -r rec; do
      [ -n "$rec" ] || continue
      case "$rec" in
        REFDEF\|*)
          rest=${rec#REFDEF|}
          ln=${rest%%|*}
          mid=${rest#*|}
          tgt=${mid#*|}
          check_target "$rel" "$ln" "$tgt" "$f" "$self_anchors"
          ;;
      esac
    done <<RECS
$(grep '^REFDEF|' "$tmp" || true)
RECS

    # phase 3: reference usages must have definitions in the same file
    # (each undefined ref name is reported once per file)
    ref_reported=""
    while IFS= read -r rec; do
      [ -n "$rec" ] || continue
      case "$rec" in
        REFUSE\|*)
          rest=${rec#REFUSE|}
          ln=${rest%%|*}
          mid=${rest#*|}
          name=${mid%%|*}
          kind=${mid#*|}
          if printf '%s\n' "$ref_reported" | grep -qxF -- "$name"; then
            continue
          fi
          ref_reported="$ref_reported
$name"
          if ! printf '%s\n' "$defnames" | grep -qxiF -- "$name"; then
            if [ "$kind" = "shortcut" ]; then
              warn "$rel: shortcut reference \"[$name]\" has no [ref]: definition (renders as literal text)"
            else
              err "$rel:$ln: reference \"[$name]\" is used but never defined in this file"
            fi
          fi
          ;;
      esac
    done <<RECS
$(grep '^REFUSE|' "$tmp" || true)
RECS

    # phase 4: definitions that are never used (case-insensitive, GitHub-style)
    while IFS= read -r n; do
      [ -n "$n" ] || continue
      if ! grep '^REFUSE|' "$tmp" | awk -F'|' -v want="$n" 'tolower($3) == tolower(want)' | grep -q .; then
        warn "$rel: reference definition \"[$n]\" is never used"
      fi
    done <<NAMES
$defnames
NAMES

    rm -f "$tmp"
  done <<FILES
$mdfiles
FILES

  ok "scanned $nfiles markdown file(s) in docs/, guides/, and the repo root"
  if [ "$errors" -eq 0 ] && [ "$warnings" -eq 0 ]; then
    ok "all links resolve: $ninline inline, $nrefdef reference-definition, $nrefuse reference-usage"
  fi
fi

emit "" "summary: $errors error(s), $warnings warning(s)"

mkdir -p "$(dirname "$REPORT")"
cp "$REPORT_TMP" "$REPORT"

if [ -n "$LOG" ]; then
  mkdir -p "$(dirname "$LOG")"
  if [ "$errors" -eq 0 ]; then verdict=PASS; else verdict=FAIL; fi
  printf '%s links %s errors=%d warnings=%d\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$verdict" "$errors" "$warnings" >> "$LOG"
fi

if [ "$errors" -gt 0 ]; then
  exit 1
fi
exit 0
