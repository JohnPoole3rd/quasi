# Quasi: Testing Strategy (Phase 0)

> Note 46 of the Quasi knowledge base. The **Phase 0 test strategy** — how the
> spec-and-syntax-freeze phase proves its claims. Organizes phase-0 verification
> into five tiers — **unit / property / corpus / harness / bench** — each with a
> committed artifact, a mechanical gate, and a recorded verdict. Operationalizes
> → 08-roadmap.md (Phase 0 deliverables + "Done when"), the test taxonomy in
> → 20-test-and-lifecycle.md §1a, the eval protocol in `harness/protocol.md`
> (→ 05-agent-workflow.md §5), the reproof gates in `spikes/reproof/run.sh`
> (→ 09-open-questions.md §D7), and the wall-clock benchmark in `bench/README.md`
> (P1-8, → 16-critique-fixes.md). Decisions live in the ledger,
> → 18-consolidation-ledger.md (SSOT).
>
> Boundary rule (→ 03-language-design.md): Quasi is strictly compiler/language;
> every runner, scorer, and fixture generator referenced here is harness-side
> tooling. The tiers below are how we *test the hypothesis*, not new language
> features.

---

## 1. Tier overview

Five tiers, ordered by what they certify. Every Phase-0 gate is mechanical —
computed from a runner's output, never by feel (→ 05 §5.3).

| # | Tier | Certifies | Lives in | Gate | Run |
|---|------|-----------|----------|------|-----|
| 1 | **unit** | the stage-0 Rust host and spike code still build and behave | `crates/`, `spikes/` | `cargo build && cargo test` exit 0 | workspace root |
| 2 | **property** | contracts hold across generated inputs, not just examples | spec (→ 04), corpus, harness T6 | property cases present + recorded decisions | via tiers 3–5 |
| 3 | **corpus** | Layer S is decidable per fragment and auto-discharges in practice | `corpus/layer-s/` + `MANIFEST.md` | ≥ 30 contracts; auto-discharge ≥ 60% (D6) | `spikes/reproof/run.sh`, corpus verdicts |
| 4 | **harness** | the syntax is usable by agents, over ≥ 3 iterations | `harness/` | exit 0; ≥ 3 iterations with all three decision kinds | `harness/run.sh` |
| 5 | **bench** | the < 1 s check+test claim survives a ~100k-line tree | `bench/`, `fixtures/monorepo/` | edit workload < 1000 ms wall-clock | `bench/run.sh` |

Tiers 1–2 are *host and language* correctness; 3–5 are *evidence* tiers — they
run the phase-0 deliverables and record verdicts. The tiers are cumulative: a
claim that fails a lower tier does not get promoted by a higher one.

## 2. Tier 1 — unit

**What it covers.** The stage-0 cargo workspace (8 crates under `crates/`) and
the self-contained reproof spike (`spikes/reproof/`, its own cargo package).
Stage-0 tests are inline `#[cfg(test)]` modules — no `tests/` directories yet;
integration-style tests land with real verbs in Phase 1 (→ 06-compiler-architecture.md).

**Gate.** `cargo build && cargo test` at the workspace root, plus
`cargo build --release --quiet && cargo test --release --quiet` inside
`spikes/reproof/` (both wired into the spike's `run.sh`). These are the repo's
baseline checks — they auto-run; no per-task duplication (repo playbook).

**Environment note.** The C linker (`gcc`) is a run package, not a repo dep:
without it `cargo test` fails at link time even when `cargo check` passes.
Fix the run package set, not the repo (→ repo playbook pitfalls).

**Phase-0 bar.** All workspace tests and spike tests pass. A red unit test
blocks every tier above it.

## 3. Tier 2 — property

**What it covers.** The `property` layer of the test taxonomy (→ 20 §1a):
canonical generator signature `(seed: u64, mut random: std.rand.Tape)`,
shrink/replay on failure, deterministic doubles via `provide`. In Phase 0 this
tier is *specified and exercised through the other tiers*, not yet implemented
in a compiler:

- **Spec surface.** Property cases are written in the language spec's test
  grammar (→ 03-language-design.md, → 04-verification-system.md); the
  `property` layer obligations (generator signature, shrink/replay) are the
  checker's contract for Phase 1.
- **Corpus exercise.** Property-shaped contracts (quantifiers, datatype
  induction) live in the Layer-S corpus — tier 3 measures their discharge.
- **Harness exercise.** Canonical task T6 ("fix a failing property test")
  scores budget/shrinking/diagnostic behavior against candidate syntax forms
  (`harness/protocol.md` §1); test-quality telemetry (assertion density,
  mutation score, anti-triviality on ≥ 3 fresh seeds) is recorded, not gated,
  in Phase 0 (protocol §3).
- **Example exercise.** `examples/` apps carry property-shaped tests as
  onboarding evidence (→ 08 Phase 0, deliverable 7).

**Gate.** Phase-0 bar: every canonical task's property obligations are
exercised by ≥ 1 task or probe in the coverage matrix (`harness/protocol.md`
§6), and ≥ 1 recorded iteration decision references property-test behavior
(T6 metrics). Phase 1 raises this to real `quasi test` property runs with
replay tokens (→ 20 §3 regression locks).

## 4. Tier 3 — corpus (Layer-S contracts)

**What it covers.** The 30-contract benchmark corpus at
`corpus/layer-s/NNN-<slug>.quasi` with `corpus/layer-s/MANIFEST.md` carrying
per-contract decidability + discharge verdicts. Required shapes: quantifier
cases and datatype-induction cases (→ 08 Phase 0 deliverable 2; grammar
frozen in → 04 §3a).

**Gates.**

| Gate | Threshold | Verdict source | Miss path |
|------|-----------|----------------|-----------|
| corpus size | ≥ 30 contracts, quantifier + induction included | `MANIFEST.md` count | add contracts before freeze |
| SMT decidability | checked per fragment | `MANIFEST.md` per-contract row | undecidable fragment → redesign note |
| auto-discharge | ≥ 60% discharged by Z3 | `spikes/reproof/run.sh` gate 1 | **D6 trigger**: < 60% forces Layer-S redesign (→ 09 D6); a spike miss logs the D7 fallback, not silence (→ 09 D7) |
| incremental re-prove | < 1 s wall-clock after one contract edit | `spikes/reproof/run.sh` gate 2 | D7 fallback logged to `.work/d7-fallback.log` |

**Repro.** `spikes/reproof/run.sh` (pagination example, ~20 Layer-S
contracts, Z3 auto-discharge) exits 0 when both gates pass *or* a gate miss
has been logged as a D7 fallback decision; exit 1 only when a miss went
unrecorded. The spike is self-contained (own `Cargo.toml`); it is evidence,
not product code.

**Phase-0 bar.** Corpus ≥ 30 contracts committed with MANIFEST verdicts, and
the spike either passes both gates or has a logged D7 fallback (→ 08 "Done
when").

## 5. Tier 4 — harness (syntax eval)

**What it covers.** The syntax-eval harness: `harness/protocol.md` (task
schema, scoring rules, thresholds, coverage matrix), `harness/tasks.tsv`
(canonical 8 tasks: scaffold CLI · add service+test · paginate a list · race
two requests · prove a contract · fix a failing property test · migrate a
package version · read-under-specification), `harness/baseline.tsv`,
`harness/proposals/*.prop`, recorded results in `harness/results/`.

**Gates.**

| Gate | Threshold | Verdict source |
|------|-----------|----------------|
| iteration count | ≥ 3 recorded iterations | `harness/results/INDEX.md`, rebuilt by `run.sh` |
| decision spread | all three kinds present across decisions: reject / warn-normalize / accept | `run.sh` computes decisions mechanically from thresholds (protocol §5) |
| runner contract | exit 0 = every planned iteration recorded with complete 8/8 per-task decisions | `harness/run.sh` |
| determinism | reruns byte-stable given same inputs (`HARNESS_DATE` pins the date) | protocol §7 |

**Scoring.** Per task, mechanically: turns-to-done, failed-verify (per verdict
kind — `prove` counts only for contracted-tier tasks), form-consistency (from
canonical-form verdicts, not regex). Decisions are never written into proposal
files — the runner derives them (protocol §4). Corpus-level triggers ride the
same ledger: D6 (discharge < 60%) and D5 (ownership-diagnostic comprehension
< 70%) are the quantitative bindings (protocol §5).

**Phase-0 mode.** The stage-0 compiler is a stub, so metric values are
recorded eval inputs from protocol dry-runs, not checker telemetry; the runner
contract is unchanged when real `quasi` verbs land — only the metric source
changes (protocol §7).

**Phase-0 bar.** `harness/run.sh` exits 0 with ≥ 3 iterations and all three
decision kinds recorded (→ 08 "Done when").

## 6. Tier 5 — bench (wall-clock gates)

**What it covers.** The "< 1 s check+test" claim, judged against the committed
synthetic dogfood monorepo at `fixtures/monorepo/` (~100k `.quasi` lines, 6
groups × 12 packages; generated by the idempotent `fixtures/generate.sh`).
`bench/run.sh` times `quasi check` + `quasi test` over two workloads — `full`
(throughput baseline) and `edit` (one deterministic comment line appended to
`core/ids/src/lib.quasi`: the gate workload) — and records medians + gate
verdicts mechanically into `bench/results/`.

**Gates.**

| Gate | Threshold | Verdict source |
|------|-----------|----------------|
| edit workload | < 1000 ms combined check+test (`--gate-ms`) | `bench/run.sh` summary, computed from the TSV |
| recording | 3 samples × 2 workloads × 2 verbs, exit 0, `results/INDEX.md` rebuilt | runner contract (same convention as `harness/run.sh`) |
| fixture idempotence | generator re-run byte-identical (repo playbook) | `fixtures/generate.sh` |

**Phase-0 mode.** The stage-0 CLI is a scaffold, so Phase-0 bench runs measure
harness plumbing and the gate verdict is *structural*, not a performance claim
(`scaffold` mode, `bench/README.md`). When Phase 1 lands real `check`/`test`
verbs, rerun against the same fixture — schema and verdict logic do not
change; CI may add `--strict` (→ 24-build-graph.md verb contract).

**Phase-0 bar.** Fixture + generator + bench runner committed and reproducible;
the performance gate itself is measured from Phase 1 onward (→ 08 Phase 1
"Done when" carries the real < 1 s criterion).

## 7. Cross-tier rules

1. **Verdicts, not vibes.** Every tier's gate is computed by a runner and
   committed as an artifact (MANIFEST rows, `results/` files, gate logs). A
   gate miss is a *recorded decision* — D6 redesign or D7 fallback — never
   silence (→ 09 §D6/§D7; → 20 §4 drift verdicts).
2. **Coverage matrix ownership.** The harness coverage matrix (protocol §6)
   is the single place that maps → 11 hypotheses (dialect escalation, FFI,
   taint, `intend`, …) to tasks or probes; → 20 §3 adds the compiler-side
   coverage-obligation families when real checking lands. A gap gets a probe
   task, not a footnote.
3. **Determinism everywhere.** Fixtures regenerate byte-identically; harness
   and bench reruns are byte-stable; property tests replay via seeded
   `Tape`. Non-deterministic tiers are the first thing to fail a gate audit.
4. **Generated scratch stays out of git.** Runner scratch (`spikes/reproof/.work/`,
   `harness/.tmp/`, `bench/.tmp/`, `scripts/out/`, `target/`) is gitignored;
   only verdict artifacts under `results/`, `corpus/`, `fixtures/monorepo/`,
   and `docs/` are committed (repo `.gitignore`).
5. **Tier escalation mirrors dialect escalation.** Quick-dialect claims need
   only tiers 1–2; contracted claims add tier 3; verified claims add the
   `quasi prove` gate (harness task schema, protocol §2). The tiers and the
   dialect ladder (→ 03-language-design.md) escalate together.

## 8. Running the whole strategy

```sh
cargo build && cargo test            # tier 1 — workspace baseline (auto-checked)
spikes/reproof/run.sh                # tiers 2–3 — D6/D7 gates on ~20 contracts
harness/run.sh                       # tier 4  — record ≥ 3 iterations, decisions
bench/run.sh                         # tier 5  — time check+test on the fixture
scripts/check-docs-as-data.sh        # docs-as-data CI check (docs/ lane)
```

Each runner exits 0 when its recordings are complete; non-zero means an
incomplete or malformed run (harness/bench convention: 0 = recorded,
1 = incomplete, 2 = data error). Phase 0 is done when tiers 1–5 all record —
`PHASE0-REPORT.md` audits the roadmap "Done when" criteria against these
artifacts (→ 08; report lane).

## 9. What this note does not claim

- No new test kinds, runners, or CI workflows are introduced here — the tiers
  are a *map* over the committed Phase-0 artifacts (→ 20 §0 "no new item
  kinds"; L7 compiler-not-platform).
- Phase-0 harness/bench metric values are eval inputs, not telemetry; the
  tier gates that depend on real compiler verbs become performance claims in
  Phase 1, with the same runners and schemas.
- Coverage percentages and mutation scores are Phase-0 *recorded* metrics;
  enforcement rides the debt machinery (→ 20 §3, L2) from Phase 1 on.
