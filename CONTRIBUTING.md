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

Repo gates — the same three jobs CI runs:

```sh
sh harness/run.sh          # syntax-eval harness; exit 0 = every planned
                           # iteration recorded (protocol.md, results/)
sh scripts/check-docs.sh   # docs-as-data: guide cards / signature files vs
                           # the source of truth
```

Area-specific checks:

| Area | Check |
|---|---|
| fixtures | `sh fixtures/generate.sh` — idempotent: re-run must be byte-identical |
| spike | `sh spikes/reproof/run.sh` — prints gate numbers; exits non-zero on a gate miss unless the fallback is logged |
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
- **License.** Project code is GPL-3.0-or-later; code *written in* Quasi is
  unrestricted (example code is license-neutral).
