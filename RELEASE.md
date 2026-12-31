# Quasi — Release Policy

> How Quasi ships: release channels, tag scheme, promotion rules, and the
> feedback loop. This file operationalizes the **Release channels (P2-7)**
> continuous track in `docs/08-roadmap.md` (fix P2-7 in
> `docs/16-critique-fixes.md`) and the Release Gate in
> `docs/21-distribution-registry.md`. SSOT for decisions:
> `docs/18-consolidation-ledger.md`.

Scope: the stage-0 Rust-host toolchain (the `quasi` binary) **and** Quasi
packages published from it. Both follow the same channel set.

## 1. Channels

Five channels — the same set as the `[release] channel` manifest key
(`docs/21-distribution-registry.md` §1a). The channel is *metadata*:
promotion is a harness event, never a hand-edited manifest field.

| Channel | What it is | Cadence | Tag form | Audience |
|---|---|---|---|---|
| `nightly` | snapshot of `main` | daily (or every merge, whichever is quieter) | none — floating build | evaluators, early adopters |
| `canary` | per-merge build of `main` | every merge | none — floating build | dogfood apps, harness runs |
| `alpha` | `0.x` milestone cut | within a phase, at deliverable-group boundaries | `v0.<phase>.0-alpha.<n>` | external testers |
| `beta` | phase-gate cut | exactly at a phase's "Done when" gate | `v0.<phase>.0-beta.<n>` | external testers, integrators |
| `stable` | semver promise | from 1.0 (phase 4c) on | `v<major>.<minor>.<patch>` | everyone |

Rules:

- **No tags before Phase 1.** Phase 0 is the hypothesis phase (spec + syntax
  freeze); it ships docs, corpus, and harness results — not a tagged
  toolchain.
- **`0.x` alpha tags start at Phase 1** (`docs/08-roadmap.md`, continuous
  tracks): the first cut is `v0.1.0-alpha.1` when the MVP lane first lands a
  buildable workspace.
- **Beta tags land at phase gates.** A beta is cut only when the phase's
  "Done when" criteria pass — or a logged fallback exists (e.g. the D7
  reproof fallback, `docs/09-open-questions.md`). A gate miss with no logged
  fallback blocks the beta.
- **Canary/nightly live between tags.** Continuous builds keep feedback
  flowing between alpha/beta cuts; they are never tagged and carry no
  stability promise.
- **1.0 stability policy** (phase 4c, `docs/08-roadmap.md`): store + rewrite
  tooling carry migrations; the API freeze is announced before the `stable`
  channel opens.

## 2. Tag & version scheme

- Tag version = `0.<phase>.0-<channel>.<n>`: `<phase>` is the roadmap phase
  that produced the cut, so the tag itself says which gate it answers to.
- Within a channel cut, versions are **contract-derived**
  (`docs/11-new-ideas.md` §2): bump semantics come from the contract diff,
  not from taste:

| Change | Bump |
|---|---|
| `requires`/`ensures` weakened; axiom added | MAJOR |
| `requires`/`ensures` strengthened; new public item (additive) | MINOR |
| no contract delta (refactor only) | PATCH |

- Every tagged cut carries a `release_verdict` (`docs/21` §6):
  content-addressed `rel-…` id, artifact hashes + signatures, grades,
  derived changelog, provenance. Install artifacts ship with SHA-256
  checksums (home-dir install, no root — phase 1 deliverable).

## 3. Promotion is harness-driven

Publishing goes through the Release Gate — `quasi pkg publish` *is* the gate
(`docs/21` D122). A cut is `release-ready` only when the REL rungs pass:

1. **REL1 built** — artifact compiles; hash + provenance captured;
   reproducible check.
2. **REL2 consistent** — version derived & manifest agrees; changelog
   derived; deps/lock resolve.
3. **REL3 covered** — surface meets `floor`; grades recorded; docs fresh;
   error coverage.
4. **REL4 budgeted** — `@budget` on the public surface; debt within ceiling.
5. **REL5 shippable** — obligations discharged; signed; `release-ready`;
   published with provenance.

Channel promotion (canary → alpha → beta) is recorded as a decision-log
entry (`docs/11-new-ideas.md` §5: actor, delta, rationale); humans approve
the gate, the harness does the motion. Re-cutting a channel (e.g. `beta.2`
after a gate re-run) increments `<n>` — tags are never moved or deleted.

## 4. Feedback loop

External feedback is captured as **decision-log entries** (`docs/11` §5),
not ad-hoc issues only, and is fed back through the syntax-eval harness
(`docs/05-agent-workflow.md` §5), not absorbed silently:

1. Feedback arrives (issue, dogfood report, harness run).
2. It is recorded as a decision-log entry with actor + rationale.
3. Feedback affecting syntax/format/diagnostics is gated by an eval-harness
   iteration; the reject / warn-normalize / accept decision is recorded.
4. The outcome lands in the next channel cut's derived changelog.

Each phase ends with one **non-reference dogfood app** (agent-built,
`docs/08-roadmap.md` continuous tracks) that exercises the new rung and
feeds this loop: the fixture + reference examples are the showcase surface,
the dogfood app is the feedback surface.

## 5. Per-phase channel plan

| Phase | Gate (beta trigger) | Channel cuts |
|---|---|---|
| 0 — spec & syntax freeze | spec + Layer S corpus + harness + spike gates land | none (docs only) |
| 1 — MVP compiler | three reference apps build/check/test/run on the dogfood fixture; < 1 s check+test on a one-line change | `v0.1.0-alpha.*` → `v0.1.0-beta.*` |
| 2 — verification depth | pagination tier 1 → 4 at < 5 agent turns per rung; blocking reproof gate (< 1 s) or logged D7 fallback | `v0.2.0-alpha.*` → `v0.2.0-beta.*` |
| 3 — ecosystem & depth | fresh agent ships a tested CLI+HTTP service from skill + guide alone; functionality checklist published | `v0.3.0-alpha.*` → `v0.3.0-beta.*` |
| 4 — frontier | 4a refinement theorem + threat model; 4b byte-identical rebuild; 4c API freeze announced | `v0.4.0-alpha.*` → `v0.4.0-beta.*` → `v1.0.0` (stable opens) |

Nightly/canary run continuously in every phase, including phase 0.
