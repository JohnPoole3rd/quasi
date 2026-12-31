# Quasi: Reflection & Learning

**Thesis: reflection completes the cognitive loop.**
observe → intend → plan → act → verify → **reflect** — every step now carries a
declared, content-addressed, drift-verifiable artifact. The KB named the loop
step (`reflect` body scaffold, 10 §11) but had no artifact column: no record
shape, no obligation, no drift flag, no verdict kind. This note supplies the
layer by extending two landed seams — the `reflect` block (authoring surface)
and the 11 §5 store record family (storage surface). **No new item kind, no
ordinal claim, no new CLI verb.**

Boundary rule (L7): Quasi owns *"is this reflection artifact well-declared,
consistent with verification outcomes, and drift-verifiable?"*; the harness owns
*"what should the agent learn?"*.

## 1. Language surface — reflection artifacts

**Artifact 1 — reflection record** (third shape of the 11 §5 family, after
`decision`/`attempt`; a store fact, not a source item). Mirrors the
decision/attempt envelope exactly (same `id`/`actor`/`about`/`verified` slots),
adding reflection-specific slots:

```text
reflection {
  id:         ref-4c91…              // content-addressed (hash of about+learned+changes+pays_down+reflects)
  actor:      agent:session-42 | human:jane
  about:      pub fn paginate        // stable symbol ID — same slot as decision/attempt
  reflects:   [ob-77b2…, tst-1a04…]  // REQUIRED: verdict hashes being reflected on
  learned:    "empty final page when rows % per_page == 0 — the +1 bound needs a guard"
                 // or "none — verdict batch confirmed the contract as stated" (a valid declared outcome)
  changes:    [hu-5e27…]             // heuristic-update artifacts proposed (may be empty)
  pays_down:  [{ gap: "std.http.Router", close: "add ensures to 3 of 6 fns",
                 cost: "~3 obligations, auto-dischargeable" }]   // debt-paydown slot family
  supersedes: ref-2b08…              // optional — replaces an earlier reflection on the same about
  verified:   tier-3 recheck passed, 2026-12-30T09:14Z
}
```

**Authoring seam — extend the `reflect` block with a `learned` clause** (fixed
position, formatter-normalized):

```quasi
reflect learn_pagination {
    learned: "empty final page when rows % per_page == 0 — the +1 bound needs a guard"
    if report.events < window_hours * 60 {
        log.schedule_retry(minutes: 5)?      // runtime adaptation (landed role, unchanged)
    }
}
```

This closes the loop in code: a `learned` clause pre-fills the record's
`learned` slot when the verdict batch lands — exactly the 11 §5 decision
pattern ("rationale is pre-filled from the `intend` block and confirmed or
edited"). A verdict batch with no `reflect` block still gets an auto-emitted
**reflection candidate** (compiler drafts, author approves — 11 §10).
Unconfirmed candidates = open reflection obligations.

**Artifact 2 — heuristic-update artifact** (declared rule change proposed after
reflection; composes with the constraints/policy rule vocabulary):

```text
heuristic_update {
  id:       hu-5e27…
  actor:    agent:session-42
  rule:     lint.cognitive.verify-required   // rule ID — constraints vocabulary
  change:   tighten | loosen | amend | retire
  proposal: "require an anchor on every intend block at contracted+ (was: proved only)"
  rationale:"3 reflection records cited missing anchors as the top cause of contract drift"
  from:     ref-4c91…        // REQUIRED — no rule change without a reflection
  status:   proposed | adopted | rejected | superseded
}
```

Lifecycle composes with 11 §10's speculative-proof pattern: `proposed` is
compiler-recorded and a flagged review event (04 §3c) until accepted;
`adopted`/`rejected` are **harness write-backs** the compiler records but does
not decide. Mirrors "no decision happens without a logged why" → **no rule
change happens without a logged reflection**.

**Artifact 3 — debt-paydown** is a **slot family on the reflection record, not
a record kind** (cheaper; the debt ledger already exists): each `pays_down`
entry cites a debt-ledger gap name + declared close + price; the ledger tracks
`declared → landed → redeclared/superseded`. Flag: if consolidation wants
independent paydown lifecycle, the envelope is compatible.

**Declared vs ad-hoc:** the RL0–RL4 ladder (§5) is the discriminator — RL0 =
ad-hoc (verification happens, nothing recorded/learned); RL1+ = declared (a
record cites the verdict batch). `"none"` is a valid `learned` value — a
verification that confirmed the design without teaching anything new is still
a *declared* fact, preventing ambient-memory false negatives.
## 2. Obligation families

Ledger §5 registers **`reflection-trace`** / **`heuristic-update`** entering the
04 §3b pipeline with structural-hash identity (06 §3: dependency set = cited
verdict hashes / rule IDs / gap names). Four check facets:

| Facet | Family | Holds you to | Failure mode caught |
|---|---|---|---|
| reflection-completeness | reflection-trace | every verdict batch is cited by exactly one current reflection record (or an approved no-lesson record) | ad-hoc post-verification (RL0) |
| reflection-consistency | reflection-trace | record claims match cited store verdicts; cited verdicts exist and belong to `about` | "record exists but lies" (→ 29-governance-audit.md) |
| heuristic-validity | heuristic-update | proposed rule change is conflict-free vs the declared rule set (`policy_conflict`) **and** carries provenance (`from`) | rule change without a lesson; conflicting rules |
| debt-paydown-landing | heuristic-update | declared paydowns are landed or explicitly re-declared/superseded | silent commitment decay |

**Key unification:** reflection records are **dependencies in the invalidation
graph**. A record citing verdict hashes `ob-77b2…` means an edit that
invalidates those verdicts invalidates the record's consistency obligation →
**stale-reflection** drift is detected *structurally*, not by polling — the
06 §3 mechanism applied verbatim ("an edit recomputes hashes transitively and
re-proves only obligations whose statement-or-dependency hash changed").

**Budget posture:** all four facets are pure store lookups + structured
rule-set comparisons — **no solver**, comfortably under the < 1 s loop. Keep
`policy_conflict` decidable (rule changes are declarative, compared against
the declared rule set) so reflection never becomes the loop's bottleneck.

## 3. Drift & coverage

Per-area invocation, area-generic storage (L1/L6): flags on `quasi check`,
coverage rides the debt machinery (L2).

| Surface | Job |
|---|---|
| `quasi check --reflect-delta` | what changed in reflection state since base/`--since`: new/edited records, heuristic updates, paydowns |
| `quasi check --reflect-drift` | what diverged: stale lessons, rule conflicts, unlanded paydowns, coverage holes |
| `quasi check --reflect-coverage` | coverage **view** over the reflection debt dimension (ledger §4a) — invocation convenience, not a third verdict kind (L2) |
| `quasi debt --reflect` | reflection-coverage section: score, trend, named gaps with prices; opt-in ceiling `quasi debt --reflect --budget 80%` (default off, same posture as the debt ceiling) |
| `quasi log` / `show` / `map` | record queries — rides existing verbs; no new verb, no unregistered flag |

`quasi check --next` becomes reflection-aware (proposes the cheapest reflection
close with a price), composing with 11 §8's debt-aware `--next`.

## 4. Machine-readable verdicts

Generic envelope (L1) + per-area store kinds `reflection_verdict` /
`heuristic_verdict` (ledger §6b; additive minor bump, no migration). Store
record kinds `reflection` / `heuristic_update` are additive records in the
11 §5 family.

```json
{ "kind": "drift_verdict", "area": "reflection", "artifact": "reflection_record",
  "entries": [ { "id": "ref-4c91…", "drift": "stale_lessons",
                 "detail": "record cites 2 verdicts invalidated by the 2026-12-30 edit to paginate",
                 "code": "QUASI7603" } ] }

{ "kind": "delta_verdict", "area": "reflection", "artifact": "heuristic_update",
  "entries": [ { "id": "hu-5e27…", "change": "new", "code": "QUASI7610" } ] }
```

`artifact` ∈ `reflection_record` | `heuristic_update` | `debt_paydown`. JSON
`kind` snake_case / prose kebab-case (L6). Coverage never becomes a verdict
kind (L2) — it rides `debt_verdict` with `area: "reflection"`.

## 5. Completeness ladder — RL0–RL4

**Re-anchor (ledger L5/§7, mandatory):** reflection's rungs were briefed
`R0–R4`, which collides with the runtime tiers `R0–R2` (06 §8) →
**`RL0–RL4`**. Cross-cutting measurement column — not a 6th verification tier
(the 5-tier ladder grades *code promises*; a package can be fully proved with
poor reflection). Reflection grades the *learning loop's output* on a
different axis, reported via the debt machinery, opt-in ceiling, not a default
gate.

| Rung | Name | Property |
|---|---|---|
| RL0 | ambient | verification happens, nothing recorded (ad-hoc post-verification) |
| RL1 | reflected | a reflection record cites the verdict batch (`learned` slot; "none" valid) |
| RL2 | adapted | the record proposes ≥1 change (heuristic update or paydown) |
| RL3 | tracked | changes have lifecycle status; paydowns landed or re-declared |
| RL4 | looped | the record cites prior reflections (`supersedes`/`follows`) — learning from learning history |

RL4 is the unification payoff: the agent demonstrably builds on its own
learning history rather than logging in isolation. The ladder is the *metric
vocabulary*; the debt machinery is the *surface*; `--next` prices the cheapest
close. Reporting shape (L5): `tier1: 62%  tier3: 31%  tier5: 7%  |
reflection: RL1 58%, RL3 22%, RL4 8%`.

## 6. Diagnostic bands

Ledger §3b: primary **760x–769x** (reflection & learning, within the 7###
toolchain/quality family — reflection records are store/toolchain artifacts);
dormant fallback **4020x–4049** (reflection as a learning/effort-budget concern
within 40xx budgets; clear of streaming 4050–4059 and query 406x–409x).
Promote the fallback only if 76xx is taken — re-run the §3 collision audit
first (ledger §11 item 4).

| Code | Meaning |
|---|---|
| QUASI7601 | reflection-record completeness — verdict batch without a current record |
| QUASI7602 | reflection-record consistency — claims don't match cited verdicts (lies) |
| QUASI7603 | stale reflection — cited verdicts invalidated by edit |
| QUASI7610 | heuristic-update provenance — no `from` reflection record |
| QUASI7611 | heuristic-update conflict — `policy_conflict` with declared rule set |
| QUASI7612 | heuristic-update lifecycle — adopted without rationale / broken supersession |
| QUASI7620 | debt-paydown mismatch — gap name not in debt ledger |
| QUASI7621 | unlanded paydown — declared but not landed/re-declared |
| QUASI7630 | reflection coverage gap — RL0 surface |
| QUASI7631 | lesson without rule change — same lesson cited ≥N×, 0 heuristic updates (re-learning waste) |
| QUASI7632 | reflection drift — delta/drift divergence beyond the above |

Codes assigned once, never reused; causal-trace anatomy (11 §12) for all.

## 7. Worked example — one verdict batch, end to end

```text
verdict batch lands:  tier-3 checks on pub fn paginate (ob-77b2…, tst-1a04…)

candidate:  compiler auto-emits a reflection candidate (no reflect block in source)
            → open reflection obligation until confirmed (RL0 → RL1 gate)

record:     ref-4c91… cites ob-77b2…, tst-1a04…
            learned: "empty final page when rows % per_page == 0 — the +1 bound needs a guard"

changes:    hu-5e27… — tighten lint.cognitive.verify-required: require an anchor on
            every intend block at contracted+ (status: proposed → flagged review event)

pays_down:  { gap: "std.http.Router", close: "add ensures to 3 of 6 fns",
              cost: "~3 obligations, auto-dischargeable" }   (status: declared → landed)

debt view:  quasi debt --reflect
              reflection-coverage: 62% (was 55% last session, +7)
                covered: 19 of 31 verdict batches cited by a reflection record
                gap: pub fn handle_request — tier-3 verdicts landed, no reflection record
                     cheapest close: 1 reflection record (learned + changes; ~2 lines)
                gap: 3 lessons without heuristic updates — "always bound the chunk loop"
                     (3× cited, 0 rule changes)                     → QUASI7631
                     cheapest close: 1 heuristic update on rule lint.loop-bound
                     (or mark no-change with rationale)
```

## 8. Language-vs-harness boundary

| Quasi (compiler) | Harness (orchestration) |
|---|---|
| Defines the reflection/heuristic_update record schema | authors lesson *content* |
| Auto-emits reflection candidates on verdict batches (drafts, 11 §10) | decides which lessons to apply |
| Checks completeness/consistency/validity/paydown as obligation families | decides heuristic **adoption** (compiler records `adopted`, doesn't decide) |
| Stores records as content-addressed verdicts; invalidation graph over cited hashes | commits to paydowns; sets reflection-coverage ceilings |
| Reports delta/drift/coverage | adjusts autonomy per learning trajectory |

Rule of thumb: *"what should the agent learn?"* → harness; *"is this reflection
artifact well-declared, consistent with verification outcomes, and
drift-verifiable?"* → Quasi. **No new CLI verb** — reflection rides `check`
(delta/drift), `debt` (coverage), `log`/`show`/`map` (queries), `review --pr`
(handoff packet — the collaboration surface's handoff carries `reflections:` /
`heuristic_updates:` / `paydowns:` slots so a compacted session replays what
was *learned*, not just what was chosen, → 31-collaboration.md).

## 9. Decisions (ledger §2 renumbered)

| ID | Decision |
|---|---|
| **D295** | Reflection record = third shape of the 11 §5 store record family; `reflect` block gains a `learned` clause; auto-candidate emission on verdict batches; `"none"` is a valid learned value |
| **D296** | Heuristic-update artifact + lifecycle (`proposed → adopted/rejected → superseded`); adoption is a harness write-back; `policy_conflict` check |
| **D297** | Debt-paydown = slot family on the reflection record + reflection-coverage section in the debt machinery (ride-debt stance, L2 — no dedicated coverage verdict kind) |
| **D298** | Reflection obligation families `reflection-trace` / `heuristic-update` (ledger §5) in 04 §3b — completeness/consistency/heuristic-validity/paydown-landing facets — with structural-hash identity + invalidation-graph dependency over cited verdict hashes |
| **D299** | `--reflect-delta` / `--reflect-drift` / `--reflect-coverage` on `check` (ledger §4a); coverage scores ride the debt machinery (view, not verdict kind); record queries ride existing `log`/`show`/`map` — no new verb |
| **D300** | Reflection ladder **RL0–RL4** as cross-cutting measurement column (re-anchored from `R0–R4`, ledger §7 — collision with runtime tiers `R0–R2` dissolved); reported via debt machinery; opt-in ceiling; not a 6th verification tier |
| **D301** | Diagnostic band **760x–769x** primary (reflection & learning), fallback **4020x–4049** dormant (record both per allocation convention); promotion re-runs the §3 collision audit |

## 10. Observability & telemetry — the frozen emission surface

> Consolidated from the phase-0 observability lane: what a program (and the
> toolchain itself) declares it emits, in which vocabulary, and how the
> check/bench gates and the syntax-eval harness record telemetry-related
> decisions. Telemetry is the artifact vocabulary reflection reflects on —
> the tapes and verdict batches a `reflection` record cites (§1) are exactly
> what §10.1 freezes. It adds no new rules to the SSOT and names each rule's
> source: → 18-consolidation-ledger.md (observability-telemetry lens
> D115–D121 — telemetry artifacts, metric/span/tape; band registry 80xx–83xx
> §3; flag registry `--telemetry-delta` §4a; obligation families §5; verdict
> kinds §6b; ladder registry OBS1–OBS5 §7), → 06-compiler-architecture.md
> (§2 store verdicts, §6 CLI flag registry), → 07-stdlib-ecosystem.md (§1
> `std.log.Log` service family, §2 `otel` / `metrics` / `log` packages),
> → 48-diagnostics.md (diagnostic anatomy, severity vocabulary, JSON shape),
> → 05-agent-workflow.md (§4 diagnostics, §5 evals), `harness/protocol.md`
> (decision thresholds + recording), `bench/README.md` (wall-clock gates),
> `scripts/README.md` (repo gates).
>
> Boundary rule (→ 00-overview.md "Scope"): Quasi is strictly compiler/language
> — §10 freezes the *declarable* telemetry surface and the vocabulary every
> gate speaks; collection, routing, and decision orchestration live in the
> wrapping harness (→ 05 §5, `harness/protocol.md`). The rules below ship as
> *spec text*, not as Rust, and are validated on agents through the eval
> harness (≥ 3 recorded iterations with reject / warn-normalize / accept
> decisions — → 05 §5, `harness/protocol.md`) before any implementation
> depends on them.
>
> **Frozen in §10 (Phase 0):** the telemetry artifact vocabulary (metric /
> span / tape, §10.1, D115–D121); the diagnostics sync — observability
> diagnostics speak the causal-diagnostic language of → 48 §2, in the
> 80xx–83xx band (§10.2); the check/bench gate wiring — how telemetry
> declarations feed the mechanical gates (§10.3); the harness decision
> logging — telemetry-form candidates are decided and recorded per
> `harness/protocol.md` (§10.4); the OBS1–OBS5 completeness ladder — rungs
> frozen here (§10.5), prefix collision-audited in → 18 §7. **Deferred past
> Phase 0:** concrete 80xx–83xx sub-band allocations (→ 18 §3), the
> `std.telemetry` service API, OTel export wiring (→ 07 §2 package list),
> production telemetry pipelines, telemetry-label i18n (→ 48 §6) — each with
> a landing spot in §10.6.

### 10.1 Telemetry artifact vocabulary (frozen — D115–D121)

Three artifact kinds cover everything a Quasi program or the toolchain emits;
everything else is a composition of these.

| Artifact | What it is | Carried by | Phase-0 use |
|---|---|---|---|
| **metric** | named numeric sample with a unit (counter / gauge / histogram) | store facts (→ 06 §2) | `quasi check --grades` rungs (§10.5); bench wall-clock medians |
| **span** | named timed interval with parent/child nesting | store facts | the `< 1 s` gate — spans around `quasi check`/`quasi test` in `bench/run.sh` |
| **tape** | append-only ordered event log, replayable | `std.log.Log` service family (→ 07 §1) | harness decision records; stream-tape capture (`std.sys.Stdio.Capture`) |

Rules:

- **One vocabulary, two speakers.** The same three kinds describe *program*
  telemetry (what a service emits at runtime — declarable in source) and
  *toolchain* telemetry (what the compiler/harness records: gate verdicts,
  iteration decisions, timings). Toolchain telemetry is harness-side; program
  telemetry is a compiler surface.
- **Metric names are stable identifiers** — agents grep and branch on them
  exactly as on diagnostic codes (→ 48 §3.1); a retired metric name stays
  retired.
- **Spans nest; tapes do not.** A tape is a flat replayable sequence — the
  nesting is a span property. This mirrors the derivation split in → 48 §2.1
  (what derived what vs how long it took).
- **Tape ≠ `std.rand.Tape`.** The seeded tape generators of → 07 §1 are the
  property-test determinism seam; only the name overlaps.
- **Shape determinism.** Same input → same telemetry *shape* (names, units,
  span structure), not necessarily the same values — frozen as the
  `telemetry-determinism` obligation family (§10.3).

### 10.2 Sync with the Phase-0 diagnostics vocabulary (frozen)

Observability failures are diagnostics, not prose. They speak the
→ 48-diagnostics.md language exactly:

- **Band.** Observability & telemetry diagnostics live in `QUASI80xx–83xx`
  (→ 18 §3 band registry: observability & telemetry, sub-bands 800x–839x).
  Allocation rules — assign once, never reuse, every code documented in its
  guide card — are → 48 §3.1; the ledger is the only place bands move.
- **Anatomy.** A telemetry refusal carries the frozen five-part anatomy —
  headline, context, expected vs actual, derivation, fixes (→ 48 §2.1).
  Illustrative instance (the code is illustrative until a sub-band claim
  lands, §10.1):

```text
QUASI8100  warning  unbounded metric cardinality    src/service.quasi:31:3
  pub fn request_latency: metric<ms>
  expected: bounded label set (declared cardinality)
  actual:   unbounded label derivation (per-request id in the label)
  derivation:
    request id varies per call                    [fact: call site]
    label set grows with every request            [derived: label derivation]
    ⚠ cardinality unbounded                       [derived: no bound declared]
  fixes:
    1. bound the label set: enumerate the known route shapes
    2. move the id onto a span attribute: keep metric cardinality fixed
```

- **Severity vocabulary** — identical: `error` / `warning` / `note`
  (→ 48 §2.3). Telemetry advisories (unbounded cardinality, a declared
  surface with no tape) are warnings by default; a telemetry rule the program
  violates is an error.
- **JSON shape** — telemetry verdicts ride alongside the frozen diagnostic
  JSON shape (→ 48 §5): `observability_verdict` / `telemetry_verdict`
  (→ 18 §6b) are additive store verdict kinds carrying the same
  `code`/`severity`/`span`/`fixes` fields. Coverage never becomes a verdict
  kind (L2, → 18 §6b) — it rides `debt_verdict` with an `area` discriminator.
- **Review flag** — `--telemetry-delta` (registered → 18 §4a, → 06 §6):
  telemetry declared-vs-measured divergence is a `drift_verdict` (→ 18 §6a),
  a review event, never a silent change — the same treatment as
  `--contract-delta` (→ 48 §4.1).

### 10.3 Check/bench gate wiring (frozen)

The Phase-0 gates are mechanical — computed from a runner's output, never by
feel (→ 46-testing-strategy.md; → 05 §5.3). Telemetry syncs with each gate
family:

#### 10.3.1 The `quasi check` verb gate

- `quasi check <path>` exits 0 on a healthy tree (verb contract:
  `bench/README.md`; registry → 23-cli-tooling-registry.md).
- `--telemetry-delta` surfaces telemetry drift as review events (§10.2);
  `--grades` reports the OBS1–OBS5 rungs (§10.5) alongside the other area
  columns (L5 convention, → 18 §7).
- Telemetry-caused failures obey the diagnostic anatomy (§10.2) — a repair
  loop scripts against the same JSON shape (→ 48 §5).

#### 10.3.2 Repo CI gates

The gates in `scripts/` are telemetry producers themselves: each records an
`[ok]/[warn]/[FAIL]` line plus a summary, and `--log` appends a
UTC-timestamped PASS|FAIL line (`scripts/README.md`):

| Gate | What it certifies for observability |
|---|---|
| `scripts/check-docs-as-data.sh` | guide cards + signature files stay in sync — the guide-card linkage rule (→ 48 §4.3) covers telemetry codes |
| `scripts/check-links.sh` | this note's cross-references into the ledger, harness, and gates resolve |
| `scripts/check-format.sh` | formatting is canonical — telemetry declarations format like any other item |
| `scripts/check-corpus.sh` | Layer-S corpus contracts stay well-formed — telemetry obligations ride the corpus verdicts |

#### 10.3.3 Bench gates

`bench/run.sh` measures the "< 1 s check+test" gate (docs/08 Phase 1 "Done
when"; P1-8, → 16-critique-fixes.md) against the dogfood fixture
(`fixtures/monorepo/`, ~102k lines):

- **Spans are the primitive** — wall-clock is measured with a nanosecond
  clock around each verb invocation; medians over per-sample check+test sums
  decide the verdict (`bench/README.md`).
- **Recorded, not invented** — raw samples land in `bench/results/<tag>.tsv`
  (`sample · workload · verb · wall_ms · exit · mode`) with a summary and
  `INDEX.md` alongside: the tape vocabulary (§10.1) applied to gate runs.
- **Phase-0 mode** — the stage-0 CLI is a scaffold, so the first runs measure
  plumbing only (`scaffold` mode); the schema and verdict logic do not change
  when real `check`/`test` verbs land.
- **Obligation sync** — the two observability obligation families (→ 18 §5,
  tier 2) gate telemetry declarations at corpus scale:
  `observability-coverage` — every effectful surface declares its telemetry
  plan (which metrics, spans, tapes); `telemetry-determinism` — same input →
  same telemetry shape (§10.1).

#### 10.3.4 Exit-code convention

Every gate shares the runner convention: **0** pass · **1** completed but
incomplete · **2** harness/data error (`harness/protocol.md` §7,
`bench/README.md`, `scripts/README.md`). Telemetry records follow the same
convention so a repair loop can branch on exit codes.

### 10.4 Harness decision logging (frozen)

Telemetry-surface changes go through the syntax-eval harness before merge
(→ 05 §5; Blood's policy, → 01-research-blood.md):

- **Evaluated** — every candidate is scored mechanically against the
  canonical 8-task list (`harness/tasks.tsv`; → `harness/protocol.md` §1):
  turns-to-done, form-consistency, failed-verify per verdict kind (protocol
  §3). Telemetry metrics are **recorded, not gated** in Phase 0:
  diagnostic-comprehension rate, ownership-diagnostic comprehension (D5
  watch metric, → 09-open-questions.md), test quality, token spend.
- **Decided** — per task and per iteration: **reject / warn-normalize /
  accept**, computed from the thresholds in protocol §5 — decisions are never
  hand-written into proposal files (protocol §4).
- **Recorded** — `harness/results/iter-NN-<slug>.md` per iteration plus a
  machine-rebuilt `harness/results/INDEX.md` (protocol §7); the
  machine-readable per-run summary lives in `harness/.tmp/last-run.jsonl`
  (local data, gitignored). Phase 0 runs in dry-run mode (recorded eval
  inputs) — the runner is unchanged when real `quasi` telemetry lands (→ 18
  §12d): a telemetry decision recorded in Phase 0 reads identically when the
  checker emits real telemetry.

### 10.5 OBS1–OBS5 completeness ladder (frozen rungs)

Reported on `quasi check --grades` + `quasi debt` as a tier × dimension
column (L5 convention, → 18 §7). The prefix is collision-audited in the
ledger registry (`OBS` unused ✓); the rungs are frozen here:

| Rung | Meaning |
|---|---|
| OBS1 declared | telemetry plan declared — metrics, spans, tapes named for the effectful surface |
| OBS2 emitted | artifacts actually emitted at runtime — a tape exists per declared surface |
| OBS3 bounded | cardinality/sample bounds declared — no unbounded metric labels |
| OBS4 correlated | spans/metrics/tapes link back to verdicts and derivations — the §10.2 anatomy holds over telemetry |
| OBS5 drift-checked | `--telemetry-delta` verified — declared-vs-measured divergence reviewed (§10.2) |

The ladder is declarable now (spec text) and mechanically checked from
Phase 1, riding the same store verdicts as every other ladder (→ 18 §7).

### 10.6 Change policy & the freeze boundary

**Change policy (frozen).** Telemetry-surface changes — a new artifact kind,
a renamed metric convention, a new obligation family, a rung change — go
through the agent-eval harness before merge (→ 05 §5; → 48 §6). A telemetry
change that skips the harness is not a Phase-0-compliant change. Vocabulary
additions require a ledger entry (→ 18) — the same rule as derivation tags
(→ 48 §2.2).

**Deferred past Phase 0** (landing spots named):

| Surface | Phase-0 status | Lands |
|---|---|---|
| 80xx–83xx sub-band allocations | band-registry claim only | Phase 1+ per → 48 §3.1 rules |
| `std.telemetry` service API | vocabulary frozen (§10.1); API unspecified | Phase 1+ (→ 07 §2) |
| OTel export wiring | `otel` package listed (→ 07 §2) | Phase 1+ |
| Production telemetry pipelines | out of scope (harness-side) | the wrapping harness |
| Telemetry-label i18n | English only in Phase 0 | a11y lens (→ 48 §6) |

## See also

- → 18-consolidation-ledger.md (L1/L2/L5; §3b bands, §4a flags, §5 families, §6b verdict kinds, §7 RL column + mandatory re-anchor)
- → 04-verification-system.md §3b (obligation pipeline) · → 05-agent-workflow.md §5 (eval probe: verdict batch → record → heuristic update → paydown) · → 06-compiler-architecture.md §2/§3 (store, invalidation)
- → 11-new-ideas.md §5 (decision log), §8 (debt machinery), §10 (compiler drafts, author approves) · → 10-pseudocode.md §11 (`reflect` scaffold)
- → 31-collaboration.md (handoff packets replay learned lessons) · → 33-structural-evolution.md (refactor sessions cite learned lessons) · → 29-governance-audit.md (rule vocabulary, "record exists but lies")
- → 48-diagnostics.md (telemetry diagnostics anatomy, severity vocabulary,
  JSON shape — §10.2) · → 46-testing-strategy.md (gate wiring, §10.3) ·
  → 23-cli-tooling-registry.md (`quasi check` verb contract, §10.3)
- `harness/protocol.md` · `bench/README.md` · `scripts/README.md` — the gate
  producers telemetry records feed (§10.3–§10.4)
