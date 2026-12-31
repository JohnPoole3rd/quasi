# Quasi: Human vs AI Code-Writing & Thought Patterns

> Research note grounding → 13-ai-native-design.md. Findings here drive the
> design moves in → 03-language-design.md and → 10-pseudocode.md. Terms in
> → 12-glossary.md.

**Why this note exists:** Quasi is optimized for AI, not humans (→ 13). That
only works if we know *how* AI actually writes and thinks differently from
humans. This note collects the empirical and architectural evidence, then maps
each difference to a concrete Quasi design move.

---

## 1. How humans write and think code

> Evidence grade: these are cognitive commonplaces and design-doc claims
> (→ §5 evidence tiers), not empirical results — they frame the design space;
> the shipped syntax-eval harness (`harness/protocol.md`, → 05 §5) is what
> tests the conclusions drawn from them: every claim is adjudicated
> reject / warn-normalize / accept by mechanical thresholds (§4.1).

Human code-writing is shaped by the limits and strengths of human cognition:

- **Read far more than they write.** Humans compress syntax because *working
  memory is small* — they rely on familiarity, chunking, and pattern recognition
  built from experience. (Overt DESIGN.md states this as the central inversion:
  "Current languages compress because human working memory is small.")
- **Iterate toward understanding.** Humans refactor as comprehension deepens;
  they write "clever" code when tired or when showing off, and boilerplate when
  bored.
- **Think in narrative.** Humans use comments, naming, and layout as a story;
  they value elegance, idioms, and "pythonic"/"rustacean" style.
- **Debug by hypothesis.** Humans form a mental model, step through, and test
  guesses — but the mental model is lossy and implicit.
- **Prefer implicit convenience.** Humans tolerate (even like) inference, sugar,
  and hidden dispatch because they can hold the convention in their head.

## 2. How AI writes and thinks code

AI code-writing is shaped by transformer architecture and training, not by
working memory:

- **Large context, weak causal tracking.** LLMs have big context windows but
  track *causality across calls* poorly (Overt — design-doc claim, not a
  study; echoed in practice by causal-trace diagnostics, → 11 §12). They excel
  at local pattern completion and struggle to hold global architectural
  consistency without explicit structure.
- **Generation is next-token prediction.** AI produces variance when given many
  valid options; it is most consistent when choices are constrained and
  canonical.
- **No persistent memory across calls.** Without external structure, an agent
  forgets past edits and *reintroduces previously resolved errors* (CodeMEM,
  ACL 2026). Memory must be externalized.
- **Attention is a budget that degrades.** "Lost in the middle": relevant facts
  in distant parts of a large codebase are missed; compaction/summaries are all
  lossy (Sourcegraph; Leimer 2026). Nominal context length ≠ *usable* context
  capacity (arxiv 2602.16069).
- **AI code is structurally compressed and templated.** Empirically (CQBench,
  arxiv 2609.12708): AI functions are ~half the lines, half the cyclomatic
  complexity, and a third-to-half the Halstead volume of human functions; AI
  code clusters as repetitive boilerplate, human code as mature-codebase issues.
- **AI writes bigger, more additive changes.** GitHub-scale study: AI-assisted
  commits are ~3x the median LOC of human commits; very large commits (500+
  LOC) are twice as frequent; agents use additive/modifying verbs far more
  ("creat*" 42.8% vs 17.7%), humans use restructuring verbs ("introduc*",
  "merg*") more.
- **AI controls-and-is-controlled.** Professionals don't "vibe code"; they
  *control* agents through planning and supervision — plan before implementing,
  validate every output (arxiv 2512.14012). Agents suit well-described,
  straightforward tasks; they underperform on open-ended behavior-changing work.
- **Reasoning = decomposition + planning.** Two distinct operations (Manning,
  AI Agents in Action): *decomposition* (break into subproblems) and *planning*
  (choose sequence, dependencies, approach). Best practice externalizes both
  (chain-of-thought, plan-and-execute, ReAct).

## 3. The inversion (the core synthesis)

> **Humans optimize for small working memory; AI optimizes for large context but
> weak causal tracking. Quasi inverts human-first defaults accordingly.**

| Human-optimized default | Quasi (AI-optimized) | Why |
|---|---|---|
| Short, terse names | Verbose, self-documenting names | AI can't hold abbreviations; meaning-per-token beats brevity |
| Implicit effects (exceptions, ambient state) | Effects declared in every signature | AI must see side effects to reason causally |
| Types inferred and hidden | Types restated at use-sites; **redundancy is a feature** | Redundant types are self-checking redundancy for the model |
| Positional arguments | **Named binding by default** — required for 3+ params, positional allowed for ≤ 2 | Positional-swap is a *common* LLM failure mode (hypothesis-grade; note: ilo — a cited agent-first language — keeps positional args everywhere; Quasi deliberately departs with the ≤ 2 positional rule) |
| Stack traces (what called what) | **Causal traces** (what derived what) | AI reasons about derivation, not call stacks |
| Errors point to a location | Errors explain **expected vs actual + why** | AI needs the mismatch, not just the coordinate |
| Conventions, idioms, style | **One canonical form, formatter-enforced** | Removes choice-entropy; AI drifts without enforcement |
| Clever/minimal syntax | Regular, explicit, compresses linearly with complexity | AI reasons better about verbose-but-regular than terse-but-irregular |
| OO data/behavior bundling | Explicit data + transformations (methods optional) | Nouns-with-methods is a human mental-model crutch |
| Invisible unwinding exceptions | Result types in the main path | AI overuses broad try/catch; results force handling |
| Zero values / implicit nil | Explicit absence (Option/Result) | Implicit nil is a surprise AI must remember to check |
| Hidden dispatch (duck typing, auto-convert) | Explicit, declared dispatch | AI can't infer coincidence-based satisfaction |

The inversion table is a design-doc synthesis (Overt DESIGN.md), not an
empirical result; each row's "why" is a hypothesis the shipped harness
measures and adjudicates reject / warn-normalize / accept (§4.1;
`harness/protocol.md` §5), and where a cited source disagrees (e.g. ilo's
positional args), Quasi states the deliberate departure rather than averaging
the two.

**Keep anyway** (not human-only crutches — Overt): structured/block control flow
(parseable CFG), static typing (self-check redundancy), indentation/visible
structure (training-corpus priors), ordinary variable names.

## 4. Design implications for Quasi

Each finding maps to a concrete move. Cross-links show where it lands.

| # | Research finding | Quasi design move | Lands in |
|---|---|---|---|
| 1 | Weak causal tracking across calls | Types + effects restated at use-sites; redundancy is a feature | → 03, → 13 |
| 2 | Off-by-one/swap is a top LLM failure | Named binding by default (required for 3+ params); positional allowed for ≤ 2 args | → 03, → 10 |
| 3 | AI code is templated/compressed | Canonical forms + formatter-enforced; explicit types cut drift | → 13 |
| 4 | AI writes larger, additive changes | Shallow nesting, flat labeled sequences, diff-stable constructs | → 13, → 10 |
| 5 | Humans control, AI generates; plan first | Cognitive-loop primitives `intend/plan/act/verify/reflect` | → 13, → 10 |
| 6 | Context window is the bottleneck | Self-contained units; critical info at declaration head; labels as anchors | → 13, → 06 |
| 7 | AI forgets / reintroduces errors | Store-as-memory: decision log + externalized context | → 11, → 06 |
| 8 | Batch errors beat retry loops | Report **all** verification errors at once, each with a hint | → 05 |
| 9 | Causal > stack tracing | Diagnostics explain expected-vs-actual + derivation chain | → 05 |
| 10 | Effect clarity needed | `needs`/`fails` on every signature | → 03 |
| 11 | AI overuses try/catch | `fails { }` + `?`/`??`/`catch`; no invisible unwinding | → 03 |
| 12 | No access by default | Effects = capabilities granted explicitly (least privilege) | → 03 |
| 13 | Built-in budgets help review | `@budget` first-class (time/memory/allocs/IO/tasks/wall-clock/cost) | → 03, → 11 |
| 14 | Reviewable before it runs | Totality + bounded loops + no `eval`; checker computes a plan | → 04 |
| 15 | Expressive abstractions guide models | Pattern matching + ADTs with exhaustiveness; domain concepts | → 03 |
| 16 | Familiar syntax → writes from a short guide | C-family surface, ML-family semantics | → 03, → 13 |
| 17 | No "two languages" problem | Code understandable from plain text; explicit qualification; no index/LSP required to read | → 13 |
| 18 | DSLs ship deterministic validators | Compiler *is* the validator: generate → check → repair loop | → 05, → 06 |
| 19 | Spec quality > syntax cleverness | Examples + spec are first-class; living examples | → 11 |
| 20 | Agents document with generic verbs | Require intent + rationale in `intend { goal / rationale / rejects / anchor }`, not just change verbs | → 11 |
| 21 | Reversibility & recovery for agent actions *(hypothesis — grounded by #24, not by recovery studies)* | `@idempotent`/`@reversible`/`on_fail` compensation paths + `@budget` envelopes | → 13 §5, → 11 §4 |
| 22 | Untrusted-input handling *(hypothesis — no security/injection finding in the evidence base)* | Taint/provenance types: `Tainted<T>` → `Pure<T>` via contract-carrying validators | → 11 §3, → 03 |
| 23 | Name vocabulary guides invariants *(partially #15; the specific prefixes are opinion)* | `@newtype` prefix set (`Non*`/`Port`/`Email`…); eval hypothesis, probe in corpus | → 11 §9 |
| 24 | Agents better at docs, worse at behavior change (AIware) | Handoff artifact: externalize intends/decisions/attempts/debt for the next actor; workspace consistency checks | → 13 §7, → 05 §6 |

### 4.1 How a finding becomes a decision (harness sync)

The Phase 0 harness (`harness/protocol.md` — SSOT for mechanics; policy
surface → 05 §5) is the instrument that adjudicates the hypothesis-grade
claims above. Every candidate syntax form is evaluated against the canonical
8-task list (`harness/tasks.tsv` T1–T8: scaffold CLI · service+test ·
paginate · race two requests · prove contract · fix property test · migrate
package · read-under-spec) and decided **mechanically, never by taste** —
`harness/run.sh` computes decisions from integer thresholds
(`harness/protocol.md` §5):

- **reject** — turns-to-done worsened ≥ 10% relative (`cand·10 ≥ base·11`),
  or ≥ 1 blocking acceptance gate failed (failed-verify, per verdict kind):
  the form hurts agent performance; rework it.
- **warn-normalize** — not rejected, but form-consistency < 90%: verdicts are
  unaffected yet the form is used inconsistently → ship it; formatter
  defaults + lint warnings normalize the weak spots.
- **accept** — not rejected and form-consistency ≥ 90%: metrics neutral or
  better → ship as canonical.

Per-task decisions aggregate into the iteration decision: **REJECT** at ≥ 2
task rejects (or the same slug rejected across ≥ 3 recorded runs),
**WARN-NORMALIZE** at exactly 1 reject or ≥ 1 warn-normalize, **ACCEPT** only
when all 8 tasks accept. Phase 0 has recorded **4 iterations covering all
three kinds** (`harness/results/INDEX.md`; → 18 §12a): named-binding →
ACCEPT · intend-blocks → WARN-NORMALIZE · contract-delta → ACCEPT ·
dialect-escalation → REJECT — the findings in §1–§3 are testable claims, not
just plausible ones. Phase 0 runs in dry-run mode (recorded eval inputs
against the docs/18 canonical forms); the runner is unchanged when real
`quasi` telemetry lands.

## 5. Empirical evidence base

Sources consulted (2024–2026), tagged by evidence tier: **`[study]`** =
archived empirical work · **`[design-doc]`** = opinion/design artifact (DESIGN.md,
practice guides, blog posts) · **`[anecdote]`** = practitioner report without
systematic evidence. Claims resting on a lower tier are treated as hypotheses
in the design notes (cost rows → 13 §6; harness adjudication → §4.1,
`harness/protocol.md` §5).

- **`[study]` CQBench** (arxiv 2609.12708) — human vs AI code quality gap; AI
  code structurally compressed + templated; defect profiles differ in kind.
- **`[study]` GitHub agentic-adoption study** (ACM TOSEM 2026) — AI commits ~3x
  LOC; larger, more additive.
- **`[study]` Refactoring-PR study** (arxiv 2612.17282) — agents document more,
  with generic verbs; humans restructure more.
- **`[study]` Human–agent PR collaboration** (ACM AIware 2026) — agent PRs merge
  faster but lower merge rate; better at docs, worse at behavior change.
  Grounds → 13 §7 (handoff artifact) and → 14 §4 #21/#24.
- **`[study]` "Professional Developers Don't Vibe, They Control"** (arxiv
  2512.14012) — plan-before-implement, validate-all-output.
- **`[study]` Context-limit studies** — LongCodeBench (1M window); arxiv
  2602.16069 (usable ≠ nominal context); CodeMEM (ACL 2026, AST-guided
  memory, forgetting).
- **`[design-doc]` Context-drift practice** — Sourcegraph "toward infinite
  context"; Leimer 2026 (context drift).
- **`[design-doc]` Agent-first language design** — Overt DESIGN.md (the
  inversion table); ilo (prefix notation, positional args, batched errors);
  Zena (expressive abstractions guide models); Kamran Zafar "AI-first
  languages" (7 principles); Leonardo Gavaudan (explicit syntax,
  greppability, effect clarity, result types); Microsoft "AI coding agents &
  DSLs"; Martin Fowler "DSLs enable reliable LLMs"; OpenAI "harness
  engineering" (capability = legible + enforceable for the agent).
  *Deliberate departure noted:* ilo uses positional args; Quasi requires named
  binding for 3+ params but allows positional for ≤ 2 (→ §3).
- **`[design-doc]` Agent reasoning/planning** — Manning "AI Agents in Action"
  ch.5 (decomposition vs planning, CoT, ReAct, plan-and-execute); Google Cloud
  agentic patterns (hierarchical decomposition, ReAct); Snowflake
  agent-planning patterns. This is the grounding for the cognitive-loop
  vocabulary in → 13 §3–4 (the keywords themselves remain an eval hypothesis,
  → 05 §5).

**Reconciliation rule:** where cited sources disagree, Quasi states the
departure rather than averaging them — e.g. ilo's positional args vs named
binding; CQBench's compressed-AI-code finding vs Quasi's verbose-but-regular
preference (both kept: AI code *is* compressed — Quasi makes the compression
canonical instead of accidental, → §3).

## 6. See also

- → 13-ai-native-design.md — the stance this research grounds (cross-file /
  session consistency, incl. the handoff artifact, in its §7).
- → 03-language-design.md — where the implications become syntax/types.
- → 10-pseudocode.md — the concrete realization.
- → 11-new-ideas.md — the bolder moves (store-as-memory, intent layer, budgets).
- → 05-agent-workflow.md — the eval-harness policy surface (§5) that measures
  whether these choices help.
- `harness/protocol.md` — the shipped harness protocol: canonical 8-task
  list, mechanical reject / warn-normalize / accept decisions (§4.1).
- → 12-glossary.md — terms defined.
