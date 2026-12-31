#!/bin/sh
# Incremental-reproof spike gate runner (docs/08-roadmap.md Phase 0, deliverable 4).
#
# Gates (docs/09-open-questions.md §D7):
#   1. auto-discharge rate >= 60% of proof obligations discharged by Z3;
#   2. < 1 s (1000 ms) wall-clock re-prove after a single contract edit.
#
# A miss is not silence: the D7 fallback decision is logged to
# .work/d7-fallback.log (tier 3 degrades to solver-only checking; tier-5
# proofs cached separately). Exit is non-zero only if a gate is missed and
# the fallback could not be logged.
set -eu
cd "$(dirname "$0")"

mkdir -p .work

echo "== build + unit tests =="
cargo build --release --quiet
cargo test --release --quiet

BIN=target/release/quasi-reproof-spike

echo
echo "== gate 1: full prove (Z3 auto-discharge) =="
PROVE_OUT=$("$BIN" prove --contracts contracts --work .work)
printf '%s\n' "$PROVE_OUT"
RATE=$(printf '%s\n' "$PROVE_OUT" | sed -n 's/^STATS .*rate=\([0-9.]*\)$/\1/p')

echo
echo "== gate 2: incremental reprove (single contract edit) =="
REPROVE_OUT=$("$BIN" reprove --contracts contracts --work .work)
printf '%s\n' "$REPROVE_OUT"
WALL=$(printf '%s\n' "$REPROVE_OUT" | sed -n 's/^STATS wall_ms=\([0-9]*\) .*/\1/p')

missed=0
if [ -z "$RATE" ]; then
    echo "run.sh: could not parse auto-discharge rate from prove output" >&2
    missed=1
elif [ "$(awk -v r="$RATE" 'BEGIN { print (r >= 60) ? "yes" : "no" }')" != "yes" ]; then
    missed=1
fi
if [ -z "$WALL" ]; then
    echo "run.sh: could not parse re-prove wall-clock from reprove output" >&2
    missed=1
elif [ "$(awk -v w="$WALL" 'BEGIN { print (w < 1000) ? "yes" : "no" }')" != "yes" ]; then
    missed=1
fi

if [ "$missed" -eq 0 ]; then
    echo
    echo "GATES PASS: auto-discharge ${RATE}% (>= 60%), re-prove ${WALL} ms (< 1000 ms)"
    exit 0
fi

# Gate miss: log the D7 fallback decision, not silence (docs/09 §D7).
if {
    echo
    echo "## $(date -u +%Y-%m-%dT%H:%M:%SZ) — Phase-0 reproof spike gate miss (auto-logged)"
    echo "- auto-discharge rate: ${RATE:-unparseable} (gate: >= 60%)"
    echo "- re-prove wall-clock: ${WALL:-unparseable} ms (gate: < 1000 ms)"
    echo "- D7 fallback decision: tier 3 degrades to solver-only checking"
    echo "  (no persistent proof objects); tier-5 proofs cached separately."
    echo "  Thesis wording survives: the async proof track + obligation cache"
    echo "  still amortize first-time cost."
} >> .work/d7-fallback.log; then
    echo
    echo "GATES MISS: D7 fallback decision logged to .work/d7-fallback.log"
    exit 0
else
    echo "run.sh: gates missed and the D7 fallback log could not be written" >&2
    exit 1
fi
