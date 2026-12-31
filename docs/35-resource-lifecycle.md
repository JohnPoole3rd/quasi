# Quasi: Resource Lifecycle

Thesis: a **resource** is a declared, lifecycle-bearing artifact —
acquire → use → release under a declared **quota** — verified by named
obligation families and surfaced through the drift/verdict/ladder machinery.
Quasi already owns the *mechanisms* (linear ownership + `defer`/`errdefer`,
`@budget`, the effects vocabulary); this note adds the **declared layer** that
makes resource management checkable, cacheable, and drift-verifiable. Net new
surface: exactly one base kind (`resource`), one clause family (`quota`).
Everything else rides landed machinery.

Ledger ground: → 18-consolidation-ledger.md — L3 (16 base kinds; fold-path
recorded), L4 (zoned clause order), L5 (tier × dimension ladder), L7 (compiler
not platform); decisions **D302–D307** (§2b, renumbered from D316–D321).

## 1. Premise — what the KB has, what it lacks

| KB has (landed) | KB lacks (this note designs) |
|---|---|
| Ownership algebra + `defer`/`errdefer` on **every** exit path (→ 03 §4, → 10 §5/§8) — the *mechanism* | No **declared** lifecycle-bearing entity with acquire/use/release phases and an identity that drift/verdict surfaces key on |
| `@budget` per-**function** cost envelope (→ 11 §4) — bounds a *call* | No artifact-scoped **quota** (pool capacity, rate, TTL, buffer max) |
| Effects vocabulary `needs`/`fails`/`provide` (→ 03 §3) — the *permission* set | No capacity/quota declaration distinct from permissions |
| Obligation pipeline + structural-hash identity (→ 04 §3b), debt machinery (→ 11 §8) | No named **cleanup/quota obligation family** making "every acquire releases" a checkable fact |
| Drift-family CLI convention (→ 06 §6) | No `--resource-delta` / `--resource-drift`; no resource rung on `--grades` |

Distinction the layer must establish — **declared-resource vs ad-hoc-allocation**:
a `resource` (or `@quota`-annotated item) has a lifecycle record and is
verifiable; a bare `let x = …` with no lifecycle record is *legal debt* —
flagged by the debt machinery, never a violation (mirrors the gradual-dialect
stance, → 03 §9).

## 2. Language surface

### 2a. `resource` — new base kind (slot pattern: `attributes → keyword → name → clauses → body`, → 03 §8 / → 10 §2)

**Fold-path recorded (ledger L3, §11):** `resource` can fold into `struct` —
a resource is a shaped value with a lifecycle; the `quota`/`acquire`/
`release` clause family is the load-bearing part, not the keyword. Evals
decide whether the base kind or the fold-path ships (ledger §11.3).

### 2b. Worked example

```quasi
// src/page/pool.quasi
pub resource DbSessionPool
    intend {
        goal:      "bound concurrent DB sessions; every acquire releases on every exit"
        rationale: "agents leak connections under retry loops; a declared quota makes the bound checkable"
        rejects:   "unbounded pool — hides the capacity fact from the checker"
        anchor     { live <= capacity }
    }
    quota  { capacity: 64, ttl: 30min, waiters: 128 }   // CONCERN zone — declared bound (@budget key grammar, → 11 §4)
    needs  { std.sys.Net }                              // EFFECT zone — acquire surface (effects vocabulary, → 03 §3)
    fails  { std.sys.IoError }                          // EFFECT zone — acquire error set (effects vocabulary, → 03 §3)
{
    acquire: session = std.sys.Net.connect(host: db)    // acquisition — service call; ownership transfer into scope (→ 03 §4)
    release: defer std.sys.Net.close(mut session)       // cleanup guarantee — defer runs on EVERY exit path (→ 03 §4; → 10 §8)
}
```

Phase semantics — each composes with a landed decision, none invents
a subsystem:

| Phase | Composes with | New syntax? |
|---|---|---|
| **acquire** | effects vocabulary (`needs` names the service, `fails` names its error set) + ownership algebra — a `let`-style binding **transfers ownership** into scope, one named owner (→ 03 §4 default) | `acquire:` slot on the kind |
| **use** | the landed ownership algebra — **linear by default**: owned by exactly one scope at a time; borrow/transfer per call-site mode (`f(x)` / `f(mut x)` / `f(move x)`) | none — it *is* → 03 §4 |
| **release** | landed `defer`/`errdefer` cleanup protocol — reverse registration order on **every** exit path: normal, `?`-fail, cancellation, panic-after-defer | `release:` slot naming the handler |

Effect annotations on a `resource` kind use the frozen effects vocabulary
verbatim: `needs`/`fails` name the acquire surface and its error set; test
scopes swap in first-party service doubles via `provide { ... }` (compile-time
resolution, → 03 §3), so acquire/release/quota obligations hold against
deterministic doubles as well as live services.

### 2c. `quota` — declared bound clause (two forms)

- **`quota { … }` clause** on a `resource` kind (full declaration).
- **`@quota(...)` attribute** bounds an *existing* `struct`/`service` without a
  full declaration — the cheap on-ramp, mirroring how `@budget` is an
  attribute (→ 10 §12). An item with `@quota` but no `resource` kind is a
  **bounded-but-undeclared-lifecycle** resource (legal, lower ladder rung).
- **Zone placement (L4):** `quota` is a CONCERN-zone clause (declared bound =
  operational how) — on a kind it precedes the EFFECT zone's `needs`/`fails`
  (→ 18 L4; worked example §2b).

Quota keys reuse the `@budget` upper-bound grammar (size/duration literals,
→ 10 §3), extended with resource keys:

| Quota key | Limits (all upper bounds, ≤) | Composes with |
|---|---|---|
| `capacity` | max live instances | `@budget(allocs)` family (counting via ownership analysis) |
| `rate` | max acquisitions per time unit | `@budget(io)` / `std.ratelimit` (GCRA, → 07 §2) |
| `ttl` | max lifetime per instance | `@budget(time)` / duration literals (`5min`, `1h30min`) |
| `waiters` | max queued waiters | `@budget(tasks)` (concurrent-task cap, → 42-concurrency-task-model.md) |
| `memory` | peak bytes held by the resource | `@budget(memory)` (size literals) |

## 3. Obligation families (→ 04 §3b step 2; structural-hash identity)

Three named families enter the 04 §3b pipeline (ledger §5 registry), each
keyed by structural hash of (obligation statement + dependency set: MIR
subgraph, cited quota text, declaration hashes, solver/toolchain version +
config) — obligation IDs are `ob-<family>-…` (ledger §5 naming rule). Heavy
proofs dispatch to the async track (→ 04 §3b step 6).

Obligation statements are **Layer S** propositions — first-order + equality +
user-defined predicates, with quantifiers and induction over declared
datatypes (frozen minimal grammar → 04 §3a). Lifecycle invariants are
naturally quantified ("for every acquire, some release handler covers it"),
so they land in the fragments the corpus measures: decidable shapes
auto-discharge via the SMT mapping (Z3-style), the rest print as open goals
per the per-fragment decidability rule (→ 04 §3a/§3b).

| Family (ledger §5) | What it proves | Dependency set (hash keys on) | Composes with |
|---|---|---|---|
| `resource-acquire` | every acquire is declared, quota'd, and effect-consistent (∃ a release handler covering this acquire) | acquire site + release handler + MIR subgraph | ownership algebra + `Drop` opt-in (custom cleanup; → 03 §4) |
| `resource-release` | every acquired instance is released on **every** exit path — normal, `?`-fail, cancellation, panic-after-defer; every phase reachable & complete | exit-path enumeration + release handlers + phase-reachability graph | abort-after-defer model (→ 03 §4); totality (→ 04 tier 2); cancellation ownership (→ 03 §4/→ 10 §9) |
| `quota-fit` | usage stays within declared bounds — Layer S predicates over usage (quantified bound checks auto-discharge where the fragment is decidable) | quota declaration + usage expression + dep set | `@budget` check/measure duality (→ 11 §4) |

Auto-discharge pass discharges the obvious cases (a `defer` immediately after
the acquire); open goals print with known facts (the acquire's service, the
declared quota) per → 04 §3b steps 3–4. A quota violation is a **causal
diagnostic** (→ 11 §12): "capacity 64 exceeded — 71 live sessions at peak;
derivation: …; fixes: …".

**Invalidation-graph grounding (→ 06 §3):** an edit to a `quota` value
invalidates only the `quota-fit` obligations citing that quota; an edit to a
`release` handler invalidates only the `resource-acquire`/`resource-release`
obligations for that resource. A narrow resource edit re-proves a narrow
subgraph — preserving the < 1 s loop thesis (→ 00, → 04).

## 4. Drift & coverage (ledger L2, §4a)

**Flags for change detection** on `quasi check` (register in 06 §6 SSOT):

- `--resource-delta` — *what changed*: resource declarations added/removed/
  modified; `quota` value changes; new/removed `release` handlers. A quota
  **weakening** (capacity raised, TTL extended) is a **review event** —
  flagged + decision-log entry with rationale (composes with contract hygiene,
  → 03 §5, → 11 §5).
- `--resource-drift` — *what diverged*: declared `quota` vs **measured**
  usage (check-bound vs measure-bound divergence); undeclared-resource growth
  (ad-hoc allocations accumulating without a lifecycle record); cleanup gaps
  (acquires whose release coverage is incomplete).

**Coverage rides the debt machinery** (L2 — events get flags, metrics ride
debt): `quasi debt` scores resource coverage as a named gap class with a
price; `quasi check --grades` reports it as a column; `quasi check --next`
proposes the cheapest rung ("add `@quota(capacity: …)` to 3 undeclared
resources, ~1 obligation each, auto-dischargeable"). The registered
`--resource-coverage` flag is a thin projection over the same debt-gap data —
not a third verdict surface.

## 5. Machine-readable verdicts (ledger L1, §6b)

Drift surface uses the **two generic envelope kinds** (L1): `delta_verdict` /
`drift_verdict`, payload skeleton `{ area, artifact, entries }` with
`area: "resource"`; `entry.kind`/`change`/`concern` fields keep per-artifact
granularity grep-able. Storage = store-recorded per structural hash
(→ 06 §2, schema-versioned); invocation = the flags above (→ 06 §6). JSON
`kind` snake_case / prose kebab-case (L6).

| Store verdict kind (ledger §6b) | Records |
|---|---|
| `resource_verdict` | lifecycle facts per resource: acquire/release pairing, exit-path coverage, lifecycle phase state |
| `quota_verdict` | quota conformance: declared bound vs measured peak, violation events |

```json
{ "kind": "drift_verdict", "area": "resource", "artifact": "DbSessionPool",
  "entries": [
    { "kind": "quota-vs-measured", "declared": "capacity<=64", "measured_peak": 71,
      "obligation": "ob-quota-fit-9f2c…" } ] }
```

All entries ride the causal-trace anatomy (→ 11 §12: expected-vs-actual +
derivation + 1–3 fixes) so an agent learns one format. Every new verdict kind
is an additive store-schema change (minor bump, no migration, → 06 §2).

## 6. Completeness ladder — RES1–RES5 (ledger L5, §7)

Resource completeness is a **cross-cutting column**, reported alongside the
5-tier ladder on `quasi check --grades` and `quasi debt` — not a parallel
ladder axis. Reporting shape (L5):
`tier1: 62%  tier3: 31%  tier5: 7%  |  res: RES2 48%, RES4 22%, …`.

| Rung | Name | What holds | Rides tier |
|---|---|---|---|
| **RES1** | declared | `resource` kind (or `@quota`-annotated item) with a `quota` bound exists | any |
| **RES2** | acquire/release paired | every acquire has a declared release handler (`resource-acquire` discharged) | 1–2 |
| **RES3** | cleanup-complete | every exit path releases, incl. cancellation/panic (`resource-release` discharged) | 2+ |
| **RES4** | quota-fit | usage provably within declared bounds; check + measure duality (`quota-fit` discharged) | 3+ |
| **RES5** | lifecycle-proved | ghost invariant carries lifecycle state as a Layer S user predicate (`ghost live: { live <= capacity }`, frozen predicate library → 04 §3a); quota saturation model-checked (`model "pool never exceeds capacity"`, → 10 §13); `measure` runs under first-party deterministic doubles via `provide` (→ 03 §3) | 4–5 |

## 7. Diagnostic bands (ledger §3b)

**Primary claim: `QUASI402x`–`QUASI404x`** within the `QUASI4###` budgets &
resource-cost family (05 §4.1; 400x holds base `@budget`). **Dormant
fallback: `17xx`** (170x–179x) — promote only if 402x is taken; promotion
re-runs the §3 collision audit (ledger §3b, §11.4). Codes assigned once,
never reused; every code gets a guide card (→ 05 §4.1).

| Sub-band | Topic | Example codes |
|---|---|---|
| **4020–4029** | acquisition discipline (`resource-acquire`) | 4021 missing release handler · 4022 acquire without quota · 4023 ad-hoc allocation without lifecycle record |
| **4030–4039** | quota conformance (`quota-fit`) | 4031 capacity exceeded · 4032 rate bound exceeded · 4033 quota weakening (review event) · 4034 resource-nesting violation |
| **4040–4049** | cleanup coverage & lifecycle totality (`resource-release`) | 4041 exit path without release · 4042 unreachable release phase · 4043 cancellation leak · 4044 panic-path cleanup gap |

Collision-checked against streaming 4050–4059, query fallback 406x–409x,
reflection's dormant 4020x–4049x (ledger §3b resolves: reflection's fallback
dormant, resource primary stands).

## 8. Decisions (ledger §2b — renumbered D302–D307)

| # | Decision |
|---|---|
| **D302** | Resource as declared artifact: `resource` item kind + `quota` clause + `release` cleanup guarantee; declared-resource vs ad-hoc-allocation distinction; fold-path into `struct` recorded for evals (L3). |
| **D303** | Resource obligation families `resource-acquire` / `resource-release` / `quota-fit` enter 04 §3b step 2 with structural-hash identity (→ 06 §3). |
| **D304** | Drift/coverage CLI: `--resource-delta` / `--resource-drift` on `quasi check` (06 §6 registry); coverage **rides the debt machinery** (L2); quota weakening is a review event. |
| **D305** | Verdict kinds: generic envelope (`delta_verdict`/`drift_verdict`, `area: "resource"`, `{area, artifact, entries}`) for the drift surface; store kinds `resource_verdict` / `quota_verdict` (L1, §6b). |
| **D306** | Ladder: RES1–RES5 cross-cutting column (L5), reported via `--grades`/`debt`/`--next`; not a new rung set. |
| **D307** | Diagnostic bands: `QUASI402x`–`404x` primary (budgets family); `17xx` dormant fallback (170x–179x). |

## 9. Language-vs-harness boundary (ledger L7)

| Quasi (compiler) declares & checks | Harness decides & orchestrates |
|---|---|
| the `resource` declaration, `quota` contracts, `release` guarantees | **which quotas to set** (actual `capacity`/`rate`/`ttl` values — the language checks the bound is declared and conformed; it does not pick the number) |
| the three obligation families as compile-time, structural-hash-identified obligations | **sizing policy** (how to grow a pool, when to scale) |
| drift verdicts (`--resource-delta`/`--resource-drift`) + debt-gap coverage | **scaling decisions** (horizontal vs vertical, when to shed load) |
| RES1–RES5 column + 402x–404x diagnostics | resource strategy per deployment |

Rule of thumb: "is this resource lifecycle well-declared, cleanup-complete,
quota-conformed, and drift-verifiable?" → **Quasi**. "what should the quota
be / when should the pool grow?" → **harness**. Mirrors the `@budget` split
exactly (language checks the envelope; harness sets the values).

Composes with: → 42-concurrency-task-model.md (`waiters` quota vs task caps),
→ 38-cache-incremental.md (resource TTLs bound cached entries),
→ 40-multi-tenancy-isolation.md (`tenant-budget-fit`), → 39-edge-constrained.md
(capacity bounds under constrained envs), → 33-structural-evolution.md
(resource edits re-prove narrow subgraphs).

## See also

- → 18-consolidation-ledger.md (L1–L7, §2b D302–D307, §3b bands, §4a flags, §5 obligations, §6b verdicts, §7 rungs)
- → 03-language-design.md §4 (ownership algebra, defer/cleanup protocol)
- → 04-verification-system.md §3a (frozen Layer S grammar: quantifiers, datatype induction, predicate library, SMT mapping), §3b (obligation pipeline)
- → 06-compiler-architecture.md §2/§3/§6 (store, invalidation graph, CLI registry)
- → 10-pseudocode.md §2 (slot pattern), §8 (defer protocol), §12 (`@budget`)
- → 11-new-ideas.md §4 (`@budget`), §8 (debt machinery)
- → 12-glossary.md (`resource`, `quota`, `cleanup guarantee`, `resource-coverage`)
