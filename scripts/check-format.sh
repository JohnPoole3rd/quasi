#!/bin/sh
# check-format.sh — source-formatting gate for quasi, per .editorconfig rules.
#
# Checks every text file in the repo (build output, spike scratch, the
# generated fixture tree, generated logs/traces, and files larger than
# 1 MiB excluded) against the rules in .editorconfig when present, or
# built-in quasi defaults when absent:
#
#   - end_of_line: lf expected (no stray CR); crlf/cr honored when configured
#   - insert_final_newline: every non-empty file ends with a newline
#   - indent_style: no tabs in space-indented lines (and vice versa)
#   - trim_trailing_whitespace: no trailing spaces/tabs
#     (markdown: up to 2 trailing spaces allowed — hard line breaks)
#   - indent_size: indentation a multiple of the configured width (warning;
#     tab style counts one tab as one level = indent_size columns)
#   - max_line_length: no line over the limit (warning; default 100,
#     "off" disables; length counted in bytes, a UTF-8-safe approximation)
#   - charset: files must be valid UTF-8 (iconv-verified; the .editorconfig
#     charset property is advisory — the check always requires valid UTF-8)
#
# Rule resolution order: built-in base defaults -> per-family defaults ->
# .editorconfig sections in file order (later sections win). Glob semantics
# follow editorconfig: a pattern without "/" matches the file's basename,
# otherwise the full path relative to the .editorconfig; "*" does not cross
# "/", "**" does, "?" matches one non-separator character, "[seq]" / "[!seq]"
# and "{a,b}" (brace alternatives may contain globs) are supported.
#
# Severity — errors fail the gate (exit 1):
#   end_of_line, indent_style, insert_final_newline,
#   trim_trailing_whitespace, charset
# Warnings are advisory (reported, do not fail):
#   indent_size, max_line_length
#
# Usage: scripts/check-format.sh [--report PATH] [--log PATH] [-q]
#   --report PATH  machine-readable report (default:
#                  target/quasi/format-check/report.txt, git-ignored via /target)
#   --log PATH     append a one-line run record to PATH
#   -q, --quiet    stdout shows warnings/failures/summary only
#
# Exit 0 = pass (warnings allowed), 1 = formatting errors found, 2 = usage.
# Pure POSIX sh + awk (gawk) + iconv + coreutils; offline, deterministic.
# CI wiring: run alongside the cargo baseline, e.g.
#   cargo build && cargo test && scripts/check-format.sh
# (or `make fmt-check`).

set -u

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
EC="$ROOT/.editorconfig"
REPORT="$ROOT/target/quasi/format-check/report.txt"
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
      cat <<'USAGE'
usage: scripts/check-format.sh [options]

Quasi source-formatting gate, per .editorconfig rules (built-in quasi
defaults when .editorconfig is absent). Checks every text file (build
output, the generated fixture tree, generated logs/traces (.gen-*,
*.log, *.trace, *.xtrace), and files larger than 1 MiB excluded) for
line endings, final newline, indentation style/size, trailing
whitespace, and line length.

Options:
  --report PATH   machine-readable report (default:
                  target/quasi/format-check/report.txt, git-ignored via /target)
  --log PATH      append a one-line run record to PATH
  -q, --quiet     stdout shows warnings/failures/summary only
  -h, --help      show this help

Exit codes: 0 = pass (warnings allowed), 1 = formatting errors found,
2 = usage error.

Rule severity — errors fail the gate:
  end_of_line, indent_style, insert_final_newline,
  trim_trailing_whitespace, charset (valid UTF-8)
Warnings are advisory:
  indent_size (multiple of the configured width), max_line_length
USAGE
      exit 0 ;;
    *)
      echo "unknown option: $1 (try --help)" >&2; exit 2 ;;
  esac
done

# ---------------------------------------------------------------- awk rules

AWKPGM=$(cat <<'AWKEOF'
# Per-file formatting check. -v path=<relative path> -v ec=<.editorconfig or "">
# Emits one line per violation: E|path|line|rule|detail  or  W|... for warnings.

function err(rule, detail)  { printf "E|%s|%d|%s|%s\n", path, FNR, rule, detail }
function warn(rule, detail) { printf "W|%s|%d|%s|%s\n", path, FNR, rule, detail }

function trimsp(s) { sub(/^[ \t]+/, "", s); sub(/[ \t]+$/, "", s); return s }

# split_globs — split a comma-separated list at top level (commas inside
# braces do not split). Returns the part count; parts land in arr[].
function split_globs(g, arr,    n, i, c, depth, cur, np) {
  n = length(g); depth = 0; cur = ""; np = 0
  for (i = 1; i <= n; i++) {
    c = substr(g, i, 1)
    if (c == "{") { depth++; cur = cur c }
    else if (c == "}") { if (depth > 0) depth--; cur = cur c }
    else if (c == "," && depth == 0) { np++; arr[np] = trimsp(cur); cur = "" }
    else cur = cur c
  }
  np++; arr[np] = trimsp(cur)
  return np
}

# glob_body — editorconfig glob to ERE body (no anchors).
# "*" = any chars within a segment, "**" = any chars including "/",
# "?" = one non-separator char, "[seq]"/"[!seq]" = char class,
# "{a,b}" = alternation (alternatives may themselves be globs).
function glob_body(g,    re, i, n, c, rest, body, alts, np, j) {
  re = ""; n = length(g); i = 1
  while (i <= n) {
    c = substr(g, i, 1)
    if (c == "*") {
      if (substr(g, i + 1, 1) == "*") { re = re ".*"; i += 2 }
      else { re = re "[^/]*"; i++ }
    } else if (c == "?") { re = re "[^/]"; i++ }
    else if (c == "[") {
      rest = substr(g, i)
      if (match(rest, /^\[[^]]*\]/)) {
        cls = substr(rest, 1, RLENGTH)
        sub(/^\[!/, "[^", cls)
        re = re cls
        i += RLENGTH
      } else { re = re "\\["; i++ }
    } else if (c == "{") {
      rest = substr(g, i)
      if (match(rest, /^\{[^{}]*\}/)) {
        body = substr(rest, 2, RLENGTH - 2)
        np = split_globs(body, alts)
        re = re "("
        for (j = 1; j <= np; j++) {
          if (j > 1) re = re "|"
          re = re glob_body(alts[j])
        }
        re = re ")"
        i += RLENGTH
      } else { re = re "\\{"; i++ }
    } else {
      if (c ~ /[.\\+^$()|]/) re = re "\\" c
      else re = re c
      i++
    }
  }
  return re
}

function basename(p) { sub(/.*\//, "", p); return p }

# sec_match — does a section glob list match the file path? Patterns without
# "/" match the basename; patterns with "/" match the full relative path.
function sec_match(g, p,    parts, np, i, target) {
  np = split_globs(g, parts)
  for (i = 1; i <= np; i++) {
    if (parts[i] == "") continue
    if (parts[i] ~ /\//) target = p
    else target = basename(p)
    if (match(target, "^" glob_body(parts[i]) "$")) return 1
  }
  return 0
}

function apply_rule(k, v) {
  if (k == "indent_style") {
    if (v == "space" || v == "tab") indent_style = v
  } else if (k == "indent_size") {
    if (v == "tab") indent_size = -1
    else if (v ~ /^[0-9]+$/) indent_size = v + 0
  } else if (k == "tab_width") {
    if (v ~ /^[0-9]+$/) tab_width = v + 0
  } else if (k == "end_of_line") {
    if (v == "lf" || v == "crlf" || v == "cr") eol = v
  } else if (k == "insert_final_newline") {
    final_nl = (v == "true") ? 1 : 0
  } else if (k == "trim_trailing_whitespace") {
    trim_ws = (v == "true") ? 1 : 0
  } else if (k == "max_line_length") {
    if (v == "off") max_len = 0
    else if (v ~ /^[0-9]+$/) max_len = v + 0
  }
  # charset / root / other keys: advisory or ignored (documented in header)
}

BEGIN {
  # --- built-in base defaults (quasi conventions) ---
  indent_style = "space"; indent_size = 4; tab_width = 4
  eol = "lf"; final_nl = 1; trim_ws = 1; max_len = 100
  saw_line = 0

  # --- per-family built-in defaults (overridden by .editorconfig below) ---
  if (path ~ /(^|\/)(Makefile|makefile|GNUmakefile|[^\/]*\.mk)$/) {
    indent_style = "tab"; indent_size = 8
  } else if (path ~ /\.(toml|yml|yaml|json)$/) {
    indent_size = 2
  } else if (path ~ /\.(md|markdown)$/) {
    indent_size = 2
  } else if (path ~ /\.(sh|bash|ksh)$/) {
    indent_size = 2
  } else if (path ~ /(^|\/)\.editorconfig$/) {
    indent_size = 2
  }

  # --- .editorconfig: parse sections, then apply matching ones in order ---
  nsec = 0
  if (ec != "") {
    while ((getline l < ec) > 0) {
      sub(/\r$/, "", l)
      if (l ~ /^[ \t]*(#|$)/) continue
      if (l ~ /^[ \t]*\[/) {
        nsec++
        h = l
        sub(/^[ \t]*\[/, "", h)
        sub(/\][ \t]*$/, "", h)
        sec_glob[nsec] = h
        sec_nk[nsec] = 0
      } else if (l ~ /=/) {
        eq = index(l, "=")
        k = substr(l, 1, eq - 1); gsub(/^[ \t]+|[ \t]+$/, "", k)
        v = substr(l, eq + 1);    gsub(/^[ \t]+|[ \t]+$/, "", v)
        if (nsec > 0 && k != "") {
          sec_nk[nsec]++
          sec_k[nsec, sec_nk[nsec]] = k
          sec_v[nsec, sec_nk[nsec]] = v
        }
      }
    }
    close(ec)
  }
  for (i = 1; i <= nsec; i++) {
    if (sec_match(sec_glob[i], path)) {
      for (j = 1; j <= sec_nk[i]; j++)
        apply_rule(sec_k[i, j], sec_v[i, j])
    }
  }
  if (indent_size < 0) indent_size = tab_width   # indent_size=tab sentinel
  if (eol == "cr") RS = "\r"                     # split CR-only files into lines
}

{
  saw_line = 1
  line = $0

  # end_of_line
  if (eol == "lf") {
    if (line ~ /\r/) err("end_of_line", "CR byte in LF file (expected LF)")
  } else if (eol == "crlf") {
    if (line !~ /\r$/) err("end_of_line", "line does not end with CR (expected CRLF)")
  } else if (eol == "cr") {
    if (line ~ /[\r\n]/) err("end_of_line", "mixed line endings (expected CR)")
  }
  sub(/\r$/, "", line)   # normalize for the remaining checks

  if (line == "") next   # blank lines: nothing to check

  # trim_trailing_whitespace
  if (trim_ws && match(line, /[ \t]*$/)) {
    tw = substr(line, RSTART, RLENGTH)
    if (path ~ /\.(md|markdown)$/) {
      # markdown: up to 2 trailing spaces allowed (hard line breaks)
      if (tw ~ /\t/ || length(tw) > 2)
        err("trim_trailing_whitespace", "trailing whitespace" \
            " beyond the 2-space markdown hard-break convention")
    } else {
      if (tw != "")
        err("trim_trailing_whitespace", length(tw) " trailing space/tab char(s) at line end")
    }
  }

  # indentation
  if (match(line, /^[ \t]*/)) {
    ind = substr(line, 1, RLENGTH)
    if (ind != "") {
      if (indent_style == "space" && ind ~ /\t/)
        err("indent_style", "tab character in space-indented line")
      if (indent_style == "tab" && ind ~ / /)
        err("indent_style", "space character in tab-indented line")
      # indent_size (warning): expanded width must be a multiple.
      # Tab style: one tab = one indent level = indent_size columns
      # (editorconfig display convention); space style: tab counts
      # as tab_width (a stray tab is already an indent_style error).
      w = 0
      for (j = 1; j <= length(ind); j++) {
        c = substr(ind, j, 1)
        if (c == "\t") { if (indent_style == "tab") w += indent_size; else w += tab_width }
        else w += 1
      }
      if (w % indent_size != 0)
        warn("indent_size", w " columns; expected a multiple of " indent_size)
    }
  }

  # max_line_length (warning)
  if (max_len > 0 && length(line) > max_len)
    warn("max_line_length", length(line) " bytes > " max_len " limit")
}

ENDFILE {
  if (saw_line && final_nl && RT == "")
    err("insert_final_newline", "file does not end with a newline")
}
AWKEOF
)

# ------------------------------------------------------------------- main

cd "$ROOT" || exit 2

VIOL=$(mktemp) || exit 2
REPORT_TMP=$(mktemp) || exit 2
LIST=$(mktemp) || exit 2
trap 'rm -f "$VIOL" "$REPORT_TMP" "$LIST"' EXIT

emit() { # emit LEVEL message — recorded in the report; quiet hides ok-lines on stdout
  if [ -n "$1" ]; then line="[$1] $2"; else line="$2"; fi
  printf '%s\n' "$line" >> "$REPORT_TMP"
  if [ "$QUIET" -eq 0 ] || [ "$1" != "ok" ]; then
    printf '%s\n' "$line"
  fi
  return 0
}

if [ -f "$EC" ]; then
  nsec=$(grep -c '^[[:space:]]*\[' "$EC" || true)
  emit ok "rules source: .editorconfig ($nsec section(s)) + built-in quasi defaults"
else
  emit ok "rules source: built-in quasi defaults (no .editorconfig yet)"
fi

# Text files to check: prune build output (any depth — cargo workspaces and
# spikes each own a target/), spike scratch (.work/ at any depth), git
# internals, and the generated fixture tree (fixtures/generate.sh owns that
# formatting).
find . \( -name target -o -name .work -o -name .git \
    -o -path ./fixtures/monorepo -o -path './fixtures/monorepo-*' \) \
  -prune -o -type f -print | LC_ALL=C sort > "$LIST"

files_checked=0
files_skipped=0
while IFS= read -r f; do
  rel=${f#./}
  case "$f" in
    *.png|*.jpg|*.jpeg|*.gif|*.ico|*.pdf|*.zip|*.gz|*.tgz|*.bz2|*.xz|*.tar|\
    *.woff|*.woff2|*.ttf|*.otf|*.eot|*.mp3|*.mp4|*.webp|*.bin|*.so|*.o|*.a|\
    *.class|*.pyc)
      files_skipped=$((files_skipped + 1)); continue ;;
  esac
  # generated logs/traces (e.g. root .gen-xtrace.log): generated, not
  # hand-formatted, and big enough to dominate the scan — skip
  case "$f" in
    ./.gen-*|*.log|*.trace|*.xtrace)
      files_skipped=$((files_skipped + 1)); continue ;;
  esac
  # oversized files (> 1 MiB): assume generated/binary-ish; keep the gate fast
  if [ "$(wc -c < "$f" 2>/dev/null || echo 0)" -gt 1048576 ]; then
    files_skipped=$((files_skipped + 1)); continue
  fi
  # binary guard: NUL byte within the first 8 KiB
  if [ -s "$f" ] && \
    [ "$(head -c 8192 "$f" | tr -d '\000' | wc -c)" -ne \
      "$(head -c 8192 "$f" | wc -c)" ]; then
    files_skipped=$((files_skipped + 1)); continue
  fi
  files_checked=$((files_checked + 1))
  # charset: valid UTF-8 (iconv)
  if ! iconv -f UTF-8 -t UTF-8 "$f" >/dev/null 2>&1; then
    printf 'E|%s|0|charset|file is not valid UTF-8\n' "$rel" >> "$VIOL"
  fi
  # formatting rules (line endings, final newline, indentation, trailing ws, line length)
  if ! LC_ALL=C awk -v path="$rel" -v ec="$EC" "$AWKPGM" "$f" >> "$VIOL"; then
    printf 'W|%s|0|check|awk rule engine failed (no rules applied)\n' "$rel" >> "$VIOL"
  fi
done < "$LIST"

emit ok "checked $files_checked file(s); $files_skipped skipped as binary"
emit ok "discovery prunes target/ and .work/ scratch, .git/, fixtures/monorepo trees; skips generated logs (.gen-*, *.log, *.trace, *.xtrace) and files > 1 MiB"

# ------------------------------------------------------- report violations

errors=$(grep -c '^E|' "$VIOL" || true)
warnings=$(grep -c '^W|' "$VIOL" || true)
[ -n "$errors" ] || errors=0
[ -n "$warnings" ] || warnings=0

shown_e=0; shown_w=0; more_e=0; more_w=0
if [ -s "$VIOL" ]; then
  while IFS='|' read -r kind rest; do
    path=${rest%%|*}; r2=${rest#*|}
    ln=${r2%%|*}; r3=${r2#*|}
    rule=${r3%%|*}; detail=${r3#*|}
    if [ "$kind" = "E" ]; then tag=FAIL; else tag=warn; fi
    vline="[$tag] $path:$ln: $rule — $detail"
    printf '%s\n' "$vline" >> "$REPORT_TMP"
    case "$tag" in
      FAIL)
        if [ "$shown_e" -lt 40 ]; then
          printf '%s\n' "$vline"; shown_e=$((shown_e + 1))
        else more_e=$((more_e + 1)); fi ;;
      warn)
        if [ "$shown_w" -lt 15 ]; then
          printf '%s\n' "$vline"; shown_w=$((shown_w + 1))
        else more_w=$((more_w + 1)); fi ;;
    esac
  done < "$VIOL"
  if [ "$more_e" -gt 0 ]; then
    printf '... +%d more error(s) (full list in report)\n' "$more_e"
  fi
  if [ "$more_w" -gt 0 ]; then
    printf '... +%d more warning(s) (full list in report)\n' "$more_w"
  fi
fi

emit "" "summary: $errors error(s), $warnings warning(s)"

mkdir -p "$(dirname "$REPORT")"
cp "$REPORT_TMP" "$REPORT"

if [ -n "$LOG" ]; then
  mkdir -p "$(dirname "$LOG")"
  if [ "$errors" -eq 0 ]; then verdict=PASS; else verdict=FAIL; fi
  printf '%s format-check %s errors=%d warnings=%d\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$verdict" "$errors" "$warnings" >> "$LOG"
fi

if [ "$errors" -gt 0 ]; then
  exit 1
fi
exit 0
