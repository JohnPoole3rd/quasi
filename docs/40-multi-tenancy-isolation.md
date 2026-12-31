# Quasi: Multi-Tenancy & Isolation

**Thesis.** Multi-tenancy is a declared, drift-verifiable concern, not an ops
afterthought: a package must say *whose* data, *whose* effects, *whose*
budget — and the checker holds it to segregation, leakage-freedom,
per-tenant totality, boundary conformance. The KB's primitives were strong
but the layer was absent (grep: zero tenant/isolation/segregation hits):
services are global (→ 03 §3), `provide { … }` swaps services for a *test
scope only* (→ 10 §4), taint models trusted/untrusted but not *whose* data
(→ 11 §3), `@budget` composition is per-function (→ 11 §4). This note adds
**two support forms (`tenant`, `boundary`), four obligation families, a
drift/coverage surface, the TI1–TI4 column** (→ 18-consolidation-ledger.md
= SSOT).

**Scope (ledger L7).** Quasi declares & checks isolation scopes, seams,
labels, per-tenant contracts; the harness decides tenancy strategy (how many,
sizing, provisioning, quota policy).

## 1. Language surface — `tenant` + `boundary` support forms

Both are new **slot-pattern support forms** (ledger L3/§10a — join the
support-form set `impl`/`layer`/`use` + `plugin` (→ 37-plugin-architecture.md);
same skeleton `attributes → keyword → name → structure` (→ 10 §2), no ordinal
claim, distinct from the 16 base kinds (→ 10 §2)).

### 1.1 `tenant` — persistent named isolation scope

```quasi
pub tenant acme {
    intend    { goal: "acme's isolated workspace" }               // → 11 §1, optional
    provides  { Store => Store.Sqlite,                             // tenant-scoped bindings
                std.sys.Clock => std.sys.Clock.Fixed }
    partition {
        data:   Row by tenant,                                     // data segregation
        budget: { memory: 512mb, tasks: 16, io: 10gb }             // @budget keys (→ 11 §4)
    }
    requires  { active_users <= 10_000 }                           // admission contract
    ensures   { every_row_tenant_labeled && budget_within }        // per-tenant guarantee
}
```

Fixed clause order `intend → provides → partition → requires → ensures`
(low choice-entropy; mirrors the fn zone discipline of ledger L4):

| clause | declares | composes with |
|---|---|---|
| `intend` | why the tenant exists | `intend` block (→ 11 §1), reused |
| `provides` | tenant-scoped service namespace | **generalizes test-scope `provide`** (→ 10 §4) to a *persistent* isolation scope |
| `partition` | data + resource partitioning | `@budget` (→ 11 §4); data persistence (→ 26-data-persistence.md); release-to-partition (→ 35-resource-lifecycle.md) |
| `requires` | admission contract | contracts (→ 03 §5) |
| `ensures` | per-tenant guarantee | contracts + totality (→ 04 tier 2/3) |

**Key integration — `provides`:** a tenant binding *is* a `provide` made
persistent. `needs { Store }` inside acme resolves to `Store.Sqlite` —
dotted-path service resolution per the phase-0 module model (→ 07 §3), with
`<Service>.<Impl>` layer naming (→ 03 §7) keeping bindings inside the frozen
effect vocabulary (→ 03 §3, → 07 §1; SSOT → 44-glossary.md §2). A test's
`provide { … }` overrides tenant bindings **for the test scope only**. Every
binding must satisfy the service's `requires`/`ensures` — double-conformance
(→ 07 §1) applies per tenant. Resources acquired inside a tenant scope
release *to that tenant's partition* — `errdefer` cleanup is tenant-scoped
(→ 03 §4).

### 1.2 `boundary` — contract-carrying seam

```quasi
pub boundary acme_to_globex: acme → globex {
    fn share(row: Tenant<acme, Row>) -> Pure<Row>
        requires { row.summary_only }
        ensures  { result.tenant == .Shared && !result.contains_pii }
}
```

- Rule borrowed verbatim from taint (→ 11 §3 rule 3): **"crossing is a
  contract"** — a value moves between tenants only through a declared
  boundary whose `requires`/`ensures` discharge (tier-3 minimum;
  auto-discharge where possible). The upgrade is a proof, not a cast.
- **Ghost tenant label** extends taint/provenance (→ 11 §3): `Tenant<Name, T>`
  — **orthogonal** to `Tainted`/`Pure`, composing elementwise (taint rule 4).
  Enforcement modes mirror taint: `quick` = runtime tag byte; `contracted`+
  = ghost labels, zero runtime bytes (→ 04 tier 5).
- **Ownership conformance** (→ 03 §4): a scope-anchored borrow escaping its
  tenant scope is a violation — reference-escape re-applied at the tenant seam.

### 1.3 Declared vs ad-hoc-shared (the checkable distinction)

- **Declared:** state/effects/resources inside a `tenant` block with a
  boundary record → verifiable.
- **Ad-hoc-shared:** `Shared<T>`/`Channel<T>`/caches/global state crossing a
  seam with **no boundary record** → unverifiable isolation. Lint QUASI9301:
  warn at `quick`/`contracted`, error at `proved`. Fixes: declare a
  `boundary`, or tag with a tenant label.
- **Lighter convention alternative:** `pub type TenantId : u64` newtype
  (→ 10 §3) + `ghost tenant: TenantId` fields; `@derive` encoders preserve
  the label (→ 10 §10 rule 2) — but then isolation is convention, **not** a
  declared, drift-verifiable artifact.

## 2. Obligation families (→ 04 §3b; structural-hash identity → 06 §3)

Four families enter the pipeline (ledger §5, step 2), keyed by structural
hash of (statement + dependency set — now incl. **tenant declaration hash +
boundary declaration hash + tenant label set**). Instantiated **per tenant**
(`tenant-leakage:acme→globex`, `tenant-totality:acme`); auto-discharge pass
applies (label present, binding resolves → silent; open goals print with
known facts, → 04 §3b step 4).

| family | holds you to | composes with |
|---|---|---|
| `tenant-segregation` | tenant data/effects/resources isolated: service calls resolve within the boundary; every persisted row carries a tenant label | taint labels (→ 11 §3), effects (→ 03 §3), data persistence (→ 26-data-persistence.md) |
| `tenant-leakage` | no data/effect path A→B crosses a seam without a declared `boundary` with discharged contract — cross-tenant leak, tenant-scoped analogue of QUASI5002 | taint flow (→ 11 §3), boundary-transfer (→ 03 §4) |
| `tenant-totality` (+ `tenant-budget-fit`) | tenant contract total: every public fn in scope discharges `requires`/`ensures` for admitted inputs. Sub-obligation **`tenant-budget-fit`**: per-fn `@budget` fits the partition budget — extends `@budget` composition from "callee fits caller" to "callee fits its *tenant*" (→ 11 §4) | contracts (→ 03 §5), totality (→ 04 tier 2), resource lifecycle (→ 35-resource-lifecycle.md) |
| `tenant-boundary-conformance` | boundaries respected by all accesses: borrows don't escape the tenant; boundary contracts discharge at tier 3+ | ownership (→ 03 §4), effects-as-services (→ 03 §3) |

**Invalidation (→ 06 §3):** editing acme's `partition` invalidates acme's
obligations + leakage obligations citing acme; globex untouched unless it
cites acme's boundary — narrow re-proof, never the package. Loop stays < 1 s:
obligations are per-tenant-instantiated and content-addressed.

## 3. Drift & coverage

Drift family per ledger L6. Area word: **`tenant`**. Registered in 06 §6a
(drift-family flag registry; ledger §4), alongside `--intent-drift`.

| flag | verb | reports |
|---|---|---|
| `--tenant-delta` | `quasi check` | tenants added/removed/renamed, `partition` changes, `requires`/`ensures` **weakened** (= review event, with `--contract-delta`, → 03 §5 / → 04 §3c) |
| `--tenant-drift` | `quasi check` | declared vs actual: undeclared ad-hoc-shared state (QUASI9301), label violations, undeclared boundary crossings, silently unsatisfied contracts |

**Coverage rides debt (ledger L2):** no `--tenant-coverage`, no third kind.
`quasi debt` reports `tenant_coverage` (TI distribution) + named gaps with
prices (`area: "tenant"` inside `debt_verdict`); `--grades` reports the
column; `--next` proposes the cheapest closure (→ 11 §8).

## 4. Machine-readable verdicts (ledger L1)

Generic envelope `delta_verdict`/`drift_verdict`, `{ area, artifact,
entries }` — granularity from `area`, not per-area kind names. snake_case
JSON / kebab-case prose (L6). Storage/invocation split: store-recorded per
structural hash (→ 06 §2, additive minor bump); invocation via flags. Area
store kind (ledger §6b): **`tenant_verdict`**. Causal-trace anatomy (→ 11
§12) for every tenant diagnostic: expected-vs-actual + derivation + fixes.

Phase-0 storage layout (→ 06 §2, §9a): records land in the content-addressed
verdict store (`quasi-store` crate; `--db DIR` / `$QUASI_DB`, cache at
`~/.cache/quasi`, prunable + branch-aware via `--store-branch`), keyed by the
structural hash incl. tenant/boundary declaration hashes + tenant label set;
every record carries `schema_version` — `tenant_verdict` is an additive kind
(minor bump, no migration, ledger §6b). The invalidation graph keeps re-proof
narrow: editing a tenant invalidates only its own + citing leakage
obligations (§2).

```json
{
  "kind": "drift_verdict",
  "area": "tenant",
  "artifact": { "name": "acme", "hash": "tenant-41c9…" },
  "entries": [
    { "entry": "undeclared_shared", "item": "Shared<SessionCache>",
      "detail": "crosses acme/globex seam with no boundary record",
      "code": "QUASI9301" }
  ]
}
```

`delta_verdict`: same envelope (`entries[].change` — tenant added/removed,
partition changed, contract weakened). Coverage rides `debt_verdict` (L2).

## 5. Completeness ladder — TI1–TI4 (ledger L5: cross-cutting column)

Isolation is *orthogonal* to the 5-tier ladder (any tenant sits at
`quick`→`proved`); folding into the effects axis loses data/resource, into
security loses partitioning/contract — it *composes* with both. Tier ×
dimension column on `--grades`/`debt`. `TI` collision-audited (ledger §7);
`MT1–MT4` dormant fallback.

| rung | name | buys |
|---|---|---|
| **TI1** | declared | tenant with tenant-scoped service namespace (boundary record exists) |
| **TI2** | segregated | data + resources partitioned per tenant (contract declared, checked) |
| **TI3** | contracted | per-tenant `requires`/`ensures` declared + discharged (tier-3 grade) |
| **TI4** | proved | ghost tenant labels, boundary-conformance proofs, leakage-free provenance (tier-5 grade) |

```
tier1: 62%  tier3: 31%  tier5: 7%  |  tenant: TI1 40%  TI2 30%  TI3 20%  TI4 10%
```

## 6. Diagnostic bands (ledger §3b)

Primary **93xx** (9### multi-tenancy family, 930x–933x). Fallbacks dormant
per allocation convention: `3040x–3049x` (ownership seams) / `54xx–58xx`
(taint provenance); promotion re-runs the §3 audit. Codes once, never
reused; guide card per code (→ 05 §4.1).

| sub-band | family | examples |
|---|---|---|
| 930x | declaration & boundary artifacts | 9301 ad-hoc-shared state, no boundary record; 9302 missing boundary at a seam; 9303 label missing on crossing/persisted value |
| 931x | segregation & leakage | 9310 cross-tenant data leak (leak path, mirrors QUASI5002); 9311 effect/service leak; 9312 borrow escapes tenant scope |
| 932x | contracts & resources | 9320 contract incomplete at TI3; 9321 budget-partition violation (`tenant-budget-fit`); 9322 totality gap |
| 933x | drift & coverage | 9330 tenant drift (`--tenant-drift`); 9331 coverage gap (debt machinery) |

## 7. Worked example — two tenants, one seam, drift-checked

```quasi
pub tenant acme {
    intend    { goal: "acme's isolated workspace" }
    provides  { Store => Store.Sqlite, std.sys.Clock => std.sys.Clock.Fixed }
    partition { data: Row by tenant, budget: { memory: 512mb, tasks: 16, io: 10gb } }
    requires  { active_users <= 10_000 }
    ensures   { every_row_tenant_labeled && budget_within }
}

pub tenant globex {
    intend    { goal: "globex's isolated workspace" }
    provides  { Store => Store.Postgres }
    partition { data: Row by tenant, budget: { memory: 256mb, tasks: 8, io: 4gb } }
    requires  { active_users <= 2_000 }
    ensures   { every_row_tenant_labeled && budget_within }
}

pub boundary acme_to_globex: acme → globex {
    fn share(row: Tenant<acme, Row>) -> Pure<Row>
        requires { row.summary_only }
        ensures  { result.tenant == .Shared && !result.contains_pii }
}
```

Obligations: `tenant-segregation:acme`/`:globex` (rows labeled; `needs {
Store }` resolves per tenant), `tenant-leakage:acme→globex` (`share`
discharges at tier 3), `tenant-totality:acme` (+ `tenant-budget-fit`: per-fn
`@budget` inside 512mb/16 tasks/10gb), `tenant-boundary-conformance`.

```
$ quasi check --tenant-drift
QUASI9301  drift  ad-hoc shared state across a tenant seam
  Shared<SessionCache> crosses acme/globex with no boundary record
  derivation:
    acme.provides   … no binding for SessionCache
    globex.needs    … resolves SessionCache outside the tenant namespace
  fixes:
    1. declare `pub boundary acme_to_globex` covering the cache seam
    2. or tag: `Shared<Tenant<acme, SessionCache>>`

$ quasi debt
tenant_coverage: TI1 100%  TI2 60%  TI3 40%  TI4 10%
  gap: tenant globex — no boundary declared; 2 Shared<T> cross tenant seams
       cheapest close: declare one `boundary` (~2 obligations)
```

## 8. Decisions (ledger §2b: D336–D341)

| # | decision | changes if |
|---|---|---|
| **D336** | `tenant` support form: persistent named isolation scope; `intend → provides → partition → requires → ensures`; `provides` generalizes test-scope `provide` (→ 10 §4) | evals prefer newtype + ghost-field convention (§1.3) |
| **D337** | `boundary` support form: contract-carrying seam; "crossing is a contract" from taint (→ 11 §3); ghost `Tenant<Name, T>` orthogonal to/composing with `Tainted`/`Pure`; quick tag byte vs contracted+ ghost | Layer S freeze (→ 04 §3a) shows label flow rules don't auto-discharge |
| **D338** | families `tenant-segregation`, `tenant-leakage`, `tenant-totality` (incl. `tenant-budget-fit`), `tenant-boundary-conformance` → 04 §3b, hashed incl. tenant/boundary hashes (ledger §5) | reproof gate (→ 09 D7) misses tenant subgraphs |
| **D339** | `--tenant-delta`/`--tenant-drift` on `check` (ledger §4); weakening = review event | CLI folds area flags into `--area` |
| **D340** | envelope + `area: "tenant"` + `{area, artifact, entries}`; store kind `tenant_verdict`; coverage rides debt (L1/L2) | consolidation prefers per-area triplets |
| **D341** | **TI1–TI4** column (L5/§7; `MT1–MT4` fallback); bands **93xx** (930x–933x); standalone note `40-multi-tenancy-isolation.md` | column renamed; 9### allocated elsewhere |

## 9. Language vs harness boundary (ledger L7)

| Compiler — declares & checks | Harness — decides & orchestrates |
|---|---|
| `tenant`/`boundary` declarations | how *many* tenants; tenant sizing |
| `partition` contracts (data/resources/budgets) | isolation-level *selection* per tenant |
| per-tenant `requires`/`ensures` + obligation families | provisioning / orchestration / lifecycle |
| tenant-scoped service resolution (`provides`) | quota *policy* (what the caps should be) |
| leakage obligations + drift/coverage verdicts | when to split/merge tenants; billing |
| `--tenant-delta`/`--tenant-drift` + TI column | surfacing verdicts to humans/CI |

Rule of thumb: Quasi *checks* isolation is declared and verifiable; the
harness *decides* the tenancy strategy.

## 10. Phase-0 isolation surfaces (stage-0 workspace)

Where the tenant/boundary layer lands in the phase-0 repo (→ 06 §9):
compiler in Rust `crates/`, orchestration harness-side.

### 10a. Crate boundaries (→ 06 §9a)

| Crate | Isolation responsibility |
|---|---|
| `quasi-parse` | `tenant` / `boundary` support forms; fixed clause order `intend → provides → partition → requires → ensures` (§1.1) |
| `quasi-hir` | tenant-scoped service resolution (`provides`/`needs`), effects + ownership facts with tenant labels (§1.2) |
| `quasi-mir` | formal semantics: `Tenant<Name, T>` ghost labels, boundary contracts as the proof substrate (§1.2, §2) |
| `quasi-store` | `tenant_verdict` records, content-addressed by structural hash (§4, §10b) |
| `quasi-prove` | tenant obligation families, structural-hash identity, auto-discharge (§2) |
| `quasi-codegen` | runtime representation per dialect: quick tag bytes vs contracted+ ghost labels (§1.2) |
| `quasi-cli` | `--tenant-delta` / `--tenant-drift`, `quasi debt` `tenant_coverage`, TI column on `--grades` (§3, §5) |
| `quasi-lsp` | inline tenant/boundary hints + drift decorations |

The store and proof crates stay language-neutral so self-hosting is never
blocked by the Rust host (→ 06 §9a guardrail, → 15-rust-bootstrap.md).

### 10b. Store package layout

Two "store" surfaces, one vocabulary:

- **Verdict store (compiler side):** `quasi-store` — content-addressed facts
  keyed by input hash (→ 06 §2). Tenant records: `tenant_verdict` kind
  (ledger §6b), keyed by structural hash incl. tenant/boundary declaration
  hashes + tenant label set; `schema_version` on every record; additive
  minor bump per new kind (no migration); `--db DIR` / `$QUASI_DB`, cache at
  `~/.cache/quasi` (prunable, branch-aware `--store-branch`); invalidation
  graph over hashes keeps re-proof narrow (§2).
- **Store service (language side):** the `Store` examples in §1.1 / §7
  follow the frozen patterns — `pub service Store` (→ 10 §2),
  `<Service>.<Impl>` layers (`Store.Sqlite`, `Store.Postgres`; → 03 §7),
  `std.store.*` access package (→ 07 §1), dotted-path module model
  (→ 07 §3). Tenant `partition { data: … }` binds these
  (→ 26-data-persistence.md), and persisted rows carry tenant labels
  (§2 obligation families).

### 10c. Effect vocabulary (frozen palette)

Tenant examples use only the phase-0 frozen effect vocabulary (→ 03 §3,
→ 07 §1; SSOT → 44-glossary.md §2): `needs` / `fails` / `provide` clauses;
OS-level services under `std.sys.*` (`std.sys.Fs`, `std.sys.Clock`, …) with
named doubles carrying tier-3 conformance contracts (`std.sys.Clock.Fixed`,
`std.sys.MemFs`, …); sharing kit `Shared<T>` / `Channel<T>` / `Sink<T>`
(→ 03 §4) is the ad-hoc-shared surface QUASI9301 warns about (§1.3).
Runtime permissions follow the needs-set-is-the-permission-set rule
(→ 06 §6a): a tenant's `provides` bindings + `partition` budgets (`@budget`,
→ 11 §4) bound what each tenant's effects may touch; the harness still
decides quota policy (§9).

## See also

→ 18-consolidation-ledger.md (SSOT) · → 39-edge-constrained.md (tenant
`provides` resolves inside an `env`'s `needs`; degrade layers satisfy tenant
contracts) · → 41-scheduling-automation.md (schedules fire inside a tenant
scope; `sched-no-conflict` with `tenant-budget-fit`) · →
42-concurrency-task-model.md (lifecycle per tenant partition; `@budget(tasks)`)
· → 03 §3–§5, → 06 §2/§6a/§9a, → 11 §3–§4/§8, → 26-data-persistence.md,
→ 35-resource-lifecycle.md
