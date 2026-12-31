#!/bin/sh
# check-docs-as-data.sh — docs-as-data CI gate for quasi (QUASI7010 family).
#
# Validates the machine-readable halves of the documentation against the
# source of truth:
#
#   1. Guide cards (guides/NN-<topic>.md):
#      - >= 15 cards, unique NN prefix, required topics present (incl. proofs)
#      - first heading is "# quasi guide <topic>" matching the file slug
#      - every backticked docs/*.md deep-dive reference resolves
#      - every card is registered in SKILL.md; every guides/ path SKILL.md
#        references exists on disk
#      - kind-vocabulary parity: the canonical item kinds appear (backticked)
#        in the docs that define the grammar — warning level
#
#   2. Signature data (quasi-sig v1, spec: guides/16-signature-files.md):
#      - every *.sig file: record grammar — fixed field order, required
#        item/sig fields, known kinds, sig header = canonical declaration,
#        tier 1-5, versioned since
#      - every embedded <!-- BEGIN GENERATED: tag --> ... <!-- END GENERATED -->
#        block in markdown (fence-aware: examples inside code fences are
#        illustrative and skipped) parses with the same grammar
#      - when a package ships a .sig file, item paths are cross-checked
#        against the package's .quasi declarations (full normalized paths:
#        module-qualified source declarations vs sig item paths), both
#        directions (sig -> source = error, source -> sig = warning)
#
# Usage: scripts/check-docs-as-data.sh [--report PATH] [--log PATH] [-q]
#   --report PATH  machine-readable report (default:
#                  target/quasi/docs-check/report.txt, git-ignored via /target)
#   --log PATH     append a one-line run record to PATH (by convention a
#                  *.docs-check.log file; ad-hoc scratch may go to scripts/out/)
#   -q, --quiet    stdout shows warnings/failures/summary only
#
# Exit 0 = pass, 1 = drift found, 2 = usage error.
# CI wiring: run alongside the cargo baseline, e.g.
#   cargo build && cargo test && scripts/check-docs-as-data.sh

set -u

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2

REPORT="$ROOT/target/quasi/docs-check/report.txt"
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
usage: scripts/check-docs-as-data.sh [options]

Docs-as-data CI gate: guide cards (guides/) + signature data (*.sig files
and embedded BEGIN/END GENERATED blocks in markdown), validated against
the package sources.

Options:
  --report PATH   machine-readable report (default:
                  target/quasi/docs-check/report.txt, git-ignored via /target)
  --log PATH      append a one-line run record to PATH
  -q, --quiet     stdout shows warnings/failures/summary only
  -h, --help      show this help

Exit codes: 0 = pass (warnings allowed), 1 = drift found, 2 = usage error.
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

# quasi-sig v1 record grammar. Input: one sig file (or extracted embedded
# block). Output protocol: FAIL|<msg> per problem, ITEM|<kind>|<path> per
# record, SUMMARY|<label>|records=<n>|errors=<n> at end.
SIGCHECK_AWK='
BEGIN {
  nf = split("item sig needs fails requires ensures laws tier docs double since", F, " ")
  for (i = 1; i <= nf; i++) ORD[F[i]] = i
  nk = split("fn struct enum trait type const axiom service test macro policy embed refactor resource schedule env impl layer use plugin tenant boundary model", K, " ")
  for (i = 1; i <= nk; i++) KIND[K[i]] = 1
  ncw = split("item sig needs fails requires ensures laws tier docs double since", CL, " ")
  for (i = 1; i <= ncw; i++) CLAUSE[CL[i]] = 1
  inrec = 0; nrec = 0; nfail = 0; lastord = 0
  prev = ""; curkind = ""; curpath = ""
}
function bad(ln, msg) { nfail++; printf "FAIL|%s:%d: %s\n", label, ln, msg }
# sig_tail_ok — validate the signature part following [pub ]keyword name:
# generics <...>, params (...), annotation ": T", return "-> T", numeric
# constraints. Rejects clause keywords, braces, and body punctuation.
function sig_tail_ok(t,    s, i, nw, w) {
  s = t
  gsub(/[ \t]+/, " ", s)
  sub(/^ /, "", s); sub(/ $/, "", s)
  if (s == "") return 1
  while (match(s, /<[^<>]*>/)) s = substr(s, 1, RSTART - 1) substr(s, RSTART + RLENGTH)
  while (match(s, /\([^()]*\)/)) s = substr(s, 1, RSTART - 1) substr(s, RSTART + RLENGTH)
  if (s ~ /[<()]/) return 0            # unbalanced generics/params (a bare >
                                       # only arrives via ->, caught by tokens)
  nw = split(s, W, / /)
  for (i = 1; i <= nw; i++) {
    w = W[i]
    if (w == "") continue
    if (w in CLAUSE) return 0
    if (w ~ /^[A-Za-z_][A-Za-z0-9_]*(\.[A-Za-z_][A-Za-z0-9_]*)*$/) continue
    if (w ~ /^[0-9][0-9_.=]*$/) continue
    if (w == "->" || w == ":" || w == "," || w == "=") continue
    return 0
  }
  return 1
}
function close_rec() {
  if (!inrec) return
  if (!("sig" in seen)) bad(startln, "record has no sig field (sig is required)")
  inrec = 0
}
{
  line = $0
  sub(/\r$/, "", line)
  if (line ~ /^#/) next                                  # comment / format header
  if (line ~ /^[ \t]*$/) { close_rec(); next }           # blank: record separator
  if (line ~ /^ {4}[^ \t]/) {                            # 4-space continuation
    if (!inrec) { bad(NR, "4-space continuation line outside a record"); next }
    cont = line
    sub(/^ +/, "", cont)
    if (prev in rec) rec[prev] = rec[prev] " " cont
    else rec[prev] = cont
    next
  }
  tok = line
  sub(/[ \t].*$/, "", tok)
  val = line
  sub(/^[^ \t]+[ \t]*/, "", val)
  sub(/[ \t]+$/, "", val)
  if (!(tok in ORD)) {
    bad(NR, "unknown sig field \"" tok "\" (expected: item sig needs fails requires ensures laws tier docs double since)")
    next
  }
  if (val == "") { bad(NR, "field \"" tok "\" has no value"); next }
  if (!inrec) {
    inrec = 1; startln = NR; nrec++; lastord = 0; prev = ""
    delete seen; delete rec
    curkind = ""; curpath = ""
    if (tok != "item") bad(NR, "record must begin with item (found \"" tok "\")")
  }
  if (ORD[tok] < lastord)
    bad(NR, "field \"" tok "\" out of fixed order (after \"" prev "\"); order: item sig needs fails requires ensures laws tier docs double since")
  else
    lastord = ORD[tok]
  seen[tok] = 1
  prev = tok
  rec[tok] = val
  if (tok == "item") {
    ikind = val
    sub(/[ \t].*$/, "", ikind)
    ipath = val
    sub(/^[^ \t]+[ \t]+/, "", ipath)
    sub(/^[ \t]+/, "", ipath)
    sub(/[ \t]+$/, "", ipath)
    if (ipath == "")
      bad(NR, "item field has a kind but no path: \"" val "\"")
    else if (!(ikind in KIND))
      bad(NR, "unknown item kind \"" ikind "\" (expected: fn struct enum trait type const axiom service test macro policy embed refactor resource schedule env impl layer use plugin tenant boundary model)")
    else {
      curkind = ikind; curpath = ipath
      printf "ITEM|%s|%s\n", ikind, ipath
    }
  }
  if (tok == "sig") {
    # canonical declaration header: [pub ]keyword name [signature-part]
    # — header only: no clauses, no body; clauses belong in their own fields.
    sv = val
    if (sv == "pub" || sv ~ /^pub[ \t]/) {
      sub(/^pub[ \t]+/, "", sv)
      sub(/[ \t]+$/, "", sv)
    }
    if (match(sv, /^[A-Za-z]+/)) {
      kw = substr(sv, RSTART, RLENGTH)
      rest = substr(sv, RSTART + RLENGTH)
      sub(/^[ \t]+/, "", rest)
    } else { kw = ""; rest = "" }
    if (kw == "")
      bad(NR, "sig is not a declaration header (need [pub ]keyword name ...)")
    else if (!(kw in KIND))
      bad(NR, "sig header keyword \"" kw "\" is not a known kind")
    else {
      # name: identifier/dotted path, or quoted string (test items use their
      # string name as the canonical name)
      if (rest ~ /^"/) {
        if (match(rest, /^"[^"]*"/)) { signame = substr(rest, 1, RLENGTH); sigtail = substr(rest, RLENGTH + 1) }
        else { signame = ""; sigtail = "" }
      } else if (match(rest, /^[A-Za-z_][A-Za-z0-9_]*(\.[A-Za-z_][A-Za-z0-9_]*)*/)) {
        signame = substr(rest, 1, RLENGTH); sigtail = substr(rest, RLENGTH + 1)
      } else { signame = ""; sigtail = "" }
      if (signame == "")
        bad(NR, "sig header keyword \"" kw "\" is not followed by a valid name: \"" val "\"")
      else {
        if (curkind != "" && kw != curkind)
          bad(NR, "sig keyword \"" kw "\" does not match item kind \"" curkind "\"")
        # name vs item path: quoted item paths use the quoted string; dotted
        # paths allow the full path or its last segment in the sig header
        if (curpath ~ /^"/) {
          if (signame !~ /^"/)
            bad(NR, "item path is a quoted string but the sig name is not: " signame)
          else if (signame != curpath)
            bad(NR, "sig name " signame " does not match quoted item path " curpath)
        } else if (curpath != "") {
          if (signame ~ /^"/)
            bad(NR, "sig uses a quoted name but the item path is unquoted: \"" curpath "\"")
          else {
            # last segment = text after the last "." or "/", whichever comes
            # later (canonical dotted paths; slash-style module paths also OK)
            last = curpath
            sub(/^.*[./]/, "", last)
            if (signame != curpath && signame != last)
              bad(NR, "sig name \"" signame "\" does not match item path \"" curpath "\" (use the full path or its last segment)")
          }
        }
        # signature part: generics/params/annotation/return only — no clauses,
        # no braces, no body punctuation
        if (!sig_tail_ok(sigtail))
          bad(NR, "sig header \"" val "\" has an invalid signature part (no clauses or body; parameters in (...), return type after ->)")
      }
    }
  }
  if (tok == "tier" && val !~ /^[1-5]$/)
    bad(NR, "tier must be 1-5 (got \"" val "\")")
  if (tok == "since" && val !~ /^[0-9]+\.[0-9]+(\.[0-9]+)?$/)
    bad(NR, "since must be a version such as 1.2.3 (got \"" val "\")")
}
END {
  close_rec()
  printf "SUMMARY|%s|records=%d|errors=%d\n", label, nrec, nfail
}
'

# Fence-aware scanner for embedded generated blocks in markdown.
# Output: BLOCK|<tag>|<start-line>|<end-line>, UNCLOSED|<tag>|<line>,
# ORPHAN_END|<line>. Marker lines inside fenced code blocks are illustrative
# examples and are skipped.
EMBED_AWK='
BEGIN { fence = 0; pending = 0 }
{
  l = $0
  if (l ~ /^ *```/ || l ~ /^ *~~~/) { fence = !fence; next }
  if (fence) next
  # ignore inline-code spans: prose may document the marker pattern
  l2 = l
  gsub(/`[^`]*`/, "", l2)
  if (l2 ~ /<!-- *BEGIN GENERATED: *[A-Za-z0-9._-]+ *-->/) {
    if (pending) printf "UNCLOSED|%s|%d\n", ptag, pln
    t = l2
    sub(/^.*BEGIN GENERATED:[ \t]*/, "", t)
    sub(/[ \t]*-->.*$/, "", t)
    pending = 1; ptag = t; pln = NR
    next
  }
  if (l2 ~ /<!-- *END GENERATED -->/) {
    if (pending) { printf "BLOCK|%s|%d|%d\n", ptag, pln, NR; pending = 0 }
    else printf "ORPHAN_END|%d\n", NR
  }
}
END { if (pending) printf "UNCLOSED|%s|%d\n", ptag, pln }
'

# Extract declared item names (full normalized paths) from .quasi sources.
# Module-path convention (docs/10 §"The skeleton"): files and directories are
# modules — src/page/api.quasi is module page.api; a directory's mod.quasi is
# its surface (page/mod.quasi -> module page); entry files (main.quasi,
# lib.quasi) sit at the package root. Identifier declarations are
# module-qualified; quoted declaration names (test items) are canonical as the
# full quoted string.
DECL_AWK='
BEGIN {
  nk = split("fn struct enum trait type const axiom service test macro policy embed refactor resource schedule env impl layer use plugin tenant boundary model", K, " ")
  for (i = 1; i <= nk; i++) KIND[K[i]] = 1
}
function module_of(f,    m) {
  m = f
  if (pkgdir != "" && index(m, pkgdir "/") == 1) m = substr(m, length(pkgdir) + 2)
  sub(/^src\//, "", m)
  sub(/\/(mod|main|lib)\.quasi$/, "", m)   # surface/entry files -> containing dir
  sub(/^[^\/]*\.quasi$/, "", m)            # root entry file -> package root
  sub(/\.quasi$/, "", m)                   # page/api.quasi -> page/api
  gsub(/\//, ".", m)                       # page/api -> page.api
  return m
}
{
  line = $0
  gsub(/\t/, " ", line)
  sub(/\/\/.*$/, "", line)        # strip // and /// comments
  sub(/^ +/, "", line)            # top-level declarations only
  if (line == "") next
  n = split(line, T, / /)
  s = (T[1] == "pub") ? 2 : 1
  kw = T[s]
  nm = T[s + 1]
  if (!(kw in KIND)) next
  if (nm ~ /^"/) {
    # quoted declaration name (test items): canonical name is the full
    # quoted string, unqualified
    if (match(line, /"[^"]*"/))
      print substr(line, RSTART, RLENGTH)
  } else if (nm ~ /^[A-Za-z_]/) {
    # identifier or dotted path: keep the full path, module-qualified
    if (match(nm, /^[A-Za-z_][A-Za-z0-9_]*(\.[A-Za-z_][A-Za-z0-9_]*)*/)) {
      full = substr(nm, 1, RLENGTH)
      m = module_of(FILENAME)
      print (m == "" ? full : m "." full)
    }
  }
}
'

# ------------------------------------------------------------ check: guides

check_guides() {
  emit "" "== guide cards =="
  if [ ! -d "$ROOT/guides" ]; then
    err "guides/ directory is missing"
    return
  fi
  cards=$(find "$ROOT/guides" -maxdepth 1 -type f -name '[0-9][0-9]-*.md' | sort)
  if [ -z "$cards" ]; then
    err "no guide cards matching guides/NN-<topic>.md"
    return
  fi
  count=$(printf '%s\n' "$cards" | wc -l | tr -d ' ')
  if [ "$count" -lt 15 ]; then
    err "only $count guide card(s); >= 15 required"
  else
    ok "$count guide cards (>= 15 required)"
  fi

  topic_missing=0
  for topic in language ownership effects bytes packages concurrency testing \
               ui perf ffi style naming traps upgrading proofs; do
    found=0
    for f in $cards; do
      case "$f" in *-"$topic".md) found=1 ;; esac
    done
    if [ "$found" -eq 0 ]; then
      err "missing guide card for required topic: $topic"
      topic_missing=$((topic_missing + 1))
    fi
  done
  [ "$topic_missing" -eq 0 ] && ok "all 15 required topics have cards (incl. proofs)"

  dupes=$(printf '%s\n' "$cards" | sed 's|.*/||; s|-.*||' | sort | uniq -d)
  if [ -n "$dupes" ]; then
    for d in $dupes; do err "duplicate guide-card number: $d"; done
  fi

  e0=$errors
  for f in $cards; do
    b=$(basename "$f")
    slug=${b#[0-9][0-9]-}
    slug=${slug%.md}
    h=$(head -n 1 "$f")
    case "$h" in
      "# quasi guide $slug"|"# quasi guide $slug:"*|"# quasi guide $slug —"*|"# quasi guide $slug --"*) : ;;
      *) err "$b: first line must be \"# quasi guide $slug\" (got: $h)" ;;
    esac
    if ! grep -q 'Deep dive' "$f"; then
      err "$b: missing the \"> Deep dive:\" reference line"
    fi
    badrefs=$(grep -o '`docs/[A-Za-z0-9._-]*\.md`' "$f" | tr -d '`' | sort -u |
      while IFS= read -r r; do
        [ -e "$ROOT/$r" ] || printf '%s\n' "$r"
      done)
    if [ -n "$badrefs" ]; then
      for r in $badrefs; do err "$b: deep-dive ref does not resolve: $r"; done
    fi
    if ! grep -q "$b" "$ROOT/SKILL.md" 2>/dev/null; then
      err "$b: not registered in SKILL.md (guide registry, section 9)"
    fi
  done
  [ "$errors" -eq "$e0" ] && ok "every card: heading, deep-dive refs resolve, registered in SKILL.md"

  # SKILL.md registry must not point at missing cards.
  refs=$(grep -o '`guides/[0-9][0-9]-[a-z0-9-]*\.md`' "$ROOT/SKILL.md" 2>/dev/null | tr -d '`' | sort -u)
  if [ -z "$refs" ]; then
    err "SKILL.md references no guide cards"
  else
    badrefs=$(printf '%s\n' "$refs" | while IFS= read -r r; do
      [ -e "$ROOT/$r" ] || printf '%s\n' "$r"
    done)
    if [ -n "$badrefs" ]; then
      for r in $badrefs; do err "SKILL.md references a missing card: $r"; done
    fi
  fi

  # Kind-vocabulary parity: the canonical kinds must appear (backticked) in
  # the docs that define the grammar. Warning level — prose may legitimately
  # rephrase, but silent vocabulary drift is what this surfaces.
  kinds="fn struct enum trait type const axiom service test macro policy embed refactor resource schedule env impl layer use plugin tenant boundary model"
  e0=$errors; w0=$warnings
  for doc in guides/01-language.md SKILL.md guides/16-signature-files.md; do
    if [ ! -f "$ROOT/$doc" ]; then
      warn "$doc: missing (kind-vocabulary parity skipped)"
      continue
    fi
    for k in $kinds; do
      grep -q "\`$k\`" "$ROOT/$doc" || warn "$doc: kind vocabulary does not mention \`$k\`"
    done
  done
  [ "$errors" -eq "$e0" ] && [ "$warnings" -eq "$w0" ] && ok "kind-vocabulary parity across guide 01, SKILL.md, guide 16"
}

# ------------------------------------------------------- check: sig grammar

# run_sigcheck LABEL FILE — grammar-check one sig source; emits FAIL lines
# via err(), prints an ok summary when clean.
run_sigcheck() {
  label=$1
  src=$2
  # Fail loudly if the checker itself breaks (awk syntax error, missing
  # SUMMARY) — otherwise a broken program would pass every file vacuously.
  if ! out=$(awk -v label="$label" "$SIGCHECK_AWK" "$src" 2>&1); then
    err "$label: sig-grammar checker (awk) failed: $(printf '%s\n' "$out" | head -n 3 | tr '\n' '; ')"
    return 1
  fi
  if ! printf '%s\n' "$out" | grep -q '^SUMMARY|'; then
    err "$label: sig-grammar checker produced no SUMMARY line (checker broken?)"
    return 1
  fi
  msgs=$(printf '%s\n' "$out" | sed -n 's/^FAIL|//p')
  if [ -n "$msgs" ]; then
    while IFS= read -r m; do err "$m"; done <<MSGS
$msgs
MSGS
    return 1
  fi
  nrec=$(printf '%s\n' "$out" | awk -F'|' '/^SUMMARY/ { sub(/^records=/, "", $3); print $3 }')
  ok "$label: quasi-sig v1 grammar OK ($nrec record(s))"
  return 0
}

# --------------------------------------------- check: sig files + sources

check_sig_files() {
  emit "" "== signature files =="
  sigfiles=$(find "$ROOT" -type f -name '*.sig' \
    -not -path '*/target/*' -not -path '*/fixtures/monorepo*/*' -not -path '*/.git/*' | sort)
  if [ -z "$sigfiles" ]; then
    ok "no .sig files yet (stage-0 seed set lives in embedded blocks); grammar gate waits for the first generated sig"
    return
  fi
  for f in $sigfiles; do
    rel=${f#"$ROOT"/}
    e0=$errors
    run_sigcheck "$rel" "$f" || true
    [ "$errors" -eq "$e0" ] || continue

    # Cross-check against the package sources, both directions.
    pkgdir=$(dirname "$f")
    quasi=$(find "$pkgdir" -maxdepth 3 -type f -name '*.quasi' -not -path '*/target/*' | sort)
    [ -z "$quasi" ] && continue
    declared=$(awk "$DECL_AWK" $quasi | sort -u)
    if [ -z "$declared" ]; then
      ok "$rel: no declarations found in package sources — cross-check skipped"
      continue
    fi
    # keep the full normalized item path (dotted paths stay dotted; quoted
    # test names stay quoted) so different namespaces cannot collide
    itemnames=$(awk -v label="$rel" "$SIGCHECK_AWK" "$f" |
      awk '/^ITEM\|/ { p = $0; sub(/^ITEM\|[^|]*\|/, "", p); print p }' |
      sort -u | grep -v '^$' || true)

    t1=$(mktemp); t2=$(mktemp)
    printf '%s\n' "$itemnames" > "$t1"
    printf '%s\n' "$declared" > "$t2"
    if [ -s "$t1" ]; then
      only_sig=$(comm -23 "$t1" "$t2")
      if [ -n "$only_sig" ]; then
        # names may contain spaces (quoted test names): read whole lines,
        # in the current shell so error counters propagate
        while IFS= read -r n; do
          err "$rel: sig item \"$n\" is not declared in the package .quasi sources"
        done <<NAMES
$only_sig
NAMES
      fi
      only_src=$(comm -13 "$t1" "$t2")
      if [ -n "$only_src" ]; then
        while IFS= read -r n; do
          warn "$rel: declaration \"$n\" missing from the sig items (add it or mark intentional)"
        done <<NAMES
$only_src
NAMES
      fi
    fi
    rm -f "$t1" "$t2"
    [ "$errors" -eq "$e0" ] && ok "$rel: items cross-check against package sources"
  done
}

# -------------------------------------- check: embedded generated blocks

check_embedded() {
  emit "" "== embedded generated blocks =="
  mdfiles=$(find "$ROOT" -type f -name '*.md' \
    -not -path '*/target/*' -not -path '*/fixtures/monorepo*/*' -not -path '*/.git/*' | sort)
  if [ -z "$mdfiles" ]; then
    err "no markdown files found to scan for generated blocks"
    return
  fi
  nblocks=0
  for f in $mdfiles; do
    rel=${f#"$ROOT"/}
    scan=$(awk "$EMBED_AWK" "$f")
    [ -n "$scan" ] || continue
    probs=$(printf '%s\n' "$scan" | sed -n 's/^\(UNCLOSED\|ORPHAN_END\)|.*/&/p')
    if [ -n "$probs" ]; then
      while IFS= read -r p; do
        kind=${p%%|*}
        rest=${p#*|}
        ln=${rest##*|}
        tag=${rest%|*}
        case "$kind" in
          UNCLOSED)   err "$rel: BEGIN GENERATED block (line $ln, tag \"$tag\") has no END GENERATED marker" ;;
          ORPHAN_END) err "$rel: END GENERATED marker at line $ln has no matching BEGIN" ;;
        esac
      done <<PROBS
$probs
PROBS
    fi
    tags=$(printf '%s\n' "$scan" | awk -F'|' '/^BLOCK/ { print $2 }')
    if [ -n "$tags" ]; then
      dupes=$(printf '%s\n' "$tags" | sort | uniq -d)
      if [ -n "$dupes" ]; then
        for d in $dupes; do err "$rel: duplicate generated-block tag: $d"; done
      fi
    fi
    while IFS= read -r bl; do
      [ -n "$bl" ] || continue
      tag=${bl#BLOCK|}
      tag=${tag%%|*}
      rest2=${bl#*|*|}
      s=${rest2%%|*}
      e=${rest2##*|}
      tmp=$(mktemp)
      sed -n "$((s + 1)),$((e - 1))p" "$f" > "$tmp"
      run_sigcheck "$rel (block \"$tag\")" "$tmp" || true
      rm -f "$tmp"
      nblocks=$((nblocks + 1))
    done <<BLOCKS
$(printf '%s\n' "$scan" | grep '^BLOCK|' || true)
BLOCKS
  done
  if [ "$nblocks" -gt 0 ]; then
    ok "scanned markdown for BEGIN/END GENERATED blocks; $nblocks block(s) grammar-checked"
  else
    ok "no embedded generated blocks found (markers checked when they appear)"
  fi
}

# ------------------------------------------------------------------- main

check_guides
check_sig_files
check_embedded

emit "" "summary: $errors error(s), $warnings warning(s)"

mkdir -p "$(dirname "$REPORT")"
cp "$REPORT_TMP" "$REPORT"

if [ -n "$LOG" ]; then
  mkdir -p "$(dirname "$LOG")"
  if [ "$errors" -eq 0 ]; then verdict=PASS; else verdict=FAIL; fi
  printf '%s docs-as-data %s errors=%d warnings=%d\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$verdict" "$errors" "$warnings" >> "$LOG"
fi

if [ "$errors" -gt 0 ]; then
  exit 1
fi
exit 0
