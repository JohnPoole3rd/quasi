<!--
Thanks for contributing to Quasi! Keep it to one idea per PR (a note, a crate,
a corpus fragment, a gate). Quasi is a compiler/language — correctness as a
compile-time fact — built by humans and agents side by side.

Fill in every section. Delete the guidance comments before submitting.
Start at README.md, docs/00-overview.md (knowledge-base map), SKILL.md (API),
and AGENTS.md (repo policy). Checks and decision convention below mirror
CONTRIBUTING.md §2 and §3.
-->

## What & why

<!-- One short paragraph: what changes and why. Link the note/ledger entry it
implements. Keep branches file-disjoint from parallel work
(kongchi/<run>/<lane> for agents; feat/…, fix/…, docs/… for humans). -->

## Change type

<!-- Check all that apply. -->

- [ ] Spec / language design (`docs/03`, `docs/04`)
- [ ] Corpus fragment (`corpus/layer-s/`)
- [ ] Harness / protocol (`harness/`, `docs/05`)
- [ ] Spike / gate experiment (`spikes/`)
- [ ] Fixture / generator (`fixtures/`)
- [ ] Onboarding docs (`SKILL.md`, `AGENTS.md`, `guides/`)
- [ ] Example app (`examples/`)
- [ ] Compiler crate (`crates/`)
- [ ] Docs / meta (`README.md`, `CHANGELOG.md`, `.github/`, …)

## Checks run

<!-- Run before pushing; CI runs the same gates on every push/PR
(.github/workflows/ci.yml) and a PR with failing checks does not merge.
Baseline toolchain: rustc, cargo, gcc (C linker), z3 — via Nix run packages. -->

Baseline (workspace root):

- [ ] `cargo build --workspace`
- [ ] `cargo test --workspace`

Repo gates:

- [ ] `sh harness/run.sh` — exit 0 = every planned iteration recorded
      (`harness/protocol.md`, `harness/results/`)
- [ ] `sh scripts/check-docs-as-data.sh` — guide cards / signature files vs source
- [ ] `sh scripts/check-format.sh` — final newlines, trailing whitespace, tabs
- [ ] `sh scripts/check-links.sh` — internal/external link integrity
- [ ] `sh scripts/check-corpus.sh` — Layer-S MANIFEST vs `corpus/layer-s/` fragments

Area-specific (check the ones this PR touches):

- [ ] fixtures — `sh fixtures/generate.sh` (idempotent: re-run byte-identical)
- [ ] spike — `sh spikes/reproof/run.sh` (prints gate numbers; exits non-zero
      on a gate miss unless the fallback is logged)
- [ ] corpus — `corpus/layer-s/MANIFEST.md` carries per-contract decidability +
      discharge verdicts

<!-- Inner loop while editing compiler code: quasi check → quasi test →
quasi prove (< 1 s incremental per edit); ship gate is check + test + prove +
lint. check/test/build never edit files — only lint --fix and rewrite do. -->

## Decision record

<!-- **Decisions are recorded, not absorbed.** Required if this PR touches
syntax, contracts, or a phase gate. Each entry records
date · decision · rationale · evidence · status (open / landed / superseded),
kept short. Check the kinds you touched and cite the ledger entry. -->

- [ ] **Syntax / form** — reject / warn-normalize / accept, computed
      mechanically from `harness/protocol.md` §5. Evidence in `harness/results/`
      (≥ 3 iterations per freeze cycle, all three decision kinds represented).
      Never hand-edit decisions into proposal files — the runner computes them.
- [ ] **Gate** (D6 auto-discharge ≥ 60%, D7 reproof < 1 s, …) — recorded in the
      `decisions/` gate-decision ledger (mirrors
      `docs/18-consolidation-ledger.md` §12). A missed gate logs its fallback
      (e.g. D7 → solver-only tier 3) — never silence, never a silent grade drop.
- [ ] **Spec / stance** — locked stances and registries in
      `docs/18-consolidation-ledger.md` (SSOT: where a note and the ledger
      disagree, the ledger wins — fix the note). Outcome logged back in
      `docs/09-open-questions.md`.
- [ ] **Contract hygiene** — weakening a `requires`/`ensures` or adding an axiom
      carries a decision-log entry with rationale (QUASI2100 axiom registration,
      QUASI2110 rationale lint); strengthening is safe to apply directly.

<!-- Decision entry: date · decision · rationale · evidence · status -->

## House rules

<!-- CONTRIBUTING.md §4. -->

- [ ] **Language vs harness** — compiler owns syntax, types, effects, ownership,
      contracts, verification, stdlib, pipeline, build verbs; orchestration,
      decisions, approvals, scheduling, autonomy stay in the wrapping harness.
- [ ] **Rust + shell only** — tooling is plain shell or Rust; no Python.
- [ ] **Generated artifacts are generated** — never hand-edit between
      `BEGIN GENERATED` / `END GENERATED` markers; edit the source of truth.
- [ ] **Docs are data** — guide cards (`guides/NN-<topic>.md`) are one screen,
      served by `quasi guide <topic>`; every diagnostic code is documented in
      its guide card, and codes are assigned once and never reused.
- [ ] **License** — project code GPL-3.0-or-later; code *written in* Quasi is
      unrestricted (example code is license-neutral).

## Reviewer notes

<!-- Anything the reviewer should look at first: risk, migration, tests added,
open questions. The human reviews specs and contracts; the checker reads
proofs. Syntax/form changes need harness evidence *before* merge (AGENTS.md §2). -->
