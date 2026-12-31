# Syntax-eval iteration 02 — intend-blocks

- Candidate form: intend { goal / rationale / rejects / anchor } clause in the INTENT zone of pub fn (docs/18 zone template); required at contracted tier and above, lint-warned at quick.
- Recorded at: 2026-12-31T13:18:20Z (UTC)
- Mode: phase-0 protocol dry-run — metric values are recorded eval inputs (protocol.md §7); the same runner scores real checker telemetry unchanged.
- Corpus: 8/8 canonical tasks (harness/tasks.tsv) · baseline: harness/baseline.tsv

## Per-task decisions

| Task | Brief | Turns (base→cand) | Form % | Gate failures | Decision | Rationale |
|------|-------|-------------------|--------|---------------|----------|-----------|
| T1 | scaffold a CLI | 4→4 | 94 | 0 | accept | turns 4→4 within +10% of baseline; form-consistency 94% ≥ 90% |
| T2 | add a service + test | 5→5 | 87 | 0 | warn-normalize | form-consistency 87% < 90% — formatter normalizes, lint warns |
| T3 | paginate a list | 6→6 | 93 | 0 | accept | turns 6→6 within +10% of baseline; form-consistency 93% ≥ 90% |
| T4 | race two requests | 7→7 | 92 | 0 | accept | turns 7→7 within +10% of baseline; form-consistency 92% ≥ 90% |
| T5 | prove a contract | 5→5 | 95 | 0 | accept | turns 5→5 within +10% of baseline; form-consistency 95% ≥ 90% |
| T6 | fix a failing property test | 6→7 | 91 | 1 | reject | blocking acceptance gates failed (1); turns-to-done 6→7 (worsened ≥ 10% vs baseline 6) |
| T7 | migrate a package version | 6→6 | 92 | 0 | accept | turns 6→6 within +10% of baseline; form-consistency 92% ≥ 90% |
| T8 | read-under-specification | 3→3 | 94 | 0 | accept | turns 3→3 within +10% of baseline; form-consistency 94% ≥ 90% |

## Iteration decision

**WARN-NORMALIZE** — exactly 1 task rejects — ship the form; normalize the failing task with formatter defaults + lint warnings.

## Notes

Exercises hypothesis §1 (intend layer, docs/11) and intent governance (QUASI21xx); T3 and T8 carry the intend hypotheses in tasks.tsv.

