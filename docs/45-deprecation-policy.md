# Quasi: Deprecation Policy

> Note 45 of the Quasi knowledge base. The **versioning + deprecation rules**,
> aligned with the release channels in `RELEASE.md` (Release channels P2-7,
> → 08-roadmap.md continuous tracks; fix P2-7 in → 16-critique-fixes.md).
> Operationalizes three existing sources of truth and adds nothing new to
> them: → 11-new-ideas.md §2 (contract-derived versioning), → 07-stdlib-ecosystem.md
> §3 (publishing & deprecation lifecycle), → 33-structural-evolution.md §5
> (versioning fold: stability levels, `#[deprecated]`, `#[since]`, `#[evolve]`).
> Catalog events route through → 21-distribution-registry.md (yank/deprecate
> under `--package-delta`); decisions live in the ledger,
> → 18-consolidation-ledger.md (SSOT).
>
> Scope: the stage-0 toolchain surface **and** published Quasi packages —
> both follow the same channel set (`RELEASE.md` §1). Orchestration around
> releases (scheduling, approval flows) belongs to the wrapping harness
> (→ 00-overview.md "Scope") and is out of scope here.

---

## 1. Principles

Five rules this policy never bends on:

1. **Deprecation is a compile-time fact.** A deprecated item is marked in
   code (`#[deprecated(since, successor, note)]`, → 33 §5) *and* in the
   catalog (`pkg deprecate NAME --successor X --note "..."`, → 07 §3), so an
   agent can grep it — not a convention buried in prose.
2. **Bumps are derived, never tasted.** Version semantics come from the
   contract diff (`requires`/`ensures`/axiom delta, → 11 §2); `quasi check
   --version-impact` fails CI when the manifest disagrees with the derived
   version.
3. **Removal always has a successor.** Deprecation without a successor is a
   diagnostic (QUASI2310, → 33 §5); migration notes ship via `quasi rewrite`
   (`api-diff.txt` + `UPGRADE.md`, → 07 §3).
4. **No back-compat promises before 1.0** (D10, → 09-open-questions.md), but
   stability levels (`#[stable(experimental|beta|locked)]`, → 33 §5) give
   item-level change-tolerance promises even in `0.x`; the store + rewrite
   tooling carry migrations, not frozen APIs.
5. **Every deprecation decision is logged.** Actor + delta + rationale as a
   decision-log entry (→ 11 §5), fed back through the harness loop
   (`RELEASE.md` §4), never absorbed silently.

## 2. Versioning rules — what a bump means

The derivation table (→ 11 §2) is the single source for bump semantics; this
note maps it onto the release channels (`RELEASE.md` §1–2):

| Contract delta | Bump | Channel consequence |
|---|---|---|
| `requires` weakened (caller owes more) | MAJOR | stable-only promise; in `0.x` cuts, allowed with a logged decision |
| `ensures` weakened (promises less) | MAJOR | same as above |
| axiom added | MAJOR | trust surface changed; downstream proofs inherit it (→ 04 tier 5) |
| `requires`/`ensures` strengthened | MINOR | additive; safe on any channel |
| new public item, no delta on existing | MINOR | additive; safe on any channel |
| no contract delta (refactor only) | PATCH | safe on any channel |

Mechanism: `quasi pkg version --from X.Y.Z --to HEAD` reads the stored
`--contract-delta` diffs, applies the table, emits the semver plus
`api-diff.txt` and `UPGRADE.md` notes (→ 07 §3 migration tooling). Tags are
`v<major>.<minor>.<patch>` on `stable` and `v0.<phase>.0-<channel>.<n>` on
alpha/beta cuts (`RELEASE.md` §2); re-cutting increments `<n>` — tags are
never moved or deleted.

## 3. The deprecation lifecycle

Post-1.0 lifecycle (→ 07 §3), three stages; each stage is a checked fact, not
a calendar wish:

| Stage | What happens | Checked by |
|---|---|---|
| **1. Mark** | `#[deprecated(since: "X.Y.Z", successor: S, note: "...")]` in code; `pkg deprecate NAME --successor S --note "..."` in the catalog + guide cards; decision-log entry (→ 11 §5). `quasi lint` warns on use. | successor existence + conformance (successor-conformance facet, → 33 D27); QUASI2310 if no successor |
| **2. Keep** | Item stays usable for **≥ 2 minor versions** (stable channel) — existing locks keep resolving; migration path generated via `quasi rewrite --to X.Y.Z --apply`. | deprecation-lifecycle counting (`--evolution-coverage`, → 33 §5) |
| **3. Remove** | Removal lands in a **MAJOR** cut; contract-derived versioning makes it a derived MAJOR when contracts change (→ 11 §2). Yank the superseded versions if the catalog should stop listing them: `pkg yank NAME@VERSION` unlists but keeps the record — not a fresh-pin target, existing locks keep resolving (→ 21). | `--version-impact` agrees with the derived version; `--evolution-delta` classifies the removal safe vs breaking with migration notes |

**Pre-1.0 (`0.x`, phases 0–3).** The two-minor keep window is a *stable-channel*
promise. On alpha/beta cuts the rule relaxes to its minimum: successor +
`note` still required (QUASI2310), `quasi lint` still warns, and the
deprecation is still decision-logged — but removal may land in the next cut
with the rationale recorded. This is D10 made concrete: migrations are carried
by tooling, not by frozen APIs.

**Phase 0 caveat.** Phase 0 ships docs, corpus, and harness results — no
tagged toolchain (`RELEASE.md` §1 rules). Deprecation machinery here means:
write the mark, log the decision, keep the vocabulary consistent across notes.

## 4. What can be deprecated

Every surface that carries a version promise has a deprecation route:

| Surface | Route | Source |
|---|---|---|
| Public item (fn/type/field/variant) | `#[deprecated(...)]` + `#[since(X.Y.Z)]` introduction metadata | → 33 §5 |
| Contract | weakening = MAJOR (review event); additive extension = `#[evolve(mode: extend)]` (optional, D24) | → 11 §2, → 33 §5 |
| Published package version | `pkg yank` (unlist) / `pkg deprecate` (migration mark) — catalog-state events under `--package-delta` | → 07 §3, → 21 |
| Stdlib module | catalog `pkg deprecate` + guide-card update; `quasi lint` warns | → 07 §1/§3 |
| SDK / embedding seam | removal/renames require deprecation first; bare removal → QUASI2661, rename without rewrite guidance → QUASI2663 | → 32 (D283) |
| Plugin / seam | same lifecycle applies to plugins; `quasi lint` warns on deprecated plugin/seam usage | → 37 |
| Persisted schema | `migrate { keeping … }` + migration-plan obligation; schema evolution without a plan → QUASI2320 | → 26, → 33 §5 |
| CLI flag / diagnostic text | breaking for scripts: rides the review-event path; diagnostics changes gated by an eval-harness iteration | `RELEASE.md` §4, → 05 §5 |

## 5. Machine enforcement

The policy is only real if the checker holds the line. Existing machinery
(→ 33 §5, → 18 §4a/§5):

- **`quasi lint`** — warns on use of deprecated items; QUASI2340 for missing
  evolution metadata (lint).
- **Verifier facets** — stability-conformance, successor-conformance,
  deprecation-lifecycle counting, migration-plan, version-derivation
  (D27); `evolution_verdict` stor-recorded.
- **`quasi check --evolution-delta` / `--evolution-coverage`** — what changed
  between versions (safe vs breaking, obligation refs, migration notes) and
  what fraction of the public surface carries evolution metadata.
- **Diagnostics** (→ 33 §5, → 32): QUASI2300 version-derivation mismatch;
  QUASI2310 deprecation without successor; QUASI2315 stability violation;
  QUASI2320 schema evolution without migration plan; QUASI2330 breaking
  evolution without review event; QUASI2661 breaking SDK change without
  deprecation; QUASI2662 delta disagrees with derived version; QUASI2663
  renamed entry without rewrite guidance.
- **Release Gate** — a cut is `release-ready` only when REL1–REL5 pass
  (`RELEASE.md` §3); REL3 (covered) requires docs fresh, which includes
  guide cards reflecting the deprecation marks.

## 6. Decision log & feedback

Deprecations are decisions, and decisions are logged (→ 11 §5):

1. The deprecation (or channel promotion, or removal) is recorded as a
   decision-log entry: **actor, delta, rationale**.
2. Feedback that would change the policy or a mark arrives as an issue /
   dogfood report / harness run → recorded the same way, then gated by an
   eval-harness iteration (reject / warn-normalize / accept, → 05 §5).
3. The outcome lands in the next channel cut's derived changelog
   (`RELEASE.md` §4). The per-phase non-reference dogfood app is the feedback
   surface that exercises this loop.

## 7. Channel × policy alignment

| Channel | Version promise | Deprecation strictness |
|---|---|---|
| `nightly` / `canary` | none — floating builds, never tagged | marks recommended (cheap: `since` + `note` + log entry); breaking changes free |
| `alpha` (`0.x`) | milestone cut; no semver promise | successor + note required; removal allowed at the next cut with a logged decision |
| `beta` (`0.x`) | phase-gate cut; "Done when" criteria pass or logged fallback | same as alpha, plus gate evidence (`RELEASE.md` §1) |
| `stable` (`≥ 1.0`) | full semver: MAJOR/MINOR/PATCH per §2 | full lifecycle: deprecate → keep ≥ 2 minors → remove in MAJOR; API freeze announced before the channel opens (08 phase 4c) |

Channel promotion (canary → alpha → beta) is a harness event recorded as a
decision-log entry — never a hand-edited manifest field (`RELEASE.md` §1, §3).

## 8. Worked example

Deprecating `Store.get` in favor of a typed `Store.get_v2`:

```quasi
#[deprecated(since: "1.3.0", successor: Store.get_v2, note: "returns typed value")]
pub fn get(key: str) -> Option<Vec<u8>> { ... }

#[since("1.3.0")]
pub fn get_v2(key: str) -> Option<Row> { ... }
```

1. **Mark** — attribute above; catalog: `quasi pkg deprecate mypkg --successor
   Store.get_v2 --note "returns typed value"`; guide card updated; decision-log
   entry written. `quasi lint` now warns on `get` usage.
2. **Keep** — `get` stays valid through `1.3.x` and `1.4.x` (≥ 2 minors);
   `quasi rewrite --to 1.5.0 --apply` generates the migration
   (`api-diff.txt` + `UPGRADE.md`).
3. **Remove** — in `2.0.0`: contract-derived versioning makes the removal a
   derived MAJOR; `quasi pkg version --from 1.4.0 --to HEAD` agrees;
   `quasi check --version-impact` passes. Optionally
   `quasi pkg yank mypkg@1.3.0` if the catalog should stop listing it.

## 9. Decision index

| Ref | Decision | Where |
|---|---|---|
| D10 | No back-compat before 1.0; store + rewrite carry migrations | → 09-open-questions.md |
| P2-1 | Publishing & deprecation lifecycle fix | → 16-critique-fixes.md |
| D23 | `#[deprecated(since, successor, note)]` + successor-conformance + deprecation-lifecycle facets | → 33-structural-evolution.md |
| D24 | `#[evolve(mode, note)]` — optional, eval-gated | → 33-structural-evolution.md |
| D27 | Evolution-drift detection (`--evolution-delta` / `--evolution-coverage`) | → 33-structural-evolution.md |
| D283 | Embedder compatibility feeds contract-derived versioning; SDK shrink traverses the 07 §3 lifecycle | → 32-embedding-sdk.md |
| P2-7 | Release channels | `RELEASE.md` §1, → 16-critique-fixes.md |

**Ledger note.** SSOT for decisions remains → 18-consolidation-ledger.md
(versioning-evolution fold: D22–D27 → 33 + 11 §2 + 07 §3). This note is the
policy consolidation for the release-channel alignment only; cross-cutting
term changes are recorded here until the integrator reconciles them into the
ledger.
