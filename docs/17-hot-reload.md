# Quasi: Hot-Reload / Live Code Replacement

> How Quasi replaces code — and migrates state — inside a *running* program
> without a restart. Spans runtime (→ 06), verification (→ 04), state evolution,
> and testing (→ 05, → 07). Compiler/runtime-facing per → 00 "Scope".

**Thesis.** Quasi's incremental core already re-verifies only what changed and
re-tests only what could break — measured, not assumed: the phase-0
incremental-reproof spike (`spikes/reproof/`) hit 97.0% Z3 auto-discharge and
56 ms re-prove after a single contract edit. Hot-reload extends that from
*"re-verify incrementally"* to *"replace code in a running program"* — the same
changed-parts discipline, applied to a live heap and verified before it lands.

**Scope.** The language supplies the swap / migration / gate *mechanism*;
whether and when to swap (cadence, prod-vs-test policy) is the coding harness's
job (→ 00 "Scope: Quasi is a compiler, not a platform").

---

## 1. What is reloadable & the canonical shape

Reloadable units, finest to coarsest:

| Unit | Swap | Migration? |
|---|---|---|
| **Function body** | Same signature + contract; new code behind the slot | No |
| **Service impl (`layer`)** | Bound to a service via `provide`; swap the binding | No |
| **Type / data structure** | Additive appends; a changed shape needs a `migrate` contract | Additive: no; changed: yes |
| **Additive-only change** | New fn / type / service — append | No |

**Safety criterion = contract preservation.** A swap is safe iff the new code
satisfies the existing `requires`/`ensures` (unchanged or strengthened).
Weakening is a contract-delta review event (→ 03), not a silent swap. The
`provide` seam makes service-swap natural: conformance is already proved, so
swapping a `layer` changes only the *binding*, never the semantics.

Canonical shapes:

```
@hot fn paginate(...) -> ...                 // body behind a reload-table slot
layer Store.SqliteV2: Store { ... }          // service impl, swapped via provide
replace type Session { ... } migrate { ... } // type with in-place state migration
```

## 2. Code-swap mechanism — indirection is canonical

Three mechanisms; Quasi makes **indirection** the default and the other two
opt-in profiles.

**(a) Indirection — canonical.** Each hot item gets a slot in a per-module
*reload table* (a function pointer / vtable entry); callers go through the slot.
The new code object compiles in parallel (and verifies) and the slot is swapped
by **CAS** — readers see old *or* new, never both. Old and new code objects
coexist during the drain window.
- Fits `layer`/`provide`: a service binding *is* a reload-table entry.
- Preserves zero-cost: indirection is opt-in via `@hot`; default stays static
  dispatch.
- Linear-by-default untouched: in-flight values are owned by the old code's
  `defer`/`errdefer` handlers (→ 03).

**(b) Code patching — optional profile.** Rewrite the code segment in place
(direct call, no reload table). Rejected as default: in-place byte mutation can
invalidate the MIR proof substrate (→ 06 §1) and complicates in-flight safety
(stop-the-world or instruction-boundary sync). Viable only for **MIR-invariant**
patches — same contract, tuned bytes (e.g. hot-path optimization).

**(c) Module reload — optional profile.** Unload + reload a whole module,
including statics. Coarse but simple; the module is the unit. Natural for
wasm/embedded, where there is no long-lived heap identity to preserve. The hard
part is statics/globals migration.

Runtime support for the canonical path: **reload table**, **versioned code
objects** (old + new coexist during drain), **swap coordinator** (CAS).

## 3. State migration — the hard part

Code swap is decoupled from state migration (indirection swaps *code*; heap
layout is independent). When a *type* changes, live instances must be migrated
**in place** — identity and references stay valid.

Each live object (R1+) carries a small **versioned header** (schema version +
migration-plan pointer). This extends the store's schema-versioning idea
(→ 06 §2) to the heap.

| Change | Rule | Auto or logged |
|---|---|---|
| **Add field** | Declared/derived default; object grows via header sidecar; address preserved | Auto |
| **Remove field** | Old code's cleanup (`drop`/`errdefer`) runs on the removed value before the swap completes | Auto |
| **Rename** | Declared `migrate { old => new }` mapping; mechanical | Auto (logged) |
| **Type change / split / merge** | `migrate V1 => V2 { … }` block with `requires`/`ensures` over old→new shape | Logged decision |

**Auto-migratable:** add / rename / remove-with-default. **Logged:** everything
else (type change, split, merge) — recorded in the decision log (→ 11 §5).

**Dual-read/dual-write:** during the drain window old and new code read/write
the same migrated state — no object recreation, so `Shared<T>` handles and
addresses stay valid.

## 4. In-flight operation handling

What happens to operations mid-execution at swap time — three strategies by op
class:

- **Drain** (default for pure / `#[total]` fns): in-flight completes on old
  code; the structured scope waits for children (→ 03).
- **Cancel-and-restart** (cancellable ops): scoped cancellation deterministically
  releases resources; `errdefer` runs (→ 03).
- **Versioned state** (long-lived tasks): tasks see a consistent old-or-new
  version.

**Safe points** to swap: structured scope/task boundary, lock release (lock
levels, → 03), and between `observe`/`act` loop steps (→ 13 §3).

**Rollback** = `on_fail` compensation + inverse migration (→ 10, `@reversible`).

## 5. Verification before swap — the safety gate

New code is verified *before* it lands. `quasi hot --check` composes three
existing mechanisms into a **`swap-ready` verdict**:

1. **Incremental re-verification** of the changed MIR subgraph (< 1 s budget —
   measured by the phase-0 reproof spike: 56 ms after a single contract edit,
   31 of 33 verdicts cache hits, only the edited contract's obligations go
   back to Z3; `spikes/reproof/run.sh`; → 06 §2).
2. **Contract-delta detection** — no silent weakening (→ 03); a weakened
   contract is a review event, not a silent swap.
3. **Selective testing** — only re-test what the change could break; skipped
   verdicts are store-recorded and auditable (→ 04, VER-7).

The new code object earns a **`swap-ready` verdict** keyed by content hash.
Re-verification stays incremental because obligation hashes cover only the
changed subgraph — no full re-proof.

**The contract-edit re-verify flow is measured (phase-0 spike,
`spikes/reproof/`).** The spike's edit flow — edit one contract, re-verify,
cache verdicts — is exactly the swap gate's flow, and its findings carry into
the gate design:

- **Obligation identity** = structural hash of statement + dependency set +
  solver config (spike: FNV-1a). A `requires`/`ensures` edit invalidates only
  obligations whose statement-or-dependency hash changed (→ 04 §3b step 5);
  unchanged contracts keep cached verdicts. Auto-discharge measured at 97.0%
  of obligations (≥ 60% D6 gate), so the swap gate does not wait on manual
  proofs for typical Layer-S contracts; deep induction goals fall to the
  manual proof track (→ 04 §3a).
- **On-demand SMT preamble:** only the datatypes + defining axioms an
  obligation actually uses enter its script — pure-arithmetic obligations get
  quantifier-free scripts decided in tens of ms; a full quantified preamble
  turned trivial linear goals into ~2 s MBQI churn (measured).
- **Division obligations:** `a / b` encodes as Euclidean division with
  per-occurrence quotient/remainder instance axioms — the solver's built-in
  `/` is uninterpreted (measured: valid goals came back `sat`).
- **A gate miss is never silence:** a miss fires the logged D7 fallback —
  tier 3 degrades to solver-only checking, tier-5 proofs cached separately
  (→ 09 D7).

**Consolidation obligation families compose into the gate (→ 18 §5).** The
swap-ready verdict also discharges the area-specific families whose artifacts
the swap touches — e.g. `schema-preservation` / `migration-plan` (data
modeling, → 26), `state-scope` / `state-persistence` (memory/state, → 03 §10g),
`cache-correctness` (caching, → 38), `tenant-segregation` (multi-tenancy,
→ 40). A swap that changes a schema or a cached surface must discharge those
families before it lands; they are part of "incremental re-verification of the
changed MIR subgraph," not a separate gate.

## 6. Concurrency safety

The swap must land safely while other tasks run:

- **Atomic CAS on the reload-table slot** (one word; readers see old or new,
  never both).
- **Two-phase multi-object migration:** set a "migrating" flag at safe points,
  migrate, then flip.
- The coordinator acquires locks in non-decreasing order (deadlock-freedom
  obligation already exists, → 03).

**Testability is the payoff:** under `Tasks.Deterministic` + `SimClock`
(→ 03, → 07 §2), a hot-swap is itself a **replayable test event** — seeded
injection at a controlled point. Hot-reload becomes tested, not a leap of faith.

## 7. Runtime tiers & profiles

| Tier | Runtime | Hot-reload support |
|---|---|---|
| **R0** | Zero-runtime / embedded | None — static dispatch; degrades to restart |
| **R1** | Standard native | Reload table + CAS swap (cost: one indirection per hot call) |
| **R2** | Full | R1 + state-migration runtime + dual-version state + migration log |

Hot-reload profile: `quasi run --profile hot` or per-item `@hot`. `@budget`
(→ 11 §4) measures the indirection cost, so the zero-cost tension is *measured,
not assumed*.

## 8. Testing vs. production

**Testing — edit-and-see.** `quasi run --watch` swaps changed fns/layers into a
running program; state persists across edits. `Call.Loopback` exercises service
swaps without real ports; swap events are logged. Low risk.

**Production — zero-downtime.** Same gate but stricter:
- Type changes require a `migrate` contract, not just auto-migration.
- Declared drain/cancel policy.
- Rollback via `@reversible`/`on_fail` + inverse migration + pointer CAS-back.
- Old code retained until drain + retention.
- Swap and rollback both logged in the decision log (→ 11 §5).

## 9. Worked examples

**E1 — Live service swap.** An app is bound to `layer Store.Sqlite: Store`. A
new `layer Store.SqliteV2: Store` passes `quasi hot --service Store --to
Store.SqliteV2` (tier-3 conformance proved, contract-delta empty); CAS swaps the
service-table slot; in-flight `Store.get` calls drain on the old layer. No
restart, no state loss.

**E2 — In-place type migration.** `struct Session { user: str }` is live with
10k objects. Add `theme: Theme = Theme.Auto`, rename `user`→`username` via
`migrate { user => username }`. Migration runs at safe points; every object
keeps its address, so `Shared<T>` handles stay valid; the decision is logged.

**E3 — Verified pre-swap gate.** Edit `paginate`'s body. `quasi hot --check`
re-verifies only the changed obligations (the spike's measured edit flow:
56 ms, only the edited contract back to Z3), contract-delta empty,
selective tests rerun only the pagination tests (others skipped with a recorded
verdict). A `swap-ready` verdict is cached → cleared to land.

**E4 — Production zero-downtime with rollback.** Deploy a new `PageApi.Live`;
drain window for in-flight requests; health check fails → `on_fail` compensation
runs, pointer CAS-back to the old layer, inverse state migration restores shape;
old code retained until drain + retention; swap and rollback both in the
decision log.

## See also

- → 00-overview.md — scope boundary (compiler vs. harness); hot-reload is in scope.
- → 03-language-design.md — `layer`/`provide` seam, ownership/defer, lock levels, structured concurrency.
- → 04-verification-system.md — the ladder; the pre-swap gate as a cross-cutting rung.
- → 05-agent-workflow.md — the inner loop (`quasi hot`), deterministic doubles.
- → 06-compiler-architecture.md — store, MIR, runtime tiers & hot-reload profile.
- → 07-stdlib-ecosystem.md — `Call.Loopback`, `Tasks.Deterministic`, `SimClock`.
- → 10-pseudocode.md — syntax: `@hot`, `migrate`, `replace`.
- → 11-new-ideas.md — §15 (hot-reload as a bold idea), §4 (`@budget`), §5 (decision log).
- → `spikes/reproof/README.md` — the phase-0 incremental-reproof spike whose measured gates (97.0% auto-discharge, 56 ms re-prove) back §5's swap-ready numbers.
