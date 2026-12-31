#!/bin/sh
# bench/run.sh — check+test wall-clock benchmark on the dogfood fixture.
#
# Measures what the roadmap gates will be judged against (docs/08 Phase 1
# "Done when", P1-8 in docs/16-critique-fixes.md): wall-clock of
# `quasi check` + `quasi test` over the committed ~100k-line dogfood
# monorepo (fixtures/monorepo), for two workloads:
#
#   full  — the fixture as committed (throughput baseline)
#   edit  — a scratch copy with one deterministic line appended to
#           core/ids/src/lib.quasi (the "one-line change → < 1 s check+test"
#           gate workload)
#
# Every verb invocation is timed with a nanosecond clock and logged to
# results/<tag>.tsv; the summary + gate verdict are computed mechanically
# from those rows — never hand-written.
#
# Modes (auto-detected by an untimed probe of `quasi check`):
#   scaffold — stage-0 stub CLI; timings measure harness plumbing only
#   full     — real check/test verbs (Phase 1+); timings are performance data
#
# Exit codes:
#   0  every sample ran and was recorded; gate verdict computed (pass or miss)
#   1  the run completed but a recording is incomplete
#   2  harness/data error (missing fixture, build failure, bad arguments)
#
# Usage: run.sh [--check] [--samples N] [--gate-ms MS] [--strict]
#   --check     validate inputs + print the plan, write nothing
#   --samples N timed samples per workload (default 3)
#   --gate-ms N gate for the edit workload, in ms (default 1000)
#   --strict    exit 1 when the gate is missed (default: record-only)
#
# Env: BENCH_TAG (result file tag; default UTC timestamp),
#      BENCH_BIN (pre-built quasi binary; skips the cargo build)

set -u

BENCH_DIR=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$BENCH_DIR/.." && pwd)

FIXTURE="$ROOT/fixtures/monorepo"
RESULTS_DIR="$BENCH_DIR/results"
TMP_DIR="$BENCH_DIR/.tmp"

err() { printf 'bench: %s\n' "$1" >&2; }
die() { err "$1"; exit 2; }

is_uint() {
  case "$1" in
    ''|*[!0-9]*) return 1 ;;
    *) return 0 ;;
  esac
}

# --- arguments ---------------------------------------------------------------

SAMPLES=3
GATE_MS=1000
STRICT=0
CHECK_ONLY=0

while [ $# -gt 0 ]; do
  arg=$1
  shift
  case "$arg" in
    --check)  CHECK_ONLY=1 ;;
    --strict) STRICT=1 ;;
    --samples)
      [ $# -gt 0 ] || die "--samples needs a value"
      SAMPLES=$1
      shift ;;
    --gate-ms)
      [ $# -gt 0 ] || die "--gate-ms needs a value"
      GATE_MS=$1
      shift ;;
    *) die "unknown argument: $arg" ;;
  esac
done

is_uint "$SAMPLES" || die "--samples must be a positive integer"
[ "$SAMPLES" -ge 1 ] || die "--samples must be >= 1"
is_uint "$GATE_MS" || die "--gate-ms must be a non-negative integer"

TAG=${BENCH_TAG:-$(date -u +%Y%m%dT%H%M%SZ)}
case "$TAG" in
  *[!A-Za-z0-9._-]*) die "BENCH_TAG must match [A-Za-z0-9._-] (got: $TAG)" ;;
esac

# --- fixture validation + stats -------------------------------------------------

[ -d "$FIXTURE" ] || die "missing dogfood fixture: $FIXTURE (regenerate with fixtures/generate.sh)"
[ -f "$FIXTURE/workspace.quasi" ] || die "fixture lacks workspace.quasi: $FIXTURE"
[ -f "$FIXTURE/core/ids/src/lib.quasi" ] || die "fixture edit target missing: core/ids/src/lib.quasi"

PKG_COUNT=$(find "$FIXTURE" -name package.quasi | wc -l)
FILE_COUNT=$(find "$FIXTURE" -name '*.quasi' | wc -l)
LINE_COUNT=$(find "$FIXTURE" -name '*.quasi' -exec cat {} + | wc -l)
[ "$PKG_COUNT" -ge 1 ] || die "fixture has no packages (no package.quasi files found)"

# --- toolchain --------------------------------------------------------------------

if [ -n "${BENCH_BIN:-}" ]; then
  BIN=$BENCH_BIN
  [ -x "$BIN" ] || die "BENCH_BIN is not executable: $BIN"
else
  command -v cargo >/dev/null 2>&1 || die "cargo not on PATH (run packages: rustc, cargo, gcc)"
  cargo build --release --manifest-path "$ROOT/Cargo.toml" -p quasi-cli \
    || die "cargo build --release -p quasi-cli failed"
  BIN="$ROOT/target/release/quasi"
  [ -x "$BIN" ] || die "built binary missing: $BIN"
fi

# --- mode probe (untimed): real verbs, or stage-0 scaffold? ------------------------

# The probe passes the fixture as check's optional <path> positional
# (registry: quasi check [path]); classify on the marker the stage-0 CLI
# actually prints in its verdict ("verdict: ok (stage-0 stub)").
PROBE_OUT=$("$BIN" check "$FIXTURE" 2>&1) || die "quasi check probe failed"
case "$PROBE_OUT" in
  *"stage-0 stub"*|*"stage-0 scaffold"*) MODE=scaffold ;;
  *)                                      MODE=full ;;
esac

# --- clock helpers -------------------------------------------------------------------

# nanosecond clock (GNU date); falls back to seconds×1e9 if %N is unsupported
if printf '%s' "$(date +%s%N)" | grep -q '[^0-9]'; then
  now_ns() { date +%s | awk '{ print $1 "000000000" }'; }
else
  now_ns() { date +%s%N; }
fi

# wall_ms <start_ns> <end_ns> — integer milliseconds
wall_ms() { awk -v a="$1" -v b="$2" 'BEGIN { printf "%d", (b - a) / 1000000 }'; }

# metric_vals <tsv> <workload> <verb> — sorted wall_ms stream
metric_vals() {
  awk -F'\t' -v w="$2" -v v="$3" '$2 == w && $3 == v { print $4 }' "$1" | sort -n
}

# combined_vals <tsv> <workload> — per-sample check+test sums, sorted
combined_vals() {
  awk -F'\t' -v w="$2" '$2 == w { c[$1] += $4 } END { for (s in c) print c[s] }' "$1" | sort -n
}

# median — stdin: numbers; odd count → middle, even count → rounded mean of middle two
median() {
  awk '{ a[NR] = $1 } END {
    if (NR == 0) { print 0 }
    else if (NR % 2) { printf "%d\n", a[(NR + 1) / 2] }
    else { printf "%.0f\n", (a[NR / 2] + a[NR / 2 + 1]) / 2 }
  }'
}

if [ "$CHECK_ONLY" = 1 ]; then
  printf 'bench: check OK — fixture %s (%d packages, %d .quasi files, %d lines)\n' \
    "$FIXTURE" "$PKG_COUNT" "$FILE_COUNT" "$LINE_COUNT"
  printf 'bench: toolchain %s (mode: %s)\n' "$BIN" "$MODE"
  printf 'bench: plan — %d samples × 2 workloads (full, edit) × 2 verbs (check, test); gate: edit combined median ≤ %d ms\n' \
    "$SAMPLES" "$GATE_MS"
  exit 0
fi

# --- measurement ----------------------------------------------------------------------

mkdir -p "$RESULTS_DIR" "$TMP_DIR" || die "cannot create results/tmp dirs"
rm -rf "$TMP_DIR/edit"
cp -R "$FIXTURE" "$TMP_DIR/edit" || die "failed to stage the edit-workload copy"
# deterministic single-line change: one comment line on the first core package
printf '// bench probe: single-line change (bench/run.sh)\n' >> "$TMP_DIR/edit/core/ids/src/lib.quasi"

ROWS="$RESULTS_DIR/$TAG.tsv"
: > "$ROWS"

printf 'bench: tag %s — %d samples/workload, gate %d ms (edit combined), mode %s\n' \
  "$TAG" "$SAMPLES" "$GATE_MS" "$MODE"

i=1
while [ "$i" -le "$SAMPLES" ]; do
  for workload in full edit; do
    if [ "$workload" = full ]; then
      wdir=$FIXTURE
    else
      wdir="$TMP_DIR/edit"
    fi
    for verb in check test; do
      t0=$(now_ns)
      "$BIN" "$verb" "$wdir" > "$TMP_DIR/last-$verb.out" 2>&1
      rc=$?
      t1=$(now_ns)
      ms=$(wall_ms "$t0" "$t1")
      printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$i" "$workload" "$verb" "$ms" "$rc" "$MODE" >> "$ROWS"
    done
  done
  i=$((i + 1))
done

# --- completeness ----------------------------------------------------------------------

row_count=$(wc -l < "$ROWS")
expected=$((SAMPLES * 4))
if [ "$row_count" -ne "$expected" ]; then
  err "incomplete recording: $row_count rows in $ROWS, expected $expected"
  exit 1
fi

# --- summary ----------------------------------------------------------------------------

MD="$RESULTS_DIR/$TAG.md"
RUN_UTC=$(date -u +%Y-%m-%dT%H:%M:%SZ)

{
  printf '# Bench run %s — check+test wall-clock on the dogfood fixture\n\n' "$TAG"
  printf -- '- Fixture: `fixtures/monorepo` — %d packages, %d .quasi files, %d lines\n' \
    "$PKG_COUNT" "$FILE_COUNT" "$LINE_COUNT"
  printf -- '- Toolchain: `%s` · mode: **%s**\n' "$BIN" "$MODE"
  printf -- '- Samples per workload: %d · run date: %s (UTC)\n' "$SAMPLES" "$RUN_UTC"
  printf -- '- Gate: %d ms (edit workload, combined check+test median — docs/08 Phase 1 Done-when, P1-8)\n\n' \
    "$GATE_MS"
  printf -- '## Workloads\n\n'
  printf -- '- **full** — `quasi check` + `quasi test` on the fixture as committed (throughput baseline).\n'
  printf -- '- **edit** — same verbs on a scratch copy with one deterministic line appended to `core/ids/src/lib.quasi` (the "< 1 s check+test" gate workload).\n\n'
  printf -- '## Timings (ms)\n\n'
  printf -- '| Workload | check med | check max | test med | test max | combined med | combined max |\n'
  printf -- '|----------|-----------|-----------|----------|----------|--------------|--------------|\n'
  for workload in full edit; do
    ck_med=$(metric_vals "$ROWS" "$workload" check | median)
    ck_max=$(metric_vals "$ROWS" "$workload" check | tail -1)
    ts_med=$(metric_vals "$ROWS" "$workload" test | median)
    ts_max=$(metric_vals "$ROWS" "$workload" test | tail -1)
    cb_med=$(combined_vals "$ROWS" "$workload" | median)
    cb_max=$(combined_vals "$ROWS" "$workload" | tail -1)
    printf -- '| %s | %s | %s | %s | %s | %s | %s |\n' \
      "$workload" "$ck_med" "$ck_max" "$ts_med" "$ts_max" "$cb_med" "$cb_max"
  done
} > "$MD"

# gate verdict: edit workload, per-sample combined median
edit_med=$(combined_vals "$ROWS" edit | median)
if [ "$edit_med" -le "$GATE_MS" ]; then
  VERDICT=PASS
else
  VERDICT=MISS
fi

{
  printf '\n## Gate verdict\n\n'
  printf -- '**%s** — edit-workload combined median %s ms vs gate %s ms.\n' \
    "$VERDICT" "$edit_med" "$GATE_MS"
  if [ "$MODE" = scaffold ]; then
    printf -- '\n> Mode `scaffold`: the stage-0 CLI stub implements no real check/test pipeline, so these\n> timings measure the harness plumbing. The gate is a Phase 1–2 target; rerun\n> `bench/run.sh` once `quasi check`/`quasi test` are real for performance numbers.\n'
  fi
  printf -- '\nRaw samples: [%s.tsv](%s.tsv) — columns: sample, workload, verb, wall_ms, exit, mode.\n' \
    "$TAG" "$TAG"
} >> "$MD"

# --- index (rebuilt from every recorded run) ----------------------------------------------

INDEX="$RESULTS_DIR/INDEX.md"
{
  printf '# Bench index — check+test wall-clock on the dogfood fixture\n\n'
  printf 'Rebuilt by bench/run.sh on every timed run. Medians are per-sample\n'
  printf 'combined check+test wall-clock (ms); the verdict column compares each\n'
  printf 'run'"'"'s edit median against that run'"'"'s own recorded gate (default %d ms).\n' \
    "$GATE_MS"
  printf 'Raw samples per run: `results/<tag>.tsv`.\n\n'
  printf '| Tag | Mode | Samples | full combined med | edit combined med | Verdict |\n'
  printf '|-----|------|---------|-------------------|-------------------|---------|\n'
  for tsv in "$RESULTS_DIR"/*.tsv; do
    [ -e "$tsv" ] || continue
    tag=$(basename "$tsv" .tsv)
    mode=$(awk -F'\t' 'NR == 1 { print $6; exit }' "$tsv")
    ns=$(awk -F'\t' '{ print $1 }' "$tsv" | sort -un | wc -l)
    fmed=$(combined_vals "$tsv" full | median)
    emed=$(combined_vals "$tsv" edit | median)
    gate=$(awk '$1 == "-" && $2 == "Gate:" { print $3; exit }' "$RESULTS_DIR/$tag.md" 2>/dev/null)
    [ -n "$gate" ] || gate=$GATE_MS
    if [ "$emed" -le "$gate" ]; then
      v=PASS
    else
      v=MISS
    fi
    printf '| %s | %s | %s | %s | %s | %s (%s ms) |\n' "$tag" "$mode" "$ns" "$fmed" "$emed" "$v" "$gate"
  done
} > "$INDEX"

printf 'bench: recorded %d samples × 4 verb-runs → %s\n' "$SAMPLES" "$ROWS"
printf 'bench: summary → %s · gate %s (edit combined med %s ms vs %s ms)\n' "$MD" "$VERDICT" "$edit_med" "$GATE_MS"
printf 'bench: index → %s\n' "$INDEX"

if [ "$STRICT" = 1 ] && [ "$VERDICT" = MISS ]; then
  exit 1
fi
exit 0
