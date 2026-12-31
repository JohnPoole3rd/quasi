# Quasi — Plan Overview

> **Name: Quasi** (confirmed). This folder is a knowledge base — every note cross-links
> the others; start here, then follow the map below.
> Plan started: 2026-12-29. Sources researched: Blood (anomalyco/blood), Rattle (rattle-foundation/rattle, orig. anthropics/rattle).

## Vision

**A programming language where AI agents write most of the code, and correctness is a compile-time fact, not a hope.**

Quasi takes the two best agent-era languages and fuses them:

- **Blood** (Anomaly, Dec 2026) — the *speed* language. Stupidly fast incremental
  checks and tests, effects-as-services for testability, ownership without lifetime
  syntax, built-in verification tools (property tests, model checking, refinement
  types), batteries included, and a toolchain designed for agents to operate.
- **Rattle** (Anthropic → Rattle Foundation, Dec 2026) — the *proof* language.
  Rust-like surface with `requires`/`ensures` contracts, a dependently typed proof
  assistant (AnTT) that checks every guarantee for every input, linear types by
  default, totality levels, ghost fields, interface laws, and proofs that reach
  down to the x86 machine code bytes.

Quasi is **bootstrapped off Rust**: the stage-0 compiler and toolchain are
implemented in Rust — borrowing its ownership model, traits, `Result`, and
pattern matching — with a staged path to a self-hosted Quasi compiler later
(→ 15-rust-bootstrap.md).

Quasi's thesis: **incremental re-verification stays under one second per edit at
every tier; first-time deep-proof cost is amortized via the obligation cache and
runs on an async proof track.** Loop *iteration* and *first proof* are different
clocks: the checker re-proves only what changed (obligation-level cache), while
first-time tier-5 proofs and deep model checks run in the background on an async
proof track and land in the store when ready. Agents write code in seconds; the
bottleneck is verifying it. So every Quasi feature is graded on one question:
*can an agent discover, fix, and re-verify a mistake in this thing within a
single fast loop iteration?*

## Scope: Quasi is a compiler, not a platform

For now, Quasi is a **compiler and language**. It stops at turning code and its
contracts into verified, compiled artifacts. Everything an agent *orchestrates
around* the language — deciding, approving, coordinating, scheduling work — belongs
to the **coding harness** that uses Quasi, not to Quasi itself.

**In scope — the language & its toolchain:**
- Language surface: syntax, types, effects (`needs`/`fails`/`provide`), ownership,
  contracts (`requires`/`ensures`), totality, ghost fields, dialects.
- Verification: the 5-tier ladder, contracts, property tests, model checking, proofs.
- Standard library & first-party packages (services + deterministic doubles).
- Compiler pipeline & incremental store (parse → MIR → verify → codegen; verdict cache).
- Hot-reload / live code replacement — swap code and migrate state in a running
  program without a restart (→ 17-hot-reload.md).
- CLI tooling — `check` / `test` / `prove` / `verify` / `build` / `run` / `lint` /
  `bench` / `debt` / `log` / `docs` / `pkg` / `laws` / `axioms` / `guide` / `map` /
  `show` / `review` / `rewrite` / `lsp` — each a compile / verify / inspect operation.
- Diagnostics & machine-readable verdicts (the agent's repair-loop surface).
- The decision/attempt log **as the compiler's record of code & language decisions**
  (what was chosen, why, what was rejected) — not an agent-memory or workflow system.

**Out of scope — the coding harness's job; do not build into the language:**
- **Decision-making surfaces** (e.g. "ask the human to decide," approve/veto flows).
- **Human-oversight & approval workflows** — the harness surfaces Quasi's verdicts;
  the language does not run an approval lifecycle.
- **Agent coordination & orchestration** — task allocation, multi-agent scheduling,
  fleet/org management, cross-project policy inheritance.
- **Business-process workflow** — multi-step processes with retries, compensation,
  human-in-the-loop pauses; that's application logic built *on* Quasi.
- **Autonomy levels, escalation, trust scoring** — harness policies about how much an
  agent may do; the language only checks the code is correct.

**Rule of thumb:** if it answers *"what should the agent/system do or decide?"* it is
probably harness; if it answers *"is this code correct, well-typed, and provable?"* it
is Quasi. When a round-2 idea straddles both, keep the language construct and push the
orchestration to the harness. (This boundary governs the round-2 integration: filter
harness/orchestration findings out, keep the compiler-facing ones.)

## The AI-native stance

**Quasi is optimized for the model, not the human reader.** It does not have to be
easy for a person to scan — it has to be easy for an AI to *generate*, *reason
about*, and *act through*. That changes the design center:

- **Optimize for generation, not for reading.** Prefer one canonical form per
  concept, shallow nesting, and regular declaration shapes, so an LLM produces
  consistent code with low "choice entropy" instead of stylistic variance.
- **Mirror the agent's cognitive loop.** The language has first-class constructs
  for how an agent actually works — observe → intend → plan → act → verify →
  reflect — so agent-written code has the same shape as the agent's own
  reasoning. The `intend` keyword is the loop's intention step made concrete:
  the `intend { goal / rationale / rejects / anchor }` block (→ 11 §1) is both
  the intent layer and the loop step (→ 13 §3–4); the *reflect* step's artifacts,
  trace/heuristic-update obligations, and RL0–RL4 ladder are in →
  34-reflection-learning.md.
- **High meaning per token.** Keywords name *reasoning operations*, not just data
  kinds; every construct carries intent the model can use when it reads code back.
- **Explicit at decision points, inferred for mechanics.** Types, effects,
  ownership, and contracts are written because they are decisions; pure plumbing
  is inferred so the model is not forced to invent boilerplate.
- **Self-labeling structure.** Blocks can carry labels that anchor reasoning and
  tooling, turning documentation into structure the model can reference.

Full detail in → 13-ai-native-design.md; the concrete syntax is in → 10-pseudocode.md.

## The loop Quasi is built around

```
  ┌──────────────────────────────────────────────────────────────┐
  │  agent writes / edits code + contracts                        │
  │        ↓  (< 1 s per edit, incremental — every tier)          │
  │  quasi check   — types, effects, ownership, obligations       │
  │        ↓  (< 1 s, selective)                                  │
  │  quasi test    — only tests whose results can't have changed │
  │        ↓  (incremental re-proofs; first-time deep proofs on  │
  │  quasi prove   — open goals, printed on the async proof track)│
  │        ↓                                                      │
  │  fix → loop.  Ship gate: check + test + prove + lint,         │
  │               + verify & debt gates per tier (→ 05 §3).       │
  └──────────────────────────────────────────────────────────────┘
```

## Design principles

1. **One command, everything machine-readable.** `quasi` does the full
   canonical verb set — new, check, test, prove, verify, build, run, lint,
   bench, debt, log, docs, pkg, laws, axioms, guide, map, show, review,
   rewrite, lsp (registry: → 06 §6). Every verb accepts `--json` and
   `--format=tty|compact|json`, with stable machine-readable verdict shapes
   (→ 05 §4). An agent must never need to scrape prose.
2. **Verification is a ladder, not a switch.** Every function can sit at one of
   five grades (see `04-verification-system.md`): types only → contracts
   auto-discharged → contracts + property tests → model-checked → fully proved.
   Mixing grades in one program is legal; the dialects call each other.
3. **Effects are services.** Functions declare `needs { ... }` and
   `fails { ... }`. Tests swap real services for fakes with `provide { ... }`.
   Service calls resolve at compile time — no hidden I/O, no mock framework.
4. **Ownership without ceremony.** Single owner by default (linear), borrow /
   `mut` / `move` marked at the call site, no lifetime parameters anywhere.
5. **Promises are checked for every input.** Contracts are proved (or
   auto-discharged), never run. Overflow, bad indices, and bad divisors are
   proof obligations, not runtime checks — unless the author explicitly opts
   into wrapping or trapping behavior.
6. **The agent is the author; the human is the reviewer of specs.** Humans read
   contracts and specifications. The checker reads proofs. Tooling is built to
   make that division work: skills, offline guides, signature files, and
   diagnostics that name the exact fix.
7. **Syntax is a hypothesis, tested on agents.** Changes to syntax, formatting,
   or diagnostics go through an agent-eval harness before merge (Blood's
   AGENTS.md policy). Reject, warn-and-normalize, or accept — decided by eval
   results vs compiler cost.
8. **Fast by construction.** Incremental everything: checks, tests, proofs,
   builds. This is the thesis made operational: **incremental re-verification
   < 1 s per edit at every tier; first-time deep-proof cost is amortized via
   the obligation cache and runs on an async proof track** — loop iteration
   and first proof are different clocks. Targets inherited from Rattle's
   design goals: debug builds ~10x faster than Rust; < 100 ms from edit to
   binary in incremental mode.
9. **Batteries included, same repo.** Std lib, first-party packages (UI, SQL,
   HTTP, formats), the compiler, the skill file, and the docs live together and
   version together. Self-hosting from day one of the roadmap.
10. **Trust is written down.** Every axiom, every trusted boundary, every
    "we assume" gets a register a reader (human or agent) can enumerate.
    Threat model is a first-class document, updated with the language.
11. **Bootstrapped from Rust, designed for AI.** The toolchain starts in Rust
     for speed and ecosystem leverage, but the *language* is AI-native — not
     "Rust but shorter" (→ 13, → 15).

## What we take from each (inheritance map)

| Feature | From | How Quasi uses it |
|---|---|---|
| Incremental check/test engine, store-backed cache | Blood | Core architecture (`06`) |
| `needs`/`fails`/`provide` effects | Blood | Type system + test story (`03`) |
| Ownership w/o lifetimes, `mut`/`move` at call site | Blood (+Rattle linearity) | Type system (`03`) |
| Property tests w/ shrinking, seeds, `--replay` | Blood | Verification tier 3 (`04`) |
| Model checking (`quasi verify`, all reachable states) | Blood | Verification tier 4 (`04`) |
| Refinement types (e.g. month ∈ 1..12) | Blood | Type system (`03`) |
| Structured concurrency + deterministic sim services | Blood | Concurrency + testing (`03`, `07`) |
| `@derive` compile-time codegen | Blood | Metaprogramming (`03`) |
| Agent skill file + offline `guide` + sig files | Blood | Agent tooling (`05`) |
| `requires`/`ensures` contracts | Rattle | Spec layer (`03`, `04`) |
| Dependently typed proof assistant for proofs | Rattle | Proof backend (`04`) |
| Operators-need-proofs (overflow/div/index/cast) | Rattle | Default semantics (`03`) |
| Totality levels (`never_panics`/`total`/`unconfined`) | Rattle | Function attributes (`03`) |
| Linear-by-default types, opt-in Drop/Copy | Rattle | Memory model (`03`) |
| Verified concurrency via lock levels | Rattle | Concurrency (`03`) |
| Ghost fields / invariants that vanish at runtime | Rattle | Type system (`03`) |
| Interfaces come with proved laws | Rattle | Trait design (`03`) |
| MIR with formal semantics; verified backend | Rattle | Compiler arch (`06`) |
| Gradual dialect on-ramp (`#![dialect(...)]`) | Rattle | Adoption path (`03`) |
| Reference impl + N optimized impls, same contract | Rattle | Refinement workflow (`04`) |
| Axiom register per package, threat model | Rattle | Trust governance (`04`, `05`) |
| Byte-identical self-hosting bootstrap (aspiration) | Rattle | Compiler arch (`06`) |
| Agent-eval syntax governance (AGENTS.md policy) | Blood | Process (`05`) |
| Rust bootstrap host (stage-0) | New (beyond both) | Compiler arch (`06`, `15`) |

## Non-goals (v1)

- Not a research toy: no dependent types required on day one (they're tier 5).
- Not a framework: Quasi ships libraries, but the language stays small.
- No plugin ABI before 1.0; stability comes from the store + rewrite tooling,
  not from freezing early APIs (both source languages commit to this).
- Not Python-shaped: no dynamic typing first. Agents get type safety for free
  and pay no annotation tax beyond what contracts already require.

## License

**GPL-3.0-or-later** (SPDX: `GPL-3.0-or-later`). The language spec, the
stage-0 Rust toolchain, the stdlib, and first-party packages ship under the
GNU General Public License version 3 or any later version. Code *written in*
Quasi is not restricted by this choice — its license belongs to the project
using Quasi. Decision recorded in → 09 D8.

## Knowledge base map

Read in this order; each note links forward and back. `→` = "see also".

| # | Note | Contents | Links to |
|---|---|---|---|
| 00 | `00-overview.md` | This file — vision, principles, map | everything |
| 01 | `01-research-blood.md` | What makes Blood good + how it does it | → 02, → 03, → 05 |
| 02 | `02-research-rattle.md` | What makes Rattle good + how it does it | → 01, → 03, → 04 |
| 03 | `03-language-design.md` | The fused language: syntax, types, effects, ownership, contracts, dialects | → 04, → 10, → 11 |
| 04 | `04-verification-system.md` | The 5-tier ladder: contracts, tactics, property tests, model checking | → 03, → 10, → 11 |
| 05 | `05-agent-workflow.md` | Agent tooling: skills, CLI, diagnostics, evals, review surface | → 03, → 06, → 11 |
| 06 | `06-compiler-architecture.md` | Pipeline, incremental store, MIR, backends, self-hosting | → 04, → 05, → 07 |
| 07 | `07-stdlib-ecosystem.md` | Std lib, services, packages, batteries-included libraries | → 03, → 06, → 11 |
| 08 | `08-roadmap.md` | Phases with "how you know it's done" exit criteria | → all design notes |
| 09 | `09-open-questions.md` | Tracked decisions with recommendations | → 03, → 04, → 11 |
| 10 | `10-pseudocode.md` | **The entire language in pseudocode** — every construct | → 03, → 04, → 11 |
| 11 | `11-new-ideas.md` | **Ideas beyond Blood & Rattle** — where Quasi goes further | → 03, → 04, → 05, → 07, → 13 |
| 12 | `12-glossary.md` | Terminology of the knowledge base | → everything |
| 13 | `13-ai-native-design.md` | **The AI-native stance** — optimized for how AI thinks, plans, acts | → 00, → 03, → 10, → 11 |
| 14 | `14-human-vs-ai-coding.md` | **Human vs AI code-writing & thought patterns** — research grounding the AI-native stance | → 13, → 03, → 10 |
| 15 | `15-rust-bootstrap.md` | **Bootstrapping from Rust** — stage-0 in Rust, staged path to self-hosting | → 06, → 03, → 08 |
| 16 | `16-critique-fixes.md` | **Critique synthesis & fix list** — six independent reviews, deduplicated and prioritized (P0–P3) | → all design notes |
| 17 | `17-hot-reload.md` | **Hot-reload / live code replacement** — swap code & migrate state in a running program without a restart | → 03, → 04, → 05, → 06, → 11 |
| 18 | `18-consolidation-ledger.md` | **Consolidation ledger** — SSOT for the 50-lens pass: locked stances (L1–L7), decision renumbering (D19–D355), band / flag / obligation / verdict / ladder registries, note map | everything new |
| 19 | `19-derivation-pipeline.md` | **Code generation & derivation** — derive families, composition, derivation determinism | → 03, → 06, → 10 |
| 20 | `20-test-and-lifecycle.md` | **Testing & project lifecycle** — test taxonomy, suite composition, scaffold-to-test | → 04, → 05, → 10 |
| 21 | `21-distribution-registry.md` | **Distribution, packaging & release** — package/registry model, signing/provenance, release engineering | → 06, → 07, → 08 |
| 22 | `22-macro-system.md` | **Macros & metaprogramming** — macro kind + triad, hygiene/expansion obligations | → 03, → 06, → 10 |
| 23 | `23-cli-tooling-registry.md` | **CLI & tooling design** — tool-surface registry, drift-review family convention | → 05, → 06 |
| 24 | `24-build-graph.md` | **Build & toolchain extensibility** — build graph, reproducible builds, quasi.lock | → 06, → 15 |
| 25 | `25-ffi-interop.md` | **FFI & interop** — foreign-type mapping, contract crossing, boundary taint | → 03, → 06, → 10 |
| 26 | `26-data-persistence.md` | **Data modeling, persistence & transformation** — schema artifacts, storage services, pipelines, quality | → 03, → 07, → 10 |
| 27 | `27-event-streaming.md` | **Event-driven & streaming + stdlib palette** — streams/layers, delivery semantics, stream obligations; the phase-0 frozen stdlib surface (§10) | → 03, → 07, → 26, → 44 |
| 28 | `28-units-precision.md` | **Units & numeric contracts** — unit/precision refinements, unit-preservation obligations | → 03, → 04, → 10 |
| 29 | `29-governance-audit.md` | **Governance & audit** — policy kind, policy-as-contract, audit trail as store facts | → 04, → 05, → 12 |
| 30 | `30-query-access.md` | **Query & data access** — query declarations, clause vocabulary, query obligations | → 03, → 07, → 26 |
| 31 | `31-collaboration.md` | **Collaboration & workflows** — store-branch discipline, branch-consistency obligations | → 05, → 06, → 12 |
| 32 | `32-embedding-sdk.md` | **Embedding & SDK** — embed kind, embed-time config, embedder compatibility | → 03, → 10, → 39 |
| 33 | `33-structural-evolution.md` | **Structural evolution** — refactor ops as store artifacts, stability levels, evolve/migrate | → 03, → 10, → 17 |
| 34 | `34-reflection-learning.md` | **Reflection & learning + observability** — reflection artifacts, trace/heuristic-update obligations, RL0–RL4; the telemetry artifact vocabulary (§10) | → 05, → 11, → 12, → 48 |
| 35 | `35-resource-lifecycle.md` | **Resource lifecycle** — resource kind, acquire/use/release, quota-fit obligations | → 03, → 04, → 10 |
| 36 | `36-recovery-resilience.md` | **Error recovery & resilience** — recover vocabulary, error taxonomy, RC0–RC4 | → 03, → 04, → 10 |
| 37 | `37-plugin-architecture.md` | **Plugin & extension architecture** — plugin support form, seam conformance, PL1–PL5 | → 06, → 07, → 10 |
| 38 | `38-cache-incremental.md` | **Caching & incremental computation** — cache clause, cache obligation families, CH0–CH4 | → 06, → 04, → 11 |
| 39 | `39-edge-constrained.md` | **Edge / embedded & constrained environments** — env kind, constraint packs, CE1–CE4 | → 03, → 06, → 10 |
| 40 | `40-multi-tenancy-isolation.md` | **Multi-tenancy & isolation** — tenant/boundary support forms, segregation obligations, TI1–TI4 | → 03, → 04, → 10 |
| 41 | `41-scheduling-automation.md` | **Scheduling & time-driven automation** — schedule kind, trigger/delay vocabulary, SC1–SC4 | → 03, → 10, → 27 |
| 42 | `42-concurrency-task-model.md` | **Concurrency & task model** — task clause, lifecycle states, CONC1–CONC5 | → 03, → 04, → 10 |
| 43 | `43-threat-model.md` | **Threat model** — trusted/trusted-tested/proved per stage, assumption register A1–A9 | → 02, → 04, → 06, → 08, → 09, → 12 |
| 44 | `44-glossary.md` | **Phase-0 glossary (frozen vocabulary)** — one canonical spelling per concept across types, effects, contract terms, dialects, and phase-0 deliverables | → 12, → 03, → 04, → 18 |
| 45 | `45-deprecation-policy.md` | **Deprecation policy** — contract-derived version bumps, release channels, deprecation lifecycle with successors + migration notes | → 21, → 33, → 16, → 18 |
| 46 | `46-testing-strategy.md` | **Phase-0 testing strategy** — unit/property/corpus/harness/bench tiers, each with a committed artifact + mechanical gate | → 08, → 20, → 04, → 05 |
| 47 | `47-preview-phase1.md` | **Phase-1 preview** — what phase 0 froze, what phase 1 consumes from it and must prove before claiming done | → 08, → 43, → 44 |
| 48 | `48-diagnostics.md` | **Diagnostics** — the `QUASI####` code scheme, causal anatomy, severity vocabulary, JSON verdict shape | → 05, → 18, → 09, → 44 |
| 49 | `49-naming-conventions.md` | **Naming conventions** — casing & wording rules for packages, modules, types, contracts, dialects | → 44, → 18, → 09, → 23 |
| 50 | `50-quickref.md` | **Quick reference** — one-page cheat sheet: ladder, effects, clause order, gates, key doc pointers | → 00, → 03, → 04, → 44 |
| 51 | `51-corpus-guide.md` | **Layer-S corpus guide** — how to read `MANIFEST.md` verdicts and add a contract | → 04, → 08, → 09 |

## Root policy files

Project-level policy lives in root files, not docs notes; the knowledge base
references them rather than duplicating them:

- `README.md` — repo layout + build/run entry points.
- `CONTRIBUTING.md` — how to change the plan, code, and docs (harness eval
  policy for syntax changes lives in → 05).
- `SECURITY.md` — reporting + security posture (paired with the threat model,
  → 43).
- `RELEASE.md` — release channels; the versioning/deprecation rules that ride
  on them are in → 45.
- `CHANGELOG.md` — decision-log-derived change history (→ 18 is the SSOT).
- `Makefile`, `package.quasi`, `.gitignore` — build/packaging/ignore surface;
  generated artifacts stay ignored or deterministically committed.

## How to navigate

- **Designing a feature?** Start at → 03, check the ladder in → 04, write the
  syntax in → 10, then check → 11 for a bolder option.
- **Building tooling?** → 05 (agent surface) + → 06 (compiler/store).
- **Shipping a library?** → 07 (stdlib policy) + → 10 (pseudocode patterns).
- **Making a decision?** → 09 (open questions) — log the outcome back there.
- **Fixing the plan?** → 16 (critique synthesis) — the prioritized fix list
  from six independent reviews, banded P0 (pre-freeze) → P3 (grounding).
- **Reconciling a lens finding?** → 18 (consolidation ledger) — the SSOT for
  the 50-lens discovery pass: locked stances (L1–L7), decision renumbering,
  and the band/flag/obligation/verdict/ladder registries. Where a note and
  the ledger disagree, the ledger wins; fix the note.
- **Needing a term or spelling?** → 44 (phase-0 frozen vocabulary) for
  deliverable work; → 12 for the full knowledge-base glossary.
- **Testing or gating a phase-0 claim?** → 46 (test strategy: five tiers,
  each with artifact + mechanical gate) + → 50 (one-page quickref).
- **Writing diagnostics or error messages?** → 48 (the `QUASI####` code
  scheme + causal anatomy every verdict kind shares).
- **Naming something new?** → 49 (casing & wording rules) — no-stutter
  names, `as_`/`to_`/`into_` conventions.
- **Adding a Layer-S corpus contract?** → 51 (corpus guide: MANIFEST
  verdicts, decidability recording, D6 trigger).
- **Planning past phase 0?** → 47 (phase-1 preview: what phase 1 consumes
  from the freeze and must prove).
- **Versioning or deprecating an API?** → 45 (deprecation policy) — bumps are
  derived from contract deltas; removal always names a successor.
