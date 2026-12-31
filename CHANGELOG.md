# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Per the release policy in [`RELEASE.md`](RELEASE.md), Phase 0 is the hypothesis
phase: it ships documentation, a contract corpus, and harness results — not a
tagged toolchain. All Phase-0 deliverables are therefore recorded under
[Unreleased](#unreleased) until the first tagged cut (`v0.1.0-alpha.1`, at
Phase 1); tagged cuts additionally carry the contract-derived changelog
entries required by the release gate.

## [Unreleased]

Phase 0 — spec & syntax freeze (the hypothesis phase), per
[`docs/08-roadmap.md`](docs/08-roadmap.md).

### Added

**Language & verification spec**

- **Language spec v0** — types, effects, ownership, contracts, and dialects
  (`docs/03-language-design.md`).
- **Layer S verification grammar frozen** — minimal grammar with quantifiers,
  datatype induction, predicate library, and SMT mapping
  (`docs/04-verification-system.md` §3a).
- **30-contract Layer-S benchmark corpus** — incl. quantifier/induction cases;
  per-contract SMT decidability checked and auto-discharge rate measured
  (D6 trigger: < 60% forces a redesign)
  (`corpus/layer-s/` + `corpus/layer-s/MANIFEST.md`).

**Syntax validation & reproof**

- **Syntax-eval harness + protocol** — task schema, scoring rules, thresholds,
  and corpus-coverage matrix (dialect escalation, FFI, taint, `intend`) run
  against the canonical 8-task list; 4 recorded syntax iterations
  (named-binding, intend-blocks, contract-delta, dialect-escalation) with
  reject / warn-normalize / accept decisions
  (`harness/protocol.md`, `harness/run.sh`, `harness/results/`;
  `docs/05-agent-workflow.md` §5).
- **Incremental-reproof spike** — pagination example, ~20 Layer-S contracts,
  Z3 auto-discharge; gates: ≥ 60% auto-discharge AND < 1 s wall-clock after a
  single contract edit — **both passed** (97.0% discharge, 56 ms re-prove);
  a miss would have triggered the logged D7 fallback, not silence
  (`spikes/reproof/`).

**Dogfood, onboarding & reference apps**

- **Synthetic dogfood fixture** — idempotent generator + committed ~100k-line
  benchmark monorepo (72 packages across 6 groups, mixed tiers)
  (`fixtures/generate.sh`, `fixtures/monorepo/`).
- **Onboarding docs** — `SKILL.md`, `AGENTS.md`, 15 guide cards
  (`guides/01`–`guides/15`, incl. `proofs`), and the generated signature-file
  format spec (`guides/16-signature-files.md`).
- **Three reference example apps written in the spec** (`examples/`) —
  `cli-service` (CLI w/ effects), `paginate` (paginated API w/ contract),
  `raced-replicas` (raced-replicas concurrency test); indexed by
  `examples/README.md` with run/check entry points.

**Phase-0 closure & infrastructure**

- **Gate-decision ledger** — D6/D7 and syntax-freeze decisions (`decisions/`).
- **Docs-as-data CI check** — guides and signature files vs. source
  (`scripts/`).
- **Phase-0 dogfood app** — one non-reference app exercising the new rung
  (`apps/`).
- **CI workflow** — rust build/test, harness, and docs gates
  (`.github/workflows/ci.yml`).
- **Threat model v0** — trusted / trusted-tested / proved per stage, plus the
  assumption register A1–A9 (`docs/43-threat-model.md`).
- **Release policy** — channels, tag scheme, promotion rules (`RELEASE.md`).
- **Benchmark harness** — check+test wall-clock measurement on the dogfood
  fixture (`bench/run.sh`, `bench/`).
- **Signature-file generator** (`tools/`).
- **Phase-0 audit report** — every roadmap "Done when" criterion with evidence
  or a logged fallback (`PHASE0-REPORT.md`).

**Knowledge-base expansion**

- **`docs/44-glossary.md`** — unified phase-0 vocabulary (types, effects,
  contract terms, dialects).
- **`docs/45-deprecation-policy.md`** — versioning + deprecation rules
  aligned with the release channels.
- **`docs/46-testing-strategy.md`** — phase-0 test tiers (unit / property /
  corpus / harness / bench gates).
- **`docs/47-preview-phase1.md`** — phase-0 → phase-1 handoff preview from
  the roadmap's next-phase scope.
- **`docs/48-diagnostics.md`** — error-message style, code scheme, and
  suggestion conventions for phase 0.
- **`docs/49-naming-conventions.md`** — casing/wording rules for packages,
  modules, types, contracts, dialects.
- **`docs/50-quickref.md`** — one-page phase-0 cheat sheet (syntax,
  contracts, check commands, key links).

**Governance & community files**

- **`CONTRIBUTING.md`** — branch/PR flow, check commands, decision-record
  convention.
- **`CODE_OF_CONDUCT.md`** — contributor expectations aligned with
  `CONTRIBUTING.md`.
- **`SECURITY.md`** — vulnerability disclosure policy aligned with the
  phase-0 threat model.
- **`.github/CODEOWNERS`** — phase-0 lane areas mapped to maintainer groups.
- **`.github/ISSUE_TEMPLATE/`** — bug-report + feature-request forms and
  config, aligned with `CONTRIBUTING.md` and the docs/48 diagnostics scheme.
- **`.github/PULL_REQUEST_TEMPLATE.md`** — PR template aligned with
  `CONTRIBUTING.md` checks + decision convention.

**Toolchain & repo hygiene**

- **`VERSION`** — canonical project version (`0.1.0-alpha`), single source of
  truth wired to the release-channel policy and `package.quasi`.
- **`rust-toolchain.toml`** — pinned Rust toolchain for reproducible stage-0
  builds.
- **`Makefile`** — wraps common tasks (build/check/test/docs/harness/bench/
  fixtures/spike) over the existing scripts.
- **`.gitattributes`** — LF normalization + diff/language attrs for `.quasi`,
  markdown, JSON, Makefile.
- **`scripts/new-package.sh`** — idempotent quasi package scaffold (manifest
  + module stub + contract stub).
- **`scripts/check-links.sh`** — validates markdown cross-links across
  `docs/`, `guides/`, and root files.
- **`editors/`** — asset index (`editors/README.md`) + Emacs major-mode stub
  (`editors/emacs/quasi-mode.el`) for `.quasi` files.

### Changed

- **`README.md`** — layout table and build section updated for the phase-0
  tree.
- **`docs/00-overview.md`** — knowledge-base map extended to cover the
  threat-model note (43), the phase-0 KB expansion (44, 45), and the new root
  policy files.
- **`.gitignore`** — consolidated entries for generated artifacts (build
  output, fixture scratch, example runtime data).
- **`quasi-cli`** — verb surface (start/learn · verify · ship families:
  `check` / `test` / `prove` / `build` / `run` / `bench` …) and `--help` text
  aligned with the phase-0 spec vocabulary; `check` accepts an optional
  positional path (interface-drift fix; bench probe matched).
- **`package.quasi`** — root manifest aligned with the phase-0 package/module
  model and example conventions; version cross-referenced with root
  `VERSION`.
- **`Cargo.toml`** — workspace metadata (descriptions, license) aligned with
  the phase-0 vocabulary.
- **`docs/08-roadmap.md`** — phase-0 section annotated with deliverable
  status + evidence pointers; later phases intact.
- **`docs/09-open-questions.md`** — synced with phase-0 outcomes (D6/D7
  status, D9 task-list sync).
- **`docs/18-consolidation-ledger.md`** — phase-0 decision entries recorded
  (SSOT sync).
