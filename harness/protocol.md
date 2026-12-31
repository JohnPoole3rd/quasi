# Quasi syntax-eval harness — protocol

Operationalization of the syntax-governance policy in → 05-agent-workflow.md §5
("evals, not opinions"), synced with → 09-open-questions.md D9/D14 and
→ 08-roadmap.md Phase 0. One corpus list, three notes: the task list below is
the canonical one — `harness/tasks.tsv` is its machine-readable form, and
`harness/run.sh` scores it mechanically.

Boundary rule (→ 03-language-design.md): Quasi is strictly compiler/language;
all orchestration lives here, in the harness. The harness never edits language
files; it decides syntax-form candidates and records the decisions.

---

## 1. Canonical 8-task list

Every syntax candidate is evaluated against these eight agent tasks
(→ 05 §5.2, → 09 D9 — one list, synced):

| # | Task | What it exercises |
|---|------|-------------------|
| T1 | scaffold a CLI | named binding, guide/map usage, living examples |
| T2 | add a service + test | provide/doubles, taint boundary, test quality |
| T3 | paginate a list | `intend` blocks, contracts, anchors, dialect escalation (quick → contracted) |
| T4 | race two requests | `Tasks.Deterministic`, cancellation, budgets |
| T5 | prove a contract | Layer S, proof loop, speculative proofs |
| T6 | fix a failing property test | budgets, shrinking, causal diagnostics |
| T7 | migrate a package version | contract-derived versioning, pkg lifecycle |
| T8 | read-under-specification | couplet-style contract-quality review |

Machine-readable form: `harness/tasks.tsv`
(`id ⇥ slug ⇥ brief ⇥ start_dialect ⇥ escalation_target ⇥ hypotheses`).
T5 draws its contract obligations from `corpus/layer-s/NNN-<slug>.quasi` when
the spec lane's corpus is present; the harness stays runnable without it.

## 2. Task schema

Every eval task is a data object, stored and versioned with the harness
(exact shape in → 05 §5.1):

```json
{
  "id": "T3-paginate",
  "brief": "scaffold a paginated list API with contracts and tests",
  "start_dialect": "quick",
  "escalation_target": "contracted",
  "services": ["std.sys.Fs", "std.rand.Tape"],
  "hypotheses": ["intend-blocks", "named-binding", "contract-delta"],
  "acceptance": {
    "gate": ["quasi check", "quasi test", "quasi lint"],
    "tier_gates": { "contracted": ["quasi prove"] }
  },
  "scoring": ["turns-to-done", "form-consistency", "diagnostic-comprehension"],
  "budget": { "max_turns": 12, "wall_clock": "10 min" }
}
```

`tasks.tsv` carries the runner-consumed subset in TSV (columns per §1); the
remaining fields of the shape above (services, acceptance, scoring, budget)
land with the Phase-1 task store. `hypotheses` is a semicolon list over the
→ 11 hypothesis vocabulary used by the coverage matrix (§5).

## 3. Scoring rules

No metric is scored by feel (→ 05 §5.3). What the harness scores mechanically
per task per iteration:

- **turns-to-done** — agent turns, not tokens or model calls: one turn = one
  agent message that either edits a file or runs a CLI verb. Done = the
  task's acceptance gate passes. Phase 2's "< 5 agent turns per rung"
  (→ 08-roadmap.md) is measured exactly this way.
- **failed-verify** — defined per verdict kind (`check` / `test` / `prove` /
  `verify`, → 09 D9): the harness records the count of blocking acceptance
  verbs that fail under the candidate form. `prove` counts only when the
  task's tier requires it — never for quick-dialect tasks.
- **form-consistency** — fraction of generated items matching the canonical
  form, scored from the checker's canonical-form verdicts in the store (not
  by regex on source).

Telemetry metrics (recorded, not gated in Phase 0): diagnostic-comprehension
rate, ownership-diagnostic comprehension rate (D5 watch metric), test quality
(assertion density, mutation score, anti-triviality on ≥ 3 fresh seeds),
token spend.

## 4. Candidate inputs (proposal files)

Each iteration evaluates one candidate syntax form, described by a proposal
file `harness/proposals/iter-NN-<slug>.prop`. Line format (no quoting
rules — `KEY=rest-of-line`, TAB-separated metric rows):

```
ITER=1
SLUG=named-binding
FORM=<one-line description of the candidate form>
NOTES=<grounding: which doc/ledger decision this tests>
METRIC⇥T1⇥4⇥97⇥0
METRIC⇥T2⇥5⇥95⇥0
...
```

`METRIC <task> <turns_to_done> <form_consistency_pct> <blocking_gate_failures>`.
Decisions are **never** written into proposal files — `run.sh` computes them
from the thresholds in §5. Baseline turns per task live in
`harness/baseline.tsv` (`<task>⇥<baseline_turns>`).

## 5. Thresholds — reject vs warn-and-normalize vs accept

Per-task decision (mechanical, integer arithmetic; `base` = baseline turns):

- **reject** — turns-to-done worsened ≥ 10% relative (`cand·10 ≥ base·11`),
  or ≥ 1 blocking acceptance gate failed (failed-verify, per verdict kind).
- **warn-normalize** — not rejected, but form-consistency < 90%: the form is
  used inconsistently yet verdicts are unaffected → the formatter
  normalizes, lint warns.
- **accept** — not rejected and form-consistency ≥ 90%: metrics neutral or
  better.

Iteration decision (aggregate over the 8 tasks):

- **REJECT** — ≥ 2 tasks reject (the form systematically hurts agent
  performance; rework it), or the same slug has been rejected across ≥ 3
  recorded runs (history is visible in `harness/results/INDEX.md`).
- **WARN-NORMALIZE** — not REJECT and (exactly 1 task rejects, or ≥ 1 task
  warn-normalizes): ship the form; normalize the weak spots with formatter
  defaults + lint warnings.
- **ACCEPT** — all 8 tasks accept: ship the form as canonical.

Bindings (→ 05 §5.4): D6's quantitative trigger — corpus auto-discharge rate
< 60% forces a Layer-S redesign (→ 09 D6); D5's watch metric — ownership-
diagnostic comprehension < 70% triggers the `@derive(Copy)`-everywhere
fallback discussion (→ 09 D5). These are corpus-level gates measured by the
spike/corpus lanes; the harness scores them when their telemetry lands.

## 6. Corpus coverage matrix

Every hypothesis in → 11 is exercised by ≥ 1 canonical task or a dedicated
probe; a gap gets a probe task derived from the hypothesis (→ 05 §5.2). The
four rows the Phase 0 deliverable must show explicitly:

| Dimension | Exercised by | Probe if uncovered |
|---|---|---|
| dialect escalation (quick → contracted → verified) | T3, T7 (+ iter-04 candidate) | probe: start `quick`, escalate on contract count |
| FFI | probe task | `@ffi`/`@export` boundary task (QUASI7### family) |
| taint / provenance | T2 | probe: `Tainted` → `Pure` validator crossing (QUASI5###) |
| `intend` layer | T3, T8 (+ iter-02 candidate) | probe: drift a contract, `quasi check --intent-drift` |

Full matrix (→ 11 §1–§12 + simulation lens):

| Hypothesis (→ 11) | Exercised by | Probe if uncovered |
|---|---|---|
| §1 `intend` layer | T3, T8 | drift + `--intent-drift` |
| §2 contract-derived versioning | T7 | — |
| §3 taint/provenance | T2 | `Tainted` → `Pure` crossing |
| §4 `@budget` | T4, T6 | budget-violation diagnostic comprehension |
| §5 store-as-memory | all tasks | compacted-session replay from the log |
| §6 fleet verification | — | 2-worker prove lease + reclaim |
| §7 living examples | T1 | `quasi check --docs` gate |
| §8 verification debt | T3, T7 | `quasi debt --budget` ceiling enforcement |
| §9 `@newtype` vocabulary | T3 | ambiguous-shape derive confirmation |
| §10 speculative proofs | T5 | metric: proposal-acceptance rate |
| §11 named operators | T1, T3 | metric: form-consistency named vs infix |
| §12 causal diagnostics | T6 | metric: diagnostic-comprehension |
| dialect escalation | T3, T7 | start `quick`, escalate to `contracted` |
| FFI | probe | `@ffi`/`@export` boundary task |

Scenario probes (simulation lens, D19–D21) ride the same runner: declare a
state-machine scenario, check it with `quasi verify`, report
`--scenario-delta` drift (→ 04 "Scenario model-check").

## 7. Iteration protocol & runner contract

An **iteration** = one candidate form evaluated over the full canonical
corpus, producing recorded decisions. Phase 0 requires **≥ 3 recorded
iterations** showing all three decision kinds (reject / warn-normalize /
accept) across the task table.

Running:

```sh
harness/run.sh            # run every planned iteration, record results
harness/run.sh --check    # validate inputs + print planned decisions, write nothing
```

- Inputs: `harness/tasks.tsv`, `harness/baseline.tsv`,
  `harness/proposals/*.prop` (≥ 3 files; unique `ITER` numbers).
- Outputs: `harness/results/iter-NN-<slug>.md` per iteration +
  `harness/results/INDEX.md` (rebuilt each run from the current proposal
  set) + `harness/results/decisions.jsonl` (committed decision log: one
  line per task decision — `iter`, `slug`, `task`, `decision`,
  `recorded_at` UTC timestamp); machine-readable per-run summary in
  `harness/.tmp/last-run.jsonl` (local data, gitignored).
- Exit codes: **0** = every planned iteration ran and was recorded with
  complete decisions (8/8 per-task decisions + iteration decision);
  **1** = run completed but a recording is incomplete; **2** = harness/data
  error (missing or malformed inputs, fewer than 3 planned iterations).
- Determinism: reruns are byte-stable given the same inputs; set
  `HARNESS_DATE=YYYY-MM-DD` and/or `HARNESS_TIME=HH:MM:SS` to pin the
  recorded timestamp (default: the current UTC clock).

Phase 0 mode: the stage-0 compiler is a stub, so metric values are recorded
eval inputs (from protocol dry-runs against the docs/18 canonical forms),
not checker telemetry. The runner is unchanged when real `quasi` verbs land —
only the metric source changes.

Publishing: Quasi publishes the harness + summaries (Blood keeps theirs
private); the community can re-run `harness/run.sh` and audit every decision.
