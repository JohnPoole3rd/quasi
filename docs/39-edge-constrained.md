# Quasi: Edge & Constrained Environments

**Thesis.** Every deployable Quasi artifact must answer: *is this execution
well-declared, startup-bounded, size-bounded, deterministic, and
drift-verifiable — and does reduced functionality still satisfy the contract
under constraint?* The KB has the primitives (runtime tiers R0–R2 → 06 §8,
`@budget` → 11 §4, backends → 06 §1, deterministic doubles → 07 §1) but no
named layer: no artifact declares an execution target with constraint
profiles, `@budget` has no startup/size keys, degradation is per-function
(→ 36-recovery-resilience.md) not per-artifact. This note adds **the `env`
kind, four obligation families, a drift/coverage surface, the CE1–CE4
column** (→ 18-consolidation-ledger.md = SSOT).

**Scope (ledger L7).** Quasi declares & checks constraint profiles; the
harness decides deployment strategy.

## 1. Language surface — the `env` item kind

Clause-only base kind (ledger L3/§10a), slot pattern `attributes → keyword →
name → structure` (→ 10 §2). Keyword `env` is an item keyword, distinct from
the `std.sys.Env` service path. Clause order fixed.

```
[#[...]]  env  Name  :  family
    needs         { services }           # service envelope (→ 03 §3, reused)
    startup       <duration>             # cold-start upper bound
    size          <bytes>                # artifact-size upper bound
    deterministic strong|bounded|advisory
    degrade { mode <guard> => Layer; … } # degradation ladder
```

**Target families** — closed initial set, extensible by convention; each
ships a **compiler-default constraint pack** (compiler-shipped data, not
harness policy; declared overrides become drift-verifiable facts). Runtime
is implicit via the pack, overridable; it references R0–R2 (→ 06 §8).

| family | default startup | default size | determinism | runtime tier |
|---|---|---|---|---|
| `edge` | 100 ms | 1 mb | strong | R0/R1 |
| `embedded` | 50 ms | 256 kb | strong | R0 |
| `wasm` | 100 ms | 1 mb (gz) | strong | R0/R1 |
| `serverless` | 200 ms | 8 mb | bounded | R1 |

The Phase-0 dogfood fixture (§8a) is the standing landing target: its
`edge/` group — 12 packages, tiers 2–4, "constrained-target flavor" — is the
tree these families get declared over.

| clause | composes with |
|---|---|
| `needs` | effects vocabulary `needs/fails/provide` (→ 03 §3, → 10 §4) |
| `startup` | `@budget` time/wall_clock (→ 11 §4); duration literals (→ 10 §3) |
| `size` | `@budget` memory; WASM-size metric (→ 07 §5.6, now *bounded*); build (→ 24-build-graph.md) |
| `deterministic` | deterministic doubles (→ 07 §1); `Tasks.Deterministic` (→ 03 §6) |
| `degrade` | `choose` exhaustiveness (→ 10 §12); `layer`/`provide` (→ 10 §4); totality (→ 04 tier 2) |

**Determinism levels (closed set; mirrors `@budget` checkable/measure
split):** `strong` — same input ⇒ same output, no undeclared
timing/ordering/scheduling dependence, nondeterminism sources (clock, rand)
declared + pinned by doubles; `bounded` — nondeterminism within declared
tolerance (tolerance predicates refine `ensures`); `advisory` — measured
only, not enforced (prototypes).

**Degradation pressure vocabulary:** guards are predicates over the `@budget`
key set (memory, wall_clock, time, allocs, io, tasks, cost) with
size/duration literals, plus service-availability predicates
(`<service>.available/degraded` — new form, composes with effects).
Exhaustiveness per the `choose`/`match` discipline; each arm binds a `layer`
whose `needs` ⊆ `env.needs`.

**Composition invariants:** startup — sum of startup-path `@budget(time)` ≤
`env.startup` (extends the `@budget` nesting invariant fn-pair → artifact);
size — per-module contributions ≤ `env.size`; runtime — R0 degrades via
restart/mode-switch, R1/R2 via layer swap through `provide` (→ 17-hot-reload.md);
determinism — `strong`/`bounded` require a double for every nondeterministic
service in `needs` (→ 07 §1 rule 2); degradation — every arm binds a
conforming layer, every mode carries a contract. **Boundary with error
recovery:** → 36's `degrade` is per-function transient-failure; `env.degrade`
is per-artifact sustained-pressure — env declares the mode ladder, functions
handle transient errors via `fails`/`on_fail`. No collision.

## 2. Obligation families (→ 04 §3b; structural-hash identity → 06 §3)

Four families enter the pipeline (ledger §5, step 2); IDs named by family
(`ob-startup-…`, `ob-size-…`, `ob-det-…`, `ob-degrade-…`), keyed by
structural hash of (statement + dependency set: env text, MIR subgraph,
cited spec, backend/solver version + config). Heavy proofs → async track.

| family | holds you to | check | measure |
|---|---|---|---|
| `startup-boundedness` | cold-start within bound; startup-path `@budget(time)` sum ≤ bound | static estimation of startup-path work | instrumented cold-start under sim services |
| `size-boundedness` | artifact within bound; per-module composition | build-pipeline estimate (backend + opt + strip) | tracked per release (→ 07 §5.6) |
| `determinism-under-constraints` | (a) env-independence: calls within `needs`, no undeclared env reads; (b) time/ordering determinism: sources declared + pinned; (c) tolerance provable at `bounded` | effect-check + double-conformance | seeded replay |
| `degradation-totality` | (a) ladder exhaustiveness; (b) cross-mode contract preservation; (c) mode-transition determinism, no state loss (→ 17 §3); (d) per-mode totality (→ 04 tier 2) | layer-conformance proof | seeded mode-switch exercise |

**Invalidation (→ 06 §3):** editing a startup bound invalidates only that
env's `startup-boundedness`; editing a startup-path fn invalidates citing
obligations; editing a `degrade` layer invalidates citing
`degradation-totality` obligations. Narrow edits re-prove a narrow subgraph.
Discharges enter as existing `obligation-discharge` verdicts; startup/size
measurements reuse `build-artifact` verdicts (→ 06 §2, no schema bump).

## 3. Drift & coverage

Drift family per ledger L6 (`--<area>-delta` = what changed;
`--<area>-drift` = what diverged). Area word: **`constrained`**. Registered
in 06 §6 (ledger §4).

| flag | verb | reports |
|---|---|---|
| `--constrained-delta` | `quasi check` | env-declaration edits; **loosening** (startup 50 ms → 200 ms) = review event, like contract weakening (→ 03 §5) |
| `--constrained-drift` | `quasi check` | declared vs measured: startup vs instrumented cold-start; size vs built artifact; determinism level with open obligations |
| `--env <name>` | `quasi build` | target env; checks that env's size/startup obligations at build time; composes with backend selection (→ 06 §1) |

**Coverage rides debt (ledger L2):** no `--constrained-coverage` flag, no
third verdict kind. `quasi debt` scores `constrained_coverage` (CE-rung
distribution) + named gaps with prices; `--grades` reports the column;
`--next` proposes the cheapest rung (→ 11 §8).

## 4. Machine-readable verdicts (ledger L1)

Generic envelope: `delta_verdict`/`drift_verdict`, payload `{ area, artifact,
entries }` — granularity from the `area` discriminator, not per-area kind
names; rows keep `concern`/`status` for grep-ability. snake_case JSON /
kebab-case prose (L6). Storage/invocation split: store-recorded per
structural hash (→ 06 §2, additive minor bump); invocation via flags
(→ 06 §6). Area store kinds (ledger §6b): `env_verdict` /
`constrained_verdict`. Payloads shaped so a future per-area-triplet outcome
is a mechanical re-wrap.

```json
{
  "kind": "drift_verdict",
  "area": "constrained",
  "artifact": { "name": "EdgeWasm", "hash": "env-77b2…" },
  "entries": [
    { "concern": "startup", "declared": "50 ms", "measured": "62 ms",
      "status": "drift", "code": "QUASI9210" },
    { "concern": "size", "declared": "512 kb", "measured": "498 kb",
      "status": "within" },
    { "concern": "determinism", "declared": "strong",
      "open_obligations": ["ob-det-…"], "status": "drift" }
  ]
}
```

`delta_verdict`: same envelope, per-clause `{clause, from, to, direction}`
rows; loosened bounds carry `"review_event": true`. Coverage rides
`debt_verdict` (L2), never its own kind.

## 5. Completeness ladder — CE1–CE4 (ledger L5: cross-cutting column)

Reported *alongside* the 5-tier ladder (→ 04) on `quasi check --grades` /
`quasi debt` as a tier × dimension column — not a parallel axis, not folded
into the runtime-tier axis (which `env.runtime` references). `CE`
collision-audited (ledger §7). Additive escalation (→ 10 §14).

| rung | name | buys |
|---|---|---|
| **CE1** | declared | `env` exists with a target family |
| **CE2** | bounded | `startup` + `size` declared (checkable) |
| **CE3** | deterministic | level declared + env-independence discharged |
| **CE4** | degradable | `degrade` ladder + degradation-totality discharged |

```
tier1: 62%  tier3: 31%  tier5: 7%  |  constrained: CE1 90%  CE2 60%  CE3 40%  CE4 20%
```

## 6. Diagnostic bands (ledger §3b)

Primary **92xx** (9### constrained-env family); fallback recorded dormant —
ledger re-anchors it (constraints holds 41xx); promotion re-runs the §3
audit. Codes once, never reused; guide card per code (→ 05 §4.1); causal
trace (→ 11 §12).

| sub-band | family | examples |
|---|---|---|
| 920x | env declaration | 9200 missing env for deploy target; 9201 malformed clause; 9202 unknown family |
| 921x | startup budget | 9210 bound violated; 9211 startup-path composition violated |
| 922x | size budget | 9220 bound violated; 9221 size composition violated |
| 923x | determinism | 9230 env-independence violated; 9231 undeclared nondeterminism source; 9232 tolerance unproven |
| 924x | degradation | 9240 ladder non-exhaustive; 9241 mode-contract violated; 9242 transition nondeterministic |

## 7. Worked example — `paginate` on edge-wasm + serverless

```quasi
env EdgeWasm : wasm
    needs         { std.sys.Fs, std.sys.Clock }
    startup       50 ms
    size          512 kb
    deterministic strong
    degrade {
        .Reduced   if memory < 16 mb    => PageApi.Light
        .CacheOnly if wall_clock > 1 s  => PageApi.Cached
        _                               => PageApi.Live   // default arm — exhaustiveness
    }

env EdgeServerless : serverless
    needs         { std.sys.Net, std.sys.Fs }
    startup       200 ms
    size          8 mb
    deterministic bounded
    degrade {
        .CacheOnly if wall_clock > 2 s  => PageApi.Cached
        _                               => PageApi.Live
    }
```

Each `degrade` arm binds a layer satisfying `PageApi` (`Live` full /
`Light` single-page / `Cached` no-FS reads). Obligations: `ob-startup-…`
(≤ 50 ms, static + `SimClock` cold-start), `ob-size-…` (≤ 512 kb, wasm-ld
O3 estimate), `ob-det-…` (env-independence over `{Fs, Clock}`; `strong`
requires `MemFs` + `Clock.Fixed` doubles), `ob-degrade-…` (exhaustiveness,
layer conformance, transition determinism, per-mode totality).

```
$ quasi check --constrained-drift
QUASI9210  drift  startup bound exceeded                     env EdgeWasm
  declared: 50 ms    measured: 64 ms    (instrumented cold-start, wasm-ld O3)
  derivation:
    static init         18 ms   [derived: build pipeline]
    pre-first-response  31 ms   [derived: startup path]
    PageApi.Live ctor   15 ms   [derived: layer init]
    ⚠ total 64 ms > 50 ms bound
  fixes:
    1. raise startup bound to 80 ms  (loosened — review event, QUASI9200)
    2. lazy-load PageApi.Cached      (saves ~12 ms static init)
    3. strip debug symbols           (saves ~8 ms startup)

$ quasi debt
constrained_coverage: CE1 100%  CE2 100%  CE3 100%  CE4 50%
  gap: env EdgeServerless — no `degrade` ladder declared
       cheapest close: add `degrade` clause (~3 obligations, auto-dischargeable)
```

## 8. Phase-0 grounding — fixture, bench gates, dialects

Phase 0 fixed the concrete edge scenarios this layer describes: the dogfood
fixture is the standing landing target (§8a), the bench harness is the
measurement surface (§8b), and the frozen dialect set is the enforcement axis
the `env` clauses compose with (§8c). Boundary throughout: Quasi declares &
checks; the harness measures & orchestrates (ledger L7).

### 8a. Fixture monorepo — where `env` lands

`fixtures/monorepo/` (~102k lines / 788 files, generated by the idempotent
`fixtures/generate.sh`) carries the standing edge target: the `edge/` group —
12 packages, tiers 2–4, the "constrained-target flavor" the fixture README
names. Every package ships the docs/10 §1 skeleton (`package.quasi` manifest +
module tree); `env` declarations land here in Phase 1 as a generator change
that must keep output byte-identical on re-run.

| family (§1) | fixture edge packages (flavor match) |
|---|---|
| `embedded` | iot, sensor, beacon — tiny devices, R0 |
| `edge` | kiosk, fieldkit, depot, mesh, courier — site/field compute, R0/R1 |
| `wasm` | outpost, device — portable payload flavors, R0/R1 |
| `serverless` | tenant, sync — cloud-flavored bounded targets, R1 |

The generator's tier mix (2: totality · 3: contracts + property tests ·
4: model-check seam) is the gradient the CE ladder escalates along —
expectation, not fixture text: the Phase-0 generator emits no `env` clauses
yet, so a tier-2 edge package can stop at CE2 (bounded), tier 3 reaches CE3
(deterministic), tier 4+ carries CE4 (degradable). §7's worked example is
the same shape — `PageApi` layers ↔ `verified/pagination`; the `edge/` group
is where an artifact-level `env` gets declared over it. `quasi check
--grades` against the fixture reports the CE column (§5) once `env`
declarations exist; until then the fixture fixes the *shape* (group, tier
mix, package count) the column is computed over.

### 8b. Bench gates — the measurement surface

§2's `measure` column is harness-side work; `bench/run.sh` is the Phase-0
discipline it rides: wall-clock gates over the fixture, recorded
mechanically (never invented), verdicts computed from the samples.

| bench concept | §2 measure-column instantiation |
|---|---|
| gate workload | `full` (as committed) + `edit` (one deterministic line → `core/ids`) |
| gate value | `< 1 s` check+test on the edit workload — the same "bounded wall-clock" pattern `env.startup` formalizes per artifact |
| measurement mode | `scaffold` (Phase 0: plumbing only, structural verdict) → `full` (Phase 1+: real numbers, performance claims) |
| record | `bench/results/<tag>.tsv` + `.md` + `INDEX.md`; medians over per-sample combined check+test sums |

Extension path (no schema change): the obligation families' seeded-replay and
mode-switch exercises join the same runner as new workloads when Phase 1+
lands real `check`/`test`/`prove` verbs — rerun `bench/run.sh` (optionally
`--strict` in CI) against the same fixture. Phase-0 gate precedent: the
reproof spike's `< 1 s` re-prove gate (`spikes/reproof/`, passed at 56 ms) is
the same measured-bound style; `env.startup`/`env.size` extend it from
"re-prove after an edit" to "artifact cold-start / built size".

### 8c. Dialect constraints — enforcement composition

`env` clauses compose with per-file `#![dialect(...)]` (→ 03 §9; frozen set
`quick` / `contracted` / `proved`, → 44 §4). Dialect picks *how* an
obligation is enforced; `env` picks *what* is enforced at artifact level.
The three axes stay orthogonal — dialect (per-file enforcement) × tier
(per-function completeness, → 04) × CE (per-artifact constraint, §5).

| dialect | determinism floor (§1) | obligation behavior | `degrade` arm binding |
|---|---|---|---|
| `quick` | `advisory` — measured, not enforced | startup/size bounds declared; trap-at-runtime tolerated | any conforming layer; contracts not required |
| `contracted` | `bounded` | env-independence + tolerance obligations enter the 04 §3b pipeline; unproven ⇒ ship-gate failure | layer contract must be discharged |
| `proved` | `strong` | full proof: mode-transition determinism (9242) gets ghost-invariant backing | layer carries invariants + laws |

The fixture's tier gradient is the same dialect gradient in embryo: tier-2
edge packages ship a `quick`-flavor surface (types/effects + totality),
tier-3 adds `contracted`-grade contracts, tier-4+ can escalate to `proved`
with laws. The harness protocol's dialect-escalation probe (T3, T7 — start
`quick`, escalate on contract count, `harness/protocol.md`) is the
syntax-eval counterpart; an `env` declaration on an edge package is the
artifact-level anchor that escalation lands on. No new decision numbers:
these groundings ride D326–D335 (ledger §2b) — the fixture/bench/dialect
surfaces are the Phase-0 instances of decisions already taken.

## 9. Decisions (ledger §2b: D326–D335)

| # | decision | changes if |
|---|---|---|
| **D326** | `env` clause-only base kind; `: family` signature; families `edge\|embedded\|wasm\|serverless` + compiler-shipped default packs | evals prefer manifest-only env config (→ 10 §15 `[targets]`) |
| **D327** | startup/size as **env clauses** (artifact-level); `@budget` composes via extended nesting invariant; per-fn `startup`/`size` keys held as hypothesis | evals need per-function startup declaration |
| **D328** | determinism levels closed set `strong\|bounded\|advisory` | a fourth level needed for ML/inference envs (→ 11 §13) |
| **D329** | pressure vocabulary: `@budget` keys + service-availability predicates; `choose` exhaustiveness | IoT envs need sensor/power terms |
| **D330** | families `startup-boundedness`, `size-boundedness`, `determinism-under-constraints`, `degradation-totality` enter 04 §3b | a fifth family (e.g. power-boundedness) needed |
| **D331** | generic envelope + `{area, artifact, entries}`; store kinds `env_verdict`/`constrained_verdict`; coverage rides debt (L1/L2) | consolidation prefers per-area triplets |
| **D332** | `--constrained-delta`/`--constrained-drift` on `check`; `--env` on `build`; coverage on `debt`/`--grades` | CLI folds area flags into `--area` |
| **D333** | band **92xx** (920x–924x); fallback re-anchored per ledger §3b | 9### allocated elsewhere |
| **D334** | **CE1–CE4** cross-cutting column (L5/§7), collision-audited | "CE" claimed by another scale |
| **D335** | standalone `39-edge-constrained.md` (layer warrants a note over folding into 06 §8/11) | consolidation folds constrained-env elsewhere |

## 10. Language vs harness boundary (ledger L7)

| Compiler — declares & checks | Harness — decides & orchestrates |
|---|---|
| `env` kind + clauses | which environment to deploy to |
| default constraint packs (compiler-shipped) | runtime profile (`quasi run --profile hot`) |
| four obligation families → 04 §3b | sizing/scaling (instance, count) |
| drift flags + `--env` on build | mode-switch cadence (lang declares modes/guards; harness decides when/whether to switch) |
| verdict envelope + store kinds | cold-start optimization strategy |
| CE column on `--grades`/`debt` | default build env (manifest `default_env`, later) |

Rule of thumb: *"well-declared, bounded, deterministic, drift-verifiable?"*
→ Quasi. *"what to deploy and decide?"* → harness.

## See also

→ 18-consolidation-ledger.md (SSOT) · → 40-multi-tenancy-isolation.md (tenant
`provides` resolves inside an `env`'s `needs`; degrade layers satisfy tenant
contracts) · → 41-scheduling-automation.md (shared bounded-delay vocabulary;
serverless + `interval` triggers) · → 42-concurrency-task-model.md
(`@budget(tasks)` guards as degrade pressures) · → 06 §8, → 11 §4, → 07 §1,
→ 36-recovery-resilience.md · → 44-glossary.md (frozen dialect vocabulary) ·
Phase-0 surfaces: `fixtures/monorepo/`, `bench/README.md`,
`harness/protocol.md` (§8)
