#!/bin/sh
# harness/run.sh — quasi syntax-eval harness runner.
#
# Runs the syntax-eval protocol (harness/protocol.md) over the canonical
# 8-task corpus: every planned iteration in harness/proposals/*.prop is
# validated, scored against harness/baseline.tsv with the thresholds in
# protocol.md §5, and recorded under harness/results/ — markdown iteration
# records, INDEX.md, and decisions.jsonl (one concrete, UTC-timestamped
# decision per canonical task per iteration). Decisions are computed
# mechanically — never hand-written.
#
# Exit codes:
#   0  every planned iteration ran and was recorded with complete decisions
#   1  the run completed but a recording is incomplete
#   2  harness/data error (missing or malformed inputs, < 3 planned iterations)
#
# Usage: run.sh [--check]
#   --check  validate inputs + print planned decisions, write nothing
#
# Reruns are byte-stable given the same inputs; set HARNESS_DATE=YYYY-MM-DD
# and/or HARNESS_TIME=HH:MM:SS to pin the recorded timestamp (default: the
# current UTC clock, so an unpinned rerun changes only the timestamps).

set -u

HARNESS_DIR=$(cd "$(dirname "$0")" && pwd)
TAB='	'

TASKS="$HARNESS_DIR/tasks.tsv"
BASELINE="$HARNESS_DIR/baseline.tsv"
PROPOSALS_DIR="$HARNESS_DIR/proposals"
RESULTS_DIR="$HARNESS_DIR/results"
TMP_DIR="$HARNESS_DIR/.tmp"
MIN_ITERATIONS=3

CHECK_ONLY=0
for arg in "$@"; do
  case "$arg" in
    --check) CHECK_ONLY=1 ;;
    *) printf 'harness: unknown argument: %s\n' "$arg" >&2; exit 2 ;;
  esac
done

RUN_DATE=${HARNESS_DATE:-$(date -u +%Y-%m-%d)}

err() { printf 'harness: %s\n' "$1" >&2; }
die() { err "$1"; exit 2; }

is_uint() {
  case "$1" in
    ''|*[!0-9]*) return 1 ;;
    *) return 0 ;;
  esac
}

# The run date is embedded in every recorded artifact — pin it to a
# YYYY-MM-DD shape so a bad HARNESS_DATE cannot corrupt the records.
case "$RUN_DATE" in
  [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]) ;;
  *) die "HARNESS_DATE must be shaped YYYY-MM-DD (got: $RUN_DATE)" ;;
esac

# Every recorded decision carries a full UTC timestamp (recorded_at);
# pin the time part with HARNESS_TIME for byte-stable reruns.
RUN_TIME=${HARNESS_TIME:-$(date -u +%H:%M:%S)}
case "$RUN_TIME" in
  [0-9][0-9]:[0-9][0-9]:[0-9][0-9]) ;;
  *) die "HARNESS_TIME must be shaped HH:MM:SS (got: $RUN_TIME)" ;;
esac
RUN_STAMP="${RUN_DATE}T${RUN_TIME}Z"

# --- inputs ---------------------------------------------------------------
[ -f "$TASKS" ] || die "missing tasks file: $TASKS"
[ -f "$BASELINE" ] || die "missing baseline file: $BASELINE"
[ -d "$PROPOSALS_DIR" ] || die "missing proposals dir: $PROPOSALS_DIR"

# --- helpers ---------------------------------------------------------------
baseline_turns() {
  awk -F'\t' -v id="$1" '$1 == id { print $2; exit }' "$BASELINE"
}

# turns worsened ≥ 10% relative to baseline? ($1=cand $2=base)
turns_worsened() {
  tw_cand=$1
  tw_base=$2
  if [ "$tw_base" -eq 0 ]; then
    [ "$tw_cand" -gt 0 ] && return 0
    return 1
  fi
  [ $((tw_cand * 10)) -ge $((tw_base * 11)) ]
}

# --- proposal parsing ------------------------------------------------------
# Sets PROP_ITER PROP_SLUG PROP_FORM PROP_NOTES and accumulates
# PROP_METRICS as "<id><TAB><turns><TAB><form><TAB><fails>" lines.
parse_proposal() {
  prop_file=$1
  PROP_ITER=''
  PROP_SLUG=''
  PROP_FORM=''
  PROP_NOTES=''
  PROP_METRICS=''
  prop_seen_m=' '
  prop_n_metrics=0

  while IFS= read -r line || [ -n "$line" ]; do
    case "$line" in
      ''|'#'*) continue ;;
      METRIC*)
        rest=${line#METRIC}
        case "$rest" in
          "$TAB"*) rest=${rest#"$TAB"} ;;
          *)
            err "$prop_file: METRIC line must be METRIC<TAB>id<TAB>turns<TAB>form_pct<TAB>gate_failures: $line"
            return 1
            ;;
        esac
        m_id=${rest%%"$TAB"*}
        rest=${rest#*"$TAB"}
        m_turns=${rest%%"$TAB"*}
        rest=${rest#*"$TAB"}
        m_form=${rest%%"$TAB"*}
        case "$rest" in
          *"$TAB"*) rest=${rest#*"$TAB"} ;;
          *)
            err "$prop_file: METRIC line must have 5 fields (METRIC<TAB>id<TAB>turns<TAB>form_pct<TAB>gate_failures): $line"
            return 1
            ;;
        esac
        m_fails=$rest
        [ -n "$m_id" ] || { err "$prop_file: METRIC line missing task id: $line"; return 1; }
        case "$prop_seen_m" in
          *" $m_id "*)
            err "$prop_file: duplicate METRIC for task $m_id"
            return 1
            ;;
        esac
        prop_seen_m="$prop_seen_m$m_id "
        is_uint "$m_turns" || { err "$prop_file: METRIC turns not an integer: $line"; return 1; }
        is_uint "$m_form" || { err "$prop_file: METRIC form_pct not an integer: $line"; return 1; }
        [ "$m_form" -le 100 ] || { err "$prop_file: METRIC form_pct out of range 0-100: $line"; return 1; }
        is_uint "$m_fails" || { err "$prop_file: METRIC gate_failures not an integer: $line"; return 1; }
        PROP_METRICS="$PROP_METRICS$m_id$TAB$m_turns$TAB$m_form$TAB$m_fails
"
        prop_n_metrics=$((prop_n_metrics + 1))
        ;;
      *=*)
        key=${line%%=*}
        val=${line#*=}
        case "$key" in
          ITER) PROP_ITER=$val ;;
          SLUG) PROP_SLUG=$val ;;
          FORM) PROP_FORM=$val ;;
          NOTES) PROP_NOTES=$val ;;
          *)
            err "$prop_file: unknown key: $key"
            return 1
            ;;
        esac
        ;;
      *)
        err "$prop_file: unparseable line: $line"
        return 1
        ;;
    esac
  done < "$prop_file"

  [ -n "$PROP_ITER" ] || { err "$prop_file: missing ITER= line"; return 1; }
  is_uint "$PROP_ITER" || { err "$prop_file: ITER not an integer: $PROP_ITER"; return 1; }
  [ "$PROP_ITER" -ge 1 ] || { err "$prop_file: ITER must be ≥ 1: $PROP_ITER"; return 1; }
  [ -n "$PROP_SLUG" ] || { err "$prop_file: missing SLUG= line"; return 1; }
  case "$PROP_SLUG" in
    *[!a-z0-9-]*)
      err "$prop_file: SLUG must be lowercase a-z, digits, hyphen (got: $PROP_SLUG)"
      return 1
      ;;
  esac
  [ -n "$PROP_FORM" ] || { err "$prop_file: missing FORM= line"; return 1; }
  [ "$prop_n_metrics" -eq "$task_count" ] || {
    err "$prop_file: expected $task_count METRIC rows (one per canonical task), found $prop_n_metrics"
    return 1
  }
  return 0
}

# Looks up one task's metrics; sets M_TURNS M_FORM M_FAILS (empty = not found).
lookup_metric() {
  M_TURNS=''
  M_FORM=''
  M_FAILS=''
  while IFS="$TAB" read -r lm_id lm_turns lm_form lm_fails; do
    [ "$lm_id" = "$1" ] || continue
    M_TURNS=$lm_turns
    M_FORM=$lm_form
    M_FAILS=$lm_fails
    return 0
  done <<METRICS
$PROP_METRICS
METRICS
  return 1
}

# Task decision; sets DEC and REASON. Inputs: $1=id $2=turns $3=form $4=fails $5=base.
decide_task() {
  dt_id=$1
  dt_turns=$2
  dt_form=$3
  dt_fails=$4
  dt_base=$5
  dt_dec=accept
  dt_reason=''
  if [ "$dt_fails" -ge 1 ]; then
    dt_dec=reject
    dt_reason="blocking acceptance gates failed ($dt_fails)"
  fi
  if turns_worsened "$dt_turns" "$dt_base"; then
    dt_dec=reject
    worsen="turns-to-done $dt_base→$dt_turns (worsened ≥ 10% vs baseline $dt_base)"
    if [ -n "$dt_reason" ]; then
      dt_reason="$dt_reason; $worsen"
    else
      dt_reason="$worsen"
    fi
  fi
  if [ "$dt_dec" = accept ] && [ "$dt_form" -lt 90 ]; then
    dt_dec=warn-normalize
    dt_reason="form-consistency $dt_form% < 90% — formatter normalizes, lint warns"
  fi
  if [ "$dt_dec" = accept ]; then
    dt_reason="turns $dt_base→$dt_turns within +10% of baseline; form-consistency $dt_form% ≥ 90%"
  fi
  DEC=$dt_dec
  REASON=$dt_reason
}

# --- canonical task list ----------------------------------------------------
task_count=$(awk -F'\t' 'NF >= 6 { n++ } END { print n+0 }' "$TASKS")
[ "$task_count" -ge 8 ] || die "tasks.tsv: need ≥ 8 canonical tasks (found $task_count)"

# --- planned iterations ----------------------------------------------------
PROP_COUNT=0
for prop in "$PROPOSALS_DIR"/*.prop; do
  [ -e "$prop" ] || continue
  PROP_COUNT=$((PROP_COUNT + 1))
done
[ "$PROP_COUNT" -ge "$MIN_ITERATIONS" ] || die "need ≥ $MIN_ITERATIONS planned iterations (found $PROP_COUNT) — protocol.md §7"

if [ "$CHECK_ONLY" -eq 0 ]; then
  mkdir -p "$RESULTS_DIR" "$TMP_DIR" || die "cannot create results/tmp dirs"
  : > "$TMP_DIR/last-run.jsonl"
  : > "$RESULTS_DIR/decisions.jsonl"
fi

INDEX_ROWS=''
RECORD_FILES=''
seen_iters=' '

printf 'harness: syntax-eval run — %d planned iterations (min %d), corpus %d tasks, date %s\n' \
  "$PROP_COUNT" "$MIN_ITERATIONS" "$task_count" "$RUN_DATE"

for prop in "$PROPOSALS_DIR"/*.prop; do
  [ -e "$prop" ] || continue

  parse_proposal "$prop" || die "malformed proposal: $prop"

  case "$seen_iters" in
    *" $PROP_ITER "*) die "duplicate ITER=$PROP_ITER (proposal: $prop)" ;;
  esac
  seen_iters="$seen_iters$PROP_ITER "

  [ -n "$PROP_NOTES" ] || PROP_NOTES='(none recorded)'

  n_iter=$(printf '%02d' "$PROP_ITER")
  record_file="$RESULTS_DIR/iter-$n_iter-$PROP_SLUG.md"

  N_ACCEPT=0
  N_WARN=0
  N_REJECT=0
  JSONL_TASKS=''
  JSONL_DECISIONS=''
  REC="# Syntax-eval iteration $n_iter — $PROP_SLUG

- Candidate form: $PROP_FORM
- Recorded at: $RUN_STAMP (UTC)
- Mode: phase-0 protocol dry-run — metric values are recorded eval inputs (protocol.md §7); the same runner scores real checker telemetry unchanged.
- Corpus: $task_count/$task_count canonical tasks (harness/tasks.tsv) · baseline: harness/baseline.tsv

## Per-task decisions

| Task | Brief | Turns (base→cand) | Form % | Gate failures | Decision | Rationale |
|------|-------|-------------------|--------|---------------|----------|-----------|
"

  while IFS="$TAB" read -r t_id t_slug t_brief t_start t_esc t_hyp || [ -n "$t_id" ]; do
    case "$t_id" in
      ''|'#'*) continue ;;
    esac

    lookup_metric "$t_id" || die "proposal $prop: no METRIC row for canonical task $t_id"
    base=$(baseline_turns "$t_id")
    [ -n "$base" ] || die "baseline.tsv: no baseline for task $t_id"
    is_uint "$base" || die "baseline.tsv: baseline turns for $t_id not an integer: $base"

    decide_task "$t_id" "$M_TURNS" "$M_FORM" "$M_FAILS" "$base"

    REC="$REC| $t_id | $t_brief | $base→$M_TURNS | $M_FORM | $M_FAILS | $DEC | $REASON |
"
    case "$DEC" in
      accept) N_ACCEPT=$((N_ACCEPT + 1)) ;;
      warn-normalize) N_WARN=$((N_WARN + 1)) ;;
      reject) N_REJECT=$((N_REJECT + 1)) ;;
    esac
    JSONL_TASKS="$JSONL_TASKS\"$t_id\":\"$DEC\","
    JSONL_DECISIONS="$JSONL_DECISIONS{\"iter\":$PROP_ITER,\"slug\":\"$PROP_SLUG\",\"task\":\"$t_id\",\"decision\":\"$DEC\",\"recorded_at\":\"$RUN_STAMP\"}
"
  done < "$TASKS"

  if [ "$N_REJECT" -ge 2 ]; then
    ITER_DEC=REJECT
    ITER_REASON="$N_REJECT of $task_count tasks reject — the form systematically hurts agent performance; rework it"
  elif [ "$N_REJECT" -eq 1 ]; then
    ITER_DEC=WARN-NORMALIZE
    ITER_REASON="exactly 1 task rejects — ship the form; normalize the failing task with formatter defaults + lint warnings"
  elif [ "$N_WARN" -ge 1 ]; then
    ITER_DEC=WARN-NORMALIZE
    ITER_REASON="no rejects; $N_WARN task(s) below the 90% form-consistency floor — ship with formatter normalization + lint warnings"
  else
    ITER_DEC=ACCEPT
    ITER_REASON="all $task_count tasks accept — ship the form as canonical"
  fi

  REC="$REC
## Iteration decision

**$ITER_DEC** — $ITER_REASON.

## Notes

$PROP_NOTES
"

  JSONL_TASKS=${JSONL_TASKS%,}
  RECORD_FILES="$RECORD_FILES$record_file
"
  INDEX_ROWS="$INDEX_ROWS| $n_iter | $PROP_SLUG | $N_ACCEPT | $N_WARN | $N_REJECT | **$ITER_DEC** | [iter-$n_iter-$PROP_SLUG.md](iter-$n_iter-$PROP_SLUG.md) |
"

  if [ "$CHECK_ONLY" -eq 1 ]; then
    printf '  iter %s  %-20s  %-16s  (accept %d / warn-normalize %d / reject %d)\n' \
      "$n_iter" "$PROP_SLUG" "$ITER_DEC" "$N_ACCEPT" "$N_WARN" "$N_REJECT"
  else
    printf '%s\n' "$REC" > "$record_file"
    printf '{"iter":%d,"slug":"%s","iteration_decision":"%s","tasks":{%s}}\n' \
      "$PROP_ITER" "$PROP_SLUG" "$ITER_DEC" "$JSONL_TASKS" >> "$TMP_DIR/last-run.jsonl"
    printf '%s' "$JSONL_DECISIONS" >> "$RESULTS_DIR/decisions.jsonl"
  fi
done

# --- completeness + outputs -------------------------------------------------
if [ "$CHECK_ONLY" -eq 1 ]; then
  printf 'harness: check OK — decisions complete for all %d planned iterations\n' "$PROP_COUNT"
  exit 0
fi

# every planned iteration must have produced a complete record
while IFS= read -r rf || [ -n "$rf" ]; do
  [ -n "$rf" ] || continue
  [ -s "$rf" ] || { err "incomplete recording: $rf missing or empty"; exit 1; }
  grep -q '^## Iteration decision' "$rf" || { err "incomplete recording: $rf missing iteration decision"; exit 1; }
done <<RECFILES
$RECORD_FILES
RECFILES

# the committed decision log must hold one concrete, timestamped decision
# per canonical task per iteration (protocol.md §7)
DECISION_LOG="$RESULTS_DIR/decisions.jsonl"
expected=$((PROP_COUNT * task_count))
actual=$(wc -l < "$DECISION_LOG" 2>/dev/null || echo 0)
[ "$actual" -eq "$expected" ] || {
  err "incomplete decision log: $DECISION_LOG has $actual lines, expected $expected ($PROP_COUNT iterations x $task_count tasks)"
  exit 1
}
if grep -Ev '"decision":"(accept|warn-normalize|reject)","recorded_at":"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z"' "$DECISION_LOG" | grep -q .; then
  err "incomplete decision log: $DECISION_LOG has a line without a concrete decision (accept/warn-normalize/reject) + UTC recorded_at timestamp"
  exit 1
fi

INDEX="# Syntax-eval harness — iteration index

Rebuilt by harness/run.sh from harness/proposals/ on every run (protocol.md §7).
Decisions are computed mechanically from the thresholds in protocol.md §5 —
never hand-edited. This index reflects the current planned proposal set;
recorded iterations accumulate as individual records.

| Iter | Slug | Accept | Warn-normalize | Reject | Iteration decision | Record |
|------|------|--------|----------------|--------|--------------------|--------|
$INDEX_ROWS
Phase 0 requirement: ≥ 3 recorded iterations with reject / warn-normalize /
accept decisions (protocol.md §7). Current planned set: $PROP_COUNT iterations.
Rerun harness/run.sh to rebuild."

printf '%s\n' "$INDEX" > "$RESULTS_DIR/INDEX.md"

printf 'harness: recorded %d iterations → %s\n' "$PROP_COUNT" "$RESULTS_DIR"
printf 'harness: index → %s/INDEX.md\n' "$RESULTS_DIR"
exit 0
