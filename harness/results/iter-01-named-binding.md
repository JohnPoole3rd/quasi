# Syntax-eval iteration 01 — named-binding

- Candidate form: Named-binding rule: call sites of functions with 3+ parameters must bind every parameter by name (QUASI0010); the formatter normalizes positional-only calls.
- Recorded at: 2026-12-31T13:18:20Z (UTC)
- Mode: phase-0 protocol dry-run — metric values are recorded eval inputs (protocol.md §7); the same runner scores real checker telemetry unchanged.
- Corpus: 8/8 canonical tasks (harness/tasks.tsv) · baseline: harness/baseline.tsv

## Per-task decisions

| Task | Brief | Turns (base→cand) | Form % | Gate failures | Decision | Rationale |
|------|-------|-------------------|--------|---------------|----------|-----------|
| T1 | scaffold a CLI | 4→4 | 97 | 0 | accept | turns 4→4 within +10% of baseline; form-consistency 97% ≥ 90% |
| T2 | add a service + test | 5→5 | 95 | 0 | accept | turns 5→5 within +10% of baseline; form-consistency 95% ≥ 90% |
| T3 | paginate a list | 6→6 | 96 | 0 | accept | turns 6→6 within +10% of baseline; form-consistency 96% ≥ 90% |
| T4 | race two requests | 7→7 | 93 | 0 | accept | turns 7→7 within +10% of baseline; form-consistency 93% ≥ 90% |
| T5 | prove a contract | 5→5 | 94 | 0 | accept | turns 5→5 within +10% of baseline; form-consistency 94% ≥ 90% |
| T6 | fix a failing property test | 6→6 | 95 | 0 | accept | turns 6→6 within +10% of baseline; form-consistency 95% ≥ 90% |
| T7 | migrate a package version | 6→6 | 92 | 0 | accept | turns 6→6 within +10% of baseline; form-consistency 92% ≥ 90% |
| T8 | read-under-specification | 3→3 | 93 | 0 | accept | turns 3→3 within +10% of baseline; form-consistency 93% ≥ 90% |

## Iteration decision

**ACCEPT** — all 8 tasks accept — ship the form as canonical.

## Notes

Grounded in the Write/Not-write table (docs/05 §1) and D12 (docs/09): named forms where meaning is type-dependent, infix for fixed-meaning primitives.

