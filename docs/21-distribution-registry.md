# Quasi: Distribution & Registry

One arc: how a Quasi package is **packaged** (identity, typed deps, registry declaration), **published** (the Release Gate), **distributed** (lockfile, provenance, hermetic install), and **released** (release gates, upgrade, rollback). Merges the distribution-packaging lens with the deployment-release fold per → 18-consolidation-ledger.md §8/§9. Locked stances: L1 envelope, L2 coverage-rides-debt, L3 no new item kinds, L5 tier×dimension ladder, L7 compiler-not-platform.

**Thesis.** Quasi has strong distribution *primitives* — `pkg` verbs (07 §3), contract-derived versioning (11 §2), signed artifacts, manifest governance — but no **unifying named layer** making distribution a verifiable concern: a package as a distributed, resolvable, provenance-verified artifact in a declared registry ecosystem, and a release as a content-addressed, gate-earned verdict. Stance: **no new item kinds, no new source keywords** — distribution is a property of the *existing* package system; the layer extends the manifest (10 §15), store verdicts (06 §2), obligation families (04 §3b), CLI flags (06 §6).

## 0. Premise — the gap this fills

| KB has | Missing (named here) |
|---|---|
| `pkg` verbs, derived versioning, signed artifacts | **Package identity as a machine-checkable tuple**; registry as declared/verified entity |
| `[deps] http = "1.4"` — untyped strings | **Typed dependency specs** — a fixed grammar |
| Prose: "signs the artifact", lockfile, `--frozen` | **Lockfile as verifiable, drift-detectable artifact**; transitive supply-chain verification |
| `pkg publish` as a verb | **The Release Gate as a named layer** — readiness as obligations + verdict |
| Channels (08; operationalized in `RELEASE.md`); `swap-ready` (17) | **Release ladder as a measured dimension**; upgrade/rollback as verified ops |

## 1. Language surface — manifest + verbs + flags (no new kinds)

### 1a. Package identity & registries

Identity = **(name, version, registry, content-hash)**. *Declared* (manifest): name, version, registry — version must agree with contract-derived derivation at publish (gate `--version-impact`, 11 §2) and with the root `VERSION` file — the project-version SSOT (`0.1.0-alpha`, the pre-release line tagged cuts promote from; `RELEASE.md` §2): bump `VERSION` first, then `package.quasi`/`Cargo.toml` (phase-0 wiring per the `VERSION` header). *Derived* (publish gate): content-hash (SHA-256) + publisher signature, minted by `quasi pkg publish`. `quasi pkg info` surfaces identity + registry + provenance — no new verb. **Declared vs ad-hoc:** a declared package (complete `package.quasi`) participates in resolution/lockfile/publishing; an ad-hoc directory is local-only until declared. Checker rule: any package depended on by ≥1 other must be declared (QUASI4801/4803). `quasi new` (→ 20-test-and-lifecycle.md; phase-0 shell scaffold: `scripts/new-package.sh`) promotes ad-hoc → declared; distribution owns *distributability*, scaffolding owns *structure*.

```toml
# package.quasi / workspace.quasi — extends 10 §15
[registries]
quasi-official = { url = "…", key = "sha256:…", snapshot = "2026-12-29" }

[deps]
http     = "^1.4"                    # caret: contract-compatible bumps (MINOR/PATCH)
sql      = "~2.1.0"                  # tilde: PATCH within a MINOR
kv       = "=0.3.2"                  # exact pin
bsqlite  = { path = "../bsqlite" }   # workspace/path dep
std      = "1.2"                     # bare = default pin; std ships with toolchain, pinned like any dep

[release]
channel     = "stable"        # alpha|beta|canary|nightly|stable — METADATA; promotion = harness
floor       = "contracted"    # minimum dialect the public surface must meet at publish
debt_budget = 20%             # debt ceiling enforced by the gate (omit = off)
artifacts   = ["lib", "wasm"] # artifact kinds to build & record
```

**Phase-0 landed state.** The root `package.quasi` is a workspace manifest carrying the minimal declared form — `name`, `version` (tracks root `VERSION`: `0.1.0-alpha`), toolchain pin `quasi = "1.2"`, `license = "GPL-3.0-or-later"`, `[deps]` (`std` pinned like any dep), `[project]` (`kind`/`dialect`/`surface`); each `examples/` member package carries its own `package.quasi` + `src/` skeleton, versioned together with the root (10 §15). `[registries]` and `[release]` are design-time sections, omitted until the phase-1 pkg surface lands (09 D15 — open until then; phase 0 ships docs, corpus, and harness results, not a tagged toolchain — `RELEASE.md` §1).

A registry entry = **name + url + verification key + snapshot pin** — *declared, keyed, verified*, never ambient (06 §6 SSOT pattern applied to packages). **Registry trust is a trust surface:** adding/changing a registry or publisher key is a *review event* (like an axiom, 04 §3c), flagged by `--package-delta`, recorded as a decision (11 §5). v1 policy = **same-repo-only** catalog — batteries-included, revisited at 1.0 (09 D15: open until phase 1 ships the pkg surface) — while the `[registries]` section supports external registries from day one (→ 07 §3). Dep ranges are *contract-compatibility ranges*: versioning derives bump semantics from contract diffs, so `^1.4` admitting only MINOR/PATCH is exactly the contract-compatible bump set — "compatible" means "contract-compatible by construction". `[release]` is a fixed four fields, fixed order (low entropy): `floor` reuses dialects (03 §9), `debt_budget` reuses `debt --budget` (11 §8), `channel` reuses the 08 channel track — operationalized in `RELEASE.md` §1–§3 (channel set nightly/canary/alpha/beta/stable; tag scheme `v0.<phase>.0-<channel>.<n>`; promotion is a harness event recorded as a decision-log entry, never a hand-edited manifest field) — and enters as a *registered manifest key* per governance (→ 20-test-and-lifecycle.md D193). The quasi repo itself sits on the `0.1.0-alpha` prerelease line (`VERSION`); no tags before phase 1 (`RELEASE.md` §1).

### 1b. `quasi.lock` — lockfile as verifiable artifact

Generated by `quasi pkg lock`; verified by `quasi check`. Pins the **full transitive closure** *and the catalog snapshot hash* (ledger §10c):

```toml
catalog = { registry = "quasi-official", snapshot = "sha256:9f2c…" }

[resolved.http]
version    = "1.4.2"
hash       = "sha256:…"           # artifact content hash
sig        = "ed25519:…"          # publisher signature
provenance = { toolchain = "1.2", inputs = "sha256:…", reproducible = true }
```

Drift detectable three ways: lock-vs-manifest (range no longer satisfied), lock-vs-fetched (hash mismatch), lock-vs-catalog (snapshot changed) — all under `--package-delta`.

## 2. Obligation families (→ 04 §3b step 2; ledger §5)

Four families enter with structural-hash identity (P0-1, 06 §3); IDs `ob-<family>-…`. For distribution, the *statement* is the spec/manifest fragment + catalog snapshot hash; the *dependency set* is resolved edges + toolchain pin + resolver version:

| Family | Members | Guarantee |
|---|---|---|
| `dist-artifact` | `dist-resolution` (chosen version exists in pinned snapshot, satisfies typed range, unique/deterministic), `dist-lock-integrity` (lock hash == fetched hash; lock consistent with manifest), `dist-determinism` (pure function of declared inputs; frozen re-resolution reproduces tree), `dist-publish-readiness` (tier-3 present, derived-version agreement, docs gate, lock committed) | graph well-formed, resolvable, publishable |
| `provenance` | signature verifies against declared registry/publisher key; provenance record present (toolchain, inputs hash, reproducible-build check); **transitive attestation** across the lockfile | every artifact attested |
| `release-gate` | `release.artifact-identity`, `.version-consistency`, `.changelog-derived`, `.surface-floor`, `.grade-record`, `.docs-fresh`, `.error-coverage`, `.budget-headroom`, `.debt-ceiling` — organized by REL rungs (§5) | release readiness across the gate |
| `rollback-safety` | `upgrade.contracts-preserved` (weakening = MAJOR + review), `.migration-present` (MAJOR has `rewrite`/`UPGRADE.md`/`api-diff.txt`), `.state-compat` (`migrate` contracts for shape changes), rollback target still `release-ready` | upgrades/rollbacks are verified re-locks |

Invalidation (06 §3): manifest edit → affected edges re-resolve; catalog refresh → only edges whose range *could* be affected (bounded by range, not full closure); lock edit → changed entries; key rotation → affected artifacts. A dep bump invalidates that edge's resolution **and** caller proofs citing the changed contract (via `--contract-delta`) — automatic composition. Heavy proofs dispatch to the async track.

## 3. Provenance & integrity — the key unifying layer

**Distribution without provenance is unverifiable.** Signing/checksums are *not* source syntax — manifest/store/schema constructs + verdict fields:

- **Provenance declaration** = record minted at publish, elevated from prose (07 §3) to verdict fields: toolchain, inputs hash, reproducible-build check, publisher-key fingerprint, registry, catalog snapshot. Verified at install by `provenance`.
- **Supply-chain integrity** = lockfile pins the full transitive closure; `pkg fetch --frozen` verifies every entry's hash + signature; `quasi check` re-verifies lock-integrity + provenance for installed deps.
- **Taint composition** (11 §3, package granularity): **a dependency is a supply-chain source.** Unverified dep artifact = `Tainted` surface; validation boundary = signature + hash + provenance check; after crossing, package is `Pure` (trust-attested). Upgrade is a *proof*, not a cast. Publisher keys / registry entries are **trust anchors**, axiom-like: adding one is a review event (QUASI4823), enumerated alongside `quasi axioms`.

**Yank/deprecate lifecycle:** `pkg yank` unlists a version but keeps the record (07 §3) — can't be a *fresh* pin target, existing locks keep resolving; `pkg deprecate` marks for migration (changelog + decision log). Both are catalog-state events under `--package-delta` (yanked/deprecated dep pinned = QUASI7444).

## 4. Drift & coverage

| Flag | Verb | Answers |
|---|---|---|
| `--package-delta` | `check` | graph drift since last verified state: resolution changes, lockfile drift, provenance/signature failures, catalog-snapshot changes affecting resolution, yanked/deprecated deps pinned |
| `--release-delta` | `check`/`pkg publish` | what would change in the release record since last published version: derived bump, contract/axiom deltas, grade-mix shift, changelog entries |
| `--release-coverage` | `check`/`pkg publish` | which readiness obligations unmet (REL rungs, named gaps, prices) |

Registered in 06 §6 SSOT (ledger §4a/§4b); docs-as-data CI fails on drift. Area-specific non-drift flags: `--offline`, `--emit`, `--dry-run`/`--rollback`/`--compare`.

**Coverage rides the debt machinery** (L2): `quasi debt --distribution` scores the weighted fraction of the graph lacking required properties — *unresolved dep ×4, unpinned dep ×3, unprovenanced artifact ×3, undeclared registry trust ×2, untyped dep spec ×1*. Reported as a section by default; `--distribution` scopes; `quasi check --next` becomes distribution-aware ("dep `kv` — no lock entry; cheapest close: `quasi pkg lock`, 0 new obligations, mechanical").

**Determinism posture:** hermetic installs — same dep spec + same catalog snapshot ⇒ same tree, byte-identical artifacts. Resolution is a pure function of declared inputs only: manifest deps, catalog snapshot (pinned by hash), toolchain pin. **No ambient reads** — no "latest" queries. `--frozen` fails if resolution would change; `--offline` requires a local snapshot. Extends 06 §5 to the dependency graph: not just "same source ⇒ same binary" but **"same manifest ⇒ same tree ⇒ same binary."** A dep swap in a running program is a *module reload* (06 §8), gated by `quasi hot --check` (→ 17-hot-reload.md).

## 5. Completeness ladder — cross-cutting columns (L5)

Two dimensions as columns beside the 5-tier spine on `quasi check --grades` + `quasi debt` — *not* parallel axes:

| Dimension | Prefix (ledger §7) | Rungs |
|---|---|---|
| Release engineering | `REL1–REL5` (ledger-assigned) | **REL1 built** (artifact compiles; hash + provenance captured; reproducible check) → **REL2 consistent** (version derived & manifest agrees; changelog derived; deps/lock resolve) → **REL3 covered** (surface meets `floor`; grades recorded; docs fresh; error coverage) → **REL4 budgeted** (`@budget` on public surface; debt within ceiling) → **REL5 shippable** (obligations discharged; signed; `release-ready`; published with provenance) |
| Distribution | `DIST1–DIST4` (claimed here for §7 registration; collision-audited) | **declared** (identity + typed specs) → **resolved** (deterministic conflict-free resolution; lockfile pinned) → **attested** (provenance/signature verified across transitive closure) → **hermetic** (frozen install reproduces byte-identically) |

The earlier "parallel r1–r5 ladder" is **re-anchored to the REL column** per L5. Release obligations *consume* other lenses: `release.docs-fresh` ↔ docs gate (05 §7); `release.error-coverage` ↔ `fails`-set rows (→ 36-recovery-resilience.md); `release.budget-headroom` ↔ `P1–P4` perf rungs + cost dimension.

## 6. Machine-readable verdicts

L1 envelope for drift surfaces (`{ area, artifact, entries }`, JSON snake / prose kebab); store kinds additive (minor bump, 06 §2; ledger §6b):

| Store kind | Produced by | Carries |
|---|---|---|
| `package_verdict` | `pkg publish` | gate invariants, derived version, api-diff, signature |
| `distribution_verdict` | `pkg lock`/`fetch`/`check` | resolution + lock + provenance entries: per-edge version + hash, conflict-free status, determinism inputs (manifest/snapshot/resolver hashes), signature status |
| `release_verdict` | `pkg publish` (full gate) | content-addressed `rel-…` id = sha256(artifact + manifest + toolchain hashes); rungs; artifacts; grades; derived changelog; provenance; gaps |

```json
{
  "kind": "release_verdict",
  "id": "rel-9f2c…",
  "package": "paginate",
  "version": "1.3.0",
  "channel": "stable",
  "result": "release-ready",
  "rungs": { "REL1": true, "REL2": true, "REL3": true, "REL4": false, "REL5": false },
  "artifacts": [
    { "kind": "lib",  "hash": "sha256:a1b2…", "signature": "sig-…" },
    { "kind": "wasm", "hash": "sha256:c3d4…", "signature": "sig-…" }
  ],
  "surface": { "floor": "contracted", "grades": { "tier1": "100%", "tier3": "82%", "tier5": "31%" } },
  "changelog": {
    "derived": true,
    "from": "contract-delta 1.2.0..HEAD + decision-log",
    "entries": [{ "bump": "minor", "why": "new public item paginate_all; no delta on existing" }]
  },
  "provenance": { "toolchain": "1.2.0", "inputs_hash": "sha256:e5f6…", "reproducible": true },
  "gaps": ["debt 24% > budget 20% (REL4) — close 2 tier-1 gaps OR raise debt_budget"]
}
```

Envelope form for `--package-delta`/`--release-delta`:

```json
{
  "kind": "delta_verdict",
  "area": "release",
  "artifact": { "name": "paginate@1.3.0", "hash": "sha256:…" },
  "entries": [
    { "kind": "derived_bump", "concern": "version", "change": "1.2.0 → 1.3.0 (MINOR: new public item)" },
    { "kind": "changelog_entry", "concern": "changelog", "change": "1 derived entry added; 0 contradictions (7412 clear)" }
  ]
}
```

**Versioning integration:** `release.version-consistency` *consumes* the unified diff — contract/axiom table (11 §2) plus evolution rows (→ 33-structural-evolution.md), type-signature rows, `fails`-set rows — turning them into `derived_version` + `changelog`; `--version-impact` is the enforcing gate (QUASI7411). No new derivation rules — the release layer is downstream machinery the versioning fold feeds. Agreement is three-way at publish: derived version == manifest `version` key == root `VERSION` file (SSOT; phase-0 wiring `VERSION` → `package.quasi` → `Cargo.toml`, `RELEASE.md` §2). **Verb extensions (no new verbs):** `quasi build --release` → artifacts + partial record (REL1–REL2); `quasi pkg publish [--dry-run]` → full gate, sign, upload, record provenance; `quasi pkg update --rollback [--to <prev>]` → re-lock to previous `release-ready` artifact — safe iff the prior record is still `release-ready` (store-cached) *and* contracts preserved old→new. Lockfile keeps history (store-recorded). The Release Gate rhymes with hot-reload's pre-swap gate (17 §5): *hot-reload gates a swap into a live heap; the Release Gate gates a publish into the store/catalog.*

## 7. Worked example — the publish flow

```
$ quasi pkg publish --dry-run
release gate (paginate 1.3.0, channel stable, floor contracted)
  REL1 built:       ✓  artifacts lib, wasm — hashes recorded, reproducible check ok
  REL2 consistent:  ✓  version 1.3.0 == derived (contract-delta: +2 requires strengthened, 0 weakening)
  REL3 covered:     ✓  surface floor met; grades recorded; guide cards fresh
  REL4 budgeted:    ⚠  debt 24% > budget 20% — gap: debt_ceiling (QUASI7432)
  REL5 shippable:   —  blocked by REL4
  fixes: close 2 tier-1 gaps, or raise debt_budget in [release]

$ quasi check --package-delta
package delta (paginate)
  lock drift:  resolved.kv has no lock entry — spec =0.3.2 (QUASI4813)
  verdict:     delta_verdict area=package — 1 fix, mechanical (quasi pkg lock)
```

## 8. Diagnostic bands (ledger §3b)

| Band | Family | Examples |
|---|---|---|
| QUASI48xx | distribution & packaging | 4801 undeclared package depended on; 4802 untyped dep spec; 4803 identity incomplete; 4811 resolution conflict; 4812 lockfile drift; 4813 missing lock entry; 4821 signature failure; 4822 missing provenance record; 4823 unregistered publisher key; 4831 non-hermetic resolution; 4832 publish-gate failure; 4833 catalog snapshot drift |
| QUASI74xx | deployment & release | 7401 missing/invalid `[release]` field; 7402 artifact hash mismatch; 7403 unsigned artifact; 7404 unresolved dep pin; 7411 version disagrees with derived; 7412 changelog contradicts derived; 7413 axiom without MAJOR; 7421 surface below `floor`; 7422 grade record missing; 7423 docs drift at publish; 7424 error-coverage gap; 7431 `@budget` missing; 7432 debt ceiling exceeded; 7441 upgrade weakens contracts; 7442 MAJOR lacks `UPGRADE.md`; 7443 rollback target not ready; 7444 yanked dep pinned |

Semantic home: 7### toolchain/packages/docs family (05 §4.1 hosts 7002/7005 examples); 48xx/74xx non-colliding per ledger §3b. If the band authority later allocates 7### sub-bands, 48xx migrates → 70xx with recorded mapping. Codes assigned once, never reused.

## 9. Decisions (ledger §2 renumbered)

Distribution — D200–D208:

| D# | Decision |
|---|---|
| **D200** | Package identity & declared-vs-ad-hoc: identity = (name, version, registry, content-hash); only declared packages enter the graph; extend manifest, no new item kinds |
| **D201** | Registry declaration & governance: `[registries]` (name + url + key + snapshot pin); v1 same-repo-only policy (09 D15, revisited at 1.0), external registries supported from day one; registry/publisher-key change = review event |
| **D202** | Publishing as verifiable artifact: extend 07 §3 gate with resolution determinism + lock consistency + provenance-record generation; `package_verdict` |
| **D203** | Typed dependency specs: grammar `^`/`~`/`=`/range-set/`{path}`; ranges are contract-compatibility ranges composing with derived versions (11 §2) |
| **D204** | Lockfile as verifiable artifact: `quasi.lock` pins full transitive closure + catalog snapshot hash; drift-detectable (lock-vs-manifest/fetched/catalog); `dist-lock-integrity` |
| **D205** | Provenance & integrity: signing/provenance as manifest/store facts; transitive verification at install; taint composition (dep = source, verification = boundary); publisher keys = trust anchors |
| **D206** | Distribution drift & coverage: `--package-delta`; `quasi debt --distribution` gap class; registered in 06 §6 |
| **D207** | Distribution determinism: hermetic install (`--frozen`/`--offline`); resolution purity; composes with 06 §5 byte-identical rebuild + 17 hot-reload (dep swap = module reload) |
| **D208** | Distribution ladder: cross-cutting column `DIST1–DIST4` (declared → resolved → attested → hermetic); reported in check verdict + debt machinery; subsumes-and-extends versioning/release axes without folding into them |

Deployment fold — D122–D128:

| D# | Decision |
|---|---|
| **D122** | The named release layer ("the Release Gate"): `pkg publish` *is* the Release Gate — composes re-verification, contract-delta, selective testing, `--version-impact`, `--grades`, `--docs`, debt ceilings, provenance/signing into a content-addressed `release-ready` verdict; mirrors hot-reload's `swap-ready` (17 §5) |
| **D123** | Canonical release-artifact surface: `release_verdict` schema (id/version/channel/artifacts/surface/changelog/provenance/rungs); `[release]` manifest block; **no new item kind** |
| **D124** | Release-readiness family `release-gate`: REL1–REL5 members enter 04 §3b; structural-hash identity; narrow invalidation; package-level (parallel to per-function) |
| **D125** | Release ladder `REL1–REL5` (built/consistent/covered/budgeted/shippable) as **cross-cutting dimension** (re-anchored from "parallel ladder" per L5); collision-avoidance vs runtime tiers `R0–R2` |
| **D126** | Release drift & coverage flags: `--release-delta` + `--release-coverage` on `check` and `pkg publish`; 06 §6 registry; grounded in 11 §8 debt machinery |
| **D127** | Release verdict kind & band: `release_verdict` (06 §2 additive); QUASI7401–7444 across four sub-bands, within 7### family |
| **D128** | Upgrade & rollback + channels: `rollback-safety` family; lockfile pins artifact hashes; rollback = re-lock to prior `release-ready` record; `channel` is compiler metadata — promotion cadence is harness (08; operationalized in `RELEASE.md` §1–§3) |

## 10. Language-vs-harness boundary (L7)

| Quasi (compiler/toolchain) | Harness (orchestration/decision) |
|---|---|
| Manifest schema + typed dep specs + `[registries]` + `[release]` | Which registry to publish to; publish cadence & timing |
| Registry declaration/verification schema | Dependency-update policy (widen ranges, accept MAJOR) |
| Resolution algorithm + determinism rules | Publisher-key acceptance policy |
| Lockfile format + verification + drift detection | Catalog-refresh scheduling |
| Obligation families + verdict kinds; drift/coverage flags + debt axis | Response to provenance failure (quarantine vs block) |
| Publish-gate invariants; hermetic semantics; channel *metadata field* | Channel promotion cadence; rollout strategy; MAJOR-bump approval; deploy targets |

Rule of thumb: *"is this package well-formed, resolvable, publishable, provenance-verifiable?"* → **Quasi**. *"should we publish 2.0.0 today, to registry X?"* → **harness**.

## See also

→ 18-consolidation-ledger.md (SSOT) · → 20-test-and-lifecycle.md (`[project]`/`[template]` governance) · → 07-stdlib-ecosystem.md §3 (`pkg` verbs, publish gate) · → 10-pseudocode.md §15 (manifest, `quasi.lock`) · → 06-compiler-architecture.md §2/§6 · → 11-new-ideas.md §2/§8 · → 33-structural-evolution.md (versioning fold) · → 17-hot-reload.md · → 24-build-graph.md (reproducible builds) · `RELEASE.md` §1–§3 (channels, tag scheme, harness-driven promotion) · `VERSION` (canonical `0.1.0-alpha` SSOT) · root `package.quasi` (phase-0 landed manifest)
