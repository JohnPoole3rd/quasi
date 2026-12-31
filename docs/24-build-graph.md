# Quasi: Build Graph

Thesis: **the build graph** — the declared, content-addressed graph of build
targets, build inputs, and toolchain extensions; the build-side counterpart to
the *invalidation graph* (→ 06 §3, obligations) and the *store* (→ 06 §2,
verdicts). Quasi already owns backends (→ 06 §1), runtime tiers (→ 06 §8),
dialects (→ 03 §9 / → 10 §14), and the manifest (→ 10 §15); this note supplies
the missing layer: declarable targets, a toolchain-extension architecture,
hermeticity as a *governable* property, and the build drift/verdict/ladder
surfaces. Name matches the KB's style ("the store", "the invalidation graph",
"the obligation pipeline"); content-addressed graph *is* the hermeticity/
verifiability story.

Ledger ground: → 18-consolidation-ledger.md — L3 (kinds unchanged; the build
surface is manifest + std services), L5 (tier × dimension ladder), L6 (naming +
drift family), L7 (compiler, not platform); decisions **D222–D227** (§2b,
renumbered from D237–D242).

## 1. Premise — what the KB has, what it lacks

| KB has (landed) | KB lacks (this note designs) |
|---|---|
| Backends native/wasm/gpu (→ 06 §1); runtime tiers R0/R1/R2 (→ 06 §8); dialects (→ 03 §9); manifest (→ 10 §15); `quasi build` verb (→ 06 §6) | No **"target" as a declared, verifiable construct** behind `quasi build` |
| `@derive`, `layer`, services (→ 03 §3) — the *extension* primitives | No **toolchain-extension architecture**: no extension points for custom verification/lint passes or pipeline stages |
| Hermetic build as a stage deliverable (→ 06 §5: pinned toolchain manifest, hermetic CI, byte-identical rebuild) | Hermeticity not a **governable property** — no obligation family / verdict / flag makes it a declared, drift-checkable fact |
| `build-artifact` verdict keyed by input hash (→ 06 §2) | Verdict **not target-scoped** — target-specific verdicts can't be distinguished; no build drift flags |
| Debt machinery (→ 11 §8) | No **build-completeness metric** (declared / hermetic / contracted / deterministic) |
| Effects-as-services philosophy (→ 03 §3) | Never applied to *toolchain* extensibility |

## 2. Language surface — manifest sections + `quasi.lock`

### 2a. `[targets]` — declared build targets (extends → 10 §15; sibling to `[project]`, → 20-test-and-lifecycle.md)

```toml
# package.quasi  (extends 10 §15)
name    = "paginate"
version = "0.1.0"
quasi   = "1.2"              # toolchain pin (existing)

[targets]                    # NEW — declared build targets; explicit declarations canonical
paginate-native = { platform = "linux-x86-64", runtime = "R1", profile = "release", dialect = "contracted", backend = "native" }
paginate-wasm   = { platform = "wasm32",       runtime = "R0", profile = "release", dialect = "contracted", backend = "wasm"   }

# optional matrix shorthand — sugar that EXPANDS to explicit declarations in the build graph
[targets.matrix]
platforms = ["linux-x86-64", "wasm32"]
profiles  = ["debug", "release"]
expand    = "product"        # "product" | "explicit"
```

Each target property **reuses an existing KB seam** (no new vocabulary):

| Target clause | Composes with | KB source |
|---|---|---|
| `platform` | install platform matrix | → 06 §6 |
| `runtime` | runtime tiers R0/R1/R2 | → 06 §8 |
| `profile` | build/optimization profile; `quasi run --profile` | → 06 §8 |
| `dialect` | dialect **floor** (per-file `#![dialect(...)]` override still applies) | → 03 §9 / → 10 §14 |
| `backend` | codegen backends native/wasm/gpu | → 06 §1 |

Canonical form = explicit list ("explicit at decision points", → 00); the
`matrix` shorthand cross-products the dimension pools and **expands to explicit
declarations** — the graph never holds implicit targets (mirrors the `@newtype`
sugar pattern, → 11 §9). Dimensions are *not* auto-crossed — the author declares
which cells exist (a `quick` debug target and a `proved` release target are
different targets with different obligation sets).

### 2b. `[extensions]` — toolchain extension points as std services

Design principle (D224): **generalize effects-as-services (→ 03 §3) to the
toolchain.** Extension points are declared as std services the toolchain
provides; projects extend it by implementing those services with `layer`s
(existing seam) and registering them in the manifest. No new subsystem.

| Extension point | Std service shape | What a `layer` implementation produces | Pipeline stage (→ 06 §1) |
|---|---|---|---|
| **lint** | `std.build.Lint` | diagnostic/lint passes — emits diagnostics in a **project-namespaced band** | `quasi lint` pass |
| **checker** | `std.build.Checker` | verification passes — emits a **named obligation family** into 04 §3b | obligations stage |
| **stage** | `std.build.Stage` | pipeline-stage passes — a **pure transformation with a contract** (source→MIR or MIR→MIR); determinism required | parse→HIR→MIR→backends |

```toml
# package.quasi (extends 10 §15)
[extensions]
[extensions.csv_lint]
point = "lint"                              # extension point: std.build.Lint
impl  = "page.lint.CsvHeaderCheck"          # a `layer` implementing the point
tier  = 3                                   # minimum verification tier for the extension itself
band  = "paginate.csv_lint"                 # diagnostic-namespace reservation

[extensions.domain_checker]
point       = "checker"                     # extension point: std.build.Checker
impl        = "page.check.DomainInvariant"
tier        = 3
obligations = ["domain_invariant"]          # named obligation family emitted

[extensions.mock_stage]
point = "stage"                             # extension point: std.build.Stage
impl  = "page.stage.MockGenerator"
tier  = 2
stage = "hir→mir"                           # pipeline stage
```

Worked extension layer (concrete Quasi):

```quasi
pub layer CsvHeaderCheck: std.build.Lint {
    ensure  { for every csv-row item, a diagnostic is emitted OR the item is clean }
{
    fn lint(item) {
        if item.is_csv_row && !item.has("header")
            emit paginate.csv_lint.0001     // project-namespaced band
    }
}
```

Extensions are **contract-bearing artifacts**: each `layer` carries
`requires`/`ensures` + tier (→ 07 §5 r1); the checker verifies the layer
implements its point's signature and discharges its obligations at its declared
`tier`. **Extension drift = review event**: weakening a contract, changing the
extension point, or changing the band reservation is flagged like a contract
change (→ 04 §3c). Project-local diagnostics use a package-namespaced band
`<package>.<point>.####` (Quasi reserves `QUASI####`); band reservations are
recorded in the allocation registry (→ 23-cli-tooling-registry.md) so two
extensions can't collide (collision = QUASI3504).

### 2c. `quasi.lock` — reproducible-build pin (ledger §10c)

`quasi.lock` pins **dependency + toolchain + schema versions** and is part of
the build-input set. Build inputs (fully declared, no ambient dependence) =
manifest (`package.quasi` + lockfile), toolchain pin, sources, extension
registrations, target declarations. Composes with hermetic CI flags
`--frozen` / `--offline` / `--read-only-store` (→ 05 §8) and the 06 §5
byte-identical rebuild goal — now a *verifiable* property (§3, D225), not just
a stage deliverable.

### 2d. Declared-target vs ad-hoc-build

**Declared target:** appears in `[targets]`, enters the build graph, carries
target-specific verdicts. **Ad-hoc build:** `quasi build` with **no** declared
target → an implicit `default` target is synthesized, recorded in the store as
an ad-hoc verdict, and **flagged in build coverage as "target undeclared"** (a
named build-debt gap, §4) — grounding ad-hoc builds in the debt machinery
(→ 11 §8) rather than treating them as first-class. Targets enter the manifest
(`[targets]`, `[targets.matrix]`) and the store keyed by **target hash**,
governed by the docs-as-data CI cross-check (→ 06 §6) so targets can't drift
from the registry.

## 3. Obligation families (→ 04 §3b step 2; structural-hash identity)

Two named families enter the pipeline (ledger §5 registry), one per build-
completeness axis, identity extended by target/extension identity:

| Family (ledger §5) | What it holds | Facets | Identity extended by |
|---|---|---|---|
| `build-graph` | every declared target specifies platform/runtime/profile/dialect/backend (or a declared default); every extension implements its point's signature, carries a contract + tier + band reservation | target-declaration · extension-conformance | target hash · extension-set hash |
| `build-repro` | every build input is declared (manifest/lockfile/store); no ambient dependence (env, network, clock); same inputs + target ⇒ byte-identical artifact; cache key includes target + toolchain + extension set | hermeticity · determinism | input-set hash; input hash + target hash + toolchain + extension set |

Obligation IDs are `ob-build-…` (ledger §5 naming rule). **Invalidation:** one
`requires` edit still re-proves only the invalidated subgraph; a
*target-declaration* edit re-proves that target's build obligations (→ 06 §3).
**Build-cache correctness** refines the existing `build-artifact` verdict: cache
key = `(input hash, target hash, toolchain version, extension-set hash)` — a
cache hit is valid only if all four match (principled extension of P0-1:
"cache keys include solver version/config" → "…toolchain + target +
extension-set identity for build verdicts").

**Composition:** hot-reload (→ 17) — a target rebuild produces new code objects
hot-swappable under the `swap-ready` gate; an extension change affecting `@hot`
items re-runs the hot gate. Distribution (→ 21-distribution-registry.md) — the
resolved tree (lockfile) is part of the build-input hash; `pkg publish`
provenance (→ 07 §3) *is* the store's build verdict — no new provenance
subsystem.

## 4. Drift & coverage (ledger L2, §4a)

**Flags for change detection** on `quasi check` (both registered, ledger §4a;
L6 pair — compose, don't reinvent):

| Flag | Role |
|---|---|
| `--build-delta` | *what changed* in the build surface since the last recorded state: targets added/removed/changed, extensions added/removed/changed, manifest/toolchain-pin changes |
| `--build-drift` | *where the build diverges from its declaration*: undeclared-target (ad-hoc) builds, undeclared build inputs (non-hermetic), extensions without contracts, targets missing required properties, stale cache verdicts (target hash changed but verdict reused), extension band collisions |

**Coverage rides the debt machinery** (L2 — no dedicated coverage flag): build
completeness is reported as **named gaps with prices** (→ 11 §8: "every gap
gets a name and a price"), feeding `quasi debt` and `quasi check --next`:

- `quasi debt` → build-debt gaps: *"target `paginate-wasm` declares no
  `runtime` tier — cheapest close: add `runtime = R0` (1 property,
  auto-dischargeable)."*
- `quasi check --next` becomes build-aware: proposes the cheapest
  build-completeness close alongside the verification-rung suggestions.
- Debt ceiling composes: `quasi debt --budget N%` can gate on build
  completeness the same way it gates on verification debt.

## 5. Machine-readable verdicts (ledger L1, §6b)

Generic envelope (L1): `delta_verdict` / `drift_verdict`, payload `{ area,
artifact, entries }` — `area: "build"`; per-artifact granularity via
`entry.kind`. Store verdict kinds (ledger §6b):

| Verdict kind (JSON) | Prose (kebab) | Contents | Store key |
|---|---|---|---|
| `build_verdict` | build verdict | target-scoped build/artifact verdict — **supersedes/extends the existing `build-artifact`** with target identity; `deterministic` flag + artifact hash | `(input hash, target hash, toolchain, extension set)` |
| `graph_verdict` | graph verdict | the declared target matrix + input hashes + hermeticity facts ("what should be built, from what") | manifest + lockfile + target hashes |

Schema evolution (→ 06 §2): new verdict kinds are **additive** → schema
**minor** version bump, no migration; `build-artifact` → `build_verdict` is a
superset refinement — old records remain valid under the old key, migrated
lazily (stale-major records invalidated, never silently reinterpreted).
Queryable: `quasi show --json`, `quasi map`, `quasi build --json` surface these
(→ 23-cli-tooling-registry.md owns exact verb/flag shape); every verdict shares
the one causal-trace anatomy (→ 11 §12).

```json
{
  "kind": "build_verdict",
  "schema_version": "1.0",
  "artifact": { "name": "paginate-wasm", "hash": "44c9…" },
  "entries": [
    {
      "kind": "build-target",
      "target": "paginate-wasm",
      "inputs_hash": "9ab1…",
      "toolchain": "1.2",
      "extension_set_hash": "77e0…",
      "deterministic": true,
      "artifact_hash": "c5f2…",
      "obligations": {
        "discharged": ["ob-build-graph-1a2b…", "ob-build-repro-3c4d…"],
        "open": []
      }
    }
  ]
}
```

## 6. Completeness ladder — cross-cutting column (ledger L5)

The ladder (→ 04) grades *code* (types→proofs, per function); the build graph
grades *the pipeline* (declaration→hermeticity→determinism, per target).
Conflating them would force a "build tier" into per-function grading — build
completeness is **orthogonal** to the five verification tiers, like `@budget`
(a third contract axis, → 11 §4) and taint (a provenance axis, → 11 §3): a
**cross-cutting axis, not a rung**. Column (proposed `BLD0–BLD4` for §7
registration, collision-audited):

| Rung | Property | Obligation family | Reported as |
|---|---|---|---|
| BLD0 ad-hoc | implicit `default` synthesized | (debt gap) | build-debt: "target undeclared" |
| BLD1 declared | targets declared | `build-graph` | targets declared vs ad-hoc |
| BLD2 hermetic | inputs declared, no ambient dependence | `build-repro` | hermetic ✓/✗ |
| BLD3 contracted | extensions carry contracts + tiers + bands | `build-graph` | contracted 2/3 |
| BLD4 deterministic | byte-identical rebuild per target; cache keys include target | `build-repro` | deterministic ✓ |

Reported alongside `--grades` and the debt machinery (L5 reporting shape):
`quasi check --grades` prints the tier mix; the build column prints per-target
alongside — `build: declared ✓, hermetic ✓, contracted 2/3, deterministic ✓`.
Optional refinement (flagged, not primary): a B0–B4 build-completeness
*gradient* for teams that want a build-debt score — the primary proposal is the
four-property column, keeping the language small.

## 7. Diagnostic bands (ledger §3b)

Band **35xx — build & toolchain** (sub-band examples 350x–355x). Non-collision
check: 38xx/39xx FFI (→ 25-ffi-interop.md), 37xx macros (→
22-macro-system.md), 33xx performance, 34xx code-gen/concurrency all distinct.
Each code a causal-trace diagnostic (→ 11 §12); codes assigned once, never
reused (→ 05 §4.1).

| Code | Family | Fires when |
|---|---|---|
| QUASI3501 | target-declaration | target missing a required property (platform/runtime/profile/dialect/backend undeclared) |
| QUASI3502 | hermeticity | build input undeclared / ambient dependence (env, network, clock) |
| QUASI3503 | extension-contract | extension without a contract (no `requires`/`ensures`, no tier) |
| QUASI3504 | extension-band | extension band collision (two extensions reserve the same diagnostic namespace) |
| QUASI3505 | determinism | non-deterministic build for a declared target (same inputs ⇒ different artifact) |
| QUASI3506 | cache-correctness | cache key missing target identity (target hash changed but verdict reused) |
| QUASI3507 | extension-drift | weakened extension contract / changed extension point / changed band reservation |
| QUASI3508 | ad-hoc-build | `quasi build` with no declared target (implicit `default` synthesized) |

## 8. Decisions (ledger §2b — renumbered)

| # | Decision |
|---|---|
| **D222** | **The build graph as a named layer** — Quasi's build extensibility is a named layer: the declared, content-addressed graph of build targets, build inputs, and toolchain extensions — the build-side counterpart to the invalidation graph (obligations) and the store (verdicts). |
| **D223** | **Target declaration via manifest `[targets]`** (extends 10 §15, sibling to scaffolding `[project]`); explicit declarations canonical, `matrix` shorthand expands to explicit declarations; store keyed by target hash; declared-vs-ad-hoc (ad-hoc → implicit `default`, flagged as build debt). |
| **D224** | **Three toolchain extension points as std services** — `std.build.Lint` (diagnostic passes), `std.build.Checker` (obligation-family producers), `std.build.Stage` (pipeline-stage passes); implemented via `layer`, registered via manifest `[extensions]`; extensions contract-bearing (requires/ensures + tier + band reservation); extension drift = review event. |
| **D225** | **Hermetic build as a declared, verifiable property** — inputs fully declared (no ambient dependence); target determinism (same inputs + target ⇒ byte-identical artifact); cache key = input hash + target + toolchain + extension set; `build-graph`/`build-repro` enter 04 §3b with structural-hash identity; `quasi.lock` pins dependency + toolchain + schema versions. |
| **D226** | **Build drift/coverage flags + cross-cutting completeness column** — `--build-delta` (what changed) + `--build-drift` (what diverged) registered in 06 §6; completeness column (declared/hermetic/contracted/deterministic, `BLD0–BLD4` proposed §7) alongside `--grades`/debt, **not a new rung**; band claim in the allocation registry. |
| **D227** | **Build verdict kinds** — `build_verdict` (target-scoped artifact verdict, supersedes/extends `build-artifact`), `graph_verdict` (declared matrix + input hashes + hermeticity facts); snake_case JSON kind / kebab-case prose; schema minor bump (additive). |

## 9. Language-vs-harness boundary (ledger L7; "Quasi is a compiler, not a platform")

| Compiler (Quasi) declares & checks | Harness decides & orchestrates |
|---|---|
| `[targets]` / `[extensions]` manifest declaration surfaces (→ 10 §15) | **when to build which target** (CI scheduling, build ordering) |
| extension-point service shapes (`std.build.Lint`/`Checker`/`Stage`) + extension contracts | build-cache policy tuning (pruning, retention, eviction) |
| the two obligation families + structural-hash identity in the invalidation graph (→ 04 §3b, → 06 §3) | fleet/orchestration of parallel target builds |
| the build graph structure (targets × inputs × extensions, content-addressed) | **which extensions to enable** per build (language only guarantees a registered extension is contract-bearing and drift-checkable) |
| verdict kinds (`build_verdict`, `graph_verdict`) + store keys | autonomy levels for build/extension changes |
| `--build-delta` / `--build-drift` flags + the build-completeness column; 35xx band + project-namespaced extension bands | — |

Rule of thumb: *what the build produces and how it's verified* = Quasi; *when
to rebuild / which target* = harness.

## See also

- → 18-consolidation-ledger.md (L3/L5/L6/L7; D222–D227; §3b 35xx; §4a `--build-delta`/`--build-drift`; §6b `build_verdict`/`graph_verdict`; §10c `[targets]`/`[extensions]`/`quasi.lock`)
- → 06-compiler-architecture.md §1/§2/§3/§5 (pipeline, store, hermetic build), → 10-pseudocode.md §15 (manifest — `[targets]`/`[extensions]` land here)
- → 04-verification-system.md §3b (obligation pipeline), → 07-stdlib-ecosystem.md §1 (`std.build.*` services), → 11-new-ideas.md §8 (debt machinery)
- → 17-hot-reload.md (build/reload composition), → 21-distribution-registry.md (provenance consumption), → 23-cli-tooling-registry.md (allocation registry for band reservations)
- → 03-language-design.md §9 (dialect floor), → 12-glossary.md (build graph, target, hermetic, extension point)
