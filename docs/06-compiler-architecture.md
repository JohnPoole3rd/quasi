# Quasi: Compiler Architecture

Constraints inherited from the research: **incremental everything** (Blood),
**formal semantics + proofs-to-machine-code** (Rattle), **self-hosting** (both),
**fast debug builds** (Rattle: 10x faster than Rust; < 100 ms edit→binary).

**Quasi is bootstrapped off Rust:** the stage-0 compiler/toolchain is implemented
in Rust, with a staged path to a self-hosted Quasi compiler (→ 15-rust-bootstrap.md).

---

## 1. Pipeline

```
source (.quasi / dialect files)
  → parser            (regular syntax; one statement per line; no block comments)
  → HIR               (resolved names, effects, ownership facts)
  → MIR               (formal semantics — the contract/proof substrate)
  → obligations       (contracts, operator proofs, laws → proof store)
  → backends:
      • native  (Clang/LLVM first; own O3-class backend later)
      • wasm    (wasm-ld; small modules — Blood: 25–27% smaller than Rust gz)
      • gpu     (later: PTX / SPIR-V / StableHLO — Rattle's accelerator matrix)
```

**MIR is the trust hinge** (Rattle's design): contracts become proof
obligations *over MIR's formal semantics*, so the spec→code guarantee is
stated at a stable, documented layer. The front end (source→MIR) is trusted
and tested — including its **ownership facts** (VER-12): the HIR borrow/move
analysis that feeds MIR is *assumed sound*; proofs over MIR inherit that
assumption until the ownership checker itself is independently verified (the
assumption is registered in the threat model, not hidden). The backend must
**prove meaning preservation** (refinement theorem) before proofs can be
claimed to reach the executable.

Trust chain, published as a threat model (Rattle pattern):

| Stage | Status | How verified |
|---|---|---|
| source → MIR | trusted | tested; interpreter finds UB (Rattle tooling); ownership facts assumed sound (VER-12) |
| MIR → machine code (LLVM path) | **trusted-tested** until a refinement proof exists (Phase 4 deliverable); proved is the target | golden-tested codegen + `bench`/`run` differential checks now; backend refinement theorem vs formal models later |
| machine code → hardware | tested | formal ISA/OS models run real programs (x86-model style) |
| FFI / C calls | axiom | contract taken as axiom; listed in `quasi axioms` |

## 2. The store: incremental by architecture (from Blood)

- **Content-addressed verdict store** (`--db DIR` / `$QUASI_DB`): every check,
  test, proof, and build verdict is a fact keyed by its input hash. Edits
  invalidate only the affected subgraph (invalidation graph: → 04 §3b).
- **Schema versioning from day one (P2-4).** The store is shared across
  toolchain versions (`~/.cache/quasi`), so every record carries a
  `schema_version`; the schema is JSON-documented and versioned like any
  published format. Migration policy: additive changes (new verdict kinds —
  the decision log grows over time) bump the minor version and need no
  migration; breaking changes bump major and ship a mechanical store
  migration (re-key/re-hash pass, run by `cache prune --migrate` or lazily on
  first access); a stale-major record is invalidated, never silently
  reinterpreted. Version history lives beside the schema (→ 15 §3 Stage 0).
- **Cache outside projects** (`~/.cache/quasi`), prunable, branch-aware
  (`--store-branch`), auto-synced from disk edits on the default branch.
- **Verdict kinds:** type-check, effect-check, ownership, obligation-discharge,
  proof-goal, test-result, model-check, build-artifact. All queryable with
  `--json`.
- **Verdict kinds added by the consolidation (→ 18 §6, additive).** Two
  generic envelope kinds — `delta_verdict` (what changed) and `drift_verdict`
  (what diverged) — each with payload `{ area, artifact, entries }`; plus
  area-specific store kinds: cache, config, cost, perf, safety, security,
  structure, macro_expansion, concurrency_check, query, plugin, tenant, env,
  schedule, schema, stream, unit, governance/audit, quality, domain, temporal,
  feedback/signal, goal, identity/role, state, observability/telemetry,
  release, a11y/i18n, api, comm/protocol, doc/guide, context/workspace,
  scenario, evolution, resource/quota, recovery/degrade, error, embed/sdk,
  refactor/structural_equivalence, reflection/heuristic, build/graph,
  ffi/interop, derive, distribution/package, cli, constrained. New kinds are
  additive schema changes (minor bump, no migration — schema rule above);
  coverage never becomes a verdict kind — it rides `debt` with an `area`
  discriminator (→ 18 L2). Naming: JSON `kind` is snake_case, prose is
  kebab-case (→ 18 L6).
- **Selective test execution:** reachability-based (sibling tests + 1-hop
  callers, bounded default, `--all-reaching` escape). Extended in Quasi: a
  property test may be skipped when a *contract* already covers the changed
  behavior — but the skip is a **store-recorded, auditable obligation** (VER-7):
  the verdict names the covering contract + hash and is queryable, so a wrong
  skip is reviewable like a wrong proof (→ 04 cross-cutting 5).
- **Budgets:** tier-1 recheck < 100 ms/function; tier-3 reproof < 1 s for
  typical contract edits; builds incremental < 100 ms edit→binary (Rattle's
  stated goals, adopted as Quasi's). First-time deep proofs run on the async
  proof track (§3), off these clocks.

## 3. Proof engine

- **Obligation generation** per function: pre/postconditions, operator
  obligations (overflow, div-by-zero, index bounds, cast fit), invariant
  preservation, trait laws, and for concurrent code **no-blocking-service-call-
  while-holding-a-lock** (plus re-entrant acquisition and async/channel
  hand-off) and **scheduler-termination** relative to the
  `std.tasks.Tasks.Deterministic` contract (→ 04 §3b, → 03 §6). The
  consolidation pass adds ~50 named **obligation families** (cache, tenant,
  schedule, edge, concurrency, …), each entering this pipeline step with
  structural-hash identity; the full registry is → 18 §5 (SSOT).
- **Obligation identity & invalidation (P0-1).** Each obligation is keyed by a
  structural hash of its statement + dependency set (MIR subgraph, cited spec
  text, solver version + config); cache keys include solver version/config.
  The store holds the **invalidation graph** over those hashes: an edit
  re-proves only obligations whose statement-or-dependency hash changed, so
  one `requires` edit invalidates the callee's preconditions and only the
  caller proofs that cite the changed predicate (→ 04 §3b step 5).
- **Auto-discharge pass:** borrow-checker facts + SMT-decidable goals discharged
  silently; solver = Z3-class first, custom `grind`-style tactic later.
- **Open-goal printing:** each unsolved goal with known facts at that code
  point; stable goal IDs; `quasi prove --goals` lists them; answering a goal
  caches it (incremental reproof).
- **Proof-object IR (P1-2).** SMT solver *answers* are models, not checkable
  proof terms, so the engine requires a **proof-producing or re-checkable
  solver path** (Z3-class proofs / re-check-on-demand). Every discharged goal
  emits a proof object in a small typed term calculus:

  - **nodes:** `axiom` (registered assumption), `lemma` (named previously
    proved fact), `ref` (reference to an MIR fact or a dependency-set entry),
    `rule` (inference application: congruence, quantifier-inst, case-split,
    arithmetic rule), `goal` (the obligation statement being discharged);
  - **solver config captured inside the proof object** (solver, version,
    logic, options) — a proof is checkable without re-running the original
    invocation;
  - **re-check path:** `quasi prove --check` re-verifies proof objects
    against the IR independently of the solver that produced them; a proof
    that fails re-check is an open goal again, never a silent pass;
  - **embedding:** the IR is first-order-typed today; Layer D (dependent
    extensions) extends it with dependent term nodes so the same objects a
    dependent kernel can check later (D2) — no re-proof on upgrade, only
    re-check under the richer calculus.

  End-to-end example (the gate shape for P1-2):

  ```
  goal:      ensures { result.len() == rows.len() / per_page + 1 }  (paginate)
    → SMT:   (declare result Int) … push/checked-sat
    → proof: { rule: quantifier-inst, ref: rows.len(),
               rule: arith.div-bound, goal: … }   + solver config
    → kernel: quasi prove --check re-derives the ensures from the MIR facts
  ```

- **Async proof track (P0-2).** First-time deep proofs (tier 4/5, heavy model
  checks) are enqueued to background proving workers — fleet-shaped (leases by
  hash, → 11 §6) — while the interactive loop proceeds on cached/reproved
  verdicts. `quasi prove` never blocks on first-time work; `--fleet-summary
  --json` reports async-track state (→ 08 Phase 2).
- **Spec language:** Layer S (first-order + equality + quantifiers + datatype
  induction) maps to SMT; Layer D (dependent extensions) for tier 5. Both
  share one tactic language (`elim`, case splits, `auto`). Grammar freeze +
  30-contract benchmark corpus are Phase 0 exit gates (→ 04 §3a).
- **Proof assistant integration decision** (`09`): embed a small AnTT-family
  kernel vs integrate Lean/Agda vs SMT-only at first. Recommendation: **start
  SMT-first with the proof-object IR above that a dependent kernel can check
  later** — keeps tier 3 fast and tier 5 open.
- **D7 fallback trigger:** if the reproof gates miss (Phase 0 spike or Phase
  2 blocking demo — → 08), tier 3 degrades to solver-only checking (no
  persistent proof objects) with tier-5 proofs cached separately; the
  degradation is a logged decision (→ 09 D7), not a silent default.
- **Axiom register:** per-package allow-list; `quasi axioms` enumerates;
  adding an axiom is a flagged review event.

## 4. Codegen & metaprogramming

- `@derive` expands at compile time into MIR (JSON/CLI/HTTP/SQL derives from
  Blood); derived code inherits source-type invariants and laws.
- `layer` implements services; service calls resolve at compile time (Blood).
- Compile-time execution option: small pure functions may run at compile time
  for constant folding with contract checks (extension beyond both sources).

## 5. Bootstrap & self-hosting (Rust-hosted, then Quasi-self-hosted)

**Quasi is bootstrapped off Rust.** The stage-0 compiler and toolchain are
implemented in Rust — borrowing its proven ownership model, traits, enum/struct,
`Result`, pattern matching, and cargo-like conventions — so Quasi ships fast
without waiting for a self-hosting compiler.

**The canonical stage×tier×phase matrix lives in → 15 §3** (single source of
truth; 08 and this section reference it, never restate it independently).
Architectural responsibilities per stage:

- **Stage 0 (Rust-hosted, `qtc0`):** compiler + toolchain in Rust; Quasi
  semantics (types, effects, ownership, contracts) are defined and exercised
  here; tiers 1–3 live. Full detail in → 15-rust-bootstrap.md.
- **Stage 1 (Quasi subset):** std core, doubles, and first-party packages are
  written *in Quasi* against `qtc0`; the Rust host shrinks to a bootstrap
  loader; tiers 1–4 exercised on real packages.
- **Stage 2 (self-hosted subset, `qtc-quasi`):** the compiler is written in
  Quasi and rebuilds itself — parser + HIR lowering for a defined subset,
  golden-tested against `qtc0` (same source in, same MIR/verdicts out).
  Deliverable includes **reproducible-build infra: pinned toolchain manifest,
  hermetic CI**. **Byte-identical rebuild goal:** two O3 builds of the whole
  system match byte for byte (Rattle's strongest self-hosting signal).
- **Stage 3 (full self-hosting):** `qtc-quasi` covers the whole compiler;
  `qtc0` retires to **bootstrap seed** status (rebuild check: it must still
  compile the Quasi compiler unchanged).
- **Sunset rule (P2-5):** from Stage 2 onward, new compiler features land
  **Quasi-first** — Rust parity only as fallback (→ 15 §3/§6).
- **Guardrail:** keep the incremental store and proof engine independent of the
  Rust host so self-hosting stays possible; avoid Rust-isms leaking into
  Quasi's AI-native surface (→ 15 §6).
- Migration tooling ships with the compiler: `quasi rewrite --to X.Y.Z
  [--from A.B.C] [--apply]`, `api-diff.txt`, `UPGRADE.md` (Blood pattern) —
  version jumps are mechanical.

## 6. Toolchain surface (one binary) — canonical CLI registry

**This section is the single source of truth for the CLI registry** (P0-4):
every other note references it; a docs-as-data CI cross-check fails the build
when a note, signature file, or guide card drifts from this registry (verbs,
flags, service names all generated/checked from here — → 05 §7).

`quasi` verbs (Blood's CLI, extended with the proof + lifecycle verbs):

| Group | Verbs |
|---|---|
| start/learn | `new`, `guide`, `show`, `map` |
| verify | `check`, `test`, `prove`, `verify` (model checking), `axioms`, `laws`, `debt`, `log`, `docs`, `refine` |
| ship | `build`, `run`, `bench`, `profile`, `lint`, `rewrite`, `hot` |
| packages | `pkg add\|remove\|update\|lock\|fetch\|why\|info\|search\|publish\|refresh\|yank`, `cache prune`, `toolchain install\|list\|default\|use`, `update` |
| integration | `lsp` (VS Code, Zed, Neovim, Sublime — Blood's editor matrix), `review --pr` |

Publishing lifecycle (P2-1): `pkg publish` uploads a signed package artifact
(SHA-256 + signature; provenance recorded in the store) to the configured
registry — **registry model for v1: same-repo-only** (first-party packages
ship in-repo, batteries-included → 07 §3); `pkg refresh` updates the offline
catalog itself; `pkg yank` deprecates a published version without deleting
history (post-1.0 deprecation policy: yank + `rewrite` guidance, → 07 §3).

Test iteration entry point: `quasi test <filter>` runs only tests whose name
matches the filter (substring or glob) — the cheap loop for an agent fixing
one failing property test; combinable with `--seed` / `--replay`.

Global flags: `--json`, `--db`, `--grades`, `--next`, `--replay`, `--seed`,
`--intent-drift`, `--version-impact`, `--docs`, `--frozen`, `--since`,
`--about`, `--block`, `--store-branch`, `--color/--no-color`,
`--format=tty|compact|json`, `--read-only-store`, `--all-errors`,
`--self-profile[-json]`. (`--grades`/`--next` on `check`, `--replay`/`--seed`
on `test`/`verify`, `--intent-drift` on `check`, `--version-impact` on `check`/
`pkg version`, `--docs` on `check`/`docs`, `--since`/`--about`/`--block` on
`log`/`show`/`map`.)

### 6a. Drift-family flag registry (consolidation — → 18 §4, SSOT)

**Convention (→ 18 L6):** `--<area>-delta` = *what changed* (intra-area diff);
`--<area>-drift` = *what diverged* (declared-vs-actual / cross-artifact).
Registration here is **mandatory** for every area; the docs-as-data CI
cross-check above fails the build when a note, signature file, or guide card
drifts from this list. Every flag emits the generic verdict envelope
(`delta_verdict` / `drift_verdict`, payload `{ area, artifact, entries }` —
§2 above).

**On `quasi check`** (delta/drift pairs; `*-coverage` flags score, they do not
emit change events — coverage rides the debt machinery, → 18 L2):

| Area | Flags |
|---|---|
| contracts | `--contract-delta` (**fix: referenced in 03 §5 / 05 §4 but never registered here — now registered**) |
| intent | `--intent-drift` |
| caching | `--cache-delta` / `--cache-drift` |
| multi-tenancy | `--tenant-delta` / `--tenant-drift` |
| edge/constrained | `--constrained-delta` / `--constrained-drift` |
| scheduling | `--schedule-delta` / `--schedule-drift` |
| types | `--type-delta` / `--type-coverage` |
| API surface | `--api-delta` / `--api-coverage` |
| protocols | `--comm-delta` / `--comm-coverage` |
| configuration | `--config-delta` |
| constraints/policies | `--policy-delta` / `--policy-coverage` |
| context/workspace | `--context-delta` |
| cost/economics | `--cost-delta` / `--econ-delta` |
| data quality | `--quality-delta` |
| data pipelines | `--flow-delta` |
| domain modeling | `--domain-delta` / `--domain-coverage` |
| temporal | `--timing-drift` / `--timing-coverage` |
| performance | `--perf-delta` / `--performance-drift` |
| error handling | `--error-delta` / `--error-coverage` |
| feedback | `--feedback-delta` |
| goals | `--goal-delta` / `--goal-coverage` |
| identity/roles | `--identity-delta` |
| memory/state | `--state-drift` / `--memory-delta` |
| observability | `--telemetry-delta` |
| deployment/release | `--release-delta` / `--release-coverage` |
| documentation | `--doc-delta` |
| accessibility/i18n | `--a11y-delta` / `--i18n-delta` / `--locale-delta` |
| safety | `--safety-delta` |
| security | `--security-delta` / `--security-coverage` |
| simulation | `--scenario-delta` / `--scenario-coverage` |
| versioning | `--evolution-delta` / `--evolution-coverage` |
| data persistence | `--schema-delta` / `--schema-drift` |
| streaming | `--stream-delta` / `--stream-drift` |
| units | `--numeric-delta` / `--numeric-drift` |
| governance | `--governance-delta` / `--governance-drift` |
| query | `--query-delta` / `--query-drift` / `--query-coverage` |
| collaboration | `--collab-delta` / `--collab-drift` |
| embedding | `--embed-delta` / `--embed-drift` / `--embed-coverage` |
| refactoring | `--refactor-delta` / `--refactor-drift` / `--refactor-coverage` (the one dedicated-coverage exception, → 18 L2) |
| reflection | `--reflect-delta` / `--reflect-drift` / `--reflect-coverage` |
| resource | `--resource-delta` / `--resource-drift` / `--resource-coverage` |
| error recovery | `--recovery-delta` / `--recovery-drift` / `--recovery-coverage` |
| plugin | `--plugin-delta` / `--plugin-drift` / `--plugin-coverage` |
| macros | `--macro-delta` |
| FFI | `--ffi-delta` |
| build | `--build-delta` / `--build-drift` |
| testing | `--test-delta` / `--test-drift` |
| scaffolding | `--project-delta` |
| distribution | `--package-delta` |
| CLI/tooling | `--cli-delta` |
| versioning (impact) | `--version-impact` |

**Area-specific non-drift flags:** `--env <name>` on `build` (constrained env
target, → 39-edge-constrained.md); `--profile` on `run`/`build` (unified
profile vocabulary, → 10 §15 `[profiles]`); `--sandbox <profile>` on `run`
(existing, below); `--interleavings` / `--shrink-interleavings` on
`verify`/`test` and `--tasks` on `check` (concurrency, →
42-concurrency-task-model.md); `--examples` on `check`/`test` (→
20-test-and-lifecycle.md); `--derive` / `--derives` on `check` (→
19-derivation-pipeline.md); `--policies` on `check`/`lint` (→
29-governance-audit.md); `--audit` / `--audits` / `--approve` on
`log`/`review` (→ 29-governance-audit.md); `--handoffs` on `log` (→
31-collaboration.md); `--emit` on `build`/`docs` (→ 21-distribution-registry.md);
`--fuzz` / `--seed` / `--seeds` / `--replay` on `verify`/`test` (→
20-test-and-lifecycle.md, 27-event-streaming.md); `--dry-run` / `--rollback` /
`--compare` on `build`/`run` (→ 21-distribution-registry.md); `--locale` /
`--a11y` on `check`/`docs`; `--offline` on `pkg`/`build`.

**Runtime permission model (P2-11).** `quasi run` executes under a
default-deny sandbox: a program performs no IO unless its `needs { ... }`
declaration names the service (compile-time resolution → runtime permission
check; → 03 §3). Rules:

- **Least privilege by declaration** — the `needs` set *is* the permission
  set; widening it is a signature change, reviewable like a contract change.
- **Run profiles** — `quasi run --sandbox <profile>` tightens or loosens
  grants (e.g. `--sandbox net=deny`, `--sandbox fs=ro:./tmp`); profile
  grants are recorded in the store verdict, so "what did this run touch" is
  queryable after the fact.
- **No ambient authority** — no hidden env/process/network access; anything
  outside the declared services goes through `std.sys.*` (→ 07 §1), which is
  itself contract-bearing.

Install: verified archive (SHA-256, home dir, no root) + installer script;
`update` manages pinned toolchains; platform matrix from day one:
macOS arm64, Linux x86-64/arm64, Windows x86-64 (experimental OK at start —
both source languages do this), WASM.

## 7. Performance posture

- Native codegen via Clang/LLVM first (Blood's proven path); own optimizing
  backend later with the refinement theorem attached (Rattle's endgame).
- Zero-RC small-buffer ownership (≤ 24 B inline), `Box<T>` 8 B (Blood).
- Measurable claims only: `bench --compare REF`, `profile --alloc
  --heap-live --compare`, `@budget` limits in tests. Benchmark apps ship in
  repo (Blood's bgrep/bfd/bjq pattern) so speed claims are reproducible by
  anyone — including agents.

## 8. Runtime & hot-reload profile

Hot-reload (→ 17-hot-reload.md) lets Quasi replace code — and migrate state —
in a *running* program without a restart. The compiler/runtime supplies the
mechanism; whether/when to swap is the harness's job (→ 00 "Scope").

**Runtime tiers.**

| Tier | Runtime | Hot-reload support |
|---|---|---|
| **R0** | Zero-runtime / embedded | None — static dispatch; degrades to restart |
| **R1** | Standard native | Reload table + CAS swap (one indirection per hot call) |
| **R2** | Full | R1 + state-migration runtime + dual-version state + migration log |

**Canonical swap mechanism — indirection.** Each hot item gets a slot in a
per-module *reload table* (a function pointer); the new code object compiles in
parallel and the slot is swapped by CAS, so readers see old *or* new, never
both. Runtime support: **reload table**, **versioned code objects** (old + new
coexist during drain), **swap coordinator** (CAS). Indirection is opt-in via
`@hot`; the default stays static dispatch, preserving the zero-cost posture.

**Optional profiles.** *Code patching* — rewrite the code segment in place for
MIR-invariant hot-path tuning (zero per-call indirection, but needs safe-point
sync). *Module reload* — unload/reload a whole module incl. statics, natural
for wasm/embedded.

**State migration.** When a type changes, live instances migrate **in place**
via a versioned header (schema version + migration-plan pointer) — identity and
references survive; `migrate` contracts carry non-mechanical changes. (→ 17 §3.)

**Gate & measurement.** `quasi hot --check` is the pre-swap verification gate
(→ 04); `quasi run --profile hot` (or `@hot` per item) opts a surface into the
reload table; `@budget` (→ 11 §4) measures the indirection cost so the
zero-cost tension is *measured, not assumed*.

## 9. Phase-0 workspace layout

The stage-0 repo splits into the **compiler** (Rust, `crates/`) and
**harness-side** tooling (everything that orchestrates the compiler without
being part of it). The boundary follows → 00 "Scope": Quasi is strictly
compiler/language; orchestration, decisions, and measurement live on the
harness side. Full repo layout lives in `README.md`; this section maps the
phase-0 directories onto the architecture above.

### 9a. Compiler crates (`crates/`, Rust cargo workspace)

Eight crates — one per pipeline stage (§1), all stage-0 scaffold per §5
(→ 15 §3):

| Crate | Pipeline role |
|---|---|
| `quasi-parse` | source → AST (parser, §1) |
| `quasi-hir` | resolved names, effects, ownership facts (HIR, §1) |
| `quasi-mir` | formal semantics — the contract/proof substrate (MIR, §1) |
| `quasi-store` | content-addressed verdict store (§2) |
| `quasi-prove` | obligation generation, auto-discharge, proof-object IR (§3) |
| `quasi-codegen` | native / wasm / gpu backends (§4) |
| `quasi-cli` | the single `quasi` binary — the verb registry (§6) |
| `quasi-lsp` | editor-protocol services (§6, `lsp`) |

The store and proof-engine crates stay language-neutral so self-hosting is
never blocked by the Rust host (§5 guardrail, → 15 §6).

### 9b. Harness-side directories

| Path | What it is |
|---|---|
| `harness/` | syntax-eval harness — `protocol.md`, the canonical 8-task list (`tasks.tsv`), the scoring runner (`run.sh`), and recorded decisions (`proposals/`, `results/`); the operationalization of → 05 §5 ("evals, not opinions") |
| `bench/` | check+test wall-clock benchmark on the committed dogfood fixture (`fixtures/monorepo/`) — `run.sh` + recorded `results/`; measures §2's budgets and §7's performance posture mechanically, never invented |
| `scripts/` | repo tooling — `check-docs-as-data.sh` (docs-vs-source CI gate, QUASI7010 family), `check-format.sh`, `check-links.sh`, `new-package.sh` |
| `tools/` | signature-file generator per the onboarding format spec (`guides/16-signature-files.md`) |

These are harness-side, not compiler: plain POSIX shell (like `harness/` and
`fixtures/generate.sh`), offline and deterministic; their generated artifacts
are `.gitignore`d or deterministically committed (→ root `.gitignore`).
