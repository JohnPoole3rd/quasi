# Quasi: The AI-Native Design

> Foundation note. Shapes → 03-language-design.md and is realized concretely in
> → 10-pseudocode.md. Bold options live in → 11-new-ideas.md. Terms in → 12-glossary.md.
> Phase-0 agent-facing deliverables that operationalize this note: `SKILL.md`
> (agent API manual), `AGENTS.md` (repo policy), `guides/` (16 one-screen cards),
> `harness/` (syntax-eval protocol), `corpus/layer-s/`, `examples/`,
> `spikes/reproof/` — mapping in §8.

**Premise:** Quasi does not have to be easy for a human to read. It has to be
easy for an AI to **generate**, **reason about**, and **act through**. Human
readability is a byproduct, not the goal. Every choice below trades some human
comfort for model leverage.

---

## 1. The three jobs the language must serve

An AI interacting with Quasi does three things, repeatedly. The syntax serves
each directly:

| Job | What the AI is doing | What Quasi makes easy |
|---|---|---|
| **Generate** | emitting new code from intent | low choice-entropy, canonical forms, predictable shapes |
| **Reason** | reading code back to decide the next edit | self-labeling, high meaning-per-token, explicit decision points |
| **Act** | running code that touches the world | effects-as-services, action/verification primitives, reversibility |

## 2. Generation: low choice-entropy by design

An LLM produces variance when it has many valid options. Quasi removes options:

- **One canonical form per concept.** There is exactly one way to write a
  function, a struct, a test, a contract. No trailing-semicolon choice, no
  brace-style choice, no `let mut` vs inferred choice at the declaration site.
  The model commits to one shape and the compiler accepts it.
- **Regular declaration grammar.** Every top-level item opens with
  `keyword name`; core items follow `keyword name : type ...` — `fn`,
  `struct`, `enum`, `trait`, `type`, `const`, `service`, `test`. Supporting
  forms (`impl`, `layer`, `use`, string-named `test`) attach to that header
  via the fixed clause order in → 10-pseudocode.md §2 rather than replacing
  it. Once the model learns the header + slot pattern, every new item is
  predictable.
- **Shallow nesting, flat sequences.** Prefer a flat sequence of labeled steps
  over a deep tree. Models track flat structure with less context load; deep
  nesting is where agent code drifts.
- **Explicit at decision points, inferred for mechanics.** Types, effects
  (`needs`/`fails`), ownership (`mut`/`move`), and contracts are written because
  they are *decisions*. Loop counters, intermediate bindings, and obvious
  returns are inferred. The model spends tokens where it matters.
- **No clever syntax.** No operator-precedence puzzles, no dangling-else, no
  infix soup. Where an operator could be ambiguous, Quasi prefers a named form
  (`x.add(y)` over `x + y` when the intent matters). See → 11 for the
  "named-operators" idea.

**Metric:** *form-consistency* — the fraction of generated items that match the
canonical form. Scored mechanically by the syntax-eval harness
(`harness/protocol.md` §3/§5, runner `harness/run.sh`, canonical task list in
`harness/tasks.tsv`), per → 05-agent-workflow.md §5: form-consistency ≥ 90% →
**accept** the form as canonical; < 90% → **warn-normalize** (formatter defaults
+ lint warnings); a ≥ 10% relative worsening in turns-to-done or any blocking
gate failure → **reject**. Decisions are recorded per iteration in
`harness/results/`, never absorbed by feel.

## 3. Reasoning: the code is the model's next context

When an agent reads Quasi back (to edit, review, or plan the next step), the
code should *do reasoning work* — carry intent, not just data:

- **Keywords name reasoning operations**, not just data kinds. `observe`,
  `intend`, `plan`, `act`, `verify`, `reflect` mirror the agent-reasoning
  literature — ReAct (Yao et al., 2022) and plan-and-execute (grounding in
  → 14-human-vs-ai-coding.md §2/§5) — verbs the model already uses in its own
  chain of thought. Code written in them reads like the model's own plan, so
  reading it back reinforces rather than interrupts the reasoning loop. **The
  vocabulary choice itself is an eval hypothesis**: the harness measures
  whether loop-shaped code reduces turns-to-done vs plain functions (→ 05 §5);
  if it doesn't, the keywords degrade to optional labels.
- **Self-labeling blocks.** Any block may carry a label: `act fetch_data { ... }`.
  Labels anchor reasoning ("the `fetch_data` step") and give tooling stable
  handles. Labels are optional but encouraged; they turn documentation into
  structure (→ 11 "labels-as-structure").
- **High meaning per token.** `fails { Timeout, NotFound }` says more per token
  than a comment. Quasi prefers a dense, typed signature over prose.
- **Intent is stored, not just implied.** The `intend { ... }` block (→ 11
  "intent layer") carries the goal, rationale, rejects, and anchor next to the
  code, so the model never has to reconstruct *why* from behavior alone. The
  same keyword is the cognitive loop's 'intend' step (→ §4 below) — one
  keyword, two roles.

## 4. Acting: the language is a loop the agent runs

An agent doesn't just write — it perceives, decides, acts, checks, adapts.
Quasi makes that loop first-class so agent code *is* the loop:

```
observe  →  intend  →  plan  →  act  →  verify  →  reflect  → (loop)
```

- **`observe`** — pure perception: read state/services with no side effects.
- **`intend`** — declare the goal (natural-language intent + optional formal anchor).
- **`plan`** — decompose the goal into subgoals/steps.
- **`act`** — produce effects: call services, mutate, emit.
- **`verify`** — check: assertions, contracts, budgets, tests.
- **`reflect`** — evaluate the result and choose the next action (adapt/retry).

These are **optional scaffolds**, not mandatory: a function may use all six, a
few, or none (a plain function is still valid). They give the agent a cognitive
skeleton it can lean on. Full syntax in → 10-pseudocode.md §11. The canonical
harness tasks (`harness/tasks.tsv`, `harness/protocol.md` §1) are built to
exercise the loop: T3 paginate-list drives `intend` + contracts, T4
race-two-requests drives `act`/`verify` with budgets, T6 fix-property-test
drives `verify`-then-`reflect`, T8 read-under-spec reviews the `intend` layer.

**When to use (or skip) the scaffolds** — decision criteria, not vibes:

- **Skip entirely** for small, single-responsibility functions (~≤ 20 lines,
  ≤ 1 service, nothing a human reviews as behavior change): a plain function
  is valid Quasi.
- **Use the loop** for multi-step or state-changing behavior, ≥ 2 services, or
  any change a human will review as behavior: at minimum `intend` + `verify` —
  the `intend` block doubles as the intent layer (→ 11 §1), so the loop's
  intention step and the stored why are one artifact.
- **Optional lint/checker rules** (on by default at `contracted`+, advisory at
  `quick`): *agent-shaped fn (≥ 2 steps or ≥ 2 services) without a `verify`
  block* → warn; *`intend` without an anchor at tier 3+* → warn; *`act` block
  calling a service absent from `needs`* → error. `quasi lint --cognitive`
  runs them; codes in QUASI6### (→ 05 §4.1).

## 5. Acting safely: reversibility and recovery

Agents act in the world and must recover. Quasi makes recovery first-class:

- **`@idempotent`** — the action may be repeated safely (retry-friendly).
- **`@reversible`** — the action can be undone; the compiler/checker can demand
  a compensation path.
- **`on_fail { ... }`** — explicit compensation/rollback when an `act` block fails.
- **Budgets** (`@budget`) — time, memory, allocations, IO, tasks, wall-clock,
  and cost as checkable or measured upper-bound limits, so an agent knows the
  cost envelope before it acts (→ 11 "resource budgets", → 04-verification-system.md).

**Grounding status: hypothesis.** `@idempotent`/`@reversible`/`on_fail` are
design inference, not evidence-backed yet: the nearest grounding is the
human–agent collaboration finding (agents better at docs, worse at behavior
change — → 14 §4 #21/#24), which motivates explicit compensation paths but
does not prove them. The eval corpus's recovery tasks (→ 05 §5) are what
would validate them — concretely, harness tasks T4 race-two-requests
(cancellation + budgets) and T6 fix-property-test (shrinking + repair),
with compensation paths scored via the harness's blocking-gate metric
(`harness/protocol.md` §3).

## 6. What we deliberately give up (vs a human-readable language)

Being AI-native means accepting trade-offs a human-first language would avoid.
Each row carries its cost estimate and the eval metric that would expose it
(harness: → 05 §5) — the costs are part of the deal, not afterthoughts:

| Gave up | Bought | Cost estimate / eval metric |
|---|---|---|
| Brevity-for-elegance | Predictability — one form, fewer generation errors | Form-consistency ≥ 90% target (the harness accept threshold, `harness/protocol.md` §5); measure: non-canonical forms per task |
| Implicit inference everywhere | Explicit decision points the model controls | +10–25% tokens per edit vs a terse baseline; metric: token spend per successful edit |
| Free-form style | Canonical shapes that tooling can rely on | Formatter/CI cost only — no runtime cost |
| Comments as primary docs | Structure-as-docs (labels, signatures, `intend` blocks) | Docs-gate pass rate (living examples, → 11 §7) |
| Operator cleverness | Named, unambiguous forms | Named-op form-consistency (→ 11 §11); eval keeps-or-rejects the policy |
| **Token frugality** — verbose names, named binding for 3+ params, redundant types | **Self-describing, greppable, low-choice-entropy code** | Estimate +10–25% tokens per edit — the agent's actual currency; budgeted per eval task (→ 05 §5 token-spend metric). "Meaning-per-token beats brevity" is a hypothesis measured there, not asserted (→ 14 §3) |
| **Instant verification at depth** | **Checked proofs (tier 5) + model-checked services (tier 4)** | Proof-*authoring* latency is a different clock than check latency: first-time deep proofs cost minutes-to-hours per package (an agent answering 20+ goals). Amortized by the obligation cache + async proof track (thesis, → 00); metric: goals/hour, first-proof wall-clock, proposal-acceptance rate (→ 11 §10) |
| **Familiar terse onboarding** | **Consistency across agents and contributors** | Human learnability: onboarding = read `SKILL.md` (agent API manual) + `AGENTS.md` (repo policy) + the 16 one-screen `guides/` cards (served offline by `quasi guide <topic>`), not memorize syntax; estimate: one guide read to first pass; metric: time-to-first-passing-check (human and fresh agent) |

Human readability still matters for *review* (→ 05 §6 human review surface), but
it is served by **structure** (labels, signatures, contracts), not by pretty syntax.

## 7. Cross-file & session-level consistency

→ 14 §2: AI struggles to hold global architectural consistency — yet every
mapped move so far is *local* (labels, signatures). Three mechanisms make
consistency a workspace- and session-level property, not a hope:

- **Workspace-level consistency checks.** `quasi check --workspace` runs the
  per-file dialects *plus* cross-file rules: one naming convention per concept
  across the workspace, consistent service usage (a service used in ≥ 2 files
  resolves to the same double family in tests), contract-style consistency
  (public items carry `intend` + anchor at their dialect's tier), no duplicate
  or conflicting `@newtype` shapes. Workspace verdicts are store entries like
  any other; `quasi map --workspace` outlines the whole workspace.
  Cross-file drift is a lint family (QUASI6###/7###, → 05 §4.1).
- **Session memory via the store.** The decision log (→ 11 §5) is the
  compiler's record of code and language decisions — what was chosen, why, and
  what was rejected — and using it as the session's external memory is a
  downstream benefit, not an agent-orchestration feature: a compacted or fresh
  session replays intents, decisions, and *attempts* (`quasi log --since`,
  `quasi show --decisions`) instead of re-inferring them from behavior — the
  direct answer to "no persistent memory across calls" (→ 14 §2). The store is
  shared and content-addressed, so agent B continues agent A's decisions without
  chat history. (Scope note: the store records *code/language* decisions; deciding
  *what to do* is the harness's job — → 00 "Scope: Quasi is a compiler, not a
  platform.")
- **Human–agent handoff artifact.** 05 §6's review packet is the human-facing
  surface; the handoff artifact is its machine-readable complement — what one
  actor leaves the next:

  ```
  handoff {
    session:    session-42 → session-43
    intends:    [paginate, handle_request]     // intend blocks added/changed
    decisions:  [dec-8f3a…]                    // what was decided + why
    attempts:   [att-31c7…]                    // what was tried + rejected
    debt:       { score: 34%, trend: -7 }      // debt state (→ 11 §8)
    open_goals: [ob-77b2…]                     // unresolved obligations
    next:       "close std.http.Router contracts — cheapest rung, ~3 obligations"
  }
  ```

  Produced by `quasi review --handoff` (JSON + markdown), stored in the store,
  never in chat. This operationalizes the AIware collaboration finding (→ 14
  §4 #24): agents are better at docs than behavior change, so the artifact
  externalizes the docs/decision side and keeps behavior changes reviewable.

## 8. Where this shows up — KB notes and phase-0 deliverables

**KB notes** (design space):

- → 03-language-design.md — the fused type/effect/ownership system, expressed
  with AI-native syntax rules.
- → 10-pseudocode.md — the entire language written in this style (the concrete
  realization of everything above).
- → 11-new-ideas.md — the bolder AI-native ideas (cognitive loop, intent layer,
  fleet verification, contract-derived versioning).
- → 05-agent-workflow.md — the eval harness that *measures* whether these syntax
  choices actually help agents (form-consistency, turns-to-done).
- → 14-human-vs-ai-coding.md — the evidence base these choices are graded
  against (evidence tiers in its §5).
- → 12-glossary.md — every term used here, defined.

**Phase-0 agent-facing deliverables** (realized artifacts, in this repo):

| Artifact | What it realizes from this note |
|---|---|
| `SKILL.md` | the agent API manual — canonical declaration shape (SKILL.md §2 = §2), write/not-write table (SKILL.md §1 = one-form policy), proof loop (SKILL.md §6 = §5's acting-safely ladder), guide-card index (SKILL.md §9) |
| `AGENTS.md` | repo policy for agents: harness-vs-Quasi division of labor (AGENTS.md §1 = this note's §7 scope rule), evals-not-opinions syntax governance (AGENTS.md §2 = §2's metric), docs-as-data (AGENTS.md §3) |
| `guides/01–15` + `guides/16-signature-files.md` | the one-screen onboarding cards (§6's "familiar terse onboarding" trade-off paid down) + the generated signature-file format spec (docs-as-data) |
| `harness/protocol.md` + `tasks.tsv` + `run.sh` + `results/` | the syntax-eval protocol that *grades* every choice above: canonical 8-task list, mechanical reject/warn-normalize/accept thresholds (§2's metric), recorded iterations |
| `corpus/layer-s/` + `MANIFEST.md` | the Layer-S contract corpus feeding `verify`/proof tasks (§4's verify step; D6 auto-discharge gate) |
| `examples/{cli-service,paginate,raced-replicas}/` | reference apps showing the loop in real shapes — §4's six steps at three scales |
| `spikes/reproof/` | the incremental-reproof spike validating §6's "instant verification at depth" claim (< 1 s re-prove gate) |
| `fixtures/` (+ `generate.sh`) | the dogfood monorepo the "< 1 s check+test" gates run against — §2's low-entropy forms at workspace scale |

Boundary rule shared by all of them (→ 00 "Scope: Quasi is a compiler, not a
platform"; `AGENTS.md` §1): Quasi serves *generate/reason/act*; the harness
owns orchestration, decisions, and autonomy.
