# Quasi: Consolidation Ledger (the 50-lens reconciliation)

> **What this is.** The discovery pipeline acknowledged **50 lenses** and held
> every finding until plateau. This ledger is the **single source of truth** for
> the consolidation pass: it locks the contested stances, renumbers every
> decision, allocates every diagnostic band, registers every CLI flag and
> obligation family and verdict kind, fixes the ladder vocabulary, and maps each
> lens to a note. **All new notes (19–42) and all edits to existing notes are
> generated from this ledger.** When a note and this ledger disagree, the ledger
> wins; fix the note.
>
> **How to read.** §1 locks the stances (the decisions *made in this pass*).
> §2 renumbers decisions. §3–§7 are the machine-checked registries (bands,
> flags, obligations, verdicts, ladders). §8–§9 are the note map and the
> fold-lens integration map. §10 lists the pseudocode/manifest additions. §11
> records what is still open. §12 records the phase-0 decision entries
> (synced 2026-12-30).

---

## 0. The consolidation in one paragraph

Quasi had strong *primitives* (services, contracts, `@budget`, the store, the
ladder) but was missing a **unifying named layer** per discipline. The 50-lens
pass supplied that layer: each lens added (a) a declared artifact (a new item
kind, clause, or support form), (b) a named obligation family entering the
04 §3b pipeline with structural-hash identity, (c) a `--<area>-delta` /
`--<area>-drift` pair on `quasi check`, (d) a machine-readable verdict, and
(e) a cross-cutting completeness column on `--grades`. This ledger keeps every
layer **consistent with one canonical form per concept** and pushes all
orchestration/decision-making to the harness (→ 00 "Scope").

---

## 1. Locked stances (decided in this pass — do not re-litigate)

These were contested across lenses; the vote counts and the winning stance are
recorded so the KB can't drift. Each is **locked** unless a §11 open item says
otherwise.

### L1. Verdict-kind stance — **generic envelope** (locked 9-vs-7, then 9-vs-7 with the last four lenses all concurring)

- **Lock:** `delta_verdict` / `drift_verdict` are the **two generic envelope
  kinds** for all drift surfaces. Per-area granularity comes from an `area`
  discriminator + a per-area payload, **not** from per-area kind names.
- **Canonical payload skeleton** (resource bridge, adopted by all): `{ area,
  artifact, entries }`. `area` names the lens ("cache", "tenant", "constrained",
  "schedule", …); `artifact` names the declared item (name + structural hash);
  `entries` carries the area-specific rows, each row keeping its own `kind` /
  `concern` / `change` field for grep-ability.
- **Granularity within the envelope** (scheduling bridge): `entry.kind`
  preserves per-artifact granularity, so one parser reads every area.
- **Storage/invocation split** (reflection bridge, kept as an implementation
  note): *storage* = delta/drift verdicts are store-recorded per structural
  hash (06 §2, schema-versioned); *invocation* = `--<area>-delta` /
  `--<area>-drift` flags on existing verbs (06 §6).
- **Envelope-compatible payload** (refactoring bridge): every area payload is
  shaped so a future per-area-triplet outcome is a **mechanical re-wrap** (only
  the kind wrapper differs). The stance therefore survives either outcome.
- **Dissent recorded:** 7 lenses preferred per-area `*_delta/*_drift/
  *_coverage` triplets (streaming, data, units, query, refactoring, resource,
  plugin). The kind-count-scaling argument won: ~40 areas × 3 ops = 120 kind
  names vs 2 kinds + an area registry, and the drift convention *already*
  discriminates by area at the flag level.

### L2. Coverage stance — **rides the debt machinery** (locked 11-vs-1)

- **Lock:** coverage/completeness is **not** a dedicated `--<area>-coverage`
  flag and **not** a third verdict kind. It rides the existing debt machinery
  (11 §8): `quasi debt` scores it, `quasi check --grades` reports it as a
  column, `quasi check --next` proposes the cheapest rung, and named gaps carry
  prices with an `area` discriminator inside the existing `debt_verdict`.
- **Principled split:** **flags for change detection** (delta/drift), **debt
  machinery for scoring** (coverage). Events get flags; metrics ride debt.
- **Dissent recorded:** refactoring alone wanted a dedicated `--refactor-
  coverage` flag (coverage as an *event*). Preserved as the one exception:
  refactoring keeps a `--refactor-coverage` flag **and** the debt column, via
  the flag-vs-metric split (change-history vs current-surface).

### L3. Item-kind list — **16 base kinds** + support forms + eval-gated

- **16 base kinds** (top-level slot-pattern items): `fn`, `struct`, `enum`,
  `trait`, `type`, `const`, `axiom`, `service`, `test` (the nine existing) +
  **`macro`**, **`policy`**, **`embed`**, **`refactor`**, **`resource`**,
  **`schedule`**, **`env`** (seven new).
- **Support forms** (same skeleton, different name slot; not base kinds):
  `impl`, `layer`, `use` (existing) + **`plugin`**, **`tenant`**, **`boundary`**
  (new).
- **Eval-gated alternatives** (held, not committed — decided by the agent-eval
  harness, → 05 §5): `stream`, `query`, and a lightweight `schedule`-clause-on-
  `fn` (the fold-path alternative to the `schedule` kind).
- **Fold-path recorded:** `resource` can fold into `struct` (a resource is a
  shaped value with a lifecycle); `schedule` can fold into an `fn` clause. Both
  are the low-ceremony on-ramp if evals prefer fewer kinds.

### L4. Canonical `fn` clause order — **zoned** (locked; 12+ claimants reconciled)

Order is part of the canonical form (10 §2). New clauses slot into **zones**;
the relative order of what is present never varies. All clauses optional except
where noted.

```
#[attributes]  pub fn name(params) -> ReturnType
    # ── INTENT ──────────────────────────────  why this exists
    intend { goal / rationale / rejects / anchor }
    # ── PROMISE ─────────────────────────────  what it guarantees
    requires { ... }
    ensures  { ... }
    # ── CONCERN ─────────────────────────────  operational how (all optional)
    schedule { ... }        # when / trigger / how often   (scheduling)
    cache    { ... }        # result reuse: key/fresh/invalidate/cold-start (caching)
    task     { ... }        # concurrency lifecycle: spawn/race/join/timeout (concurrency)
    # ── EFFECT ──────────────────────────────  what it touches
    needs { ... }
    fails { ... }
    # ── RECOVERY ─────────────────────────────  how failure is handled
    on_fail { ... }         # compensation; recover-vocabulary (retry/fallback/
                            #   escalate) folds in here as slots (error-handling)
{ body }
```

- **Contested zones resolved:** `ensures–needs` → the CONCERN zone (`schedule`,
  `cache`, `task` sit between `ensures` and `needs`); `fails–on_fail` → the
  RECOVERY zone (`recover` folds into `on_fail` as slots, not a separate
  clause).
- **Pushed to attributes / dedicated kinds** (not `fn` clauses, to keep the
  clause list lean): `perf` → `#[perf(...)]` attribute or the `bench` surface;
  `safety` → `#[safety(...)]`; `quality` → `#[quality(...)]` + the `quality`
  debt dimension; `domain` → the `policy` kind / `domain` clause on a struct;
  `temporal` → temporal *types* (`Duration`/`Instant`) + a `temporal` contract
  clause; `evolve` → `#[evolve(...)]` / `#[since(...)]` attributes;
  `role` → `#[role(...)]` attribute.

### L5. Ladder reporting model — **tier × dimension** (locked)

- **Lock:** every area's completeness is a **cross-cutting column** reported
  alongside the 5-tier ladder on `quasi check --grades` and `quasi debt` —
  *not* a parallel ladder axis, *not* folded into an existing axis. This is the
  20+-lens precedent, now formalized.
- **Reporting shape:** `tier1: 62%  tier3: 31%  tier5: 7%  |  <dim>: <rung> N%,
  …` — the tier ladder stays the spine; each dimension adds its rung
  distribution as a column.
- **Ladder vocabulary registry** (§7) assigns each dimension a collision-
  audited prefix. **One re-anchor is mandatory:** reflection's rungs were
  `R0–R4`, which collides with the runtime tiers `R0–R2` (06 §8) → reflection
  is re-anchored to **`RL0–RL4`**.

### L6. Naming conventions (locked)

- **Verdict kinds:** JSON `kind` is **snake_case** (`delta_verdict`,
  `cache_verdict`, `debt_verdict`); prose is **kebab-case** ("delta verdict",
  "cache verdict"). One-to-one hyphen↔underscore mapping. (code-gen D170 +
  16-lens consensus.)
- **Drift-family:** `--<area>-delta` = *what changed* (intra-area diff);
  `--<area>-drift` = *what diverged* (cross-artifact / declared-vs-actual).
  Registration in 06 §6 is **mandatory** for every area. (CLI D197.)
- **Diagnostic codes:** `QUASI####`, assigned once and never reused; every code
  documented in its guide card; causal-trace anatomy (11 §12) reused for all.
- **Item-kind growth rule:** one new base kind per lens *only if* no existing
  kind/clause/attribute expresses it; always record a fold-path. (L3.)

### L7. Scope boundary (restated — governs every note)

- **Quasi (compiler) owns:** declares & checks — syntax, types, effects,
  ownership, contracts, totality, obligation families, drift/coverage surfaces,
  verdict kinds, completeness columns, stdlib, the pipeline.
- **Harness owns:** decides & orchestrates — *what* to build, sizing/scale
  *values*, scheduling *when* to act, approval/escalation, autonomy levels,
  tenancy/deployment *strategy*.
- **Rule of thumb:** "is this correct / well-declared / provable?" → Quasi.
  "what should the agent/system do or decide?" → harness.

---

## 2. Decision renumbering (old → new) — collision-free

The existing KB decisions are **D1–D18** (09-open-questions.md); they are
unchanged. All 50 lenses proposed decisions that collided (the fold lenses
especially, briefed independently into overlapping ranges). This pass renumbers
every new decision into **two contiguous, collision-free blocks**:

- **Fold block — D19–D178** (25 extension lenses, 160 decisions). These lenses
  have no standalone note; their content integrates into existing notes or a
  map note (§9), but their decision numbers live here.
- **Standalone block — D179–D355** (25 area lenses, 177 decisions). One block
  per standalone note, in note-number order.

Total new decisions: **337 (D19–D355)**. The old→new map below is the
traceability record; lens reports and earlier coordinator messages that cite
old numbers map through it.

### 2a. Fold block (D19–D178) — logical order

| Lens | Old range | New range | n | Area / thesis |
|---|---|---|---|---|
| simulation-scenarios | D23–D25 | **D19–D21** | 3 | scenarios as a declared, model-checkable surface |
| versioning-evolution | D23–D28 | **D22–D27** | 6 | stability levels, `evolve`/`migrate`, `@since` |
| context-workspace | D29–D33 | **D28–D32** | 5 | `focus` working-set, context drift |
| identity-roles | D29–D32 | **D33–D36** | 4 | agent identity & roles as language constructs |
| constraints-policies | D34–D38 | **D37–D41** | 5 | rule/policy kinds + taxonomy + scoping |
| feedback-reward | D40–D45 | **D42–D47** | 6 | typed feedback, objective axis, `on_feedback` |
| goals-intent | D50–D56 | **D48–D54** | 7 | goal kinds, satisfaction, traceability |
| data-transformation-pipelines | D56–D61 | **D55–D60** | 6 | `pipeline` + `std.flow` + flow shapes |
| domain-modeling-vocabulary | D60–D66 | **D61–D67** | 7 | `domain`/`rel`/term, ubiquitous language |
| temporal-semantics | D64–D70 | **D68–D74** | 7 | `Duration`/`Instant`, temporal contracts |
| performance-optimization | D70–D77 | **D75–D82** | 8 | `perf` clause, cost obligations, `bench` |
| cost-economic-modeling | D76–D82 | **D83–D89** | 7 | `cost_model`, cost units, economic trade-offs |
| data-quality-integrity | D80–D85 | **D90–D95** | 6 | quality dimensions, `quality` clause, Q-rungs |
| type-system-generics | D87–D95 | **D96–D104** | 9 | generics/refinements extension, type drift |
| error-handling-recovery | D92–D96 | **D105–D109** | 5 | error taxonomy, `recover`, error-path slots |
| documentation-guides | D98–D102 | **D110–D114** | 5 | canonical doc surface, guide cards, doc gate |
| observability-telemetry | D102–D108 | **D115–D121** | 7 | telemetry artifacts, metric/span/tape |
| deployment-release | D106–D112 | **D122–D128** | 7 | release engineering, rollback, dry-run |
| accessibility-i18n | D116–D123 | **D129–D136** | 8 | a11y rungs, locale/i18n, `std.a11y` |
| memory-state | D120–D125 | **D137–D142** | 6 | state scope/persistence, state drift |
| communication-protocols | D128–D135 | **D143–D150** | 8 | `protocol` kind, endpoint vocabulary, C-rungs |
| api-interface-design | D132–D137 | **D151–D156** | 6 | API surface, ergonomics, shape-level evolution |
| configuration-profiles | D140–D145 | **D157–D162** | 6 | config artifact, `--profile` unification, cfg-rungs |
| safety-robustness | D148–D154 | **D163–D169** | 7 | `safety` clause, six safety obligations, SF-rungs |
| security-trust | D156–D164 | **D170–D178** | 9 | permissions, trust boundaries, security ladder |

### 2b. Standalone block (D179–D355) — note-number order

| Note | Lens | Old range | New range | n |
|---|---|---|---|---|
| 19 | code-generation-derivation | D164–D170 | **D179–D185** | 7 |
| 20 | testing-test-strategy | D180–D186 | **D186–D192** | 7 |
| 20 | project-scaffolding-lifecycle | D188–D194 | **D193–D199** | 7 |
| 21 | distribution-packaging | D204–D212 | **D200–D208** | 9 |
| 22 | macros-metaprogramming | D220–D226 | **D209–D215** | 7 |
| 23 | cli-tooling-design | D196–D201 | **D216–D221** | 6 |
| 24 | build-toolchain-extensibility | D236–D241 | **D222–D227** | 6 |
| 25 | ffi-interop | D228–D236 | **D228–D236** | 9 |
| 26 | data-modeling-persistence | D244–D250 | **D237–D243** | 7 |
| 27 | event-driven-streaming | D252–D257 | **D244–D249** | 6 |
| 28 | units-numeric-contracts | D260–D266 | **D250–D256** | 7 |
| 29 | governance-audit | D268–D275 | **D257–D264** | 8 |
| 30 | query-data-access | D276–D284 | **D265–D273** | 9 |
| 31 | collaboration-workflows | D285–D290 | **D274–D279** | 6 |
| 32 | embedding-sdk | D292–D298 | **D280–D286** | 7 |
| 33 | refactoring-evolution | D300–D307 | **D287–D294** | 8 |
| 34 | reflection-learning | D308–D314 | **D295–D301** | 7 |
| 35 | resource-lifecycle | D316–D321 | **D302–D307** | 6 |
| 36 | error-recovery-resilience | D324–D329 | **D308–D313** | 6 |
| 37 | plugin-extension | D332–D337 | **D314–D319** | 6 |
| 38 | caching-incremental | D340–D345 | **D320–D325** | 6 |
| 39 | edge-constrained | D348–D357 | **D326–D335** | 10 |
| 40 | multi-tenancy-isolation | D356–D361 | **D336–D341** | 6 |
| 41 | scheduling-automation | D364–D368 | **D342–D346** | 5 |
| 42 | concurrency-task-model | D172–D180 | **D347–D355** | 9 |

**Collisions fixed by this renumbering:** D180 double-claim (concurrency vs
testing) and D356/D357 double-claim (edge vs multi-tenancy) are dissolved —
every lens now owns a disjoint contiguous range. The briefed-range gaps
(e.g. old D171, D187, D195) are no longer meaningful; the two blocks are
dense.

---

## 3. Diagnostic-band registry (D13 SSOT)

One range per family, sub-ranges by topic (05 §4.1). Codes assigned once, never
reused. This registry is the allocation SSOT; 05 §4.1 and 09 D13 reference it.
**Primary** = the active claim; **fallback** = recorded dormantly per the
allocation-registry convention (CLI D201) — a fallback is only promoted if its
primary is taken, and promotion re-runs the collision audit.

### 3a. Existing families (05 §4.1, unchanged)

| Range | Family |
|---|---|
| `QUASI0###` | syntax, formatting, parser |
| `QUASI1###` | types, generics, refinements, newtypes |
| `QUASI2###` | contracts, effects, intent governance |
| `QUASI3###` | ownership, borrowing, cancellation |
| `QUASI4###` | budgets & resource cost (`@budget`) |
| `QUASI5###` | taint & provenance |
| `QUASI6###` | lint, naming, style, cognitive loop |
| `QUASI7###` | toolchain, packages, docs |
| `QUASI8/9###` | reserved (experimental; diagnostics-on-diagnostics) |

### 3b. Allocated sub-bands (by lens) — collisions resolved

| Band | Family / area | Lens | Sub-band example | Fallback (dormant) |
|---|---|---|---|---|
| 11xx | types & generics | type-system | 110x–114x | — |
| 12xx | data pipelines | data-transformation | 120x–125x | — |
| 13xx | units *(fallback only)* | units | — | primary is 18xx |
| 14xx | temporal *(dormant)* | temporal | — | temporal primary is 42xx |
| 15xx | data *(dormant fallback)* | data-quality | 150x–159x | promote only if 36xx taken |
| 16xx | collaboration *(dormant fallback)* | collab | 160x–169x | promote only if 3030s taken |
| 17xx | resource *(dormant fallback)* | resource | 170x–179x | promote only if 402x taken |
| 18xx/19xx | units & precision | units | 180x–199x | — |
| 20xx | obligations/contracts | (existing) | 203x | — |
| 21xx | intent/decision governance | (existing) | 210x–212x | goals: 212x |
| 22xx | effects/services | (existing) | 220x | — |
| 23xx | versioning + simulation | versioning, simulation | 230x–239x | — |
| 24xx | identity & roles | identity | 240x–249x | — |
| 25xx | feedback & reward | feedback | 250x–254x | — |
| 26xx/28xx | embedding & SDK | embedding | 260x–269x, 280x–289x | — |
| 27xx/29xx | structural evolution | refactoring | 270x–273x, 290x–299x | — |
| 3030–3039 | collaboration | collab | 3030x–3039x | — |
| 31xx | query & data access | query | 310x–319x | 406x–409x |
| 32xx | plugin & extension | plugin | 320x–323x | 90xx |
| 33xx | performance | performance | 330x–339x | — |
| 34xx | **derivation & concurrency** | code-gen, concurrency | 340x–343x deriv; **344x–349x concurrency** | — |
| 35xx | build & toolchain | build | 350x–355x | — |
| 36xx | data modeling & persistence | data-modeling | 360x–364x | — |
| 37xx/85xx | macros & metaprogramming | macros | 370x–373x | 85xx |
| 38xx/39xx | FFI & interop | ffi | 380x–389x | — |
| 400x–401x | budgets (base `@budget`) | (existing) | 400x–401x | — |
| 4011–4019 | error recovery | error-recovery | 4011x–4019x | — |
| 402x–404x | resource lifecycle | resource | 402x–404x | — |
| 4050–4059 | streaming | streaming | 4050x–4059x | 51xx, 59xx |
| 406x–409x | query *(fallback)* | query | 406x–409x | primary is 31xx |
| 41xx | constraints & policies | constraints | 410x–419x | — |
| 42xx | temporal semantics | temporal | 420x–429x | — |
| 43xx | cost & economic modeling | cost | 430x–439x | — |
| 44xx/45xx | testing & test strategy | testing | 440x–459x | — |
| 46xx | project scaffolding | scaffolding | 460x–469x | — |
| 47xx/49xx | CLI & tooling *(fallback)* | cli | 470x–479x | primary is 84xx |
| 48xx | distribution & packaging | distribution | 480x–489x | — |
| 50xx | taint & provenance | (existing) | 500x–509x | — |
| 52xx | data pipelines *(fallback)* | data-transformation | 520x–529x | primary is 12xx |
| 53xx | data quality | data-quality | 530x–539x | — |
| 54xx–58xx | security & trust | security | 540x–589x | — |
| 60xx | governance & audit | governance | 602x–605x | — |
| 61xx | domain modeling & lint | domain | 610x–619x | — |
| 62xx/72xx | context & workspace | context | 620x–629x | 72xx |
| 64xx/65xx | memory & state | memory-state | 640x–659x | — |
| 66xx | accessibility & i18n | accessibility | 660x–669x | 75xx (a11y toolchain) |
| 67xx | communication & protocols | comm | 670x–679x | — |
| 68xx/69xx | API & interface design | api | 680x–699x | — |
| 70xx | documentation & guides | docs | 700x–709x | — |
| 71xx | *(open — reserved for code-gen if 34xx fills)* | — | — | — |
| 73xx | *(open — reserved)* | — | — | — |
| 74xx | deployment & release | deployment | 740x–749x | — |
| 75xx | accessibility toolchain | accessibility | 750x–759x | — |
| 76xx | reflection & learning | reflection | 760x–769x | 4020x–4049x (dormant) |
| 77xx | safety & robustness | safety | 770x–775x | — |
| 78xx | configuration & profiles | config | 780x–785x | 79xx |
| 80xx–83xx | observability & telemetry | observability | 800x–839x | — |
| 84xx + 86xx–89xx | CLI & tooling | cli | 840x–899x | 47xx/49xx |
| 90xx | plugin *(dormant fallback)* | plugin | 900x–909x | primary is 32xx |
| 91xx | caching & incremental | cache | 910x–913x | 402x–404x **(re-anchor — 40xx crowded)** |
| 92xx | edge & constrained | edge | 920x–924x | 41xx **(re-anchor — constraints holds 41xx)** |
| 93xx | multi-tenancy & isolation | multi-tenancy | 930x–933x | 3040x–3049x / 54xx–58xx |
| 94xx | scheduling & automation | scheduling | 940x–945x | 425x / 14xx **(re-anchor — temporal holds)** |

**Collision resolutions recorded:**
- **12xx** (dataflow vs domain): dataflow keeps 12xx; domain moves to 61xx
  (which it already claims). Domain's 12xx/26xx claims become dormant.
- **24xx** (identity vs constraints): identity keeps 24xx; constraints moves to
  41xx (which it already claims). Constraints' 24xx claim becomes dormant.
- **34xx** (code-gen vs concurrency): **sub-band split** — 340x–343x
  derivation/code-gen, 344x–349x concurrency/task-model. Same band, distinct
  sub-bands (the sub-band-per-family convention).
- **66xx/67xx** (a11y vs comm): a11y keeps 66xx (+75xx toolchain); comm takes
  67xx. Split, no re-anchor.
- **77xx** (config vs safety): safety keeps 77xx (770x–775x); config moves to
  78xx (780x–785x). Config's 79xx becomes a dormant secondary.
- **Dormant-fallback overlaps** (data 15xx / collab 16xx / resource 17xx): split
  cleanly to 15xx / 16xx / 17xx — all open, none promoted.
- **Cache fallback 402x–404x** overlaps resource primary → **re-anchor** (40xx
  is crowded); cache's 91xx primary stands.
- **Edge fallback 41xx** overlaps constraints primary → **re-anchor**; edge's
  92xx primary stands.
- **Scheduling fallback 14xx/425x** overlaps temporal → **re-anchor**;
  scheduling's 94xx primary stands.

---

## 4. CLI flag registry (06 §6 additions)

Every `--<area>-delta` / `--<area>-drift` plus area-specific flags, registered
in the 06 §6 canonical registry (SSOT). **Fix recorded:** `--contract-delta` is
referenced in 03 §5 / 05 §4 but was absent from 06 §6 — it is added here.

### 4a. Drift-family flags on `quasi check` (L6 convention)

| Flag pair | Area | Lens |
|---|---|---|
| `--contract-delta` | contracts (existing, **now registered**) | — |
| `--intent-drift` | intent (existing) | — |
| `--cache-delta` / `--cache-drift` | caching | cache |
| `--tenant-delta` / `--tenant-drift` | multi-tenancy | multi-tenancy |
| `--constrained-delta` / `--constrained-drift` | edge/constrained | edge |
| `--schedule-delta` / `--schedule-drift` | scheduling | scheduling |
| `--type-delta` / `--type-coverage` | types | type-system |
| `--api-delta` / `--api-coverage` | API surface | api |
| `--comm-delta` / `--comm-coverage` | protocols | comm |
| `--config-delta` | configuration | config |
| `--policy-delta` / `--policy-coverage` | constraints/policies | constraints |
| `--context-delta` | context/workspace | context |
| `--cost-delta` / `--econ-delta` | cost/economics | cost |
| `--quality-delta` | data quality | data-quality |
| `--flow-delta` | data pipelines | dataflow |
| `--domain-delta` / `--domain-coverage` | domain modeling | domain |
| `--timing-drift` / `--timing-coverage` | temporal | temporal |
| `--perf-delta` / `--performance-drift` | performance | performance |
| `--error-delta` / `--error-coverage` | error handling | error-handling |
| `--feedback-delta` | feedback | feedback |
| `--goal-delta` / `--goal-coverage` | goals | goals |
| `--identity-delta` | identity/roles | identity |
| `--state-drift` / `--memory-delta` | memory/state | memory-state |
| `--telemetry-delta` | observability | observability |
| `--release-delta` / `--release-coverage` | deployment/release | deployment |
| `--doc-delta` | documentation | docs |
| `--a11y-delta` / `--i18n-delta` / `--locale-delta` | accessibility/i18n | accessibility |
| `--safety-delta` | safety | safety |
| `--security-delta` / `--security-coverage` | security | security |
| `--scenario-delta` / `--scenario-coverage` | simulation | simulation |
| `--evolution-delta` / `--evolution-coverage` | versioning | versioning |
| `--schema-delta` / `--schema-drift` | data persistence | data-modeling |
| `--stream-delta` / `--stream-drift` | streaming | streaming |
| `--numeric-delta` / `--numeric-drift` | units | units |
| `--governance-delta` / `--governance-drift` | governance | governance |
| `--query-delta` / `--query-drift` / `--query-coverage` | query | query |
| `--collab-delta` / `--collab-drift` | collaboration | collab |
| `--embed-delta` / `--embed-drift` / `--embed-coverage` | embedding | embedding |
| `--refactor-delta` / `--refactor-drift` / `--refactor-coverage` | refactoring | refactoring |
| `--reflect-delta` / `--reflect-drift` / `--reflect-coverage` | reflection | reflection |
| `--resource-delta` / `--resource-drift` / `--resource-coverage` | resource | resource |
| `--recovery-delta` / `--recovery-drift` / `--recovery-coverage` | error recovery | error-recovery |
| `--plugin-delta` / `--plugin-drift` / `--plugin-coverage` | plugin | plugin |
| `--macro-delta` | macros | macros |
| `--ffi-delta` | FFI | ffi |
| `--build-delta` / `--build-drift` | build | build |
| `--test-delta` / `--test-drift` | testing | testing |
| `--test-delta` / `--test-drift` | testing | testing |
| `--project-delta` | scaffolding | scaffolding |
| `--package-delta` | distribution | distribution |
| `--cli-delta` | CLI/tooling | cli |
| `--version-impact` | versioning (existing) | — |

### 4b. Area-specific non-drift flags

| Flag | Verb | Area | Lens |
|---|---|---|---|
| `--env <name>` | `build` | constrained env target | edge |
| `--profile` | `run`/`build` | profiles (unified vocabulary) | config |
| `--sandbox <profile>` | `run` | permissions (existing) | security |
| `--interleavings` / `--shrink-interleavings` | `verify`/`test` | concurrency | concurrency |
| `--tasks` | `check` | concurrency task model | concurrency |
| `--examples` | `check`/`test` | test/data | testing |
| `--derive` / `--derives` | `check` | derivation | code-gen |
| `--policies` | `check`/`lint` | policies | constraints |
| `--audit` / `--audits` / `--approve` | `log`/`review` | governance | governance |
| `--handoffs` | `log` | collaboration | collab |
| `--emit` | `build`/`docs` | docs/deployment | docs, deployment |
| `--fuzz` / `--seed` / `--seeds` / `--replay` | `verify`/`test` | simulation/safety | simulation, safety |
| `--dry-run` / `--rollback` / `--compare` | `build`/`run` | deployment | deployment |
| `--locale` / `--a11y` | `check`/`docs` | a11y/i18n | accessibility |
| `--offline` | `pkg`/`build` | distribution/build | distribution, build |

**Registry rule:** a docs-as-data CI cross-check (06 §6) fails the build when a
note, signature file, or guide card drifts from this registry. Every flag above
must appear in 06 §6 and in `quasi map --sig`.

---

## 5. Obligation-family registry (04 §3b additions)

New named obligation families entering the 04 §3b pipeline, each with
structural-hash identity (P0-1) in the 06 §3 invalidation graph. Heavy proofs
dispatch to the async track. Grouped by area; the pipeline step is noted.

| Obligation family | Area | Lens | Step |
|---|---|---|---|
| `derive-contract` / `derive-composition` | derivation | code-gen | 2 |
| `suite-composition` / `coverage-gap` | testing | testing | 2 |
| `structure` (manifest/schema) | scaffolding | scaffolding | 2 |
| `dist-artifact` / `provenance` | distribution | distribution | 2 |
| `macro-hygiene` / `macro-expansion` | macros | macros | 2 |
| `build-graph` / `build-repro` | build | build | 2 |
| `ffi-contract` / `ffi-boundary` | FFI | ffi | 2 |
| `schema-preservation` / `migration-plan` | data persistence | data-modeling | 2 |
| `data-quality-dimension` | data quality | data-quality | 2 |
| `flow-shape` / `flow-scoping` | data pipelines | dataflow | 2 |
| `delivery-semantics` (at-least-once etc.) | streaming | streaming | 2 |
| `stream-obligation` | streaming | streaming | 2 |
| `unit-preservation` / `precision-fit` | units | units | 2 |
| `policy-conformance` / `policy-precedence` | governance/constraints | governance, constraints | 2 |
| `query-shape-preservation` / `query-access` | query | query | 2 |
| `branch-consistency` / `collab-handoff` | collaboration | collab | 2 |
| `embed-contract` / `embed-compat` | embedding | embedding | 2 |
| `structural-equivalence` | refactoring | refactoring | 2 |
| `reflection-trace` / `heuristic-update` | reflection | reflection | 2 |
| `resource-acquire` / `resource-release` / `quota-fit` | resource | resource | 2 |
| `recovery-totality` / `degrade-bounded` | error recovery | error-recovery | 2 |
| `error-taxonomy` / `error-path-contract` | error handling | error-handling | 2 |
| `plugin-seam-conformance` | plugin | plugin | 2 |
| `cache-correctness` / `invalidation-completeness` / `staleness-boundedness` / `cold-start-totality` | caching | cache | **2b** |
| `startup-boundedness` / `size-boundedness` / `determinism-under-constraints` / `degradation-totality` | edge/constrained | edge | 2 |
| `tenant-segregation` / `tenant-leakage` / `tenant-totality` (+`tenant-budget-fit`) / `tenant-boundary-conformance` | multi-tenancy | multi-tenancy | 2 |
| `sched-trigger-complete` / `sched-delay-bounded` / `sched-repetition-total` / `sched-no-conflict` | scheduling | scheduling | 2 |
| `Conc.RaceFreedom` / `Conc.NoBlockingWhileHolding` / `Conc.SchedulerTermination` | concurrency | concurrency | 2 |
| `cost-obligation` (5 families) | cost/performance | cost, performance | 2 |
| `safety-obligation` (6 families) | safety | safety | 2 |
| `security-obligation` / `trust-boundary` | security | security | 2 |
| `temporal-contract` / `temporal-determinism` | temporal | temporal | 2 |
| `domain-rel-card` / `domain-ubiquitous` | domain | domain | 2 |
| `feedback-freshness` / `objective-gating` | feedback | feedback | 2 |
| `goal-satisfaction` / `goal-traceability` | goals | goals | 2 |
| `identity-capability` / `role-scope` | identity | identity | 2 |
| `state-scope` / `state-persistence` | memory/state | memory-state | 2 |
| `observability-coverage` / `telemetry-determinism` | observability | observability | 2 |
| `release-gate` / `rollback-safety` | deployment | deployment | 2 |
| `a11y-conformance` / `i18n-completeness` | accessibility | accessibility | 2 |
| `api-shape-evolution` / `api-discoverability` | api | api | 2 |
| `config-schema` / `config-profile-conformance` | config | config | 2 |
| `doc-gate` / `guide-card` | docs | docs | 2 |
| `context-focus` / `context-drift` | context | context | 2 |
| `scenario-model-check` | simulation | simulation | 2 |
| `version-stability` / `evolution-drift` | versioning | versioning | 2 |
| `protocol-conformance` / `endpoint-shape` | comm | comm | 2 |

**Naming rule:** obligation IDs are named by family (`ob-<family>-…`), keyed by
structural hash of (obligation statement + dependency set: MIR subgraph, cited
spec, declaration hashes, solver/toolchain version + config).

---

## 6. Verdict-kind registry (06 §2 / 05 §4.2 additions)

### 6a. The two generic envelope kinds (L1)

- **`delta_verdict`** — what changed (intra-area diff). Payload `{ area,
  artifact, entries }`.
- **`drift_verdict`** — what diverged (declared-vs-actual / cross-artifact).
  Payload `{ area, artifact, entries }`.

### 6b. Store verdict kinds (additive; minor schema bump per 06 §2)

Existing: type-check, effect-check, ownership, obligation-discharge,
proof-goal, test-result, model-check, build-artifact, debt. **New:**

| Verdict kind | Area | Lens |
|---|---|---|
| `cache_verdict` | caching (hit/miss/stale/invalidated; generalizes VER-7) | cache |
| `config_verdict` | configuration | config |
| `cost_verdict` | cost | cost |
| `perf_verdict` / `perf-measure` | performance | performance |
| `safety_verdict` | safety | safety |
| `security_verdict` | security | security |
| `structure_verdict` | scaffolding | scaffolding |
| `macro_expansion` | macros | macros |
| `concurrency_check` | concurrency | concurrency |
| `query_verdict` / `query_delta` / `query_drift` | query | query |
| `plugin_delta_verdict` / `plugin_drift_verdict` | plugin | plugin |
| `tenant_verdict` | multi-tenancy | multi-tenancy |
| `env_verdict` | edge/constrained | edge |
| `schedule_verdict` | scheduling | scheduling |
| `schema_verdict` | data persistence | data-modeling |
| `stream_verdict` | streaming | streaming |
| `unit_verdict` | units | units |
| `governance_verdict` / `audit_verdict` | governance | governance |
| `quality_verdict` | data quality | data-quality |
| `domain_verdict` | domain | domain |
| `temporal_verdict` | temporal | temporal |
| `feedback_verdict` / `signal_verdict` | feedback | feedback |
| `goal_verdict` | goals | goals |
| `identity_verdict` / `role_verdict` | identity | identity |
| `state_verdict` | memory/state | memory-state |
| `observability_verdict` / `telemetry_verdict` | observability | observability |
| `release_verdict` | deployment | deployment |
| `a11y_verdict` / `i18n_verdict` | accessibility | accessibility |
| `api_verdict` | api | api |
| `comm_verdict` / `protocol_verdict` | comm | comm |
| `doc_verdict` / `guide_verdict` | docs | docs |
| `context_verdict` / `workspace_verdict` | context | context |
| `scenario_verdict` | simulation | simulation |
| `evolution_verdict` | versioning | versioning |
| `resource_verdict` / `quota_verdict` | resource | resource |
| `recovery_verdict` / `degrade_verdict` | error recovery | error-recovery |
| `error_verdict` | error handling | error-handling |
| `embed_verdict` / `sdk_verdict` | embedding | embedding |
| `refactor_verdict` / `structural_equivalence` | refactoring | refactoring |
| `reflection_verdict` / `heuristic_verdict` | reflection | reflection |
| `build_verdict` / `graph_verdict` | build | build |
| `ffi_verdict` / `interop_verdict` | FFI | ffi |
| `derive_verdict` | derivation | code-gen |
| `distribution_verdict` / `package_verdict` | distribution | distribution |
| `cli_verdict` | CLI | cli |
| `constrained_verdict` | edge (envelope area) | edge |

**Rule:** every new verdict kind is an **additive** schema change (minor
version bump, no migration; 06 §2). Coverage never becomes a verdict kind (L2) —
it rides `debt_verdict` with an `area` discriminator.

---

## 7. Ladder / column vocabulary registry (L5)

Each area's completeness column, reported on `quasi check --grades` + `quasi
debt` as a tier × dimension column (L5). Prefixes collision-audited against the
runtime tiers `R0–R2` (06 §8), the verification tiers 1–5, and each other.

| Prefix | Dimension | Lens | Rungs | Collision audit |
|---|---|---|---|---|
| `CH0–CH4` | cache completeness | cache | recompute → declared → invalidation-complete → staleness-bounded → cache-proved | `CH` unused ✓ |
| `CE1–CE4` | constrained-env completeness | edge | declared → bounded → deterministic → degradable | `CE` unused ✓ |
| `TI1–TI4` | tenant isolation | multi-tenancy | declared → segregated → contracted → proved | `TI` unused ✓ (fallback `MT1–MT4`) |
| `SC1–SC4` | scheduling completeness | scheduling | declared → triggered → bounded → conflict-free-and-drift-checked | `SC` unused ✓ |
| `SE1–SE4` | structural evolution | refactoring | — | `SE` unused ✓ |
| `PL1–PL5` | plugin maturity | plugin | — | `PL` unused ✓ |
| `RL0–RL4` | reflection depth | reflection | **re-anchored from `R0–R4`** (collides with runtime `R0–R2`) | `RL` unused ✓ |
| `RC0–RC4` | recovery completeness | error-recovery | — | `RC` unused ✓ |
| `P1–P4` | performance rungs | performance | — | `P` unused ✓ |
| `Q1–Q5` | data quality | data-quality | — | `Q` unused ✓ |
| `API1–API5` | API surface | api | — | `API` 3-char ✓ |
| `C1–C5` | communication/protocol | comm | — | `C` single-char — **audit vs `cache` CH?** distinct prefix ✓ |
| `cfg1–cfg5` | configuration | config | — | lowercase `cfg` ✓ |
| `SF1–SF5` | safety | safety | — | `SF` unused ✓ |
| `SEC1–SEC5` | security | security | — | `SEC` unused ✓ |
| `GOV1–GOV5` | governance | governance | — | `GOV` unused ✓ |
| `QRY1–QRY5` | query | query | — | `QRY` unused ✓ |
| `STR1–STR5` | streaming | streaming | — | `STR` unused ✓ |
| `DATA1–DATA5` | data persistence | data-modeling | — | `DATA` unused ✓ |
| `RES1–RES5` | resource lifecycle | resource | — | `RES` unused ✓ |
| `EMB1–EMB5` | embedding | embedding | — | `EMB` unused ✓ |
| `COL1–COL5` | collaboration | collab | — | `COL` unused ✓ |
| `CONC1–CONC5` | concurrency completeness | concurrency | — | `CONC` unused ✓ |
| `TEM1–TEM5` | temporal | temporal | — | `TEM` unused ✓ |
| `DOM1–DOM5` | domain modeling | domain | — | `DOM` unused ✓ |
| `OBS1–OBS5` | observability | observability | — | `OBS` unused ✓ |
| `A11Y1–A11Y5` | accessibility | accessibility | — | `A11Y` unused ✓ |
| `REL1–REL5` | release engineering | deployment | — | `REL` unused ✓ |
| `DOC1–DOC5` | documentation | docs | — | `DOC` unused ✓ |
| `VER-EVOL1–5` | versioning/evolution | versioning | — | folds into SE? **audit** |
| `DRV1–DRV4` | derivation completeness | code-gen | — | `DRV` unused ✓ (audit vs `DOM`/`DATA`/`DIST` ✓) |
| `TEST1–TEST4` | test completeness | testing | — | `TEST` unused ✓ (audit vs `TEM` ✓) |
| `PRJ1–PRJ4` | project/scaffolding completeness | scaffolding | — | `PRJ` unused ✓ (audit vs `P` ✓) |
| `DIST1–DIST4` | distribution completeness | distribution | — | `DIST` unused ✓ |
| `MAC1–MAC4` | macro completeness | macros | — | `MAC` unused ✓ |
| `CLI1–CLI5` | tool-surface completeness | cli | — | `CLI` unused ✓ |
| `BLD0–BLD4` | build-graph completeness | build | — | `BLD` unused ✓ |
| `NUM1–NUM5` | numeric/units completeness | units | — | `NUM` unused ✓ (audit vs `TEM`/`DOM` ✓) |
| `DRV1–DRV4` | derivation completeness | code-gen | — | `DRV` unused ✓ (audit vs `DOM`/`DATA`/`DIST` ✓) |
| `TEST1–TEST4` | test completeness | testing | — | `TEST` unused ✓ (audit vs `TEM` ✓) |
| `PRJ1–PRJ4` | project/scaffolding completeness | scaffolding | — | `PRJ` unused ✓ (audit vs `P` ✓) |
| `DIST1–DIST4` | distribution completeness | distribution | — | `DIST` unused ✓ |
| `MAC1–MAC4` | macro completeness | macros | — | `MAC` unused ✓ |
| `CLI1–CLI5` | tool-surface completeness | cli | — | `CLI` unused ✓ |
| `BLD0–BLD4` | build-graph completeness | build | — | `BLD` unused ✓ |
| `NUM1–NUM5` | numeric/units completeness | units | — | `NUM` unused ✓ (audit vs `TEM`/`DOM` ✓) |

**Mandatory re-anchor:** reflection `R0–R4` → **`RL0–RL4`** (the one collision
the discovery pass caught: reflection claimed to avoid the runtime-tier
collision but its prefix overlapped). All other prefixes audited collision-free
against `R0–R2`, `SE/PL/CH/CE/TI/SC/RC` (+ the drafting-pass claims
`DRV/TEST/PRJ/DIST/MAC/CLI/BLD/NUM`), and the eval-corpus `T1–T8` task ids
(05 §5.2).

**Versioning note:** versioning's ladder folds into `SE` (structural evolution)
or stands as `VER-EVOL`; the ledger records it as **folding into SE1–SE4** to
avoid a near-duplicate column (versioning and refactoring are both "evolution"
dimensions; 33-structural-evolution carries both).

---

## 8. Note map (lens → note)

**24 standalone notes (19–42), plus a phase-0 extension (43–51).**
Notes 00–18 exist; 18 is this ledger.

| # | Note file | Lens(es) |
|---|---|---|
| 19 | `19-derivation-pipeline.md` | code-generation-derivation |
| 20 | `20-test-and-lifecycle.md` | testing-test-strategy + project-scaffolding-lifecycle |
| 21 | `21-distribution-registry.md` | distribution-packaging (+ deployment-release fold) |
| 22 | `22-macro-system.md` | macros-metaprogramming |
| 23 | `23-cli-tooling-registry.md` | cli-tooling-design |
| 24 | `24-build-graph.md` | build-toolchain-extensibility |
| 25 | `25-ffi-interop.md` | ffi-interop |
| 26 | `26-data-persistence.md` | data-modeling-persistence (+ data-quality, dataflow folds) |
| 27 | `27-event-streaming.md` | event-driven-streaming |
| 28 | `28-units-precision.md` | units-numeric-contracts |
| 29 | `29-governance-audit.md` | governance-audit |
| 30 | `30-query-access.md` | query-data-access |
| 31 | `31-collaboration.md` | collaboration-workflows |
| 32 | `32-embedding-sdk.md` | embedding-sdk |
| 33 | `33-structural-evolution.md` | refactoring-evolution (+ versioning-evolution fold) |
| 34 | `34-reflection-learning.md` | reflection-learning |
| 35 | `35-resource-lifecycle.md` | resource-lifecycle |
| 36 | `36-recovery-resilience.md` | error-recovery-resilience (+ error-handling fold) |
| 37 | `37-plugin-architecture.md` | plugin-extension |
| 38 | `38-cache-incremental.md` | caching-incremental |
| 39 | `39-edge-constrained.md` | edge-constrained |
| 40 | `40-multi-tenancy-isolation.md` | multi-tenancy-isolation |
| 41 | `41-scheduling-automation.md` | scheduling-automation |
| 42 | `42-concurrency-task-model.md` | concurrency-task-model |

**Phase-0 extension (43–51)** — notes added by the phase-0 lanes (spec
freeze + deliverable vocabulary); not lens-derived, but they ride the same
registries above (bands §3, flags §4a, families §5, verdicts §6b, ladders
§7):

| # | Note file | Area |
|---|---|---|
| 43 | `43-threat-model.md` | threat-model (trusted/proved/tested per stage, assumptions A1–A9) |
| 44 | `44-glossary.md` | phase-0 frozen vocabulary (one spelling per concept) |
| 45 | `45-deprecation-policy.md` | deprecation-policy (contract-derived bumps, lifecycle) |
| 46 | `46-testing-strategy.md` | testing-strategy (phase-0: unit/property/corpus/harness/bench) |
| 47 | `47-preview-phase1.md` | phase-1 handoff preview (what phase 1 consumes + must prove) |
| 48 | `48-diagnostics.md` | diagnostics surface (QUASI#### scheme, causal anatomy) |
| 49 | `49-naming-conventions.md` | naming conventions (casing & wording rules) |
| 50 | `50-quickref.md` | quick reference (one-page phase-0 cheat sheet) |
| 51 | `51-corpus-guide.md` | Layer-S corpus guide (MANIFEST verdicts, adding contracts) |

**Note-number collisions resolved:** the old "20-test-strategy vs
20-lifecycle" collision is dissolved by merging testing + scaffolding into
`20-test-and-lifecycle.md`. Concurrency, which the discovery pass left without
a slot, gets `42-concurrency-task-model.md` (the map extends 19–41 → 19–42).

---

## 9. Fold-lens integration map (25 lenses → existing notes / map notes)

These lenses have **no standalone note**; their decisions live in the fold block
(§2a) and their content integrates as follows. Each row: lens → target(s).

| Lens | Integrate into |
|---|---|
| simulation-scenarios | 04 tier 4 (scenario model-check) + 05 §5 (sim probes) + 12 |
| versioning-evolution | **33-structural-evolution** (fold) + 11 §2 (contract-derived versioning) + 07 §3 |
| context-workspace | 03 (context layer) + 11 (new idea) + 12 |
| identity-roles | 03 (identity/roles) + 11 + 12 |
| constraints-policies | 03 + 10 (`policy` kind) + **29-governance-audit** |
| feedback-reward | 07 §2 (`std.feedback`) + 11 (new idea) |
| goals-intent | 10 §11/§12 (`intend`/`decompose`, extends) + 03 |
| data-transformation-pipelines | **26-data-persistence** (fold: `pipeline`/`std.flow`) |
| domain-modeling-vocabulary | 03 + 10 (`domain` clause) + 12 (glossary) |
| temporal-semantics | 03 + 10 (`Duration`/`Instant` types) + 12 |
| performance-optimization | 06 §7 (perf posture) + 07 §2 (`std.perf.*`) + 11 |
| cost-economic-modeling | 11 §4 (`@budget` cost) + 07 §2 (`std.cost`) |
| data-quality-integrity | **26-data-persistence** (fold: `quality` dimension) |
| type-system-generics | 03 §2 (type system) + 10 §3 (types) |
| error-handling-recovery | **36-recovery-resilience** (fold: `recover` vocabulary) |
| documentation-guides | 05 §7 (onboarding artifacts) + 07 §4 (ecosystem artifacts) |
| observability-telemetry | 07 §2 (`std.log`/metrics) + 06 (store/verdicts) |
| deployment-release | **21-distribution-registry** (fold: release engineering) + 08 |
| accessibility-i18n | 03 + 10 §3 (text/i18n) + 07 §2 (`std.a11y`) + 12 |
| memory-state | 03 §4 (ownership/memory) + 11 (state lifecycle) + 12 |
| communication-protocols | 07 §2 (`std.comm.*`) + 03 §3 (effects) |
| api-interface-design | 03 §3/§5 (effects/contracts) + 10 |
| configuration-profiles | 10 §15 (manifest `[profiles]`) + 06 §6 |
| safety-robustness | 04 (ladder cross-cut) + 06 + 12 |
| security-trust | 04 (threat model) + 06 (permissions) + 12 |

---

## 10. Pseudocode & manifest additions (10)

### 10a. New base kinds (10 §2) — slot pattern, `attributes → keyword → name → structure`

`macro`, `policy`, `embed`, `refactor`, `resource`, `schedule`, `env`. Each
follows the slot pattern; each gets a worked example in 10 §2 and a glossary
entry (12). Support forms `plugin`, `tenant`, `boundary` join `impl`/`layer`/
`use`.

### 10b. New `fn` clauses (10 §2, per L4 zone order)

`schedule`, `cache`, `task` (CONCERN zone). `recover` folds into `on_fail`
(RECOVERY zone). Attributes: `#[perf]`, `#[safety]`, `#[quality]`, `#[evolve]`,
`#[since]`, `#[role]`.

### 10c. New manifest sections (10 §15, `package.quasi` / `workspace.quasi`)

`[ffi]`, `[targets]`, `[extensions]`, `[project]`, `[registries]`,
`[template]`, `[storage]`, `[access]`, `[embed]`, `[profiles]`. Plus
`quasi.lock` (pinned dependency + toolchain + schema versions) for
reproducible builds (24-build-graph).

### 10d. New stdlib surfaces (07)

`std.flow`, `std.feedback`, `std.perf.*`, `std.cost`, `std.quality`,
`std.comm.*`, `std.a11y`, `std.build.*`, `std.store.*`, `std.units`,
`std.stream`, `std.schedule`, `std.tenant`, `std.env`. Each with a deterministic
double (07 §1 rule 2).

### 10e. New temporal types (10 §3)

`Duration` (literal grammar `5min`, `1h30min` — already present) and `Instant`
(new); temporal contract clause; `SimClock` composition (07 §1).

---

## 11. Open items / residual conflicts (carry forward)

1. **File extension** (D1 residual): **RESOLVED — `.quasi` locked** (john,
   2026-12-30). Collision sweep run beforehand: `.qs` collides with **Q#**
   (Microsoft QDK — `.qs`/`.qsc` program files, VS Code QDK); `.qua` collides
   with **Quaver** beatmaps, **Avira** quarantine files, and **QuArK** maps;
   `.quasi` has no known collision. Local workspace clean. D1 + 09 updated;
   00/10 already use `.quasi` consistently — no further note changes needed.
2. **Eval-gated kinds** (L3): `stream`, `query`, `schedule`-clause-on-`fn` are
   held, not committed. Decided by the agent-eval harness (05 §5), not taste.
3. **Fold-path viability** (L3): `resource`→`struct` and `schedule`→`fn`-clause
   fold-paths are recorded; evals decide whether the base kind or the fold-path
   ships.
4. **Dormant fallback promotions:** any promoted fallback (e.g. plugin 90xx,
   reflection 4020x–4049x, cli 47xx/49xx) must re-run the §3 collision audit
   before use.
5. **Governance model** (D8 residual): **RESOLVED — single-owner (john) for
   now** (john, 2026-12-30). Foundation/community question (Rattle handoff as
   the model) revisitable later; nothing blocks on it.
6. **`--refactor-coverage` exception** (L2): refactoring's dedicated coverage
   flag is the single dissent; if consolidation ever unifies coverage onto debt
   only, this flag retires to a debt column.
7. **Concurrency ladder prefix** `CONC1–CONC5` (§7) vs folding concurrency into
   an existing axis — the ledger records it as its own column (42); revisit if
   `--grades` columns crowd.

---

## 12. Phase-0 decision entries (synced 2026-12-30)

Phase 0 (spec & syntax freeze, → 08-roadmap.md) produced decisions that must
live in this SSOT. They **extend** the locked stances (§1) and the registries
(§3–§7); the gate-decision ledger under `decisions/` mirrors these entries.
Where a gate is measured by a still-running lane, the ledger records the gate
**structure and recording points** now; the measured verdict lands in
`decisions/` + `PHASE0-REPORT.md`, never silently.

### 12a. Syntax freeze — iteration decisions (landed)

The syntax-eval harness (`harness/protocol.md`, `harness/run.sh`) has recorded
**4 iterations** covering all three decision kinds (≥ 3 required, → 09 D9).
Decisions are computed mechanically from the protocol §5 thresholds — never
hand-edited (`harness/results/INDEX.md`):

| Iter | Candidate form | Decision | Stance impact |
|---|---|---|---|
| 01 | named-binding (3+ params bind by name, QUASI0010) | **ACCEPT** | ships as canonical (confirms D12 named-vs-infix split) |
| 02 | `intend { goal / rationale / rejects / anchor }` | **WARN-NORMALIZE** | ships; T2/T6 normalized via formatter defaults + lint warnings — validates the L4 INTENT zone |
| 03 | contract-delta review flag (QUASI2100) | **ACCEPT** | ships as canonical — `--contract-delta` (§4a) confirmed as a review-event flag |
| 04 | dialect-escalation (count-triggered quick→contracted→verified) | **REJECT** | T4/T6 gate failures — count-triggered escalation reworks; the coverage-matrix dialect row (→ 05 §5.2, harness/protocol.md §6) stays exercised, the mechanism is not yet canonical |

### 12b. D6 — Layer S surface gate (structure locked; measurement pending)

- The frozen minimal Layer S grammar (→ 04 §3a) is the corpus's **grammar of
  record**; quantifiers + equality + user predicates + datatype induction at
  tier 3 (09 D6 recommendation, unchanged).
- 30-contract benchmark corpus (incl. quantifier/induction cases) lands under
  `corpus/layer-s/` with per-contract decidability + discharge verdicts in
  `corpus/layer-s/MANIFEST.md`.
- **< 60% auto-discharge forces a redesign** (fewer auto-dischargeable shapes,
  richer predicate library, or tactic-language investment). Verdict — gate met
  vs redesign trigger — is recorded in `decisions/` + `PHASE0-REPORT.md`,
  never absorbed silently.
- Status at sync time: the spec lane (corpus) is still landing; this entry
  locks the gate structure, not the numbers.

### 12c. D7 — incremental-reproof gate (structure locked; measurement pending)

- Measuring instrument: the reproof spike — pagination example, ~20 Layer-S
  contracts, Z3 auto-discharge (`spikes/reproof/run.sh` prints the gate
  numbers; exits non-zero on a miss unless the fallback is logged).
- Gates: **≥ 60% auto-discharge AND < 1 s wall-clock after a single contract
  edit**. A miss fires the logged fallback — solver-only tier 3 (09 D7), not a
  silent grade drop; the Phase 2 blocking named-demo gate is unchanged.
- Status at sync time: the spike lane is still landing; same rule as §12b.

### 12d. D9 / D14 — eval corpus + harness protocol (resolved / landed)

- **D9 RESOLVED for Phase 0:** the canonical 8-task list is frozen and landed
  (`harness/protocol.md` §1; machine-readable `harness/tasks.tsv` T1–T8):
  scaffold CLI · add service+test · paginate a list · race two requests ·
  prove a contract · fix a failing property test · migrate a package version ·
  read-under-specification. The list — not taste — gates future syntax
  changes.
- **D14 landed for Phase 0:** protocol.md §§2–6 (task schema, scoring rules,
  thresholds, coverage matrix incl. dialect escalation, FFI, taint, `intend`),
  `run.sh`, `results/`. Phase 0 runs in dry-run mode (recorded eval inputs);
  the runner is unchanged when real `quasi` telemetry lands.

### 12e. Effect on §11 open items

- §11 item 2 (eval-gated kinds `stream` / `query` / `schedule`-clause-on-`fn`):
  **unchanged — still held.** The 4 landed iterations (§12a) did not exercise
  these candidates; they remain decided by future harness evals, not taste.
- §11 items 3–7: unchanged by this sync.

---

## See also

- → 00-overview.md (scope, principles, note map)
- → 09-open-questions.md (D1–D18; D13 band scheme references §3)
- → 04-verification-system.md §3b (obligation pipeline — §5 families enter here)
- → 05-agent-workflow.md §4 (diagnostics/verdicts — §3/§6/§7 land here)
- → 06-compiler-architecture.md §2/§3/§6 (store, invalidation, CLI registry —
  §4/§6 land here)
- → 10-pseudocode.md §2/§15 (kinds, clauses, manifest — §10 lands here)
- → 11-new-ideas.md (idea log — fold-lens ideas extend here)
- → 12-glossary.md (terminology — new terms land here)
- → 17-hot-reload.md (gate composition — §5 obligation families compose here)
- → harness/protocol.md (syntax-gate protocol — §12a iteration decisions land
  here; §12b–§12c gates are measured by corpus/layer-s + spikes/reproof)
