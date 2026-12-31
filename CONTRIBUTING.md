# Contributing to Quasi

Thanks for contributing. Quasi is an AI-agent-optimized language — *correctness
as a compile-time fact* — and this repo is built by humans and agents working
side by side. Start at `README.md` for the pitch, `docs/00-overview.md` for the
knowledge-base map, `SKILL.md` for the API manual, and `AGENTS.md` for repo
policy.

## 1. Branch & PR flow

1. **Branch** off `main`. Keep branches focused: one concern, file-disjoint
   from parallel work. Agent runs use Kongchi branch naming
   (`kongchi/<run>/<lane>`); human branches are free-form
   (`feat/…`, `fix/…`, `docs/…`).
2. **Small, reviewable changes.** One PR = one idea: a note, a crate, a corpus
   fragment, a gate. Split unrelated changes.
3. **Run the checks** (§2) before pushing. CI runs the same gates on every
   push/PR (`.github/workflows/ci.yml`); a PR with failing checks does not
   merge.
4. **Describe the change** in the PR body: what and why, which checks you ran,
   and — if the change touches syntax, contracts, or a phase gate — the
   decision record that backs it (§3).
5. **Review.** The human is the reviewer of specs and contracts; the checker
   reads proofs. Syntax/form changes need harness evidence *before* merge
   (`AGENTS.md` §2). Decisions are recorded, not absorbed.

## 2. Checks — run before pushing

Baseline, at the workspace root. Toolchain: `rustc`, `cargo`, `gcc` (the C
linker — Rust test binaries fail to link without it) and `z3` for SMT work,
provisioned via Nix run packages; no repo flake.

```sh
cargo build --workspace   # build the 8-crate stage-0 host
cargo test  --workspace   # unit + doc tests
```

Repo gates — the local pre-push set (CI enforces the rust baseline plus the
harness and docs-as-data jobs):

```sh
sh harness/run.sh                # syntax-eval harness; exit 0 = every planned
                                 # iteration recorded (protocol.md, results/)
sh scripts/check-docs-as-data.sh # docs-as-data: guide cards, signature files,
                                 # and generated blocks vs the source of truth
sh scripts/check-format.sh       # formatting per .editorconfig rules (built-in
                                 # quasi defaults when absent); errors fail the
                                 # gate, warnings are advisory
sh scripts/check-links.sh        # markdown cross-links and #anchors resolve
                                 # across docs/, guides/, and root *.md
sh scripts/check-corpus.sh       # Layer-S corpus files vs MANIFEST
                                 # (numbering, slugs, contract headers)
```

The root `Makefile` wraps the same scripts (`make docs`, `make fmt-check`,
`make harness`, `make bench`, `make fixtures`, `make spike`; `make all` runs
the full set, `make help` lists them) — the scripts stay the source of truth.
Gate conventions are uniform: `--report PATH` / `--log PATH` / `-q` flags;
default reports land under `target/quasi/<gate>/` (git-ignored), ad-hoc
scratch under `scripts/out/` (also ignored); exit 0 pass · 1 findings ·
2 usage error.

Area-specific checks:

| Area | Check |
|---|---|
| fixtures | `sh fixtures/generate.sh` — idempotent: re-run must be byte-identical |
| spike | `sh spikes/reproof/run.sh` — prints gate numbers; non-zero exit unless fallback logged |
| corpus | `corpus/layer-s/MANIFEST.md` carries per-contract decidability + discharge verdicts |

Inner loop while editing compiler code: `quasi check` → `quasi test` →
`quasi prove` (< 1 s incremental per edit); ship gate is
`check + test + prove + lint`. `check`/`test`/`build` never edit files — only
`lint --fix` and `rewrite` do.

## 3. Decision-record convention

**Decisions are recorded, not absorbed.** Three places, by kind:

- **Syntax / form decisions** — reject / warn-normalize / accept, computed
  mechanically from the thresholds in `harness/protocol.md` §5. Evidence lands
  in `harness/results/` (≥ 3 iterations per freeze cycle, all three decision
  kinds represented). Never hand-edit decisions into proposal files — the
  runner computes them.
- **Gate decisions** (D6 auto-discharge ≥ 60%, D7 reproof < 1 s, …) — recorded
  in the `decisions/` gate-decision ledger, which mirrors
  `docs/18-consolidation-ledger.md` §12. A missed gate logs its fallback
  (e.g. D7 → solver-only tier 3) — never silence, never a silent grade drop.
- **Spec / stance decisions** — locked stances and registries live in
  `docs/18-consolidation-ledger.md` (the SSOT: where a note and the ledger
  disagree, the ledger wins — fix the note). Outcomes are logged back in
  `docs/09-open-questions.md`.

Each entry records **date · decision · rationale · evidence · status**
(open / landed / superseded), kept short. Contract hygiene is a decision event
too: weakening a `requires`/`ensures` or adding an axiom requires a
decision-log entry with rationale (QUASI2100 axiom registration, QUASI2110
rationale lint); strengthening is always safe to apply directly.

## 4. House rules

- **Language vs harness.** Quasi is strictly a compiler / language: syntax,
  types, effects, ownership, contracts, verification, stdlib, pipeline, and
  build verbs are the compiler's job. Orchestration, decisions, approvals,
  scheduling, and autonomy belong to the wrapping harness.
- **Rust + shell only.** Tooling is plain shell scripts or Rust — no Python.
- **Generated artifacts are generated.** Signature files, guide cards, and
  embedded signature blocks are CI-checked; never hand-edit between
  `BEGIN GENERATED` / `END GENERATED` markers — edit the source of truth.
- **Docs are data.** Guide cards (`guides/NN-<topic>.md`) are one screen,
  served by `quasi guide <topic>`; every diagnostic code is documented in its
  guide card, and codes are assigned once and never reused.
- **Doc sync travels with the change.** A spec/syntax/contract change is not
  done until every derived surface is synced in the same PR: the deep-dive
  notes (`docs/03`–`docs/04` for spec and grammar), the topic's guide card
  (registered in the `SKILL.md` §9 registry with a `> Deep dive:` line), any
  affected examples, and the decision record (§3) when a stance moved.
  `scripts/check-docs-as-data.sh` and `scripts/check-links.sh` fail on drift,
  so a synced PR passes all gates.
- **License.** Project code is GPL-3.0-or-later; code *written in* Quasi is
  unrestricted (example code is license-neutral).

## 5. Starting a new package

`scripts/new-package.sh <name>` scaffolds the canonical phase-0 package
skeleton (guides/05-packages.md, docs/10-pseudocode.md §15,
docs/20-test-and-lifecycle.md §1b). Idempotent by construction: content is
deterministic and existing files are kept, so re-running fills in only what
is missing and a second run produces no diff.

```
<name>/
├── package.quasi        # manifest: name, version, toolchain pin, license,
│                        # [deps], [project], [template]
└── src/
    ├── main.quasi       # binary entry stub (wiring only)
    ├── lib.quasi        # public-surface stub (`use <name>` exposes it)
    ├── contracts.quasi  # tier-3 requires/ensures sample + `test "it runs"`
    └── core/mod.quasi   # module-surface stub (types + pure core)
```

Options (full list: `scripts/new-package.sh --help`):

| Flag | Meaning | Default |
|---|---|---|
| `-k, --kind` | `lib` · `bin` · `workspace` | `lib` |
| `-d, --dialect` | `quick` · `contracted` · `proved` | `contracted` |
| `-V, --version` | package version | `0.1.0` |
| `-P, --pin` | toolchain pin (`quasi = "…"`) | `1.2` |
| `-L, --license` | SPDX license id | `GPL-3.0-or-later` |
| `-C, --root` | parent directory for the new package | `.` |
| `-f, --force` | overwrite scaffold-owned stubs | keep them |
| `-n, --dry-run` | report what would be written, touch nothing | — |

After scaffolding, run the §2 gates before the first push.
