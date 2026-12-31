# Syntax-eval iteration 04 — dialect-escalation

- Candidate form: Default dialect escalation: every package starts at quick and escalates to contracted once 3 contracts exist, and to verified once prove obligations close.
- Recorded at: 2026-12-31T00:00:00Z (UTC)
- Mode: phase-0 protocol dry-run — metric values are recorded eval inputs (protocol.md §7); the same runner scores real checker telemetry unchanged.
- Corpus: 8/8 canonical tasks (harness/tasks.tsv) · baseline: harness/baseline.tsv

## Per-task decisions

| Task | Brief | Turns (base→cand) | Form % | Gate failures | Decision | Rationale |
|------|-------|-------------------|--------|---------------|----------|-----------|
| T1 | scaffold a CLI | 4→4 | 93 | 0 | accept | turns 4→4 within +10% of baseline; form-consistency 93% ≥ 90% |
| T2 | add a service + test | 5→5 | 90 | 0 | accept | turns 5→5 within +10% of baseline; form-consistency 90% ≥ 90% |
| T3 | paginate a list | 6→6 | 91 | 0 | accept | turns 6→6 within +10% of baseline; form-consistency 91% ≥ 90% |
| T4 | race two requests | 7→8 | 88 | 1 | reject | blocking acceptance gates failed (1); turns-to-done 7→8 (worsened ≥ 10% vs baseline 7) |
| T5 | prove a contract | 5→5 | 92 | 0 | accept | turns 5→5 within +10% of baseline; form-consistency 92% ≥ 90% |
| T6 | fix a failing property test | 6→8 | 86 | 2 | reject | blocking acceptance gates failed (2); turns-to-done 6→8 (worsened ≥ 10% vs baseline 6) |
| T7 | migrate a package version | 6→6 | 89 | 0 | warn-normalize | form-consistency 89% < 90% — formatter normalizes, lint warns |
| T8 | read-under-specification | 3→3 | 92 | 0 | accept | turns 3→3 within +10% of baseline; form-consistency 92% ≥ 90% |

## Iteration decision

**REJECT** — 2 of 8 tasks reject — the form systematically hurts agent performance; rework it.

## Notes

Exercises the dialect-escalation row of the coverage matrix (protocol.md §6); tests whether count-triggered escalation helps or hurts turns-to-done.

