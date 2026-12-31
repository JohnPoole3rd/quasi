# Quasi: FFI & Interop

**Thesis.** The foreign-code boundary as a **verifiable concern**. The KB's FFI surface was attribute names (`@ffi`/`@export` table rows) and one trust-chain line (06 §1: "FFI / C calls → axiom") — not a layer. This note names it: foreign declarations, type mapping, contract/taint crossing, drift machinery, verdicts — all by extending existing seams (slot kinds, clauses, manifest, obligation pipeline, invalidation graph, store, debt machinery). Locked stances: **no new item kinds** (L3); bindings reuse the L4 zoned clause order (`intend → requires → ensures → … → needs → fails → on_fail`); generic verdict envelope (L1); coverage rides debt (L2); cross-cutting column (L5); compiler-not-platform (L7).

## 0. Premise — the gap this fills

| KB has | Missing (named here) |
|---|---|
| `@ffi`/`@export` attribute rows (03 §7, 10 §10, 07 §2) | **Foreign-declaration grammar** — C/ABI signature → Quasi declaration; bodyless-binding rule |
| Trust chain `FFI / C calls \| axiom` (06 §1) | **Foreign-type mapping layer** — C→Quasi table, opaque handles, ownership crossing |
| 15 §5: "contracts become axioms, mechanically" (one sentence) | **Contract-crossing rules** — default tier, composition, review-event wiring |
| 11 §3 flow rules (never applied at seam); 07 §1 doubles (no foreign services) | **Taint/effects at the boundary** — sources, sinks, crossings, doubles |
| Nothing foreign-specific in 06 §2/§6/10 §15 | **Drift/coverage machinery** — binding identity, drift flag, coverage scoring, foreign pins |

## 1. Language surface

### 1a. Inbound — a foreign module is a `service` declared with `@ffi`

A foreign library/header/IDL is bound as a Quasi module by declaring it a **service** whose methods are `@ffi` bindings — reusing the service kind ("signatures only, no bodies", 10 §4) and the layer/double machinery:

```quasi
@ffi(lib: sqlite, abi: c)
pub service Sqlite {
    @ffi(sym: "sqlite3_open")
    fn open(path: str) -> Option<Db>
        intend { goal: "open a database file for read/write" }
        requires { path.len() > 0 && path.len() <= 4096 }
        ensures  { result.is_some() => result.is_open }
        fails    { SqliteError }

    @ffi(sym: "sqlite3_close")
    fn close(move db: Db) -> void            // transfer — foreign side frees

    @ffi(sym: "sqlite3_query")
    fn query(db: Db, sql: str) -> Vec<Row>   // shared borrow — caller keeps db
}
```

- `@ffi(...)` parameters: `lib:` (names the manifest `[ffi]` entry), `sym:` (foreign symbol), `abi:` (`c` | `wasm` | `objc` | `jni` — 07 §2 FFI/ABI row). Attribute form matches `@derive(...)`/`@budget(k: v)` (canonical D18 form).
- **Slot-pattern exception to register** (10 §2): a `@ffi`-marked service/fn is a **bodyless binding** — `attributes → keyword → name → signature → clauses`, no `{ body }`. Joins existing exceptions (`impl`, `layer`, `use`, string-named `test`) without a new kind.
- Clauses reuse the L4 fn zones verbatim — the frozen effects vocabulary applies unchanged (03 §3: `needs { services }` / `fails { errors }`, least privilege per 10 §4 "no access by default"); `schedule`/`cache`/`task` optional on bindings; `on_fail` carries recovery beyond `fails`.
- **Parameter ownership disposition** uses the call-site mode vocabulary (`f(x)` borrow / `f(mut x)` exclusive / `f(move x)` transfer) as a **declaration-site prefix** — a regular extension of the fn slot (modes already exist; 10 §5). Disposition (who frees) is part of the binding declaration, checked by `ffi-boundary`; cleanup composes with `defer`/`errdefer` (10 §8).

### 1b. Manifest — the `[ffi]` table (10 §15 extension; ledger §10c)

Foreign libraries are **not** Quasi packages; they get their own governed manifest table — one of the consolidated `package.quasi` sections (10 §15), slotting into the phase-0 manifest skeleton (name/version/quasi/license + `[deps]` + `[project]`; the root manifest follows the same shape):

```toml
# package.quasi — [ffi] slotted into the phase-0 manifest skeleton (10 §15)
name    = "myapp"
version = "0.1.0"
quasi   = "1.2"              # toolchain pin — same vocabulary as [deps]/[project]

[deps]
std     = "1.2"              # std ships with the toolchain; pinned like any dep

[ffi]                        # foreign libraries — manifest entries, not packages
sqlite = { lib = "sqlite3", header = "sqlite3.h", version = "3.44", abi = "c" }
zlib   = { lib = "z",       header = "zlib.h",    version = "1.3",  abi = "c" }
```

Each entry is a **drift anchor**: lib + header + version pin + ABI mode. Pins compose with lockfile/toolchain pinning and `--frozen` hermetic mode (→ 21-distribution-registry.md): foreign artifacts pinned like deps, so `quasi pkg fetch --frozen` freezes them too — `quasi.lock` records the resolved foreign-artifact hashes alongside dependency + toolchain pins (10 §15). The `pkg` verbs (`add`/`remove`/`update`/`version`/`lock`/`fetch`/`why`/`info`/`search`) are stage-0 registry data in `crates/quasi-cli/src/registry.rs` (→ 23-cli-tooling-registry.md). Keys registered per manifest-schema governance (→ 20-test-and-lifecycle.md D193).

### 1c. Declared binding vs ad-hoc linking

- **Declared binding** (canonical): a `@ffi` fn/service method with a manifest `[ffi]` source — typed, contract-crossable, drift-verifiable, registered; the default the checker pushes toward.
- **Ad-hoc linking** (escape hatch): dynamic/undeclared foreign calls (dlopen-style) legal **only inside `unsafe { ... }`** with the enumerated obligation set (10 §5: aliasing, invariant maintenance, checker parity) extended to the foreign seam. An undeclared foreign call outside `unsafe` fails `quasi check` with the existing undeclared-service pattern (22xx band) — no new construct.

### 1d. Outbound — `@export` (same seam, reversed)

`@export(sym: "paginate", abi: c)` on a fn/service: the compiler emits a C-ABI shim as **first-class generated Quasi code** (10 §10 rule 1: inspectable/diffable). The export surface gets the same checks as inbound — the contract shell is the ABI guarantee a foreign caller relies on. Export signature changes are contract-delta events (weakening breaks foreign callers → MAJOR per 11 §2). WASM remains the sandboxed export path (15 §5); no plugin ABI before 1.0 (00 non-goals) — stability via store + `rewrite`. Sig-file generation (05 §7) covers the export surface.

### 1e. Foreign-type mapping layer

Three tiers, all extending the `type` kind (`pub type Name : Base where pred`, canonical):

1. **Compiler-owned scalar table** (deterministic, versioned — "inferred for mechanics", 13 §2): `int`→`i32`, `unsigned`→`u32`, `char*`→`str` (NUL-terminated), `T*`→`Option<T>` (NULL→`.None`, "no hidden nil", 10 §3), `double`→`f64`, `bool`→`bool`, `void`→`void`, function pointers→fn types with effects, C structs/enums→declared mappings. The table is a **compiler fact**, versioned; its version enters binding hashes (§4) so a table upgrade re-derives bindings (like solver-version cache keys).
2. **Author-declared mappings** via the `ffi<...>` type constructor on `type` items — joins the composite-type grammar (`Vec<T>`, `Map<K,V>`):

```quasi
pub type RowId  : ffi<u64>                  // mapped foreign scalar
pub type Month  : ffi<u8> where 1..=12      // refinement composes over foreign base
@ffi(lib: sqlite)
pub type Db     : ffi<sqlite3*>             // opaque handle — linear by default
```

   Refinements over foreign bases are the **ghost-invariant-at-the-seam** move (tier 5): predicate is a proof obligation, zero runtime bytes.
3. **Opaque handles** are just `ffi<opaque-C-type>` bases — no Quasi structure declared; treated as linear-owned handles whose disposition is declared per binding (§1a), cleaned via `defer`.

## 2. Contract crossing & the default tier

- **Can a foreign fn carry `requires`/`ensures`?** Yes — identically to any fn. The contract shell is the binding's declaration; the foreign behavior behind it is the unverified part.
- **Default tier for uncontracted foreign code:** a `@ffi` binding without a contract shell defaults to **tier-1-equivalent + generated axiom** — typed signature + effects, behavior emitted as a generated axiom (e.g. `pub axiom ffi_sqlite3_open_contract : <proposition>`) registered in the package's axiom register (04 tier 5), rationale pre-filled from `intend` (11 §5 auto-record). Axiom additions are review events (04 §3c) and MAJOR per contract-derived versioning (11 §2).
- **Composition:** a Quasi fn calling an axiom-only binding proves its `ensures` **"modulo registered assumptions"** (15 §5) — the trust chain's FFI row becomes operational: what's declared, registered, checked.
- **Upgrade path is additive** (10 §14 rule 4): author replaces the generated axiom with a real contract shell (tier 3) → axiom retired, family re-checks, tier mix improves (visible in `--grades`, §6).

## 3. Taint & effects at the boundary

Composes with 11 §3 taint types and the security fold (trust boundaries) — applied at the seam, not re-derived:

| Rule | Statement |
|---|---|
| **F1 (source)** | `@ffi` binding return is **born `Tainted<T>`** when axiom-only (tier 1–2) — foreign code is an unattested source |
| **F2 (sink)** | values passed **into** `@ffi` methods are sinks — `Tainted<T>` input requires a prior crossing **or** the binding's `requires` shell covers it (the `requires` *is* the input-side crossing contract) |
| **F3 (crossing)** | **tier-3+ binding (contract shell) upgrades output to `Pure<T>`** — the contract is the proof, not a cast. Zero new clauses: *contract shell = taint crossing* |
| **F4 (composition)** | labels flow elementwise through foreign containers — `Tainted<Vec<Row>>` keeps per-element labeling; foreign containers map through `ffi<...>`, label rides along |

Leak diagnostics reuse the causal-trace anatomy (11 §12): "tainted `input` reached foreign sink `sqlite.query` via …; leak path: …" — general leaks in 5### taint band, FFI-specific in 38xx (§8).

**Effects:** a foreign module **is a service**, so `needs { sqlite }` on the calling fn declares the foreign capability — least privilege (10 §4: "no access by default"); the runtime permission model (06 §6: "`needs` set *is* the permission set"; `quasi run --sandbox`) extends to foreign modules. The frozen effects vocabulary applies unchanged (03 §3; guides/03-effects.md): `needs { services }` / `fails { errors }`, error composition `f()?` / `f() ?? v` / `catch` / `fail`. `fails { SqliteError }` carries the foreign error surface; error-code→variant mapping lives in the **generated binding module** (first-class Quasi code) — no new clause. **Deterministic doubles** (07 §1 rule 2): a foreign module must ship ≥1 double — a `layer` implementing the same surface (e.g. `layer Sqlite.Memory: Sqlite`) conforming to the contract shell (or axiom) at tier 3+, swapped in via `provide { ... }` for test scopes exactly like std doubles (03 §3). `@budget` on bindings: `time`/`io`/`allocs` bounds — a subset of the frozen D18 key set (`time`/`memory`/`allocs`/`io`/`tasks`/`wall_clock`/`cost`, 11 §4) — checkable statically (declaration) and measured via doubles under deterministic sim services (`std.tasks.Tasks.Deterministic` + `std.sim.SimClock`, standard doubles per guides/03-effects.md); measurement verdicts keyed by input hash.

## 4. Obligation families & drift machinery (→ 04 §3b; ledger §5)

Two families enter at step 2 with structural-hash identity (P0-1, 06 §3); IDs `ob-<family>-…`. The six seam concerns fold into these two named families as members:

| Family | Members | Open-obligation trigger |
|---|---|---|
| `ffi-contract` | contract shell present **or** registered axiom (uncontracted → generated axiom on accept); foreign-type mapping declared for every signature type; mapping-table version pinned | unmapped foreign type; binding with neither shell nor axiom |
| `ffi-boundary` | effects declared (`needs`/`fails` — foreign calls are services); taint flow F1–F4; linear/ownership crossing + disposition (`move`/`mut`/plain prefix); drift (binding hash vs foreign-artifact hash) | undeclared foreign effect; tainted value to foreign sink without crossing; linear crossing without disposition; hash mismatch (review event) |

`ffi-budget` folds into the existing `@budget` family — no new family. **Binding identity:** each `@ffi` binding carries a **structural hash** — foreign signature text + mapping resolution + contract shell + effects + taint disposition + lib pin + header hash + mapping-table version — entering the invalidation graph (06 §3) exactly like obligation identity: a foreign-artifact change re-verifies only affected bindings, not the package.

**Flag:** `quasi check --ffi-delta` (ledger §4a; 06 §6 SSOT; drift-family member per L6; `--about` covers filtering — no new filter flag). Reports: (a) **artifact drift** — fetched/pinned artifact hash ≠ manifest pin; (b) **signature drift** — re-derived binding signature ≠ recorded; (c) **contract drift** — boundary contract weakened without review (review event, 03 §5); (d) **coverage gaps** (§4a below).

**Generation determinism:** same header/library + mapping-table version + dialect ⇒ **byte-identical generated binding module** (reproducible-build goal, 15 §3, applied to FFI). `--ffi-delta` re-derives and compares — non-deterministic regeneration is drift-class (3884). Generated bindings are first-class Quasi (`quasi show`/`map`), diffable like any codegen. **Check/measure split** (11 §4): *check* — typing/contract/effect/taint declarations, < 1 s incremental via binding hashes; *measure* — foreign-call behavior via doubles, instrumented runs under deterministic sim services, `@budget` enforcement, verdicts keyed by input hash and cached.

**Coverage rides debt (L2):** no coverage flag, no coverage verdict kind. `quasi debt` gains an **FFI sub-score** — weighted fraction of bindings below tier 3 (binding ×2, foreign service ×3, axiom ×4):

```
quasi debt
  ffi: 58%   gap: sqlite — 5 bindings axiom-only
       cheapest close: add contract shells to 3 (~1 obligation each, auto-dischargeable)
```

`quasi check --next` prices the cheapest FFI rung per binding; trend/debt-ceiling machinery (`quasi debt --budget`) applies unchanged.

## 5. Worked example — bind sqlite, cross the boundary, check drift

```quasi
// package.quasi:  [ffi]  sqlite = { lib = "sqlite3", header = "sqlite3.h",
//                                  version = "3.44", abi = "c" }

@ffi(lib: sqlite, abi: c)
pub service Sqlite {
    @ffi(sym: "sqlite3_open")
    fn open(path: str) -> Option<Db>
        requires { path.len() > 0 && path.len() <= 4096 }
        ensures  { result.is_some() => result.is_open }
        fails    { SqliteError }
}

pub fn load_rows(path: str) -> Vec<Row>
    needs   { sqlite }
    fails   { SqliteError, Malformed }
{
    let db = Sqlite.open(path) ?? fail .NoDb
    let rows = db.query("SELECT * FROM t")
    Sqlite.close(move db)
    rows
}
```

`open` carries a contract shell → output upgrades to `Pure<Db>` (F3); `load_rows` declares `needs { sqlite }` (permission set); the double `layer Sqlite.Memory: Sqlite` makes the module testable without the foreign library (07 §1 rule 2). After a header bump:

```
$ quasi check --ffi-delta
ffi delta (sqlite)
  artifact drift:  libsqlite3 hash ≠ [ffi] pin 3.44 (QUASI3881)
  signature drift: sqlite3_open → sqlite3_open_v2 arity (QUASI3882 — review event, contract_delta)
  fixes: re-derive binding; update contract shell; bump [ffi] pin after review
  verdict: drift_verdict area=ffi — 2 entries, 1 review event
```

## 6. Machine-readable verdicts & the ladder

**Verdict surface.** L1 governs drift surfaces: `delta_verdict`/`drift_verdict` envelopes, payload `{ area, artifact, entries }`, `area: "ffi"`, JSON snake / prose kebab. Store kinds (ledger §6b; additive, minor bump, 06 §2): **`ffi_verdict`** (per-binding record: structural hash, mapping, contract status, effects, taint disposition, lib pin) and **`interop_verdict`** (module-level health: tier mix per module, gaps, prices). The lens's three proposed kinds subsume: binding records → `ffi_verdict`; drift → generic envelope `area: "ffi"`; coverage → `debt_verdict` with `area` discriminator (L2). Worked `drift_verdict`:

```json
{
  "kind": "drift_verdict",
  "area": "ffi",
  "artifact": { "name": "sqlite", "hash": "sha256:…" },
  "entries": [
    {
      "kind": "signature_drift",
      "concern": "pub fn open (sym sqlite3_open)",
      "change": "expected int sqlite3_open(const char*) — actual int sqlite3_open_v2(const char*, sqlite3**, int)",
      "derivation": [{ "fact": "header hash changed", "from": ["[ffi] pin"] }],
      "fixes": [
        { "action": "re-derive binding", "patch": "quasi check --ffi-delta --rederive" },
        { "action": "update contract shell for new arity" }
      ],
      "contract_delta": true
    }
  ]
}
```

**Ladder stance (D235): cross-cutting column, not a new rung set.** The 5-tier vocabulary is unchanged; FFI completeness is measured **on** the existing ladder — the column reports the binding-tier mix, collision-free by construction:

| Tier | FFI rung (applied to a binding) |
|---|---|
| 1 typed | signature + effects declared (`needs`/`fails`) |
| 2 promised | totality attributes allowed — held as axioms unless a contract proves them |
| 3 contracted | contract shell (`requires`/`ensures`) — also the taint crossing (F3) |
| 4 explored | tested via doubles (property tests through the layer; conformance at tier 3+) |
| 5 proved | axiom-registered + ghost-typed foreign types (refinement over `ffi<...>` base) |

Surfaces: `quasi check --grades` gains `ffi: 12 bindings — 4 tier1, 6 tier3, 2 tier5`; `quasi debt` gains the ffi sub-score; `--next` prices the cheapest rung per binding.

## 7. Stage-0 host — where FFI lands in the crates

The phase-0 workspace is a Rust cargo workspace — eight crates under `crates/`,
one per pipeline stage (06 §9a), stage-0 scaffolds per 15 §3 (each crate ships
a `scaffold()` stub the FFI machinery grows into). The FFI surface maps onto
the pipeline stages without inventing host structure: declaration →
resolution → formalization, with proof and storage as the verify/
keep-in-sync layers (15 §4; → 19 preamble).

| Crate (06 §9a role) | FFI surface it carries |
|---|---|
| `quasi-parse` | source → AST: `@ffi`/`@export` attributes + the bodyless-binding slot-pattern exception (§1a; 10 §2); reads the `[ffi]` manifest table (§1b) |
| `quasi-hir` | resolved names, effects, ownership facts (06 §9a): foreign names resolve against `[ffi]` entries; `needs`/`fails` effect resolution (§3); ownership-disposition prefixes + F1–F4 taint flow |
| `quasi-mir` | formal semantics — the contract/proof substrate: contract shells + `ffi<...>` mappings become formal obligations (§1e, §2); the per-binding tier ladder (§6) |
| `quasi-store` | content-addressed verdict store (06 §2): `ffi_verdict` / `interop_verdict` kinds (§6); binding structural hash as an invalidation-graph node (§4) — plain JSON schemas, language-neutral (15 §4) |
| `quasi-prove` | obligation generation + Z3 auto-discharge (06 §3): `ffi-contract` family obligations (§4); generated-axiom registration + review events (§2); open-goal printing via `quasi prove --goals` |
| `quasi-codegen` | native / wasm / gpu backends (06 §4): C-ABI shim emission for `@export` as first-class generated code (§1d); deterministic binding-module generation (§4) |
| `quasi-cli` | the `quasi` binary — verb registry (06 §6; registry data in `crates/quasi-cli/src/registry.rs`, → 23-cli-tooling-registry.md): `--ffi-delta` on `check` (registered 06 §6a); `quasi debt` ffi sub-score; `quasi axioms` audit surface; `quasi guide ffi` |
| `quasi-lsp` | editor-protocol services (06 §6, `lsp`): binding inspection + mapping navigation over the `@ffi` surface (§1d, §6) |

Two workspace guardrails carry over (06 §9a): the store and proof crates stay
**language-neutral** so self-hosting is never blocked by the Rust host (FFI
verdict kinds are plain JSON data, 15 §4), and the compiler/harness split of
§10 is unchanged — the crates compile the boundary; the harness decides which
libraries cross it.

## 8. Diagnostic bands (ledger §3b)

**Primary: QUASI38xx — FFI & interop (380x–389x). Fallback: QUASI39xx** (same sub-ranges shifted +100) — claim + fallback recorded per the allocation-registry convention (ledger §3; D236):

| Sub-range | Topic | Examples |
|---|---|---|
| 3800–3819 | foreign declaration & binding | 3801 missing `[ffi]` entry; 3802 unmapped foreign symbol; 3810 binding missing effects; 3811 binding missing contract & axiom |
| 3820–3839 | foreign type mapping | 3821 unmapped C type; 3822 opaque-handle ownership violation; 3823 linear crossing without disposition; 3824 nullability mapping violation |
| 3840–3859 | contract crossing | 3841 contract shell weakened (review event); 3842 axiom not registered; 3843 contract/drift mismatch |
| 3860–3879 | taint & effects at boundary | 3861 foreign source unvalidated; 3862 tainted value to foreign sink; 3863 foreign effect not declared; 3864 foreign service without a double |
| 3880–3899 | drift & coverage | 3881 artifact drift; 3882 signature drift; 3883 coverage gap; 3884 non-deterministic regeneration |

**Reuse rule:** 38xx covers **FFI-specific** diagnostics only; general type/effect/taint violations at the seam reuse existing bands (1004 type mismatch, 2203 undeclared service, 5002 leak path) with FFI context — no duplication. Codes assigned once, never reused.

## 9. Decisions (ledger §2 renumbered)

| D# | Decision |
|---|---|
| **D228** | FFI declaration surface: extend existing slot kinds (`service`/`fn`/`type`/`axiom` + manifest `[ffi]`); no new item kinds; `@ffi`/`@export` attributes; ad-hoc linking via `unsafe`; bodyless-binding exception registered in 10 §2 |
| **D229** | Foreign-type mapping layer: compiler-owned versioned scalar table + author-declared `ffi<C-type>` base on `type` items + refinement composition; opaque handles; ownership via call-site modes + `defer` |
| **D230** | Contract crossing & default tier: contract shell on bindings; uncontracted = tier-1 + generated axiom (registered, review-flagged, MAJOR per 11 §2); contract shell = taint crossing (output `Pure` at tier 3+) |
| **D231** | Taint & effects at the boundary: foreign module = service; `needs` = permission set; output born tainted (axiom-only) / contract-validated (tier 3+); foreign methods are sinks requiring `Pure`; doubles required (07 §1 rule 2) |
| **D232** | Drift & coverage machinery: `[ffi]` pins + binding structural hash + `--ffi-delta` on `check` + debt ffi sub-score; deterministic regeneration (mapping-table version in hash); drift-family member per L6 |
| **D233** | Verdict kinds: `ffi_verdict`/`interop_verdict` store kinds (ledger §6b) + generic envelope for drift surfaces (L1); additive schema (minor bump, 06 §2) |
| **D234** | Diagnostic band: **QUASI38xx** (380x–389x), **fallback QUASI39xx**; claim + fallback in the allocation registry; general-violation reuse rule |
| **D235** | Ladder stance: cross-cutting column, no new rungs; `--grades` ffi column reports binding-tier mix; debt ffi sub-score (L5) |
| **D236** | Band/flag allocation registry: machine-readable claim-and-fallback registry for bands, flags, D-numbers; CI cross-check (no collisions, every claim has a fallback) — converges with scaffolding D198, distribution, macros, CLI |

## 10. Language-vs-harness boundary (L7)

| Quasi (compiler) | Harness (orchestration/decision) |
|---|---|
| Declaration grammar, mapping layer, contract-shell rules | *Which* foreign libraries to bind |
| Taint flow F1–F4, effect/permission rules at the seam | *When* to regenerate bindings; foreign-version policy |
| Drift machinery + deterministic generation | Accept a generated axiom or strengthen it |
| Verdict kinds, coverage metric, `quasi guide ffi` card | Tier-upgrade strategy; approval of axiom/review events (decision log, 11 §5) |

The compiler **proposes** (repairs in diagnostics — "compiler drafts, author approves", 11 §10); the harness **approves**. Rule of thumb: *"is this boundary correctly declared, typed, contracted, drift-verified?"* → Quasi. *"which library, which version, when?"* → harness.

## See also

→ 18-consolidation-ledger.md (SSOT) · → 03-language-design.md §3/§7 (effects vocabulary; `@ffi`/`@export`, doubles) · → 04-verification-system.md (tiers, axiom register) · → 06-compiler-architecture.md §1/§2/§6/§6a/§9a (drift-flag registry; crate roles) · → 07-stdlib-ecosystem.md §1/§2 · → 10-pseudocode.md §2/§4/§15 · → 11-new-ideas.md §3/§4/§5 · → 15-rust-bootstrap.md §3/§5 (stage-0 scaffolds) · → 20-test-and-lifecycle.md (doubles; `[ffi]` registration) · → 21-distribution-registry.md (`[ffi]` pins ↔ lockfile/`--frozen`) · → 23-cli-tooling-registry.md (`registry.rs` verb/flag data)
