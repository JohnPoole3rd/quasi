# Research: Rattle — what makes it good, and how it does it

Source: anthropics/rattle (research preview, Dec 17 2026), continued by
rattle-foundation/rattle (Apache-2.0, community-maintained). Rust-like systems
language where **you prove your code does what you say it does**.

Anthropic's thesis (README): formal verification is how software stays correct
and secure *in a time when LLMs write most code*; the design should scale as
models get better at mechanising proofs. AnTT — the proof assistant holding
Rattle's contracts — is described as designed for large verification projects
made up mostly of **agent-authored code**.

The division of labor, stated crisply (agentlanguages.dev): *"A person reads the
contracts. The checker reads the proofs."* The threat model sets the terms: a
reader should be able to trust a verified program **without reading its
proofs**, even if their author was "careless or looking for a shortcut".
Proofs can't contain holes or add their own axioms; specifications can't depend
on proofs.

*Phase-0 status: the lessons below are operationalised in the repo — the
mapping (harness protocol, decision conventions, fixture conventions) is in
§15.*

---

## 1. Contracts: `requires` / `ensures`

**What's good:** a function states what it needs and what it guarantees, in a
propositional language; the compiler proves the guarantee **for every input the
function accepts**, or shows where the proof fails. Nothing is checked at run
time.

```
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}
```

**How it works:**
- Caller must prove preconditions (`requires { index < length self.now }`);
  callee must prove postconditions (`ensures { ... }`).
- Contract text is an AnTT proposition and never runs. `≡` is equality;
  functions apply without parentheses.
- The compiler turns each function into **proof obligations over MIR** (the
  compiler's intermediate representation, which has formal semantics).
- A failed build means either the code is wrong or the proof is unfinished —
  both are actionable, and the checker prints the open goal with the facts
  known at that point in the code.

**Key insight for agents:** the proof covers *all* inputs (65,536 pairs for two
`u8`s) without calling the function once. Tests sample; contracts enumerate.

## 2. AnTT: the proof assistant

**What's good:** proofs live in a real dependently typed theory (family of Lean
and Agda), so proofs are *values* — composable, checkable, and machine-checkable
to completion.

**How it works:**
- Specs and proofs live in `.antt` files; a generated type has one required
  property per open fact (e.g. `returns` for `max`).
- Proof style: `max = record { returns = λ known. elim known.if-x-y.branch
  [ inl way ↦ grind_qf | inr way ↦ grind_qf ] }` — `λ known.` binds the facts
  available at return; `elim` splits cases; `grind_qf` is an auto-tactic for
  routine arithmetic/equality (quantifier-free).
- Leaving a `?` in a proof makes the build report what is known and what still
  must be shown — an agent picks up exactly there.
- `auto` mode configures the checker to try remaining goals automatically.
- Routine facts (much of memory safety) are **discharged by the compiler itself**
  from the borrow checker; the rest goes to a default tactic or a written proof.
- AnTT runs a small compiler written in AnTT to bootstrap the first Rattle
  compiler; that compiler rebuilds itself until two O3 builds match **byte for
  byte**.

**Lesson for Quasi:** the proof assistant must expose *goals with context*, not
just pass/fail. The agent loop is "answer one open goal at a time".

## 3. Operators that need proofs

**What's good:** the default semantics kill the classic bug classes at build
time instead of runtime:

- arithmetic must not overflow,
- divisors must be nonzero,
- array indices must be in bounds,
- casts must fit the target type.

Wrapping or NaN-producing behaviour is available **when you ask for it
explicitly** (`@overflow(wrap)`-style opt-ins).

**Why it matters for agents:** an agent's generated `price - discount`
(10 − 15 → 4,294,967,291 in a release Rust build) is caught *before shipping*,
with a named obligation to fix. No runtime check cost, no fuzzing required.

## 4. Totality levels

**What's good:** attributes describe how a function may behave, and the
checker holds them to it:

| Attribute | Means |
|---|---|
| `#[never_panics]` | won't panic |
| `#[total]` | won't panic **and will terminate** |
| `#[unconfined]` | allows IO (a syscall can wait forever) |

- Termination is proved with a **measure** that decreases each iteration and
  can't go below zero (e.g. `loop-index-measure = length(children) - index`).
- Limits are documented: each thread needs a chance to run; stack can still be
  exhausted; total functions exclude IO by design.

**Lesson for Quasi:** totality attributes give agents a *vocabulary for
promises* that is cheaper than writing full contracts — a natural tier-2 rung.

## 5. Linear types by default

**What's good:** values must be used exactly once unless the type opts into
`Drop` or `Copy` — resources can't be silently leaked. Panics **abort without
unwinding** (simplest possible exception model; nothing to reason about).

**How it fits with Rust-like surface:** single ownership, `&`/`&mut` borrows,
structs, enums, traits, closures, `async` — "if you know Rust, much of Rattle
will feel familiar". The difference is what happens where the type system alone
can't show safety: contracts + proofs.

## 6. Verified concurrency

**What's good:** `Mutex<T, Leveled>` — mutexes with **lock levels** let the
program *prove deadlock freedom*. Concurrency bugs (the hardest class for
agents) become proof obligations, not heisenbugs.

## 7. Ghost fields and invariants

**What's good:** types carry rules that **disappear at runtime**:

```
#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}
```

Constructing an `Even` with `n = 8` requires a proof that 8 % 2 == 0; you
can't reuse that proof for 9. At runtime `Even` stores just the byte. A
function accepting `Even` never re-checks the remainder. (Eiffel class
invariants / Dafny ghost-variable lineage.)

**Lesson for Quasi:** invariants as *type-level facts with zero runtime cost* —
agents get "parse don't validate" for free: validate once at the boundary, then
the refined type carries the guarantee everywhere.

## 8. Interfaces come with laws

**What's good:** implementing a trait means **proving its laws**. Rattle's
`Ord` requires reflexivity, antisymmetry, transitivity — an implementation that
gets ties wrong (`a.due > b.due ? 1 : -1` returning -1 for equal items) is
refused at build time, not discovered by a flaky sort. (Haskell/Lean lineage.)

**Lesson for Quasi:** law-carrying interfaces mean an agent can *use* any
conforming implementation without reading it — composition safety by contract.

## 9. Proofs reach the machine code

**What's good:** the guarantee isn't just "the source satisfies the spec" —
it's carried down to the bytes that run.

**How it works (the trust chain):**
1. Source → **MIR** (trusted front end; contracts become proof obligations
   over MIR's formal semantics).
2. MIR → machine code: each backend must **prove it preserves the program's
   meaning** (backend refinement theorem), down to an x86-64 Linux executable
   checked against **formal models of the processor and the kernel**
   (`x86-model/`, plus `arm64-model/`, `win-model/`, `ptx-model/` in repo).
3. Model vs real hardware: tested, not proved (documented).
4. `unsafe` blocks and inline assembly are verified along with everything
   else; a verified program without foreign code has **no undefined behavior**.
5. Calling C: the C code's contract is taken **as an axiom**; verification
   stops at MIR.

**Axiom transparency:** proofs list their assumptions. If a dependency relies
on an axiom, you must allow it in your own crate — so you can *see* which
assumptions you accept when you add a dependency. A documented threat model
(`THREAT_MODEL.md`) lists known holes, including in AnTT itself.

**Lesson for Quasi:** "what do I still have to trust?" must have a one-command
answer, per package, for humans and agents alike.

## 10. Gradual on-ramp: you don't prove everything on day one

**What's good:**
- **Rust dialect**: ordinary Rust (`.rs` file or `#![dialect(Rust)]`) gets a
  proof of *memory safety* with no contracts and often no handwritten proofs;
  panics are allowed instead of carried.
- Dialects **call each other** — add a contract to one function without
  rewriting the program.
- `--unproved` flag skips verification entirely (you lose the safety
  guarantee too — stated explicitly).

**Lesson for Quasi:** adoption must be graded. An agent should be able to start
at "types + effects" and climb to "fully proved" one function at a time, with
the checker telling it what the next rung costs.

## 11. Refinement workflow: readable spec, fast implementation

**What's good:** the contract is the review surface; implementations are
replaceable. Anthropic's zlib example: a ~500-line ordinary Rattle **reference
decoder**, then three implementations (lean-zip algorithm, a faster algorithm,
handwritten assembly) all proved against the *same* contract — including the
three-outcome error contract (success bytes / `Invalid` / `TooSmall`).

Ben Driscoll's framing: think of the coding agent as a **compiler** — you give
it a specification in AnTT, it writes the implementation in Rattle. Victor
Taelin (Bend): for critical applications, English is too ambiguous; the spec
must be "written in the precise language of *logic*". You review the spec, not
the generated code.

**Failure mode to guard against (from the HN/alexop analysis):** an agent "fix"
a failing proof by *weakening the contract* (e.g. adding `x >= y` as a
precondition, ruling out half the inputs) or by adding axioms. Quasi's process
must make contract changes a separately-reviewed event.

## 12. Performance and build posture (design goals)

| Goal | Target |
|---|---|
| Correctness | End-to-end verification, source → executable on x86; memory-safe by default; scales to full functional-correctness proofs of large systems; explicit about environment assumptions |
| Fast compilation | Debug builds **10x faster than Rust**; **< 100 ms** edit→binary in incremental mode |
| Fast binaries | As expressive as Rust for kernels/drivers/runtimes/distributed systems; verified, self-hosted optimizing backend intended to compete with **LLVM O3** |

Build reality check (preview): x86-64 Linux only, Bazel builds, 4–6 h
bootstrap on 12 cores. Quasi should not inherit that pain: the incremental
store (Blood) is the answer to build speed.

## 13. Ecosystem beyond the core (what "a language" includes)

Rattle's repo counts feature completeness across **six surfaces**, each with a
public checklist:

- **Language** (66/78): generics, traits, closures, async, threads, macros, C calls.
- **Std lib** (41/45): collections, files, network, time, locks, SIMD; contracts
  per method and allocator choices still open.
- **Compiler** (8/15): optimized builds, clear errors, interpreter that finds UB; LLVM backend open.
- **Proofs** (4/8): contracts, no UB, down to machine code; ARM64 model open.
- **Tools** (17/27): formatter, AnTT-in-editor, docs, stack depth; packages open.
- **Front end** (89/107): components, signals, routing, SSR, hot reload,
  accessible widgets. **Backend** (25/29): HTTP, WebSockets, JSON, logins, SQL,
  Postgres client, jobs. **Cloud** (10/15): containers, functions, K8s,
  object storage, queues, secrets, CI deploy — mapped per major cloud.
- **Accelerators**: NVIDIA PTX (cuBLAS), Vulkan/OpenCL SPIR-V, TPU/Trainium
  StableHLO, Python wheels (NumPy, PyTorch operators via DLPack).

Community layer: playground (rattleplayground.dev), an independent book (*Proofs
All the Way Down*), and neighbor projects — Bob (3D renderer, 1.16 MB, every
index/cast proved), maraca (package manager + registry), Couplet (finds
contracts that say too little), RattleSQL (SQLite in Rattle), etc.

**Lesson for Quasi:** publish a FUNCTIONALITY-CHECKLIST.yaml with status per
feature — agents (and humans) can see exactly what works today. Both source
languages do this; it's cheap and enormously agent-friendly.

## 14. Agent tooling shipped in the repo

- **Two Agent Skills** (one for Rattle, one for AnTT) + an `AGENTS.md` that
  routes an agent to the matching skill before it writes either language.
- The Rattle skill defines the loop: **write the spec, the code and its
  contracts → run the incremental checker after each edit → answer the open
  goals one at a time, copying each name from the output instead of guessing**.
  It tells the agent to **expect twenty runs or more**, and **never to get a
  pass by weakening a contract or adding an axiom unless asked to**.

**Lesson for Quasi:** the skill file is the language's API manual *for agents*.
It must ship in-repo, versioned, and encode the proof loop above.

---

## 15. Phase-0 sync — where these lessons landed

Phase 0 (→ 08-roadmap.md) has operationalised the lessons above. This section
keeps the research as the *why* and points at the *what*, so the doc doesn't
drift from the deliverables.

| Lesson (this doc) | Phase-0 landing | Evidence |
|---|---|---|
| §2 proof loop | Harness scores turns, failed-verify, form-consistency | harness/protocol.md §3 |
| §4 totality vocabulary | Fixture packages mix tiers 1–5 per package | fixtures/generate.sh |
| §10 graded adoption | Start `quick`, escalate to `contracted`/`verified` | harness/tasks.tsv |
| §11 reviewable changes | reject / warn-normalize / accept, computed | harness/protocol.md §5 |
| §13 feature checklist | Phase-3 deliverable — scheduled, not built yet | docs/08-roadmap.md |
| §14 skill file in-repo | `SKILL.md`, `AGENTS.md`, 15 guides + signature spec | guides/ |

### Harness protocol (what Phase 0 froze)

The §1 discipline — *tests sample; contracts enumerate* — made operational:
every syntax candidate is evaluated against the canonical 8-task list
**T1 scaffold a CLI · T2 add a service + test · T3 paginate a list · T4 race
two requests · T5 prove a contract · T6 fix a failing property test · T7
migrate a package version · T8 read-under-specification**. One list, three
synced surfaces: `harness/protocol.md` §1 (prose), `harness/tasks.tsv`
(machine form), `harness/run.sh` (mechanical scorer). Phase 0 requires ≥ 3
recorded iterations showing all three decision kinds; the planned set is 4 —
named-binding, intend-blocks, contract-delta, dialect-escalation
(`harness/results/INDEX.md`).

### Decision conventions

Decisions are **computed, never written**: per-task and per-iteration verdicts
fall out of integer thresholds in `harness/protocol.md` §5 — **reject** (≥ 10%
relative worse turns-to-done, or ≥ 1 blocking acceptance-gate failure),
**warn-normalize** (verdicts unaffected but form-consistency < 90%),
**accept** (form-consistency ≥ 90%). Proposal files carry only grounding and
metrics; the runner derives the verdicts and records them where the community
can re-run `harness/run.sh` and audit every decision. This is the §11 lesson —
a change must be a separately-reviewable event — applied to syntax itself.

### Fixture conventions

The dogfood fixture (→ 08 P1-8) is the standing benchmark corpus for the
"< 1 s check+test" gates: `fixtures/generate.sh` rebuilds `fixtures/monorepo/`
(~102k lines across 788 files, 12 apps + shared core/domain/edge/services/
verified packages) **deterministically and idempotently** — fixed vocabulary
tables and integer arithmetic only, no clock, no RNG, no filesystem-order
dependence — so re-runs are byte-identical. Generated trees follow the repo
convention: committed by design when they are the benchmark (the monorepo
tree), gitignored when they are scratch (ad-hoc `MONOREPO_OUT` runs,
root `.gitignore`).
