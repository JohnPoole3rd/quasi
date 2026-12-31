# Quasi: Roadmap

Format borrowed from Rattle's roadmap: **every step says how you can tell that
it is done.** Phases are sequential but each ends with a shippable artifact.

The stage-0 compiler and toolchain are implemented in **Rust** (→
15-rust-bootstrap.md); the phases below run against that host and end at the
self-hosting exit criteria in → 15 §3. Stage×tier×phase mapping is the
canonical matrix in → 15 §3 (referenced, not restated here).

---

## Phase 0 — Spec & syntax freeze (the hypothesis phase)

**Goal:** the language on paper, its syntax validated on agents, its manual
shipped.

Deliverable status legend: `[x]` delivered — evidence pointer merged ·
`[-]` in progress — pointer names where the evidence lands.

Deliverables:
- `[-]` Language spec v0 (types, effects, ownership, contracts, dialects) — `03`.
      In progress: draft covers all five areas — `docs/03-language-design.md`
      §2 (types), §3 (effects), §4 (ownership), §5 (contracts), §9 (dialects);
      the v0 freeze pass is running (spec lane).
- `[-]` Spec language Layer S frozen — `04` §3a: minimal grammar (quantifiers,
      datatype induction, predicate library, SMT mapping) **+ 30-contract
      benchmark corpus** (incl. quantifier/induction cases) committed; SMT
      decidability checked per fragment; auto-discharge rate measured against
      the corpus (D6 trigger: < 60% forces a redesign).
      In progress: grammar specified in `docs/04-verification-system.md` §3a
      and exercised by the spike's `spikes/reproof/src/grammar.rs`; the
      corpus lands at `corpus/layer-s/NNN-<slug>.quasi` +
      `corpus/layer-s/MANIFEST.md` (per-contract decidability + discharge
      verdicts).
- [x] Syntax eval harness + **protocol** (task schema, scoring rules,
      thresholds, corpus coverage matrix incl. → 11's hypotheses: dialect
      escalation, FFI, taint, `intend`) running against candidate syntax
      versions; canonical task list (synced with → 09 D9 and → 05 §5):
      scaffold CLI · add service+test · paginate a list · race two requests ·
      prove a contract · fix a failing property test · migrate a package
      version · read-under-specification (couplet-style);
      reject/warn-normalize/accept decisions recorded — `05` §5.
      Evidence: `harness/protocol.md`, `harness/run.sh`, `harness/tasks.tsv`
      (all 8 canonical tasks T1–T8); 4 recorded iterations with
      reject/warn-normalize/accept decisions — `harness/results/INDEX.md`
      (≥ 3 required).
- [x] Incremental-reproof spike (→ 16-critique-fixes.md experiments #1):
      pagination example, ~20 Layer-S contracts, Z3 auto-discharge; gates:
      ≥ 60% auto-discharge, < 1 s wall-clock after a single contract edit.
      **Runs before Phase 1 commits** — a miss triggers the D7 fallback
      (→ 09 D7) instead of a Phase 1 surprise.
      Evidence: `spikes/reproof/` — 20 contracts in `contracts/`, both gates
      driven by `run.sh`; passed at 97.0% auto-discharge / 56 ms re-prove
      (`spikes/reproof/README.md`); no D7 fallback needed.
- [x] Synthetic dogfood fixture (P1-8): generated, committed ~100k-line
      benchmark monorepo (many packages, mixed tiers) — the corpus the
      "< 1 s check+test" gates are measured against in Phases 1–2.
      Evidence: `fixtures/generate.sh` (idempotent generator) +
      `fixtures/monorepo/` — ~102k lines across 788 files; 12 apps + shared
      core/domain/edge/services/verified packages.
- [x] `SKILL.md`, `AGENTS.md`, guide cards (15 topics incl. `proofs`), and
      generated signature-file format — `05` §1–2.
      Evidence: `SKILL.md`, `AGENTS.md`, `guides/01-language.md` …
      `guides/15-proofs.md` (15 topics), plus `guides/16-signature-files.md`
      (signature-file format spec).
- [x] Three reference example apps written *in the spec* (CLI w/ effects,
      paginated API w/ contract, raced-replicas concurrency test) — the
      "paste this prompt" onboarding test passes on paper.
      Evidence: `examples/cli-service/` (needs/fails/provide + doubles),
      `examples/paginate/` (requires/ensures contract),
      `examples/raced-replicas/` (race layer) — indexed in
      `examples/README.md`; gated by `examples/check-examples.sh` (Layer S
      parse per docs/04 §3a-i, canonical names, README/source parity).

**Done when:** an agent reading only the spec + skill file can write a
compilable-looking program in the target syntax with ≤ 1 syntax error class
per 100 lines, the eval harness has run ≥ 3 syntax iterations, the Layer S
corpus auto-discharge gate is met (or the D7 fallback is logged), and the
reproof spike passed its gates.

**Gate status:** harness has 4 recorded iterations with decisions (≥ 3 —
`harness/results/INDEX.md`); the reproof spike passed both gates (97.0% ≥
60% auto-discharge, 56 ms < 1 s — `spikes/reproof/README.md`), so the D7
fallback did not fire; the corpus-level D6 measurement lands with the corpus
MANIFEST (in progress above). The end-of-phase audit lands at
`PHASE0-REPORT.md`.

## Phase 1 — MVP compiler (tiers 1–3 live)

**Goal:** the fast loop exists. Types, effects, ownership, totality
attributes, contracts + SMT auto-discharge, incremental store, CLI, LSP.
(Tier assignment per the canonical stage×tier×phase matrix — → 15 §3; the v1
cut line is tiers 1–3, SMT-only — see Resourcing below.)

Deliverables:
- [ ] Parser → HIR → MIR with formal semantics doc (MIR is the trust hinge;
      ownership facts assumed sound — → 06 §1).
- [ ] Store-backed incremental engine: verdicts, schema versioning +
      migration policy (→ 06 §2), selective tests, cache outside project,
      `--json` on every verb.
- [ ] Ownership checker (linear-by-default, call-site modes, no lifetimes) +
      diagnostics that name the fix.
- [ ] Effects: `needs`/`fails`/`provide`, compile-time service resolution,
      `?`/`??`/`catch`, `defer`/`errdefer` (reverse-order handlers on every
      exit path — → 03 §5).
- [ ] Totality attributes `#[total]`/`#[never_panics]`/`#[unconfined]` with
      measure-based termination checking (measures optional, auto-suggested
      — → 04 tier 2).
- [ ] Contracts: `requires`/`ensures` on Layer S + SMT auto-discharge +
      open-goal printing (tier 3 at minimum depth; deepened in Phase 2).
- [ ] `quasi` CLI per the registry (→ 06 §6): new/check/test/build/run/lint +
      `guide`/`map`/`show`/`pkg search` offline; `quasi test <filter>` for
      single-test iteration.
- [ ] Native backend (Clang/LLVM) + WASM backend; install scripts (SHA-256,
      home dir, no root); macOS arm64 + Linux x86-64/arm64.
- [ ] Std core services + doubles (std.sys.MemFs, std.sys.Clock.Test/Fixed,
      std.tasks.Tasks.Deterministic, std.sim.SimClock,
      std.testing.TempDir) + pure helpers (Blood's everyday set).
- [ ] LSP + editor matrix (VS Code first-party; Zed, Neovim, Sublime via the
      same protocol — MVP cut per Resourcing below).

**Done when:** the three reference apps build, check, test, and run; the
`blood check`-equivalent numbers are beaten or matched, measured on the
committed dogfood fixture (→ Phase 0): one-line change → < 1 s check+test on
the ~100k-line fixture; `--grades` reports tier mix.

## Phase 2 — Verification depth (tier 3 deepened; tier 4 live)

**Goal:** contracts and exploration are real, incremental, and agent-drivable.

Deliverables:
- [ ] `requires`/`ensures` on Layer S; obligation generation over MIR;
      auto-discharge pass (borrow facts + SMT); open-goal printing with known
      facts; stable goal IDs; `quasi prove --goals`; proof-object IR with
      re-check path (`quasi prove --check` — → 06 §3).
- [ ] Operator obligations by default: overflow, div-by-zero, index bounds,
      cast fit; explicit `@overflow(wrap)` / `@nan` opt-ins.
- [ ] Concurrency obligations: no-blocking-service-call-while-holding-a-lock
      (incl. re-entrant acquisition, async/channel hand-off) + scheduler
      termination tied to the `std.tasks.Tasks.Deterministic` contract
      (→ 04 §3b).
- [ ] Property tests: `std.rand.Tape` generators, seeds, shrinking,
      `--replay`, `--fuzz`, `--trials`, `--shrink-probes`, `--timeout`;
      contract-covers-test skipping (store-recorded auditable obligation —
      → 06 §2, reported not hidden).
- [ ] Model checking: `quasi verify` over finite models with recorded
      model-extraction semantics (bounded params, state-space bounds,
      heap/string modeling — → 04 tier 4); `model "name" (…)` item form.
- [ ] Refinement workflow: `quasi refine --against REF`; reference-impl +
      N-optimized-impls obligation set at MIR-level-or-higher (zlib-pattern
      demo).
- [ ] Contract hygiene tooling: `--contract-delta` annotations, axiom-added
      flags, `quasi axioms` register.
- [ ] Incremental reproof: obligation identity + invalidation graph
      (→ 04 §3b / → 06 §3); obligation-level content-addressed caching.
- [ ] **Async proof track:** background proving workers (fleet-shaped,
      → 11 §6) absorb first-time deep proofs; `quasi prove --fleet-summary
      --json` (→ 06 §3).

**Done when:** the pagination example from `03` goes tier 1 → tier 4 with
< 5 agent turns per rung (measured by the Phase 0 harness protocol); a
property test finds a seeded pagination bug and shrinks it to 1 row with a
replay token (Blood's demo, reproduced); **and the blocking reproof gate
passes: edit one contract → only the affected obligations re-prove, < 1 s
wall-clock (the D7 named demo — a miss here triggers the logged D7 fallback,
solver-only tier 3, not a silent grade drop — → 09 D7).**

## Phase 3 — Ecosystem & depth (tier 5 live)

**Goal:** the language is a platform; top-rung verification works.

Deliverables:
- [ ] Ghost fields / invariants; constructor proof obligations; runtime-zero
      cost verified by codegen inspection.
- [ ] Law-carrying traits + `laws` pack (Ord/Monoid/Functor/...); proved or
      auto-discharged; `quasi laws --trait`.
- [ ] `@derive` family: Json, Eq, Show, Copy, cli.Command, http.Api
      (router+client, socket-free tests), sql.Row; `layer` service impls.
- [ ] First-party packages: `ui` (native GPU), `tui`, `sql`+`bsqlite`, `http`,
      formats, compression, `schedule`/`cache`/`ratelimit`/`pool` infra set.
- [ ] Package system complete: lock, toolchain pinning, offline catalog,
      `--frozen`, `rewrite`/`api-diff`/`UPGRADE.md` migration.
- [ ] Playground (browser prove-and-run); examples catalog generated from
      repo; FUNCTIONALITY-CHECKLIST.yaml public.
- [ ] `couplet`-style under-specification finder in-repo.

**Done when:** a new agent (fresh context, skill file only) ships a tested
CLI+HTTP service with contracts and one proved law, using only the shipped
skill + guide + offline catalog; checklist YAML published.

## Phase 4 — Frontier (proofs to the bytes, scale)

**Goal:** Rattle's endgame + Blood's scale, together. Split into three
sub-phases so no single stretch is a research black hole (P1-6):

**4a — Verified backend.**
- [ ] Refinement theorem (MIR→machine code preserves meaning) for x86-64
      Linux — the LLVM path is trusted-tested until this lands (→ 06 §1
      threat model); formal ISA/OS model tested against real hardware.
- [ ] Threat model published (trusted/trusted-tested/proved per stage,
      Rattle pattern).

**4b — Self-hosting complete.**
- [ ] Compiler in Quasi (`qtc-quasi`); bootstrap; **byte-identical rebuild**
      goal (two O3 builds match); reproducible-build infra from Stage 2
      (→ 15 §3 matrix).

**4c — Scale & surface (each independently deferrable).**
- [ ] ARM64 + Windows models; GPU targets (PTX, SPIR-V; StableHLO later).
- [ ] Python interop (wheels, NumPy/PyTorch-operator pattern) — later.
- [ ] Cloud/deploy surface (containers, functions, health checks) — later.
- [ ] 1.0 stability policy: store + rewrite tooling carry migrations; API
      freeze announced.

**Done when:** 4a: a verified Quasi program's backend guarantee is stated as
a refinement theorem with a published trust chain. 4b: two clean O3 builds of
the whole repo match byte for byte. 4c: each shipped surface has a contract +
double + example per the stdlib rules (→ 07).

---

## Resourcing & scope (P1-6)

Honest headcount/timeline math — the plan's biggest omission otherwise.

**Assumptions.** Core team of **5–8 engineers** (3 compiler, 2 verification,
1–2 tooling/ecosystem, 1 lead/spec) plus an agent fleet for scaffolding,
fixture generation, and eval runs. "Quarter" = 13 working weeks.

**Calendar estimate per phase** (sequential, but each ends shippable):

| Phase | Calendar | Notes |
|---|---|---|
| 0 — spec & syntax freeze | 1 quarter | spec lead + harness; spike work in parallel |
| 1 — MVP compiler | 2–3 quarters | parser→MIR, store, 3 checkers, CLI, LSP, LLVM+WASM, std core — the 6–18 person-year crunch zone |
| 2 — verification depth | 2 quarters | obligations, reproof, async track, model checking |
| 3 — ecosystem & depth | 2–3 quarters | tier 5, law packs, first-party packages, playground |
| 4 — frontier | 3–4 quarters | split 4a/4b/4c above; 4c items independently deferrable |

Total: ~2.5–3.5 years calendar, ~10–15 person-years. Slippage rule: a phase
overruns by > 1 quarter → cut scope from the MVP cut list below before
adding headcount.

**v1 minimum (the cut line):** tiers 1–3 (typed → promised → contracted),
SMT-only auto-discharge (no dependent kernel), native backend (LLVM),
store-backed incremental engine, CLI + LSP, std core + doubles. Everything
else is phase-scheduled, not v1-blocking.

**MVP cut list (defer, don't drop):**

- 1 first-party editor integration (VS Code); Zed/Neovim/Sublime validated
  via the same LSP protocol but not first-party-supported at v1.
- WASM backend: built in Phase 1 but *certified* (install + run gates) in
  Phase 3 if schedule slips.
- GPU targets, Python interop, cloud surface: Phase 4c or later.
- `profile` verb: ship as `bench` + store queries until Phase 3.

---

## Continuous tracks (every phase)

- **Agent evals** gate every syntax/format/diagnostic change (Blood policy);
  the Phase 0 harness protocol (task schema, scoring, thresholds) is the
  measuring stick for every gate above, incl. "< 5 agent turns per rung".
- **Release channels (P2-7):** continuous track per phase — `0.x` alpha tags
  from Phase 1, beta tag at each phase's "Done when" gate, canary/nightly
  between; feedback from external users captured as decision-log entries
  (→ 11 §5) and fed back through the eval harness, not ad-hoc issues only.
- **Benchmarks** ship in repo; speed claims reproducible via `bench`/`profile`;
  the Phase 0 dogfood fixture is the standing benchmark corpus.
- **Docs-as-data**: signature files + guide cards CI-checked against source;
  the CLI registry in → 06 §6 is cross-checked the same way (notes can't
  drift from the registry).
- **Threat model** updated with every phase; `quasi axioms` kept honest.
- **Dogfood app per phase** (Blood's bgrep/bfd/bjq pattern): each phase ends
  with one **non-reference** app — agent-built, not core-team-built — that
  exercises the new rung and feeds the release-channel loop above.
