# Quasi: Test & Project Lifecycle

One arc: a project is **born structured** (scaffold → manifest → structure obligations) and **grows tested** (typed suite → coverage obligations → regression locks). Merges the testing + project-scaffolding lenses per → 18-consolidation-ledger.md §8. Locked stances govern: L1 generic verdict envelope, L2 coverage rides debt, L3 no new item kinds, L4 zoned clause order, L5 tier×dimension ladder, L7 compiler-not-platform.

**Thesis.** Quasi has strong *primitives* — `test`/`model` kinds, `std.rand.Tape`, shrinking/replay, deterministic doubles, `quasi new` skeletons, manifests, the debt machinery — but the suite was not a **declared, typed, coverage-obligated artifact**, and project structure was not a **checked concern**. This note names the layer: *project lifecycle as a verifiable concern*, built by extending the slot pattern, the 04 §3b obligation pipeline, the 06 §3 invalidation graph, and the 11 §8 debt machinery. No new item kinds; test clause order mirrors the L4 fn zones.

**Phase-0 sync (2026-12-30).** The taxonomy is measured harness-side by five evidence tiers with mechanical gates — §10; the gate-decision entries live in ledger §12 (12a–12d), not in this note's D-table (D200+ is allocated to → 21).

## 0. Premise — the gap this fills

| KB has | Missing (named here) |
|---|---|
| `test "name" (…)`; `model "name"`; doubles; seeded `Tape` | Test **taxonomy** — typed layers; no `covers` declaration |
| `package.quasi` / `workspace.quasi` | **Manifest-schema governance** — keys untyped, unregistered |
| `quasi new` skeletons | Scaffolding as a **verifiable artifact** — checked at birth |
| Debt machinery scores verification tier (11 §8) | **Structural + test-coverage debt** dimensions |
| `--contract-delta`, `--intent-drift` | **Structure/suite drift detection** |

## 1. Language surface

### 1a. Tests — extend the `test` kind with clauses (no new kind)

Fixed test slot order (mirrors L4 zones: INTENT → PROMISE/taxonomy → CONCERN/effect):

```
test "name" (params)
    intend { … }        # INTENT — reused verbatim from fn
    layer: <taxonomy>   # closed enum
    covers { … }        # coverage intent
    provide { … }       # doubles, explicit in the slot pattern
    @budget(…)
{ body }
```

**Layer taxonomy (closed enum):** `unit | integration | model | property | regression`. Inference defaults (low choice-entropy, → 13-ai-native-design.md): generator signature (`seed`, `Tape`) → `property`; `model "name"` form → `model`; single-fn, no services → `unit`; cites a counterexample token / decision id → `regression`.

| Layer | Checker holds you to |
|---|---|
| `unit` | no real services unless a double is `provide`d; deterministic doubles (§3) |
| `integration` | ≥2 items/services composed; a double per nondeterministic service |
| `model` | bounded parameters + state-space bounds (VER-7, → 04 tier 4) |
| `property` | canonical `(seed: u64, mut random: std.rand.Tape)`; shrink/replay |
| `regression` | **must cite** a `replay_token` or decision id — locks a past counterexample |

Each layer is the language-side counterpart of a Phase-0 evidence tier (§10): `unit`/`property` map to tiers 1–2; `integration`, `model`, and `regression` evidence rides tiers 3–5 (corpus, harness, bench).

`covers { … }` declares which obligations the test exercises: public items, individual contracts (`requires`/`ensures`/`anchor`), `fails` paths, law items. Validated against the real coverage matrix: a claim pointing at a nonexistent item is stale coverage (QUASI4402); no inferable `covers` is a coverage-intent warning (QUASI4401). **Declared vs incidental:** declared = `test`/`model` items with `layer` + `covers` (enter taxonomy, obligations, composition rules); incidental = doc examples, in-function `verify { }`, `quasi test --examples` runs — these count as coverage evidence (an example that compiles and runs discharges a `covers` cell) but aren't required by composition rules.

### 1b. Project structure — governed manifest sections

`quasi new` is a **generator of conforming structure, not the definition of conformance**: conformance is a structural obligation family `quasi check` enforces regardless of provenance — declared-scaffold and ad-hoc both conform.

```toml
# package.quasi — [project]/[template], registered per manifest-schema governance
name    = "paginate"
version = "0.1.0"
quasi   = "1.2"

[project]
kind    = "lib"              # lib | bin | workspace
dialect = "contracted"       # default dialect for new files
surface = "lib.quasi"

[template]                   # a template is itself a governed package
base       = "lib"
options    = ["name", "dialect"]
invariants = ["manifest", "surface", "test_layer"]
```

`quasi new paginate --template lib-service --dialect contracted` instantiates a registered template; templates are versioned packages (→ 21-distribution-registry.md), recorded in the generated manifest so re-scaffolding is reproducible and diffable. A scaffold must satisfy the template's `invariants` *and* the universal structural obligations (§2) — `quasi new` emits a `structure_verdict` (§4): checked at birth, not trusted.

**Manifest-schema governance** is the fix for cross-lens manifest accretion: the manifest is a typed, verified, versioned artifact. Every key has a type, default, valid range, declared in a **manifest-key registry** — the 06 §6 registry-SSOT pattern applied to keys. Adding a key = registration event = **additive** (minor schema bump, no migration); removing/retyping = **breaking** (major bump + `quasi rewrite` migration); each registration is a review event (like an axiom addition, 04 §3c) + decision-log entry (11 §5). `[api]`, `[release]`, `[ffi]`, locales, profiles all enter as registered schema entries.

## 2. Obligation families (→ 04 §3b step 2; ledger §5)

Three families enter the pipeline with structural-hash identity (P0-1, 06 §3); IDs `ob-<family>-…`, keyed by structural hash of statement + dependency set:

| Family | Members | Invalidation key |
|---|---|---|
| `suite-composition` | layer presence per `(tier, dialect)`; `regression-lock` (every past shrunk counterexample locked); `determinism` (a named double per nondeterministic service) | test item hash + cited contracts + suite snapshot |
| `coverage-gap` | coverage-matrix cells — public items, each `requires`/`ensures`/`anchor`, each `fails` variant, each law, each `@derive`-generated item, per-tier reqs; `fixture-conformance` (seeded signature + tier-3 contract + doubles) | matrix-cell hash + fixture hash + item hashes |
| `structure` | `.manifest` (parses + conforms to registered schema), `.surface`, `.test_layer`, `.dialect`, `.workspace`, `.manifest_keys` (all keys registered) | structural slot + manifest key set + dialect |

`structure.surface` is the structural anchor the API-surface rules attach to (that lens governs *what the surface contains*; this governs *that a surface exists at the conventional location*). `--workspace` checks cross-file consistency; `structure` checks per-package organization — complementary. Editing structure recomputes only invalidated hashes: project-structure re-check stays on the < 1 s interactive clock (04 §3b step 5).

## 3. Drift & coverage

L6 convention: `delta` = *what changed*; `drift` = *what diverged*. Registration in 06 §6 mandatory; the ledger registers `--project-delta` and `--examples`, this note claims the testing pair per L6:

| Flag | Verb | Answers |
|---|---|---|
| `--project-delta` | `check` | structure/manifest drift since last structure verdict; additive-vs-breaking **at structure level** classified here (breaking = review event + decision log) |
| `--test-delta` | `check`/`test` | suite drift — tests added/removed/retiered since last store snapshot |
| `--test-drift` | `check` | declared layers vs actual composition; `covers` claims vs matrix |

**Coverage rides the debt machinery** (L2 — no coverage flag, no third verdict kind):

```
quasi debt
  test-coverage: 82%   gaps: pub fn build_index (no test), 1 fails path
  structural:    0.92  gaps: no test layer in package:tools
quasi check --next
  gap: pub fn build_index has no test
  cheapest close: 1 unit test covering ensures (auto-derivable from contract)
```

Gap-driven generation: the checker computes uncovered cells, emits **open coverage obligations** with named gaps + prices. `quasi test --derive` drafts candidate tests from contracts (contract → boundary cases; refinement → generator signature; state-machine service → `model` item) — compiler drafts, author approves (11 §10); proposals marked `suggested` until accepted (store write = decision, 11 §5); never silently edit contracts. Debt weights (opinionated defaults, configurable): uncovered public fn ×2, error path ×2, contract ×1, law ×2, unlocked counterexample ×3; structural gaps priced the same way.

## 4. Machine-readable verdicts

L1: two generic envelope kinds carry all drift surfaces — JSON snake_case / prose kebab-case, payload `{ area, artifact, entries }`:

```json
{
  "kind": "drift_verdict",
  "area": "project",
  "artifact": { "name": "paginate", "hash": "sha256:…" },
  "entries": [
    { "kind": "slot_removed", "concern": "test_layer", "change": "package:tools has no test module" },
    { "kind": "key_changed", "concern": "project.dialect", "change": "quick → contracted" }
  ]
}
```

Store kind `structure_verdict` (ledger §6b; additive, minor bump, 06 §2) — structural health in one shape:

```json
{
  "kind": "structure_verdict",
  "package": "paginate",
  "dialect": "contracted",
  "structure": { "manifest": "ok", "surface": "lib.quasi", "test_layer": "ok", "workspace": null },
  "manifest_schema": { "schema_version": "1.2", "keys_registered": ["name", "version", "quasi", "deps", "project", "api", "release"], "unknown_keys": [], "missing_required": [] },
  "health": { "score": 0.92, "gaps": ["no test layer in package:tools"] },
  "fixes": [{ "action": "add test module to package:tools" }]
}
```

Testing side: **extend the existing `test_verdict`** with additive fields — `layer`, `covers`, `classification`, `baseline`, `regression_of`, `flaky_evidence` — no sibling per-test kinds. Classification enum: `new_failure | known_flaky | contract_weakening | fixture_staleness | coverage_regression`. Regressions enter **review events** (04 §3c): `new_failure` against a passing baseline blocks via `quasi review --pr`; `known_flaky` logs non-blocking; `contract_weakening` routes to `--contract-delta`. Classification decisions produce decision-log entries (11 §5), rationale pre-filled from `intend`. Suite-level results emit the generic envelope (`area: "test"`), entries keeping `kind`/`concern`/`change` for grep-ability; the coverage *score* rides `debt_verdict` with an `area` discriminator (L2) — coverage never becomes a verdict kind.

## 5. Worked example — born structured, grown tested

```quasi
// lib.quasi — scaffolded by quasi new --template lib-service, dialect contracted
pub fn paginate(rows: Vec<Row>, per_page: u32) -> Vec<Vec<Row>>
    requires { per_page > 0 }
    ensures  { result.len() > 0 => rows.len() > 0 }

// tests.quasi — declared, typed, coverage-obligated
test "pagination covers every row" (seed: u64, mut random: std.rand.Tape)
    intend { goal: "every row lands on exactly one page" }
    layer: property
    covers { pub fn paginate, ensures: "result.len() > 0" }
    provide { std.sys.Fs: std.sys.MemFs }
    @budget(time: 50 ms)
{
    let rows = row_fixture(random)
    assert paginate(rows, 2).len() >= 1
}

// fixtures are ordinary seeded, contract-bearing fns — no fixture kind
pub fn row_fixture(seed: u64, mut random: std.rand.Tape) -> Row
    requires { seed != 0 }
    ensures  { result.is_valid && result.len() > 0 }
{
    Row { id: random.u64(), name: random.str(8) }
}
```

Test-data rules: fixtures use the canonical seeded signature (shrink/replay applies); fixtures for untrusted input are `Tainted<Row>` so validation-boundary tests exercise the boundary (11 §3); fs/temp fixtures use doubles (`std.sys.MemFs`, `std.testing.TempDir`), not ad-hoc literals.

```
$ quasi check --project-delta
project delta (paginate)
  slot removed:  test layer in package:tools         (QUASI4604 — breaking, review event)
  key changed:   project.dialect quick → contracted  (additive, schema minor bump)
  verdict:       drift_verdict area=project — 1 review event, 2 fixes
```

## 6. Completeness ladder — cross-cutting columns (L5)

No new rung set, no parallel axis. Two dimensions ride `quasi check --grades` + `quasi debt` as columns beside the 5-tier spine — shape: `tier1: 62% tier3: 31% tier5: 7% | test: … | project: …`:

| Dimension | Column vocabulary (claimed for ledger §7, collision-audited) | Requirement by tier |
|---|---|---|
| `test` | `TEST1–TEST4`: incidental → declared → layered → regression-locked | `quick`: incidental OK; `contracted`: ≥1 declared test per public fn + per `fails` path + `requires` boundary; `proved`: + regression-lock + `model` for stateful services + `property` for non-trivial contracts |
| `project` | `PRJ1–PRJ4`: declared → layered → governed → reproducible | structure.* obligations present; manifest conforms to registered schema; scaffolding determinism verified |

Suite maturity is expressed **as the obligation families themselves** (coverage → composition → regression-lock), not a new ladder alphabet. Prefix claims collision-audited against `R0–R2` runtime tiers and eval-corpus `T1–T8` task ids; pending ledger §7 registration. `structure_verdict` and structural debt sit *beside* the tier ladder — a package can be tier-3-contracted **and** structurally healthy; `--next` suggests the cheapest combined action across both axes. Phase 0 measures these columns harness-side: the five evidence tiers (§10) are the runner-computed counterpart of the `test`/`project` columns, and tier escalation mirrors dialect escalation (→ 46 §7).

## 7. Diagnostic bands (ledger §3b)

| Band | Family | Examples |
|---|---|---|
| QUASI44xx | testing & test strategy | 4401 missing `covers` intent (warn); 4402 stale `covers`; 4403 suite-composition gap (ship gate); 4404 uncovered public item/error path; 4405 unlocked counterexample (tier 4+); 4406 no inferable layer |
| QUASI45xx | determinism & test data | 4501 service without double; 4502 wall-clock/unseeded random; 4503 unordered iteration in assertions; 4504 verdict instability (flaky); 4505/4506 fixture without seed/contract |
| QUASI46xx | project structure & lifecycle | 4601 missing surface module; 4602 unregistered manifest key; 4603 scaffold violates template invariants; 4604 structure drift (breaking) |

Codes assigned once, never reused (ledger §3); causal-trace anatomy (11 §12) reused for all. **Determinism contract:** same seed ⇒ same result, always — generalized to *all* test kinds. Every nondeterministic service a test `needs` has a named double (07 §1): `Clock`→`SimClock`; `Tasks`→`Tasks.Deterministic`; `Fs`→`MemFs`/`TempDir`; `Stdio`→`Stdio.Capture`; `Env`→`Env.Fixed`; `Process`→`Process.Scripted`; `Net`→`Net.Loopback`; `Log`→`Log.{Null,Capture}`. Flaky detection: same input hash → different verdicts across runs = `flaky-verdict` (QUASI4504), via store history. Detecting + storing instability is Quasi; triage policy is harness.

## 8. Decisions (ledger §2 renumbered)

| D# | Decision |
|---|---|
| **D186** | Test taxonomy: `layer:` clause (closed enum `unit\|integration\|model\|property\|regression`); inference defaults; declared-vs-incidental split; fixed order `intend → layer → covers → provide → @budget` |
| **D187** | Suite-composition obligations per `(tier, dialect)` enter 04 §3b with structural-hash identity |
| **D188** | Coverage + gap-driven generation: `covers` clause; matrix axes; `--test-delta`/`--test-drift` + `quasi test --derive` registered in 06 §6; debt `test-coverage` gap class |
| **D189** | Test-data: fixtures as seeded, contract-bearing `fn`s; doubles rule; shrink/replay; taint composition |
| **D190** | Determinism contract: named double per nondeterministic service; `determinism` obligation; flaky detection via verdict instability |
| **D191** | Regression classification: extend `test_verdict` (`classification`/`baseline`/`regression_of`/`flaky_evidence`); review events + decision log; suite results via generic envelope (L1) |
| **D192** | Test ladder folds into existing axes: per-tier requirement column; `--grades` test column; debt component; **no new rung set** (L5) |
| **D193** | Manifest-schema governance: manifest = typed/verified/versioned artifact; manifest-key registry is SSOT (type/default/range/introduced-in); add = additive/minor, remove/retype = breaking/major + `quasi rewrite`; each registration = review event + decision-log entry |
| **D194** | Structural obligation family `structure` (`.manifest`/`.surface`/`.test_layer`/`.dialect`/`.workspace`/`.manifest_keys`) enters 04 §3b; scaffolding verified at birth regardless of provenance; identity = hash of slot + key set + dialect |
| **D195** | `--project-delta` on `quasi check`, registered in 06 §6; additive-vs-breaking-at-structure-level classification surfaced here |
| **D196** | `structure_verdict` kind (06 §2 additive); JSON `kind` snake_case / prose kebab-case (L1) |
| **D197** | Scaffolding determinism: `quasi new` is a pure function (same template + options ⇒ byte-identical structure — no timestamps/seeds, sorted keys, deterministic ordering); templates are versioned packages; verdict is a store entry |
| **D198** | Diagnostic-band allocation registry: machine-readable claim-and-fallback registry extending 06 §6 + docs-as-data CI (fails on unregistered/colliding claims); claims 44xx/45xx/46xx |
| **D199** | Project health folds into existing axes: no new rung set; structural health = `structure_verdict` + `structural` debt dimension + structure-level review events (L5) |

## 9. Language-vs-harness boundary (L7)

| Quasi (compiler) | Harness (orchestration) |
|---|---|
| Taxonomy, `layer` inference, `covers` validation | When to run which layer (CI scheduling) |
| Coverage obligations + matrix computation | Prioritization beyond structural gaps |
| Suite-composition rules per `(tier, dialect)` | Flaky-tolerance policy (quarantine, who decides) |
| Fixture-determinism lint; regression classification + storage | Rewrite-or-accept a flaky test; budget allocation |
| Manifest-schema governance; scaffolding determinism | Template choice at runtime; restructure policy; autonomy |
| `--project-delta`/`--test-delta`/`--test-drift` | Accepting/rejecting structure-delta review events |
| Verdict shapes the tier gates read (§4: `test_verdict`, `structure_verdict`, `debt_verdict`) | Running the five evidence tiers (§10) and recording verdicts mechanically (`harness/run.sh`, `bench/run.sh`, `spikes/reproof/run.sh`) |

Rule of thumb: *"is this project well-structured, well-tested, correctly scaffolded?"* → Quasi. *"what should the agent do about it?"* → harness.

## 10. Phase-0 evidence tiers & recorded gates

The taxonomy above is the *language* side of testing; Phase 0 measures it from
the *harness* side with five evidence tiers (→ 46-testing-strategy.md — the
tier map's SSOT; gate-decision entries in ledger §12a–12d). Every gate is
mechanical — computed by a runner and committed as an artifact, never by feel
(§4 verdicts). Tiers are cumulative: a claim that fails a lower tier is not
promoted by a higher one.

| # | Tier | Certifies | Artifact | Gate (threshold) | Phase-0 verdict (recorded) |
|---|------|-----------|----------|------------------|---------------------------|
| 1 | unit | stage-0 host + spike still build and behave | `crates/`, `spikes/reproof/` | `cargo build && cargo test` exit 0 | baseline checks auto-run (repo playbook) |
| 2 | property | contracts hold across generated inputs, not just examples | §1a `layer: property` + canonical task T6 | property obligations exercised by ≥1 task/probe; decisions recorded | exercised via tiers 3–5 (protocol §6 matrix) |
| 3 | corpus | Layer S decidable per fragment; auto-discharges in practice | `corpus/layer-s/` + `MANIFEST.md` | ≥30 contracts incl. quantifier + induction cases; auto-discharge ≥60% (D6); re-prove <1 s | structure locked, measurement lands with the MANIFEST (ledger §12b); spike subset already **PASS: 97.0% / 56 ms** |
| 4 | harness | syntax usable by agents, over ≥3 iterations | `harness/` | exit 0; ≥3 recorded iterations with all three decision kinds | **PASS: 4 iterations** — ACCEPT / WARN-NORMALIZE / ACCEPT / REJECT (`results/INDEX.md`) |
| 5 | bench | the <1 s check+test claim survives a ~100k-line tree | `bench/`, `fixtures/monorepo/` | edit workload <1000 ms (`--gate-ms`), 3 samples × 2 workloads × 2 verbs | **PASS (structural)**: scaffold mode, medians full 13 ms / edit 12 ms (`results/phase0-baseline.*`) |

**Mapping to this note.** Tiers 1–2 certify the language surface directly
(`layer: unit` / `layer: property`, §1a); tier 3 measures the `covers`
obligation families (§2) on Layer-S contracts; tier 4 scores the canonical
8-task list (T1–T8) against candidate syntax forms; tier 5 times the
check+test verbs whose verdicts §4 defines. The compiler-side obligation
families and verdict kinds are what the harness-side gates *consume*; the
runner, scorer, and fixture generator stay harness-side (L7, §9).

**Thresholds that bind the gates** (mechanical, never hand-edited):

- **Harness per task** (protocol §5): reject = turns-to-done worsened ≥10%
  relative (`cand·10 ≥ base·11`) or ≥1 blocking acceptance-gate failure;
  warn-normalize = not rejected but form-consistency <90%; accept = not
  rejected and form-consistency ≥90%. Iteration aggregate: REJECT on ≥2 task
  rejects (or the same slug rejected across ≥3 recorded runs);
  WARN-NORMALIZE on exactly 1 reject or ≥1 warn-normalize; ACCEPT when all 8
  tasks accept.
- **Corpus / D6–D7**: <60% auto-discharge forces a Layer-S redesign (→ 09
  D6); a gate miss logs the D7 fallback — solver-only tier 3, tier-5 proofs
  cached separately — never silence (→ 09 D7; ledger §12b–c). The reproof
  spike is the measuring instrument: obligation identity = hash of statement
  + dependency set + solver config (§2 invalidation keys), so only edited
  contracts re-prove.
- **Bench**: gate = edit-workload median of combined check+test wall-clock
  <1000 ms (default `--gate-ms 1000`); Phase 0 runs in `scaffold` mode, so
  the verdict is structural, not a performance claim — real numbers land with
  Phase 1 `check`/`test` verbs on the same fixture (bench/README.md).
- **D5 watch metric**: ownership-diagnostic comprehension <70% triggers the
  `@derive(Copy)`-everywhere fallback discussion (protocol §5) — recorded,
  not gated, in Phase 0.

**Phase-0 mode caveat** (ledger §12d): the stage-0 compiler is a stub, so
harness/bench metric values are recorded eval inputs from protocol dry-runs,
not checker telemetry; the runner contracts do not change when real `quasi`
verbs land — only the metric source changes.

## See also

→ 18-consolidation-ledger.md (SSOT; §12 phase-0 gate decisions) · → 46-testing-strategy.md (phase-0 evidence tiers — §10) · → 05-agent-workflow.md §5 (syntax-eval harness) · → 04-verification-system.md §3b · → 06-compiler-architecture.md §2/§3/§6 · → 10-pseudocode.md §2/§13/§15 · → 11-new-ideas.md §5/§8/§10 · → 21-distribution-registry.md (templates are packages) · → 24-build-graph.md (`quasi.lock`) · → 33-structural-evolution.md · → 17-hot-reload.md (code vs structure gates compose)
