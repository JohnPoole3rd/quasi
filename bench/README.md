# bench/ — check+test wall-clock benchmark on the dogfood fixture

The "< 1 s check+test" gates (docs/08 roadmap, Phase 1 "Done when"; P1-8 in
docs/16-critique-fixes.md) are judged against the committed synthetic
dogfood monorepo at `fixtures/monorepo/` (6 groups × 12 packages, ~100k
`.quasi` lines). This directory is the measurement harness for those gates:
it times `quasi check` + `quasi test` wall-clock over that fixture and
records the numbers — mechanically, never invented.

Boundary: harness-side tooling only (plain POSIX shell, like `harness/` and
`fixtures/generate.sh`). Quasi itself stays strictly compiler/language; the
orchestration lives here.

## Workloads

| Workload | What runs | Purpose |
|----------|-----------|---------|
| `full` | `quasi check` + `quasi test` on `fixtures/monorepo` as committed | throughput baseline for the ~100k-line tree |
| `edit` | same verbs on a scratch copy (`.tmp/edit/`) with one deterministic line appended to `core/ids/src/lib.quasi` | the gate workload: *one-line change → < 1 s check+test* |

The edit is a single `//` comment line on the first core package — chosen by
fixed path, not by search order, so reruns are comparable. Phase 1+ may
extend the probe to semantic edits without changing the schema.

## Modes

The runner probes `quasi check <fixture>` once (untimed) and classifies the
toolchain:

- `scaffold` — the CLI prints the stage-0 scaffold line; timings measure the
  harness plumbing (process spawn + arg handling) and the gate verdict is
  structural, not a performance claim.
- `full` — the CLI implements real check/test verbs (Phase 1+); timings are
  real numbers and the gate verdict is a performance claim.

## Usage

```sh
bench/run.sh                      # 3 samples × 2 workloads × 2 verbs, record results
bench/run.sh --check              # validate inputs + print the plan (builds the toolchain to probe the mode; writes no result files)
bench/run.sh --samples 5          # timed samples per workload (default 3)
bench/run.sh --gate-ms 1000       # gate for the edit workload (default 1000 ms)
bench/run.sh --strict             # exit 1 when the gate is missed (default: record-only)
```

Env knobs:

- `BENCH_TAG` — result file tag (default: UTC timestamp `YYYYmmddTHHMMSSZ`).
  Same tag on rerun overwrites that run's files.
- `BENCH_BIN` — pre-built `quasi` binary to benchmark; skips the
  `cargo build --release -p quasi-cli` step (useful for comparing candidate
  toolchain builds without touching the workspace).

Verb contract the harness assumes (docs/23 registry, docs/08 Phase 1):
`quasi check <path>` and `quasi test <path>` exit 0 on a healthy tree.

## Outputs

- `results/<tag>.tsv` — raw timed samples, one row per verb-run, tab-separated,
  no header: `sample · workload · verb · wall_ms · exit · mode`.
- `results/<tag>.md` — summary: fixture stats, per-workload medians/max,
  gate verdict (computed mechanically from the TSV).
- `results/INDEX.md` — rebuilt on every timed run; one row per recorded run
  (tag, mode, sample count, combined medians, verdict vs that run's gate).

Wall-clock is measured with a nanosecond clock (`date +%s%N`, GNU coreutils)
around each verb invocation; medians are over the per-sample combined
check+test sums, so sample jitter does not decide the verdict.

Exit codes (same convention as `harness/run.sh`):

- `0` — every sample ran and was recorded; gate verdict computed (pass or miss)
- `1` — the run completed but a recording is incomplete (missing rows/files)
- `2` — harness/data error (missing fixture, build failure, bad arguments)

## Phase-0 status & extension

Phase 0 records the baseline: the stage-0 CLI is a scaffold, so the first
runs measure plumbing only. When Phase 1 lands real `check`/`test` verbs,
rerun `bench/run.sh` (optionally `--strict` in CI) against the same fixture —
the schema and verdict logic do not change. Natural extensions: semantic
edit probes, cold/warm sample separation, per-tier breakdowns aligned with
`quasi check --grades`. Generated scratch lives in `.tmp/` (gitignored via
`bench/.gitignore`).
