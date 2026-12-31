#!/bin/sh
# Incremental-reproof spike gate runner (docs/08-roadmap.md Phase 0, deliverable 4).
#
# Gates (docs/09-open-questions.md §D7):
#   1. auto-discharge rate >= 60% of proof obligations discharged by Z3;
#   2. < 1 s (1000 ms) wall-clock re-prove after a single contract edit.
#
# Reproducibility: the gates run REPEAT times (default 3), each in a fresh
# work directory, and the deterministic machine-readable results (obligation
# verdicts + STATS, wall-clock number normalized) must be identical across
# every run. Wall-clock varies by machine load by design and is only checked
# against the gate threshold. Override with e.g. `REPEAT=5 ./run.sh`.
#
# A gate miss is not silence: the D7 fallback decision is logged to
# .work/d7-fallback.log (tier 3 degrades to solver-only checking; tier-5
# proofs cached separately). Exit is non-zero only if a gate is missed and
# the fallback could not be logged; a reproducibility failure always exits
# non-zero (no solver fallback papers over nondeterminism).
#
# Exit codes:
#   0  gates pass, or a gate miss was logged to the D7 fallback log
#   1  hard failure (build/test/binary error, reproducibility miss, or a
#      gate miss whose fallback log could not be written)
#   2  usage error (invalid REPEAT)
set -eu
cd "$(dirname "$0")"

REPEAT="${REPEAT:-3}"
case "$REPEAT" in
    ''|*[!0-9]*)
        echo "run.sh: REPEAT must be a positive integer (got: $REPEAT)" >&2
        exit 2
        ;;
esac
if [ "$REPEAT" -lt 1 ]; then
    echo "run.sh: REPEAT must be >= 1 (got: $REPEAT)" >&2
    exit 2
fi

mkdir -p .work

echo "== build + unit tests =="
if ! cargo build --release --quiet; then
    echo "run.sh: cargo build failed" >&2
    exit 1
fi
if ! cargo test --release --quiet; then
    echo "run.sh: cargo test failed" >&2
    exit 1
fi

BIN=target/release/quasi-reproof-spike

missed=0
repro_failed=0
first_fp=""
i=1
run_summary=""
while [ "$i" -le "$REPEAT" ]; do
    W=".work/verify-$i"
    rm -rf "$W"
    mkdir -p "$W"

    if [ "$i" -eq 1 ]; then
        echo
        echo "== gate run $i/$REPEAT (full prove, then incremental reprove) =="
    else
        echo
        echo "== gate run $i/$REPEAT (fresh work dir; key lines only) =="
    fi

    if ! PROVE_OUT=$("$BIN" prove --contracts contracts --work "$W" 2>&1); then
        echo "run.sh: spike binary 'prove' failed (run $i)" >&2
        printf '%s\n' "$PROVE_OUT" >&2
        exit 1
    fi
    if ! REPROVE_OUT=$("$BIN" reprove --contracts contracts --work "$W" 2>&1); then
        echo "run.sh: spike binary 'reprove' failed (run $i)" >&2
        printf '%s\n' "$REPROVE_OUT" >&2
        exit 1
    fi

    if [ "$i" -eq 1 ]; then
        printf '%s\n' "$PROVE_OUT"
        printf '%s\n' "$REPROVE_OUT"
    else
        printf '%s\n' "$PROVE_OUT" | grep -E '^(STATS|  .*\[open\])' || true
        printf '%s\n' "$REPROVE_OUT" | grep -E '^(STATS|edit applied)' || true
    fi

    RATE=$(printf '%s\n' "$PROVE_OUT" | sed -n 's/^STATS .*rate=\([0-9.]*\)$/\1/p')
    WALL=$(printf '%s\n' "$REPROVE_OUT" | sed -n 's/^STATS wall_ms=\([0-9]*\) .*/\1/p')

    if [ -z "$RATE" ]; then
        echo "run.sh: could not parse auto-discharge rate from prove output (run $i)" >&2
        missed=1
    elif [ "$(awk -v r="$RATE" 'BEGIN { print (r >= 60) ? "yes" : "no" }')" != "yes" ]; then
        echo "run.sh: auto-discharge ${RATE}% < 60% (run $i)" >&2
        missed=1
    fi
    if [ -z "$WALL" ]; then
        echo "run.sh: could not parse re-prove wall-clock from reprove output (run $i)" >&2
        missed=1
    elif [ "$(awk -v w="$WALL" 'BEGIN { print (w < 1000) ? "yes" : "no" }')" != "yes" ]; then
        echo "run.sh: re-prove ${WALL} ms >= 1000 ms (run $i)" >&2
        missed=1
    fi

    # Deterministic fingerprint: everything except the wall-clock number,
    # which varies by machine load by design.
    FP=$(printf '%s\n%s\n' "$PROVE_OUT" "$REPROVE_OUT" \
        | sed 's/wall_ms=[0-9][0-9]* /wall_ms=N /')
    if [ "$i" -eq 1 ]; then
        first_fp="$FP"
    elif [ "$FP" != "$first_fp" ]; then
        echo "run.sh: reproducibility failure — run $i disagrees with run 1 (deterministic results differ)" >&2
        repro_failed=1
    fi

    run_summary="${run_summary}
- run $i: rate=${RATE:-unparseable}%, wall=${WALL:-unparseable} ms"
    i=$((i + 1))
done

if [ "$missed" -eq 0 ] && [ "$repro_failed" -eq 0 ]; then
    echo
    echo "GATES PASS: auto-discharge ${RATE}% (>= 60%), re-prove ${WALL} ms (< 1000 ms) — identical deterministic results across $REPEAT fresh runs"
    exit 0
fi

if [ "$repro_failed" -eq 1 ]; then
    # Nondeterminism is a hard failure: the D7 solver fallback cannot fix it.
    exit 1
fi

# Gate miss: log the D7 fallback decision, not silence (docs/09 §D7).
if {
    echo
    echo "## $(date -u +%Y-%m-%dT%H:%M:%SZ) — Phase-0 reproof spike gate miss (auto-logged)"
    echo "- auto-discharge rate: ${RATE:-unparseable} (gate: >= 60%)"
    echo "- re-prove wall-clock: ${WALL:-unparseable} ms (gate: < 1000 ms)"
    printf '%s\n' "$run_summary"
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
