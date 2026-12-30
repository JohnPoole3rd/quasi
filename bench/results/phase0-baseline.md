# Bench run phase0-baseline — check+test wall-clock on the dogfood fixture

- Fixture: `fixtures/monorepo` — 72 packages, 787 .quasi files, 102629 lines
- Toolchain: `/work/target/release/quasi` · mode: **scaffold**
- Samples per workload: 3 · run date: 2026-12-30T23:12:36Z (UTC)
- Gate: 1000 ms (edit workload, combined check+test median — docs/08 Phase 1 Done-when, P1-8)

## Workloads

- **full** — `quasi check` + `quasi test` on the fixture as committed (throughput baseline).
- **edit** — same verbs on a scratch copy with one deterministic line appended to `core/ids/src/lib.quasi` (the "< 1 s check+test" gate workload).

## Timings (ms)

| Workload | check med | check max | test med | test max | combined med | combined max |
|----------|-----------|-----------|----------|----------|--------------|--------------|
| full | 7 | 7 | 6 | 6 | 13 | 13 |
| edit | 6 | 6 | 6 | 6 | 12 | 12 |

## Gate verdict

**PASS** — edit-workload combined median 12 ms vs gate 1000 ms.

> Mode `scaffold`: the stage-0 CLI stub implements no real check/test pipeline, so these
> timings measure the harness plumbing. The gate is a Phase 1–2 target; rerun
> `bench/run.sh` once `quasi check`/`quasi test` are real for performance numbers.

Raw samples: [phase0-baseline.tsv](phase0-baseline.tsv) — columns: sample, workload, verb, wall_ms, exit, mode.
