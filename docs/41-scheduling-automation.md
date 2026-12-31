# Quasi: Scheduling & Time-Driven Automation

**Thesis.** The *when* of a Quasi package must be a declared, compile-time
fact, not an ops convention: **one artifact (`schedule`) + four obligation
families + two drift flags + one verdict envelope + one completeness
column**, riding existing machinery. The KB's primitives were strong but the
dimension was unstaked: `schedule` existed only as a package name (→ 07 §2)
and ad-hoc calls in `reflect` blocks (→ 10 §11); the pipeline had
scheduler-termination (→ 04 §3b) but no time-driven repetition family; the
CLI registry (→ 06 §6) had no schedule drift. Distinct from temporal (time
*types*, → 10 §3), concurrency (→ 42-concurrency-task-model.md), event flow
(→ 27-event-streaming.md). (→ 18-consolidation-ledger.md = SSOT.)

**Scope (ledger L7).** The compiler *declares & checks* WHEN things run
(triggers valid/complete, delays bounded, repetitions total, conflicts
absent, drift verifiable); the harness *chooses the values* (which
schedules, what cron/interval, retry/escalation policy).

## 1. Language surface — `schedule` kind + clause fold-path

### 1.1 The `schedule` item kind (new base kind, ledger L3/§10a)

The named temporal-trigger artifact; slot pattern `attributes → keyword →
name → structure` (→ 10 §2). **Why a kind:** a schedule needs *stable
identity* for drift checks, coverage gaps, decision-log entries (`quasi log
--about nightly_sync`), `quasi show`. The `intend` precedent (→ 11 §1) shows
a named, stored, diffable artifact is the right shape for "when".

```quasi
pub schedule nightly_sync
    intend     { goal: "reconcile the ledger nightly before the daily report" }
    trigger    { cron: "0 2 * * *", tz: "UTC", horizon: 30d }
    delay      { max: 5min, backoff: exponential(base: 2, cap: 10min), jitter: 10% }
    on_conflict { skip: this }
    fires      sync_ledger
```

### 1.2 Fold-path — `schedule` clause on `fn` (eval-gated, ledger L3/§11)

For simple bindings, a clause avoids the new kind; lands in the **CONCERN
zone** of the zoned clause order (ledger L4): `intend → requires → ensures →
schedule → cache → task → needs → fails → on_fail`.

```quasi
@idempotent
pub fn sync_ledger() -> SyncResult
    schedule { trigger: interval(15min), delay: { max: 2min } }
    needs    { std.sys.Fs, std.log.Log }
    fails    { SyncError }
{ … }
```

Kind vs clause is an **eval hypothesis** (→ 05 §5) — "syntax is a
hypothesis"; both recorded, KB doesn't pre-commit (ledger §11 items 2–3).

### 1.3 Trigger vocabulary — three forms, no fourth

One per intent, matching the three-forms discipline (`?`/`??`/`catch`,
→ 10 §8):

| form | syntax | notes |
|---|---|---|
| cron | `cron: "0 2 * * *"` (+ `tz`, `horizon`) | value is a declaration; choosing it is harness strategy |
| interval | `interval: 15min` | `Duration` literal grammar (→ 10 §3) |
| one-shot | `one-shot: at <Instant>` / `after <Duration>` | needs temporal `Instant` (ledger §10e) — dependency flagged, not re-designed |

### 1.4 Delay vocabulary — all bounded

Mirrors `@budget`'s "every value is a bound" rule (→ 11 §4): `max` (upper),
`min` (floor), `backoff: exponential(base, cap)` — **unbounded (no `cap`) is
an open goal, not legal** — `jitter: <pct>` within the declared range.

### 1.5 Declared vs ad-hoc timer

- **Declared:** has a `schedule` artifact → drift-checkable,
  coverage-countable, decision-loggable.
- **Ad-hoc:** bare `std.tasks.sleep(…)` / `timeout(…)` (→ 10 §9), no record
  — legal but not drift-checkable; coverage flags recurring units lacking a
  declaration.

### 1.6 Compositions (extend existing seams, no new kinds)

| concern | expressed as | composes with |
|---|---|---|
| recurring job | `schedule` whose `fires` targets an `fn` | task model (→ 42) — each firing under a structured scope; `Tasks.Deterministic` + `SimClock` make firing reproducible |
| delay policy | `delay` clause on schedule/fn retry path | error recovery (→ 36-recovery-resilience.md, `on_fail` slots); `@budget(wall_clock)` (→ 11 §4) |
| time-driven workflow | `fires` targets a `decompose` sequence (→ 10 §12) | goals `intend` blocks (→ 11 §1) |

**Stdlib seam (flag, don't design — → 07):** declaration is compiler-owned;
firing mechanism is a service — `std.schedule` + double `std.schedule.Sim`
(reproducible under `SimClock` + `Tasks.Deterministic`, → 07 §1 rule 2;
ledger §10d).

## 2. Obligation families (→ 04 §3b; structural-hash identity → 06 §3)

Four families enter the pipeline (ledger §5, step 2), keyed by structural
hash of (statement + schedule spec + dependency set: MIR subgraph of the
fired unit + trigger/delay spec + solver version/config). Editing one cron
expression invalidates only that schedule's obligations.

| family | holds you to | composes with |
|---|---|---|
| `sched-trigger-complete` | every trigger fires **exactly once per schedule** within `horizon` — no skipped/duplicated/missing firings; auto-dischargeable for simple specs (solver-decidable over the trigger grammar), open goals for complex cron w/ DST edges | temporal types (ledger §10e) |
| `sched-delay-bounded` | delays/backoffs within `delay` bounds (`max`, `cap`, jitter range); unbounded backoff = open goal | `@budget(wall_clock)` (→ 11 §4); retry (→ 36) |
| `sched-repetition-total` | each repetition of a recurring job is **total** — fired unit terminates (or `#[unconfined]` with a measure). **Extends** scheduler-termination (→ 04 §3b) to *time-driven repetition*, not a parallel family | totality (→ 04 tier 2); `#[total]`/`#[unconfined]` (→ 10 §6); `Conc.SchedulerTermination` (→ 42) |
| `sched-no-conflict` | overlapping schedules (same trigger window) don't conflict on shared resources — e.g. two simultaneous firings mutating the same `Mutex<T, level>` | lock levels (→ 03 §6); policy-conflict discipline (→ 29-governance-audit.md) |

## 3. Drift & coverage

Drift family per ledger L6. Area word: **`schedule`**. Registered in 06 §6
(ledger §4; docs-as-data CI cross-checks).

| flag | verb | reports |
|---|---|---|
| `--schedule-delta` | `quasi check` | **what changed**: triggers, delay bounds, `fires` targets added/removed/modified. Mirrors `--contract-delta` (→ 03 §5) |
| `--schedule-drift` | `quasi check` | **what diverged**: declarations vs `intend` anchor (schedule changed, anchor didn't) or vs recorded decision (edit without decision-log entry, → 11 §5). Mirrors `--intent-drift` |

**Coverage rides debt (ledger L2):** no `--schedule-coverage` — scheduling
completeness is a *structural-completeness gap* fitting the named-gap model
(→ 11 §8); a dedicated flag would duplicate the `debt --next` loop. `quasi
debt` reports `schedule_coverage` (SC distribution) + named gaps with prices
(`area: "schedule"`); `--grades` reports the column.

## 4. Machine-readable verdicts (ledger L1)

Generic envelope `delta_verdict`/`drift_verdict`, `{ area, artifact,
entries }`. Per-artifact-kind granularity lives **inside** the envelope
(`entry.kind`), not in kind names — the drift convention already discriminates
by area at the flag level. snake_case JSON / kebab-case prose (L6): prose
labels "schedule-delta"/"schedule-drift". Storage/invocation split:
store-recorded content-addressed per structural hash (→ 06 §2, additive
minor bump); invocation via flags. Area store kind (ledger §6b):
**`schedule_verdict`**.

```json
{
  "kind": "drift_verdict",
  "area": "schedule",
  "artifact": { "name": "nightly_sync", "hash": "sched-2e88…" },
  "entries": [
    { "kind": "trigger",      "spec": "cron(0 2 * * *)", "drift": "anchor-stale" },
    { "kind": "delay_policy", "bound": "5min",           "drift": null },
    { "kind": "fires",        "target": "sync_ledger",  "drift": null }
  ],
  "code": "QUASI9452",
  "severity": "warning",
  "message": "schedule changed but its intend anchor did not",
  "guide": "quasi guide scheduling#anchor-drift"
}
```

`entry.kind ∈ {schedule, trigger, delay_policy, fires}` — one parser reads
every area. `delta_verdict`: same envelope, `entries[].change`. Causal trace
(→ 11 §12) for every schedule diagnostic.

## 5. Completeness ladder — SC1–SC4 (ledger L5: cross-cutting column)

Scheduling cuts across temporal (types), concurrency (tasks), events (flow)
— folding into any loses the "when" dimension. Tier × dimension column on
`--grades`/`debt`. `SC` collision-audited (ledger §7).

| rung | name | measures |
|---|---|---|
| **SC1** | declared | every recurring unit has a `schedule` artifact (or documented ad-hoc exemption) |
| **SC2** | triggered | triggers complete — fires exactly per schedule |
| **SC3** | bounded | delays bounded + per-repetition totality discharged |
| **SC4** | conflict-free & drift-checked | no overlapping conflicts + declarations drift-verified vs anchors/decisions |

```
tier1: 62%  tier3: 31%  tier5: 7%  |  sched: SC1 100%  SC2 62%  SC3 31%  SC4 12%
```

## 6. Diagnostic bands (ledger §3b)

Primary **94xx** (9### scheduling family, 940x–945x). Fallbacks dormant:
425x / 14xx — re-anchored in the ledger (temporal holds those); promotion
re-runs the §3 audit. Codes once, never reused; guide card per code
(→ 05 §4.1).

| sub-band | family | examples |
|---|---|---|
| 940x | declaration | 9401 recurring unit without a schedule; 9402 malformed trigger spec |
| 941x | trigger completeness | 9411 firing skipped/missing; 9412 duplicated firing |
| 942x | delay boundedness | 9421 unbounded backoff (no cap); 9422 jitter out of range |
| 943x | repetition totality | 9431 repetition does not terminate (no measure) |
| 944x | conflict | 9441 overlapping conflicting schedules on a shared resource |
| 945x | drift | 9451 edited without decision-log entry; 9452 anchor stale |

## 7. Worked example — ledger reconciliation, cron + interval, drift-checked

```quasi
pub schedule nightly_sync
    intend      { goal: "reconcile the ledger nightly before the daily report" }
    trigger     { cron: "0 2 * * *", tz: "UTC", horizon: 30d }
    delay       { max: 5min, backoff: exponential(base: 2, cap: 10min), jitter: 10% }
    on_conflict { skip: this }
    fires       sync_ledger

pub schedule ledger_poll
    intend      { goal: "keep the report feed warm between reconciliations" }
    trigger     { interval: 15min }
    delay       { max: 2min }
    fires       poll_feed
```

Fired units run under structured task scopes (→ 42); `SimClock` +
`Tasks.Deterministic` make firing reproducible under test. Obligations:
`ob-sched-trigger-…` (one firing/day within `horizon: 30d`, solver-decidable),
`ob-sched-delay-…` (cap 10min, jitter 10% in range), `ob-sched-repetition-…`
(each `sync_ledger` repetition terminates), `ob-sched-no-conflict-…`
(nightly_sync and ledger_poll windows don't both mutate the ledger at 02:00).

```
$ quasi check --schedule-drift
QUASI9452  drift  anchor stale — schedule changed but its intend anchor did not
  schedule nightly_sync
    trigger  cron "0 3 * * *"   (was "0 2 * * *")   [no decision-log entry]
  derivation:
    intend.goal   "…nightly before the daily report"   [unchanged]
    schedule.diff trigger 02:00 → 03:00                [edited, unlogged]
  fixes:
    1. record the change:  quasi log --about nightly_sync
    2. or update the intend anchor if the goal moved

$ quasi debt
schedule_coverage: SC1 100%  SC2 100%  SC3 50%  SC4 50%
  gap: schedule ledger_poll — no `on_conflict` strategy declared
       cheapest close: add `on_conflict { … }` (1 obligation)
```

## 8. Decisions (ledger §2b: D342–D346)

| # | decision | changes if |
|---|---|---|
| **D342** | `schedule` base kind + eval-gated clause fold-path (CONCERN zone, L4); triggers cron/interval/one-shot — **three forms, no fourth**; delays `max`/`min`/`backoff`/`jitter`, all bounded | evals prefer clause only, or a fourth trigger form earns its place |
| **D343** | families `sched-trigger-complete`/`sched-delay-bounded`/`sched-repetition-total`/`sched-no-conflict` → 04 §3b, hashed (ledger §5); `sched-repetition-total` **extends** scheduler-termination | repetition needs its own family |
| **D344** | `--schedule-delta`/`--schedule-drift` on `check` (ledger §4); coverage rides debt — no `--schedule-coverage` (L2) | CLI folds area flags into `--area` |
| **D345** | envelope + `area: "schedule"` + `{area, artifact, entries}` w/ `entry.kind` granularity (L1); store kind `schedule_verdict`; snake_case/kebab-case (L6) | consolidation prefers per-area triplets |
| **D346** | **SC1–SC4** column (L5/§7); bands **94xx** (940x–945x); standalone `41-scheduling-automation.md` | column renamed; 9### allocated elsewhere |

## 9. Language vs harness boundary (ledger L7)

**Compiler declares and checks WHEN; harness chooses the values.**

| concern | Compiler (Quasi) | Harness |
|---|---|---|
| schedule artifact | declares kind/clause, trigger/delay/fires; checks well-formedness | decides *which* schedules exist |
| trigger values | checks spec valid + complete | chooses cron/interval as business strategy |
| delay policy | checks bounds declared + bounded | chooses retry/escalation policy |
| recurring job | checks repetition total + conflict-free | decides whether/when to run now |
| drift/coverage | emits verdicts + debt gaps | acts on gaps (approve/fix/escalate) |
| firing mechanism | `std.schedule` + `std.schedule.Sim` (→ 07) | orchestrates fleet/agent scheduling |

Rule of thumb: declaration + correctness obligations are Quasi; strategy
choices are harness.

## 10. Phase-0 repo automation — a worked harness instance

This repo's own phase-0 scheduling is harness-side tooling (§9, ledger L7):
plain shell/Make/CI, no `schedule` artifacts required — but it maps cleanly
onto the vocabulary above, so a package that *did* declare these can be
checked against the same model.

### 10.1 CI triggers and overlap policy

`.github/workflows/ci.yml` fires on `push` + `pull_request` (event-driven
triggers — the harness-chosen analog of `trigger`/`fires` in §1) and runs
three jobs: **rust** (`cargo build` + `cargo test --workspace`),
**harness** (`sh harness/run.sh`), **docs**
(`sh scripts/check-docs-as-data.sh`). The workflow-level
`concurrency: { group: workflow-ref, cancel-in-progress: true }` is an
overlap policy — the harness analog of `on_conflict { skip: this }` (§1.1):
a newer firing supersedes an in-progress one on the same scope. The docs job
is the CI cross-check §3 promises: `check-docs-as-data.sh` validates the
docs-as-data registry (whose item-kind vocabulary already includes
`schedule`) against docs/06 §6, so the `--schedule-delta`/`--schedule-drift`
flags stay registered, not aspirational.

### 10.2 Makefile targets — declared entry points, harness-chosen args

The root `Makefile` is the thin wrapper layer: `build` / `check` / `test` /
`docs` / `fmt-check` / `harness` / `bench` / `fixtures` / `spike`, plus
`all` = check + test + docs + fmt-check + harness + bench — a declared
*firing sequence* (the `fires`-targets-a-sequence composition, §1.6).
Pass-through variables (`BENCH_ARGS`, `HARNESS_ARGS`, `DOCS_ARGS`,
`FMT_ARGS`, `SPIKE_ARGS`) are exactly the §9 split: the scripts own the
correctness contract, the caller owns the values. `make spike` degrades
gracefully when its lane is absent — tolerance for a missing declaration,
the §1.5 ad-hoc case, handled without failing the wrapper.

### 10.3 Bench/gate scheduling — bounds, repetition, verdicts

`bench/run.sh` is the time-driven measurement family in miniature:

| bench surface | vocab mapping (§ refs) |
|---|---|
| `--gate-ms 1000` wall-clock gate on the edit workload | declared delay bound → `sched-delay-bounded` (§2); the `@budget(wall_clock)` seam (§1.6) |
| `--samples 3`, median over per-sample sums | repetition totality with noise control → `sched-repetition-total` (§2): every repetition runs, the verdict rides the median |
| `--strict` (exit 1 on miss) vs record-only default | verdict enforcement: `delta_verdict`/`drift_verdict` semantics (§4) — record vs gate |
| `BENCH_TAG` → `results/<tag>.tsv` + `.md` + `INDEX.md` | store-recorded, content-addressed verdicts (§4): one entry per firing, committed as baseline data |
| `scaffold` vs `full` mode probe | eval-gated hypothesis (§1.2): verdict is structural until the real `check`/`test` verbs land, then becomes a performance claim |

Generated vs recorded artifacts follow §1.5's discipline: scratch
(`bench/.tmp/`, `bench/.cache/`, `*.log`, `scripts/out/`,
`*.docs-check.log`) is gitignored; recorded verdicts (`bench/results/`,
committed run logs) are kept. Nothing in this section is a Quasi
declaration — it is the harness side of §9, shown so the declared form has a
concrete thing to check.

## See also

→ 18-consolidation-ledger.md (SSOT) · → 42-concurrency-task-model.md
(`sched-repetition-total` extends the same scheduler-termination obligation
as `Conc.SchedulerTermination`; firings run under structured scopes) · →
39-edge-constrained.md (serverless + `interval` triggers; shared bounded
vocabulary) · → 40-multi-tenancy-isolation.md (schedules fire inside a tenant
scope) · → 03 §6, → 04 §3b, → 10 §3/§9, → 11 §1/§4/§5,
→ 36-recovery-resilience.md · repo automation surface (§10):
`Makefile`, `.github/workflows/ci.yml`, `bench/README.md`,
`scripts/check-docs-as-data.sh`, `docs/06-compiler-architecture.md` §6
