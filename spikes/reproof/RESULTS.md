# Reproof spike — recorded gate results

## Original Phase-0 record

Measured when the spike landed (cited in docs/08-roadmap.md, CHANGELOG.md,
docs/19-derivation-pipeline.md, docs/38-cache-incremental.md):

- auto-discharge: **97.0%** — 32 of 33 obligations `unsat` (gate ≥ 60%)
- re-prove: **56 ms** wall-clock after a single contract edit (gate
  < 1000 ms), 31 of 33 verdicts cache-hit, 2 obligations re-proved
- docs/47-preview-phase1.md cites the same measurement as 59 ms — machine-
  load variance, both far under the 1 s gate.

The single open obligation is `page_nth.post.1` (016-page-nth-generic): a
deep induction goal that falls to manual proof (Layer D, docs/04 §3a) —
expected, not a gate miss.

## Re-verification (fresh run, 2026-12-31)

Re-verified reproducibly with `sh run.sh` (REPEAT=3, fresh work dir per
run; Z3 5.4.1, cargo 1.99.0, rustc 1.99.1):

- every fresh run: `STATS contracts=20 obligations=33 discharged=32 rate=97.0`
- re-prove across the three runs: `wall_ms=53/58/59 hits=31
  reproof_runs=2 obligations=33` — wall-clock varies by machine load,
  deterministic results identical
- gate verdict: **PASS** — identical deterministic results across 3 fresh
  runs

Sanity: the gate reacts to corpus edits (breaking 001's ensures drops the
rate to 93.9%, 31/33) — the numbers are measured, not recorded constants.

**Verdict: the recorded results match a fresh run.** The deterministic
numbers (rate, discharged/obligations, cache hits) are identical; the
wall-clock differs (recorded 56 ms vs fresh 53–59 ms) by machine load,
well within the < 1 s gate.
