# Syntax-eval iteration 03 — contract-delta

- Candidate form: requires/ensures contract clauses with a --contract-delta review flag: weakenings and axiom additions are review events (QUASI2100), strengthenings apply directly.
- Recorded at: 2026-12-31T07:02:28Z (UTC)
- Mode: phase-0 protocol dry-run — metric values are recorded eval inputs (protocol.md §7); the same runner scores real checker telemetry unchanged.
- Corpus: 8/8 canonical tasks (harness/tasks.tsv) · baseline: harness/baseline.tsv

## Per-task decisions

| Task | Brief | Turns (base→cand) | Form % | Gate failures | Decision | Rationale |
|------|-------|-------------------|--------|---------------|----------|-----------|
| T1 | scaffold a CLI | 4→4 | 96 | 0 | accept | turns 4→4 within +10% of baseline; form-consistency 96% ≥ 90% |
| T2 | add a service + test | 5→5 | 94 | 0 | accept | turns 5→5 within +10% of baseline; form-consistency 94% ≥ 90% |
| T3 | paginate a list | 6→5 | 95 | 0 | accept | turns 6→5 within +10% of baseline; form-consistency 95% ≥ 90% |
| T4 | race two requests | 7→7 | 93 | 0 | accept | turns 7→7 within +10% of baseline; form-consistency 93% ≥ 90% |
| T5 | prove a contract | 5→4 | 96 | 0 | accept | turns 5→4 within +10% of baseline; form-consistency 96% ≥ 90% |
| T6 | fix a failing property test | 6→6 | 95 | 0 | accept | turns 6→6 within +10% of baseline; form-consistency 95% ≥ 90% |
| T7 | migrate a package version | 6→6 | 93 | 0 | accept | turns 6→6 within +10% of baseline; form-consistency 93% ≥ 90% |
| T8 | read-under-specification | 3→3 | 94 | 0 | accept | turns 3→3 within +10% of baseline; form-consistency 94% ≥ 90% |

## Iteration decision

**ACCEPT** — all 8 tasks accept — ship the form as canonical.

## Notes

Exercises hypothesis §2 (contract-derived versioning) and the proof loop; T5 draws obligations from corpus/layer-s/ when the spec-lane corpus is present.

