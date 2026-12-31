# Quasi: Observability & Telemetry

> Note 34 of the Quasi knowledge base. The **observability & telemetry
> surface** — what a program (and the toolchain itself) declares it emits, in
> which vocabulary, and how the check/bench gates and the syntax-eval harness
> record telemetry-related decisions. Consolidation note: it adds no new rules
> to the SSOT and names each rule's source. Sources:
> → 18-consolidation-ledger.md (observability-telemetry lens D115–D121 —
> telemetry artifacts, metric/span/tape; band registry 80xx–83xx §3; flag
> registry `--telemetry-delta` §4a; obligation families §5; verdict kinds §6b;
> ladder registry OBS1–OBS5 §7),
> → 06-compiler-architecture.md (§2 store verdicts, §6 CLI flag registry),
> → 07-stdlib-ecosystem.md (§1 `std.log.Log` service family, §2 `otel` /
> `metrics` / `log` packages),
> → 48-diagnostics.md (diagnostic anatomy, severity vocabulary, JSON shape),
> → 05-agent-workflow.md (§4 diagnostics, §5 evals),
> `harness/protocol.md` (decision thresholds + recording), `bench/README.md`
> (wall-clock gates), `scripts/README.md` (repo gates).
>
> Boundary rule (→ 00-overview.md "Scope"): Quasi is strictly compiler/language
> — this note freezes the *declarable* telemetry surface and the vocabulary
> every gate speaks; collection, routing, and decision orchestration live in
> the wrapping harness (→ 05 §5, `harness/protocol.md`).

---

## 1. Scope: what "frozen" means in Phase 0

Phase 0 is the spec & syntax freeze (→ 08-roadmap.md): the rules below ship as
*spec text*, not as Rust. They are validated on agents through the eval
harness (≥ 3 recorded iterations with reject / warn-normalize / accept
decisions — → 05 §5, `harness/protocol.md`) before any implementation depends
on them.

**Frozen in this note (Phase 0):**

- the **telemetry artifact vocabulary** — metric / span / tape (§2, D115–D121);
- the **diagnostics sync** — observability diagnostics speak the causal-
  diagnostic language of → 48 §2, in the 80xx–83xx band (§3);
- the **check/bench gate wiring** — how telemetry declarations feed the
  mechanical gates (§4);
- the **harness decision logging** — telemetry-form candidates are decided and
  recorded per `harness/protocol.md` (§5);
- the **OBS1–OBS5 completeness ladder** — rungs frozen here (§6), prefix
  collision-audited in → 18 §7.

**Deferred past Phase 0:** concrete 80xx–83xx sub-band allocations (→ 18 §3),
the `std.telemetry` service API, OTel export wiring (→ 07 §2 package list),
production telemetry pipelines, telemetry-label i18n (→ 48 §6) — each with a
landing spot in §7.

## 2. Telemetry artifact vocabulary (frozen — D115–D121)

Three artifact kinds cover everything a Quasi program or the toolchain emits;
everything else is a composition of these.

| Artifact | What it is | Carried by | Phase-0 use |
|---|---|---|---|
| **metric** | named numeric sample with a unit (counter / gauge / histogram) | store facts (→ 06 §2) | `quasi check --grades` rungs (§6); bench wall-clock medians |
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
  `telemetry-determinism` obligation family (§4.3).

## 3. Sync with the Phase-0 diagnostics vocabulary (frozen)

Observability failures are diagnostics, not prose. They speak the
→ 48-diagnostics.md language exactly:

- **Band.** Observability & telemetry diagnostics live in `QUASI80xx–83xx`
  (→ 18 §3 band registry: observability & telemetry, sub-bands 800x–839x).
  Allocation rules — assign once, never reuse, every code documented in its
  guide card — are → 48 §3.1; the ledger is the only place bands move.
- **Anatomy.** A telemetry refusal carries the frozen five-part anatomy —
  headline, context, expected vs actual, derivation, fixes (→ 48 §2.1).
  Illustrative instance (the code is illustrative until a sub-band claim
  lands, §1):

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

## 4. Check/bench gate wiring (frozen)

The Phase-0 gates are mechanical — computed from a runner's output, never by
feel (→ 46-testing-strategy.md; → 05 §5.3). Telemetry syncs with each gate
family:

### 4.1 The `quasi check` verb gate

- `quasi check <path>` exits 0 on a healthy tree (verb contract:
  `bench/README.md`; registry → 23-cli-tooling-registry.md).
- `--telemetry-delta` surfaces telemetry drift as review events (§3);
  `--grades` reports the OBS1–OBS5 rungs (§6) alongside the other area
  columns (L5 convention, → 18 §7).
- Telemetry-caused failures obey the diagnostic anatomy (§3) — a repair loop
  scripts against the same JSON shape (→ 48 §5).

### 4.2 Repo CI gates

The gates in `scripts/` are telemetry producers themselves: each records an
`[ok]/[warn]/[FAIL]` line plus a summary, and `--log` appends a
UTC-timestamped PASS|FAIL line (`scripts/README.md`):

| Gate | What it certifies for observability |
|---|---|
| `scripts/check-docs-as-data.sh` | guide cards + signature files stay in sync — the guide-card linkage rule (→ 48 §4.3) covers telemetry codes |
| `scripts/check-links.sh` | this note's cross-references into the ledger, harness, and gates resolve |
| `scripts/check-format.sh` | formatting is canonical — telemetry declarations format like any other item |
| `scripts/check-corpus.sh` | Layer-S corpus contracts stay well-formed — telemetry obligations ride the corpus verdicts |

### 4.3 Bench gates

`bench/run.sh` measures the "< 1 s check+test" gate (docs/08 Phase 1 "Done
when"; P1-8, → 16-critique-fixes.md) against the dogfood fixture
(`fixtures/monorepo/`, ~102k lines):

- **Spans are the primitive** — wall-clock is measured with a nanosecond
  clock around each verb invocation; medians over per-sample check+test sums
  decide the verdict (`bench/README.md`).
- **Recorded, not invented** — raw samples land in `bench/results/<tag>.tsv`
  (`sample · workload · verb · wall_ms · exit · mode`) with a summary and
  `INDEX.md` alongside: the tape vocabulary (§2) applied to gate runs.
- **Phase-0 mode** — the stage-0 CLI is a scaffold, so the first runs measure
  plumbing only (`scaffold` mode); the schema and verdict logic do not change
  when real `check`/`test` verbs land.
- **Obligation sync** — the two observability obligation families (→ 18 §5,
  tier 2) gate telemetry declarations at corpus scale:
  `observability-coverage` — every effectful surface declares its telemetry
  plan (which metrics, spans, tapes); `telemetry-determinism` — same input →
  same telemetry shape (§2).

### 4.4 Exit-code convention

Every gate shares the runner convention: **0** pass · **1** completed but
incomplete · **2** harness/data error (`harness/protocol.md` §7,
`bench/README.md`, `scripts/README.md`). Telemetry records follow the same
convention so a repair loop can branch on exit codes.

## 5. Harness decision logging (frozen)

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

## 6. OBS1–OBS5 completeness ladder (frozen rungs)

Reported on `quasi check --grades` + `quasi debt` as a tier × dimension
column (L5 convention, → 18 §7). The prefix is collision-audited in the
ledger registry (`OBS` unused ✓); the rungs are frozen here:

| Rung | Meaning |
|---|---|
| OBS1 declared | telemetry plan declared — metrics, spans, tapes named for the effectful surface |
| OBS2 emitted | artifacts actually emitted at runtime — a tape exists per declared surface |
| OBS3 bounded | cardinality/sample bounds declared — no unbounded metric labels |
| OBS4 correlated | spans/metrics/tapes link back to verdicts and derivations — the §3 anatomy holds over telemetry |
| OBS5 drift-checked | `--telemetry-delta` verified — declared-vs-measured divergence reviewed (§3) |

The ladder is declarable now (spec text) and mechanically checked from
Phase 1, riding the same store verdicts as every other ladder (→ 18 §7).

## 7. Change policy & the freeze boundary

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
| `std.telemetry` service API | vocabulary frozen (§2); API unspecified | Phase 1+ (→ 07 §2) |
| OTel export wiring | `otel` package listed (→ 07 §2) | Phase 1+ |
| Production telemetry pipelines | out of scope (harness-side) | the wrapping harness |
| Telemetry-label i18n | English only in Phase 0 | a11y lens (→ 48 §6) |

**Links.** → 48-diagnostics.md, → 05-agent-workflow.md (§4, §5),
→ 06-compiler-architecture.md (§2, §6), → 07-stdlib-ecosystem.md (§1, §2),
→ 18-consolidation-ledger.md (§3, §4a, §5, §6, §7, §12d),
→ 46-testing-strategy.md, `harness/protocol.md`, `bench/README.md`,
`scripts/README.md`, → 08-roadmap.md (Phase 0).