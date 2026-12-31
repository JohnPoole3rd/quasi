# Quasi: Concurrency & Task Model

**Thesis.** Concurrency gets a named layer: every concurrent unit is a
callable with a declared *concurrency promise* — how it cancels, how its
result is collected, how it joins — held to race-freedom, blocking-freedom,
and termination. The KB had primitives (scope forms `race`/`parallel`/
`fork`/`timeout`, → 10 §9; `std.tasks.spawn`; lock levels +
`Tasks.Deterministic`, → 03 §6) but no layer: no task *declaration*, no
lifecycle vocabulary, no family taxonomy (race-freedom, cancellation-safety,
join/completeness absent), no drift/coverage story, no verdict kind, no
interleaving shrink spec, no ladder dimension, no declared-vs-incidental
split. This note fills it (→ 18-consolidation-ledger.md = SSOT).

**Scope (ledger L7).** Quasi owns *what a concurrent unit is and whether it
is race-free, cancellable, provable*; the harness owns *granularity,
scheduling policy, load-balancing beyond what's declarable*.

## 1. Language surface — `task` as a clause on `fn`

### 1.1 The clause (CONCERN zone, ledger L4)

A task *is* a callable unit of work — what `fn` already models via the slot
pattern (→ 10 §2); what it lacked was the concurrency promise. So `task`
extends the **zoned clause order** rather than minting a kind (lowest
choice-entropy; promotable to keyword later without breaking the form):

```
intend → requires → ensures → schedule → cache → task → needs → fails → on_fail
                                  # ── CONCERN ──
```

Two enum slots, fixed order (low choice entropy — generated code stays
predictable):

```quasi
task {
    policy: cancel-safe     // cancel-safe | atomic | graceful
    join:   value           // value | handoff | sink
}
```

- **`policy:`** — `cancel-safe` (**default**): cancellable at *any* await /
  service / yield point; every cancel point leaves state consistent
  (invariants hold, `errdefer` releases; → 03 §4, → 10 §8). `atomic`: cancels
  *only at declared safe points* (labeled `act` steps, lock-release
  boundaries; → 10 §9 / → 17 §4) — for tasks mid-mutation. `graceful`:
  drains in-flight sub-operations first, then cancels (composes with
  hot-reload drain, → 17 §4).
- **`join:`** — `value` (**default**): result returned to the enclosing
  scope. `handoff`: emitted over a `Channel<T>` (linear, one-value-per-op) —
  task is a producer. `sink`: streamed into a `Sink<T>`. Sharing-kit types
  from the signature (→ 10 §5); clause slots stay simple enums.

### 1.2 Structured-concurrency lifecycle (named vocabulary)

Scope *forms* are the **structuring**; the `task` clause is the
**declaration**; `std.tasks.spawn` is the **action**. Named state machine —
the vocabulary obligations hang on:

```
spawned ──▶ running ──┬──▶ completed ──▶ joined
                      └──▶ cancelled ──▶ joined
```

| stage | semantics |
|---|---|
| **spawn** | `std.tasks.spawn(expr)` creates a child of the enclosing scope; valid **only inside a structured scope**; the scope **owns** the child |
| **scope** | `fork`/`race`/`parallel`/`timeout` = TaskScope; **waits for all children before exiting** (implicit join); no detached tasks (→ 10 §9) |
| **join** | at scope exit every child is completed (value/handoff collected) or cancelled (`errdefer` ran) — join/completeness guarantee |
| **cancel** | scope exit / race-loser / timeout-expiry cancels remaining children; each runs in-scope `errdefer` handlers (→ 03 §4, → 10 §9) |

**Cancellation semantics:** cancellation-safe iff for **every reachable
cancel point** state is consistent (ghost invariants + refinement predicates
hold) and the `errdefer` set fully releases resources. Composes with the
safety exit-path vocabulary, the `defer`/`errdefer` protocol, and
`timeout(d) { … }` / `@budget(time, wall_clock)` envelopes (→ 11 §4). **No
third cost axis** — completion is `@budget` + `timeout`, keeping the clause
to two slots.

### 1.3 Worked example

```quasi
pub fn fetch_from(source: Replica, key: str) -> ReadResult
    requires { key.len() > 0 }
    ensures  { result.source == source && result.revision.value > 0 }
    task     { policy: cancel-safe, join: value }   // cancellable anywhere; result returned
    needs    { std.sys.Fs, std.tasks.Tasks }
    fails    { ReadError, std.sys.IoError }
{
    let f = std.sys.Fs.open(store_path(source: source, key: key))?
    defer std.sys.Fs.close(mut f)                   // every exit path…
    errdefer std.sys.Fs.discard(mut f)              // …incl. race-loser cancellation
    ReadResult { source: source, revision: 1, body: std.sys.Fs.read(mut f)? }
}

pub fn serve_reads(rx: Channel<str>) -> Channel<ReadResult>
    task     { policy: graceful, join: handoff }    // drain-then-cancel; emits over a channel
    needs    { std.tasks.Tasks }
    fails    { ReadError }
{ … }
```

**Effects (phase-0 vocabulary, → 03 §3):** `needs` names capabilities —
`std.sys.Fs`, `std.tasks.Tasks`, … — and `fails` names the error set:
domain enums (`ReadError`) plus service errors (`std.sys.IoError`),
composed with `?`/`??`/`catch`/`fail` (→ 03 §3). Tests bind the same
envelope with `provide { … }` doubles (`std.sys.MemFs`,
`std.tasks.Tasks.Deterministic`, `std.{tasks,sim}.SimClock`) —
compile-time resolution, no registry, no mocks. A `#[total]` task may not
`need` IO services unless `#[unconfined]` — which waives **only** the
no-IO restriction; termination is still required relative to the
fair-scheduler contract (→ 03 §3/§6).

**Composition:** a task's `needs` set is its permission set (→ 06 §6 runtime
permissions); `std.tasks.Tasks` in `needs` marks a spawning/awaiting task.
Scope owns child; child owns captured state; `join:` uses the sharing kit
(`Channel`/`Sink`/`Shared`, → 10 §5); boundary-transfer applies across the
task boundary (→ 03 §4). Spawn budget is *already* `@budget(tasks: N)`
(→ 11 §4) — referenced, never duplicated. Lock levels (→ 03 §6) govern
where `atomic` safe points sit; `Tasks.Deterministic` + `SimClock`
(→ 03 §6/§9, → 07 §1) make interleavings reproducible.

## 2. Obligation families (→ 04 §3b; structural-hash identity → 06 §3)

Three families (ledger §5, `Conc` prefix), keyed by structural hash of
(statement + dependency set: MIR subgraph, task declaration, cited spec,
solver version + config). Emitted **per task** alongside contract/operator
obligations, same invalidation: a `policy:` edit re-proves only that task's
subgraph.

| family | property | sub-obligations (folded in) | check / measure |
|---|---|---|---|
| **`Conc.RaceFreedom`** | no two tasks mutate shared state without sync | race-freedom; handoff linearity (each `Channel`/`Sink` value handed off exactly once — extends the async/channel handoff obligation) | **check** (static): borrow/ownership facts, solver-decidable goals |
| **`Conc.NoBlockingWhileHolding`** | no blocking service call while holding a lock | lock-level order, re-entrant acquisition, blocking-while-holding, handoff order — **extends** the existing 04 §3b obligation (lock levels alone don't prove deadlock freedom); cancel points preserve these | **check** (static) |
| **`Conc.SchedulerTermination`** | every spawned task terminates or is collected, relative to the fair-scheduler contract | join/completeness (no orphan/detached); cancellation-safety (consistent at every cancel point, `errdefer` complete); liveness (no starvation, throughput under fair scheduler) — **extends** scheduler-termination relative to `std.tasks.Tasks.Deterministic` | join/cancel: **check**; liveness: **measure** (seeded) |

Auto-discharge: structural facts (scope ownership, linear handoff) silent;
open goals print with known facts (→ 04 §3b step 4). Deep interleaving
exploration → async proof track (→ 04 §3b step 6), off the interactive clock.

## 3. Drift & coverage

Drift family per ledger L6. Area word: **`concurrency`**. Registered in 06
§6 (ledger §4) — the registry previously had **no** concurrency flags.

| flag | verb | reports |
|---|---|---|
| `--concurrency-delta` | `quasi check` | **what changed**: `task` clause edits (policy/join), spawn-site adds/removes, cancellation-policy changes, lock-level changes, channel/sink endpoint changes. Weakening cancellation or dropping a `join:` = **review event** (→ 11 §5) |
| `--tasks` | `quasi check` | concurrency **coverage**: items lacking cancellation-safety or join declarations — no `task` clause (at `contracted`+), no cancellation-safety discharge, never joined/cancelled at scope exit |
| `--interleavings N` | `quasi verify`/`test` | random interleavings to explore (N per unit) |
| `--shrink-interleavings` | `quasi verify`/`test` | minimize the failing interleaving (fewest preemptions/channel ops), print `--replay TOKEN` |

**Seeded scheduling (existing doubles, formalized):** every concurrency
test/measurement carries a scheduling seed; same seed ⇒ same interleaving ⇒
same result. `--seed`/`--replay` already exist (→ 06 §6) — **reused**. Store
verdicts keyed by **input hash + scheduling seed** (extends → 06 §2):
re-measure only when implementation *or* seed changes — mirrors → 04 tier-4
determinism (bisect any failure across runs).

**Coverage rides debt (ledger L2):** verification-debt (→ 11 §8) gains a
concurrency dimension — concurrent surface (tasks, spawn sites, channel
endpoints) below the floor is weighted debt; a rise must carry a recorded
decision. `--next` is concurrency-aware: *"add `join:` to 3 spawned tasks"*,
*"3 tasks missing `policy:` — ~1 obligation each."*

## 4. Machine-readable verdicts (ledger L1)

`delta_verdict`/`drift_verdict` are the generic envelope kinds for
concurrency change/divergence (`area: "concurrency"`, `{area, artifact,
entries}`). Area **store verdict kind** (ledger §6b): **`concurrency_check`**
— one spelling, snake_case canonical (L6; reconciles the → 05 §4.2 / → 06 §2
kebab-snake drift for new kinds). Envelope-compatible so one parser reads it:

```json
{
  "kind": "concurrency_check",
  "area": "concurrency",
  "artifact": { "name": "ReadApi.Race", "hash": "fn-9f2c…" },
  "entries": [
    { "family": "join", "result": "pass", "obligations": ["ob-…"],
      "coverage": { "spawned": 2, "joined": 1, "cancelled": 1, "unjoined": 0 } },
    { "family": "liveness", "result": "pass", "seed": 8817263341,
      "replay": "quasi test --replay rt-9f2c…" }
  ]
}
```

`family` ∈ {race, blocking, termination, liveness, handoff}; `result` ∈
{pass, fail, open}. Drift entries ride the envelope via `--concurrency-delta`
(`entries[].change`). Coverage rides `debt_verdict` (L2).

## 5. Completeness ladder — CONC1–CONC5 (ledger L5: cross-cutting column)

Cross-cutting completeness **column**, not own rungs, not folded (ledger §7;
open item 7 records the revisit-if-columns-crowd caveat). Tier × dimension
column on `--grades`/`debt`, measured per task. `CONC` collision-audited
(ledger §7).

| rung | name | buys |
|---|---|---|
| **CONC1** | declared | well-typed callable; `task` clause present; effects declared; scope structure valid |
| **CONC2** | scoped | every spawn inside a structured scope; lifecycle valid — no detached tasks |
| **CONC3** | contracted | per-task contracts + cancellation-safety discharged (cancel points consistent, `errdefer` complete) |
| **CONC4** | explored | exercised under seeded interleavings (`Tasks.Deterministic` + `SimClock`); join + liveness measured |
| **CONC5** | proved | `Conc.*` families fully proved; ghost invariants over task state |

```
tier1: 62%  tier3: 31%  tier5: 7%  |  conc: CONC1 80%  CONC2 65%  CONC3 40%  CONC4 20%  CONC5 8%
```

## 6. Diagnostic bands (ledger §3b)

Sub-band split inside 34xx (ledger §3b: **340x–343x** derivation/code-gen,
**344x–349x** concurrency/task-model — sub-band-per-family convention).
Codes once, never reused; guide card per code (→ 05 §4.1); causal trace
(→ 11 §12).

| sub-band | family | examples |
|---|---|---|
| 344x | declaration & lifecycle | 3440 `task` clause missing at `contracted`+; 3441 spawn outside a structured scope; 3442 lifecycle-state violation |
| 345x | cancellation & join | 3450 cancelled task with no `errdefer` cleanup; 3451 never joined/cancelled at scope exit |
| 346x | race & blocking | 3460 race-freedom violation; 3461 blocking-while-holding / lock-order violation |
| 347x | handoff | 3470 double-send / use-after-handoff |
| 348x | liveness | 3480 starvation / scheduler-termination measure unproven |
| 349x | drift & coverage | 3490 concurrency drift (`--concurrency-delta`); 3491 coverage gap (debt) |

## 7. Worked example — the raced-replicas reference app

`examples/raced-replicas/` is this layer's reference app: one read
capability, two replicas, **first completion wins**. Service signature
(§1.3 effects), task-declared fetches, and a race layer that composes
them; the app's README mirrors this note (→ 10 §9):

```quasi
#![dialect(contracted)]

pub service ReadApi {
    fn fetch(key: str) -> ReadResult fails { ReadError, std.sys.IoError }
}

pub fn fetch_from(source: Replica, key: str) -> ReadResult
    requires { key.len() > 0 }
    ensures  { result.source == source && result.revision.value > 0 }
    task { policy: cancel-safe, join: value }
    needs { std.sys.Fs, std.tasks.Tasks }
    fails { ReadError, std.sys.IoError }
{
    let f = std.sys.Fs.open(store_path(source: source, key: key))?
    defer std.sys.Fs.close(mut f)                   // every exit path…
    errdefer std.sys.Fs.discard(mut f)              // …incl. race-loser cancellation
    std.tasks.sleep(std.time.millis(latency_of(source)))?   // modeled latency; a cancel point
    ReadResult { source: source, revision: 1, body: std.sys.Fs.read(mut f)? }
}

layer ReadApi.Race: ReadApi {
    fn fetch(key: str) -> ReadResult
        task { policy: cancel-safe, join: value }
        needs { std.sys.Fs, std.tasks.Tasks }
        fails { ReadError, std.sys.IoError }
    {
        race {
            fetch_from(source: .Primary, key: key),
            fetch_from(source: .Secondary, key: key),
        }                                  // winner joined; loser cancelled
    }
}
```

The race is tested deterministically — `provide` binds the doubles
(§1.3), no sockets, no real clock; `parallel { … }` composes the same
fetches when *all* results are wanted (joined at scope exit, declaration
order). The pure decision rule (`race_winner` in the app's model module,
tiers 2–4) stays the single source of truth the layer applies — the layer
never invents its own race semantics:

```quasi
test "the faster replica serves the race" {
    provide { std.sys.MemFs, std.tasks.Tasks.Deterministic, std.{tasks,sim}.SimClock } {
        let result = ReadApi.Race.fetch(key: "phase-0")?
        assert result.source == .Secondary        // 10 ms < 40 ms
    }
}
```

```
$ quasi verify --interleavings 256 --shrink-interleavings --seed 8817263341
concurrency_check  ReadApi.Race   pass
  join:        2 spawned, 1 joined (winner), 1 cancelled (loser ran errdefer), 0 unjoined
  race:        discharged (first completion wins; loser cancellation-safe)
  blocking:    discharged (no blocking service call under a held lock)
  termination: measured under Tasks.Deterministic, seed 8817263341
  replay:      quasi test --replay rt-9f2c…

$ quasi check --tasks
concurrency coverage:
  ok:  fetch_from — `task` clause (cancel-safe/value); errdefer set complete (CONC3)
  ok:  ReadApi.Race.fetch — race children joined/cancelled at scope exit (CONC2)
  gap: serve_reads — cancellation-safety not discharged at the graceful drain point
       cheapest close: discharge the drain-point cancel obligations (~1 obligation each)
```

A failure shrinks to a minimal interleaving (fewest preemptions) + replay
token; same seed ⇒ same failure, always.

## 8. Decisions (ledger §2b: D347–D355)

| # | decision | changes if |
|---|---|---|
| **D347** | `task` as **clause on `fn`** (not a kind; no ordinal claim), CONCERN zone (L4); slots `policy: cancel-safe\|atomic\|graceful`, `join: value\|handoff\|sink` | evals show a distinct keyword earns its place |
| **D348** | lifecycle states `spawned/running/completed/cancelled/joined` as named obligation vocabulary | a sixth state (e.g. `paused`) needed under eval |
| **D349** | families `Conc.RaceFreedom`/`Conc.NoBlockingWhileHolding`/`Conc.SchedulerTermination` → 04 §3b, hashed (ledger §5); check/measure split (→ 11 §4); latter two **extend** existing obligations | a sub-obligation (e.g. handoff linearity) promoted to its own family |
| **D350** | `--concurrency-delta` + `--tasks` on `check` (ledger §4); weakening cancellation / dropping `join:` = review event | CLI folds area flags into `--area` |
| **D351** | `concurrency_check` verdict kind (ledger §6b; snake_case, L6), stored keyed by input hash + **scheduling seed** | store consolidates seeds into the envelope |
| **D352** | `--interleavings N` / `--shrink-interleavings` on `verify`/`test` (ledger §4b); reuse `--seed`/`--replay`; shrink to minimal interleaving | shrink needs a concurrency-specific variant beyond → 05 §4.2 |
| **D353** | **CONC1–CONC5** cross-cutting column (L5/§7), per task, on `--grades`/`debt` | `--grades` columns crowd (ledger §11 item 7) |
| **D354** | **declared-vs-incidental threading**: compiler guarantees incidental threading safe (fn-level race-freedom); harness decides granularity/scheduling/load-balancing | runtime exposes a declarable parallelism knob |
| **D355** | bands **344x–349x** (34xx split, ledger §3b); standalone `42-concurrency-task-model.md` (map extends 19–41 → 19–42, ledger §8) | 34xx fills beyond 343x |

## 9. Language vs harness boundary (ledger L7)

| concern | Quasi (compiler) | Harness |
|---|---|---|
| task structure | `task` clause, scope forms, lifecycle states | — |
| safety properties | `Conc.*` families (race / blocking / termination) | — |
| liveness/throughput | seeded measurement (`Tasks.Deterministic` + `SimClock`) | chooses *which* workloads to parallelize |
| scheduling | fair-scheduler contract (`Tasks.Deterministic`, → 03 §6) | policy beyond what's declarable |
| granularity / load-balancing | — | runtime granularity, balancing decisions |
| incidental threading | guarantees safe (fn-level race-freedom) | decides *whether/when* to parallelize |
| fleet/orchestration | conflict-free mechanism (leases by hash, → 11 §6) | drives the fleet |

Rule of thumb: *"race-free, cancellable, provable?"* → Quasi; *"what should
the system decide/schedule?"* → harness.

## See also

→ 18-consolidation-ledger.md (SSOT) · `examples/raced-replicas/`
(the reference app for this layer — service + `task` clauses + `race`/
`parallel` scopes + `provide` doubles) · → 41-scheduling-automation.md
(`sched-repetition-total` extends the same scheduler-termination obligation;
firings run under structured scopes) · → 39-edge-constrained.md
(`@budget(tasks)` guards as degrade pressures) · →
40-multi-tenancy-isolation.md (lifecycle per tenant partition;
`tenant-budget-fit`) · → 03 §3/§6, → 04 §3b, → 10 §5/§9, → 11 §4/§8, → 17 §4
