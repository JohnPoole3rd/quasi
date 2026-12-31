# Quasi: New Ideas — Beyond Blood & Rattle

> Note 11 of the Quasi knowledge base. The ideas here are the **delta**: where
> Quasi goes further than a straight fusion of Blood (speed) and Rattle (proofs).
> Shapes land in → 03-language-design.md; concrete syntax in → 10-pseudocode.md;
> the stance these serve in → 13-ai-native-design.md; the phase-1 landing map
> (post–phase-0 sync) in → 47-preview-phase1.md — table at the end.

## What "beyond Blood & Rattle" means here

The inheritance map in → 00-overview.md covers what Quasi takes from the two
source languages as-is. This note covers only the delta — features where both
sources stop short and Quasi pushes further. Every idea here is graded against
three criteria:

1. **Sub-one-second loop** (→ 00-overview.md): the feature must not slow the
   edit–check–prove loop at any verification depth.
2. **AI-first authorship** (→ 13-ai-native-design.md): the feature must serve
   generate / reason / act, not human scanning.
3. **Machine-readable by default** (→ 05-agent-workflow.md): every verdict,
   gap, and decision is queryable with `--json`; prose is never the only output.

These are bold options, not settled syntax: every construct below is an
hypothesis tested in the agent-eval harness (→ 05-agent-workflow.md §5) before
it becomes canonical.

---

## 1. Intent layer — `intend { goal / rationale / rejects / anchor }`

**What.** A first-class block immediately after the declaration header carrying
the *why*: natural-language goal, rationale, what was rejected, and a formal
anchor tying intent to the contract. Code says *what*, contracts say *what must
hold*, intent says *why this shape*.

**Why beyond.** Blood and Rattle have doc comments and contracts, but intent is
prose or absent. Contracts capture the what, never the why — and agents
document with generic verbs ("add", "update", "fix") without rationale (→
14-human-vs-ai-coding.md §4 #20). Quasi makes the why a machine-stored,
diffable, drift-checkable artifact.

**How.**

```quasi
pub fn paginate(rows: Vec<Row>, per_page: u8) -> Vec<Vec<Row>>
    intend {
        goal:      "split rows into page-sized chunks; last page may be short"
        rationale: "callers cache pages — fixed-size chunks avoid recomputation"
        rejects:   "flattening to Vec<Row> — loses page boundaries"
        anchor:    { result.len() > 0 when rows.len() > 0 }
    }
    requires { per_page > 0 }
    ensures  { ... }
{ ... }
```

Four slots, fixed order (low choice-entropy, → 13-ai-native-design.md §2):

- `goal` — free NL text; the sentence an agent reads back to remember the point.
- `rationale` — *why this shape*. Lint `QUASI2110`: a rationale must be a full
  sentence, not a bare change verb ("add"/"update"/"fix" alone fails); the
  check is mechanical because the store records whether a rationale was
  supplied at every contract-delta event (→ 03-language-design.md §5).
- `rejects` — considered-and-rejected alternatives; raw material for the
  decision log (→ 11 §5 below).
- `anchor` — a proposition in the spec language (→ 04-verification-system.md
  §3a, layer S). The checker proves `contract ⇒ anchor` at tier 3+, and
  `quasi check --intent-drift` flags: contract changed but anchor didn't
  (drift), anchor unsatisfiable given the contract (contradiction), or a
  public item with a contract but no intent (silent intent).

`intend` blocks are stored as decisions (→ 11 §5), so a compacted agent
session re-reads the why from the store instead of re-inferring it from
behavior. The same keyword `intend` is the cognitive loop's intention step
(→ 13-ai-native-design.md §4): one keyword, two roles — the block *is* the
loop step made concrete.

**Links.** → 13-ai-native-design.md (§3), → 04-verification-system.md (§3a),
→ 14-human-vs-ai-coding.md (§4 #20), → 05-agent-workflow.md (§4),
→ 10-pseudocode.md.

## 2. Contract-derived versioning

**What.** Package semver is *computed* from contract diffs, not chosen by the
author. Weakening a contract is automatically a breaking change; the version
number is a derived fact, like a test verdict.

**Why beyond.** Both sources version packages (→ 07-stdlib-ecosystem.md §3)
and both flag contract weakening as a review event (→ 03-language-design.md
§5, → 04-verification-system.md §3c) — but neither propagates the delta into a
version number. Quasi: the contract diff *is* the changelog. `quasi pkg
version` derives the number for a `pkg publish` candidate (publish lifecycle:
→ 07-stdlib-ecosystem.md §3); a manifest that disagrees with the derivation
fails CI. (The `std.semver` package in → 07-stdlib-ecosystem.md §2 becomes the
representation, not the decision-maker.)

**How.** Derivation rules over the `requires`/`ensures`/axiom diff between two
published versions:

| Contract delta | Bump | Reason |
|---|---|---|
| `requires` weakened (caller owes more) | MAJOR | callers may break |
| `ensures` weakened (promises less) | MAJOR | dependents may break |
| `requires` strengthened / `ensures` strengthened | MINOR | more permissive, still compatible |
| axiom added | MAJOR | trust surface changed; downstream proofs inherit it |
| new public item, no delta on existing | MINOR | additive |
| no contract delta (refactor only) | PATCH | behavior contract unchanged |

Mechanism: the store already diffs contracts for `--contract-delta` (→
05-agent-workflow.md §4); `quasi pkg version --from 1.2.0 --to HEAD` reads
those diffs, applies the table, and emits the semver plus `api-diff.txt` and
`UPGRADE.md` notes (→ 07-stdlib-ecosystem.md §3 migration tooling).
Downstream, `pkg why X` answers "dep bumped MAJOR — here is the contract delta
that caused it." CI gate: `quasi check --version-impact` fails when the
manifest version disagrees with the derived one. Opinionated call: **axiom
additions are MAJOR, not MINOR** — an unregistered assumption is a breaking
change for every proof stacked on top (→ 04-verification-system.md tier 5).

**Links.** → 07-stdlib-ecosystem.md (§3), → 04-verification-system.md (§3c),
→ 06-compiler-architecture.md (§2 store), → 05-agent-workflow.md (§6 review).

## 3. Taint / provenance types

**What.** Data carries provenance labels — `Tainted<T>` vs `Pure<T>` — and the
checker enforces flow rules: untrusted input is born tainted and must cross an
explicit validation boundary (a contract-carrying validator) before it reaches
a sink. Security-by-construction for agent code handling untrusted input.

**Why beyond.** Blood has capabilities (`needs`/`fails`) but no data-provenance
level; Rattle has linear types and contracts but says nothing about *where data
came from*. Agent-written code is the top injection risk surface (prompt
injection, SQL/shell sinks); Quasi makes provenance a type-level fact, not a
convention. Std already ships the pieces (`std.Redacted`, `std.SecureMap`, →
07-stdlib-ecosystem.md §1); this makes them the default shape.

**How.**

```quasi
// sources are untrusted: std.sys.Fs.read, std.http bodies, std.sys.Env, std.sys.Process.stdout
fn handle(req: HttpRequest) -> HttpResponse
    needs { std.sys.Fs, std.http.Server }
{
    let name = sanitize(req.query("name"))?   // Tainted<str> → Pure<str>
    std.sql.query("SELECT * FROM users WHERE name = $1", name)  // sink: Pure only
}

fn sanitize(input: Tainted<str>) -> Pure<str>
    requires { input.len() <= 4096 }
    ensures  { result.is_printable_ascii && !result.contains('<') }
```

Flow rules the checker enforces:

1. **Sources are born `Tainted`** — every service that reads untrusted input.
2. **Sinks require `Pure`** — SQL, shell, HTML, redirects, eval-like APIs.
3. **Crossing is a contract.** A validator upgrades `Tainted<T>` → `Pure<T>`
   only by supplying `requires`/`ensures` (tier-3 minimum; simple predicates
   auto-discharge, → 04-verification-system.md §3b). The upgrade is a proof,
   not a cast.
4. **Labels compose** — `Tainted<Vec<Row>>` flows elementwise; a container of
   pure items is pure.

Two enforcement modes by dialect (→ 03-language-design.md §9): `quick` uses
runtime newtype wrappers (one tag byte); `contracted`+ uses proof-time flow
(ghost labels, zero runtime bytes — the Rattle ghost-field machinery, →
04-verification-system.md tier 5). A leak diagnostic is a causal trace (→ 11
§12): "tainted `input` reached sink `sql.query` via `let x = input`; leak
path: …".

**Grounding status: hypothesis.** No security/injection finding exists in the
evidence base (→ 14-human-vs-ai-coding.md §4 #22); the taint probe in the
eval corpus (→ 05-agent-workflow.md §5) is what would validate it.

**Links.** → 03-language-design.md (§2, §3), → 07-stdlib-ecosystem.md (§1),
→ 04-verification-system.md (tier 3/5), → 13-ai-native-design.md (§4 act).

## 4. Resource budgets as first-class — `@budget`

**What.** Cost is a third contract axis beside `requires`/`ensures`: every
function declares budgets for time, memory, allocations, IO, tasks,
wall-clock, and money — either **checkable** (statically estimated) or
**measured** (instrumented run) — with every verdict cached in the store.
Canonical form: `@budget(key: value, …)`; every key is an upper bound.

**Why beyond.** Blood has `@budget(allocs: 0)` in test wrappers (→
05-agent-workflow.md §3) and Rattle has totality — but neither treats cost as
a composable, verified facet of the signature. Today an agent discovers cost
by running; Quasi lets it know the envelope *before* acting (→
13-ai-native-design.md §5) and lets the checker hold the budget like any other
obligation.

**How.** Generalizes the `@budget` seed above into a full cost contract:

```quasi
pub fn build_index(docs: Vec<Doc>) -> Index
    @budget(
        time:       250 ms,    // deterministic sim clock — upper bound
        memory:     64 MB,     // peak live bytes
        allocs:     10_000,    // hard allocation cap
        io:         100,       // calls into IO services
        tasks:      8,         // concurrent task cap (std.tasks.spawn)
        wall_clock: 1 s,       // end-to-end, measured
        cost:       0.01       // money per call (advisory; model/API services)
    )
{ ... }
```

The key set is fixed — `time`, `memory`, `allocs`, `io`, `tasks`,
`wall_clock`, `cost` — and every value is an upper bound; the checker holds
each budget like any other obligation.

- **Two modes per budget.** `check` = static: allocation counting via
  ownership analysis, IO counts via effect analysis — no runtime needed.
  `measure` = instrumented run under deterministic sim services (→
  03-language-design.md §6); the measurement is a store verdict keyed by
  input hash, so re-measurement happens only when the implementation changes
  (→ 06-compiler-architecture.md §2).
- **Composition invariant.** An inner function's budgets must fit inside the
  enclosing function's remaining budget; the checker enforces nesting, so a
  callee cannot quietly demand more than its caller granted.
- **Budgets × totality.** `#[total]` + `@budget` = *bounded* total function —
  terminates and within envelope (→ 04-verification-system.md tier 2).
- **Violation is a causal diagnostic** (→ 11 §12): "the sort step allocates
  n log n temporaries; expected ≤ 10,000, actual ~40,000 at n = 1000" + fix.
- `quasi bench --compare REF` reports budget headroom per function, so speed
  claims stay measurable (→ 06-compiler-architecture.md §7).

**Links.** → 04-verification-system.md, → 05-agent-workflow.md (§3),
→ 06-compiler-architecture.md (§2, §7), → 13-ai-native-design.md (§5),
→ 03-language-design.md.

## 5. Store-as-memory / decision log

**What.** The incremental store holds more than verdicts: it also holds agent
session context and a **decision log** — every contract change, axiom
addition, and intent edit recorded with actor, delta, and rationale.

**Why beyond.** Blood's store caches verdicts; Rattle keeps an axiom register.
Neither stores *why* or *who decided*. LLMs have no persistent memory across
calls and reintroduce previously resolved errors (→ 14-human-vs-ai-coding.md
§4 #7, CodeMEM). Quasi externalizes memory into the compiler's own store: an
agent that forgets re-reads the log instead of re-deriving — or re-breaking —
the decision.

**How.** New verdict kinds in the store (→ 06-compiler-architecture.md §2):

```
decision {
  id:        dec-8f3a…              (content-addressed)
  actor:     agent:session-42 | human:jane
  about:     pub fn paginate        (stable symbol ID)
  delta:     ensures weakened: "result.len() > 0" → "result.len() >= 0"
  rationale: "last page may be empty — callers filter; see intend block"
  verified:  tier-3 recheck passed, 2026-12-29T09:14Z
}
```

- **Auto-recorded.** Contract-delta review events (→ 03-language-design.md
  §5, → 04-verification-system.md §3c) and axiom additions automatically
  produce a decision entry; rationale is pre-filled from the `intend` block
  (→ 11 §1) and confirmed or edited by the agent/human. No decision happens
  without a logged why.
- **Attempt history.** Alongside decisions, the log records *attempts and
  outcomes* — what the agent already tried and rejected — so exploration
  history survives compaction and a fresh session doesn't re-run dead ends:

  ```
  attempt {
    id:      att-31c7…            (content-addressed)
    actor:   agent:session-42
    about:   pub fn paginate
    tried:   "flatten to Vec<Row> — single cached page"
    outcome: rejected
    reason:  "loses page boundaries — see intend block"
  }
  ```

  `quasi log --attempts paginate` replays them; every rejected attempt feeds
  the forgetting counter below — a rejection is exactly what the counter
  warns about re-introducing.
- **Queryable.** `quasi log --since SESSION`, `quasi map --decisions`,
  `quasi show --decisions paginate` — all `--json`. A compacted agent session
  replays the why from the store, losslessly (context compaction is lossy —
  → 14-human-vs-ai-coding.md §2; the log is not).
- **Forgetting counter.** `quasi check` warns when an edit re-introduces a
  previously rejected alternative: "you are reintroducing a decision rejected
  on 2026-12-20: flatten to Vec<Row> — rejected because page boundaries are
  lost."
- Branch-aware (`--store-branch`) so decisions survive rebases; prunable with
  the rest of the cache (→ 05-agent-workflow.md §3).

**Links.** → 06-compiler-architecture.md (§2), → 14-human-vs-ai-coding.md
(§4 #7), → 05-agent-workflow.md (§6), → 03-language-design.md (§5),
→ 13-ai-native-design.md (§3).

## 6. Fleet verification

**What.** Parallel agent workers prove different obligations of the same
package concurrently; the content-addressed store coordinates, so there are no
conflicts to resolve.

*Scope note:* the compiler provides the parallel-**verification** mechanism — the
store acts as a work queue and obligations are leased by hash. Who drives the
fleet, how workers are coordinated, and when to parallelize is the coding
harness's job (→ 00 "Scope: Quasi is a compiler, not a platform"); the language
only guarantees that distributed proof work stays conflict-free and correct.

**Why beyond.** Blood's incremental engine is per-workspace; Rattle's checker
runs per-crate, single-process. Neither distributes *proof work* across
agents. Quasi's obligation pipeline already emits named, content-addressed
obligations (→ 04-verification-system.md §3b) — the natural unit of parallel
work, and the one thing both source languages leave on the table.

**How.**

- `quasi prove --fleet [--workers N]`: the store acts as a work queue. Each
  open obligation is **leased** by hash; N workers (agents or processes) claim
  goals, prove them, and write proof objects back.
- **Conflicts are structural, not managed.** Obligations are content-addressed
  and proofs are values: two workers on the same goal produce the same goal
  ID, and the store dedupes by hash (first-writer-wins; identical proofs merge
  trivially). A lease that times out (worker died) is reclaimed and re-leased.
- **Verification is author-agnostic.** A proof is valid iff it checks against
  the same MIR hash (→ 06-compiler-architecture.md §1/§3) — who wrote it does
  not matter, so an orchestrating agent can spawn arbitrary worker agents
  without trust plumbing.
- **Output.** `quasi prove --goals --by worker` shows the split;
  `quasi prove --fleet-summary --json` gives an orchestrator machine-readable
  state (leased / proved / open / failed), so a fleet can be driven by a
  supervisor agent (→ 05-agent-workflow.md) without human coordination.
- Budgets apply per obligation (→ 11 §4): the fleet's throughput is itself a
  measured budget ("prove the package in < 10 min across 4 workers").

**Links.** → 04-verification-system.md (§3b), → 06-compiler-architecture.md
(§2, §3), → 05-agent-workflow.md, → 08-roadmap.md (later phase).

## 7. Living examples

**What.** Doc comments contain executable examples — fenced `example` blocks
extracted, compiled, and run in CI. Docs-as-data cannot drift because the docs
*are* data: the same source of truth feeds the compiler and the rendered docs.

**Why beyond.** Both sources have doc comments, and Blood generates +
CI-checks signature files (→ 05-agent-workflow.md §7, → 07-stdlib-ecosystem.md
§1). Quasi goes one level deeper: every example is a test with expected
output, generated from the doc comment itself, with the verdict cached like
any other (→ 06-compiler-architecture.md §2). An example that compiles but
does not run is not an example.

**How.**

```quasi
/// Split rows into page-sized chunks.
///
/// ```example
/// let rows = vec![1, 2, 3, 4, 5]
/// assert paginate(rows, 2) == vec![vec![1, 2], vec![3, 4], vec![5]]
/// ```
pub fn paginate(rows: Vec<Row>, per_page: u8) -> Vec<Vec<Row>> { ... }
```

- `quasi test --examples` extracts every fenced block, wraps it in a
  generated test (seeded, replayable — → 04-verification-system.md tier 4
  machinery), and runs it; the verdict is a store entry, so unchanged examples
  are skipped on re-check.
- `quasi check --docs` is the CI gate: an example that fails to compile or run
  fails the build. `quasi docs --emit` renders markdown/HTML from the same
  source and feeds the examples catalog (→ 07-stdlib-ecosystem.md §4).
- Examples are **tier-3 evidence by construction**: cheap, executable, always
  fresh, exercising the contract — a failing example is a contract failure
  with a causal diagnostic (→ 11 §12), not a prose mismatch.
- Budgets apply (→ 11 §4): an example that allocates without bound fails the
  docs gate, keeping documented usage inside the advertised envelope.

**Links.** → 05-agent-workflow.md (§7), → 07-stdlib-ecosystem.md (§1, §4),
→ 04-verification-system.md, → 06-compiler-architecture.md (§2),
→ 14-human-vs-ai-coding.md (§4 #19).

## 8. Verification-debt metric

**What.** Unverified surface is tracked as a *metric* — like technical debt —
with a score, a trend, and named gaps; `quasi check --next` suggests the
cheapest rung to close each named gap.

**Why beyond.** Blood and Rattle report what *is* checked; neither scores what
*is not*. `--grades` (→ 03-language-design.md §9, → 04-verification-system.md
cross-cutting) gives a tier mix, but a mix is a snapshot, not a debt. Quasi
turns the complement into a tracked, trending number an agent (or team) can be
held to — and every gap gets a name and a price, so "verify more" becomes a
concrete next action.

**How.**

- **Score.** `verification-debt` = weighted fraction of public surface below
  tier 3. Weights are opinionated defaults, configurable per package: public fn
  ×2, service ×3, trait impl ×2, axiom ×4 (axioms are the most expensive kind
  of unverified surface — → 04-verification-system.md tier 5).
- **Trend.** Scores are store verdicts (→ 06-compiler-architecture.md §2), so
  `quasi debt --trend` shows debt per commit/session — debt that rises must
  carry a recorded decision (→ 11 §5): "debt +6%: 4 functions left at tier 1,
  rationale: prototype dialect" is legal; unexplained debt rise is a lint
  failure.
- **Named gaps with prices** (new verb `debt`, added to the toolchain surface
  in → 06-compiler-architecture.md §6):

```
quasi debt
  score: 34% (was 41% last session, −7)
  gap: std.http.Router — no contracts on 6 public fns
       cheapest close: add `ensures` to 3 of them (auto-dischargeable,
       ~1 obligation each)
  gap: pkg:sql — 2 axioms unregistered
       cheapest close: register + one-line rationale each (QUASI2100)
```

- **Ceilings.** `quasi debt --budget 20%` fails CI above threshold — teams and
  agent fleets set a debt ceiling and pay it down deliberately. Dialects make
  this sane (→ 03-language-design.md §9): a `quick`-dialect function is
  *legal* debt, not a violation; the metric tracks the plan, not dogma.
- `quasi check --next` (→ 04-verification-system.md) becomes debt-aware: it
  proposes the cheapest rung that closes the *named* gap, with an estimated
  obligation count — the ladder's rungs get prices.

**Links.** → 04-verification-system.md, → 03-language-design.md (§9),
→ 06-compiler-architecture.md (§2, §6), → 05-agent-workflow.md (§6),
→ 08-roadmap.md.

## 9. Self-explaining types — `@newtype`

**What.** `@newtype` derives contracts and invariants from a type's *name* and
field shape: declaring `@newtype(NonEmpty) Text` makes the compiler synthesize
the invariant, the constructor contract, and law-pack membership. Types carry
intent with no comment required.

**Why beyond.** Blood's `@derive` generates code (Json, Eq, CLI — →
03-language-design.md §7); Rattle has ghost invariants and laws (→
04-verification-system.md tier 5). Neither *synthesizes* a contract from
meaning. Quasi closes the gap between a name and a proof: the name is the spec
seed, the derive is the contract author.

**How.**

```quasi
@newtype(NonEmpty)
pub struct Text { body: str }

// derive emits (auto-discharged where possible, → 04-verification-system.md §3b):
//   refined type:   type Text : str where len body > 0   (canonical, → 03 §2)
//   ghost field:    in_nonempty: { len body > 0 }   (→ 04-verification-system.md tier 5)
//   constructor:    Text.new requires { len body > 0 }
//                   ensures  { result.is_valid }
//   law membership: Eq/Ord consistent with the invariant (→ 07-stdlib-ecosystem.md §2 `laws`)
```

- **Name vocabulary → invariant shape.** A standard prefix set maps names to
  shapes: `Non*` (non-empty/non-null), `Positive`/`NonNegative` (numeric
  ranges), `Port` (1..=65535), `Percent` (0..=100), `Email`, `*Id` (opaque +
  Eq/Hash consistency). The vocabulary ships in `quasi guide naming` (→
  05-agent-workflow.md §2) and is an eval hypothesis (→ 05 §5). Grounding
  status: the mechanism is design inference; the specific prefixes are
  opinion, partially justified only by → 14 §4 #15/#23 — marked hypothesis
  and measured by the §9 probe in the eval corpus.
- **Smart constructors only.** `@newtype` makes the raw constructor private by
  default — the only way in is a derived (or hand-written) constructor that
  supplies the invariant proof. Invariants cannot be bypassed by an agent in a
  hurry.
- **When the shape is ambiguous, the derive asks.** "Port ⇒ 1..=65535? Confirm
  or edit" — the derive emits an open goal with the name as a hint rather than
  guessing silently. Approval is a store write (→ 06-compiler-architecture.md
  §2), so the choice is logged like any decision (→ 11 §5).
- Derived code inherits everything downstream: `@derive(std.Json)` on a
  newtype serializes with the invariant intact (→ 03-language-design.md §7).

**Links.** → 03-language-design.md (§2, §7), → 04-verification-system.md
(§3b, tier 5), → 13-ai-native-design.md (§2), → 10-pseudocode.md.

## 10. Speculative proof generation

**What.** The compiler proposes candidate proofs for open goals — tactic
scripts, lemma candidates, invariant suggestions — ranked by confidence, for
human or agent approval. Proof work starts from a draft, not a blank page.

**Why beyond.** Blood has no proofs at all; Rattle's auto-discharge handles
routine facts but leaves the *structure* of non-trivial proofs to the author
(→ 04-verification-system.md §3b). Quasi adds a proposal layer on top of the
obligation pipeline: the solver does not just discharge — it drafts, and the
author approves.

**How.**

- `quasi prove --suggest` (also runs automatically inside `check`): for each
  open goal, the engine emits, in order:
  1. **auto-discharge** (tier 3, → 04-verification-system.md §3b) — silent
     when it works;
  2. **candidate tactic scripts** — `grind`-style auto + `elim`/case splits
     (→ 04-verification-system.md §3a tactic language), each with predicted
     discharge status and a confidence score;
  3. **lemma / invariant candidates** — when the goal fails as stated, propose
     the intermediate fact that would make it go through ("try proving `len
     result == ceil(rows / per_page)` first").
- **Approval is a store write.** Accepting a proposal caches the proof object
  (content-addressed — → 06-compiler-architecture.md §2/§3); proposals are
  marked `suggested` in the axiom register until accepted, so an unapproved
  speculative proof is a flagged review event, never a silent assumption (→
  04-verification-system.md §3c).
- **Guardrails.** Proposals never silently edit contracts: they propose
  proofs *for* existing contracts. If the contract itself looks unprovable,
  the engine proposes contract alternatives as diff suggestions, each carrying
  a rationale (→ 11 §1 intent) — the author chooses, the compiler drafts.
- **Measured, not vibes.** Proposal-acceptance rate is a metric in the
  agent-eval harness (→ 05-agent-workflow.md §5): if suggestions are accepted
  less than ~30% of the time, the generator is noise and gets tuned or demoted.

**Links.** → 04-verification-system.md (§3b), → 06-compiler-architecture.md
(§3), → 05-agent-workflow.md (§5), → 03-language-design.md (§5).

## 11. Named operators

**What.** Where an operator's meaning depends on the type, use a named form.
Infix stays for fixed-meaning primitives; named methods carry intent where the
symbol is ambiguous.

**Why beyond.** Rust/Blood/Rattle keep infix operators and let convention
decide meaning (`+` = sum? concat? append?). → 13-ai-native-design.md §2
already gestures at this; Quasi makes it a policy with a canonical mapping and
lint enforcement, because an LLM reading `a + b` cannot know which `Add` impl
is in scope without re-reading types (→ 14-human-vs-ai-coding.md §3: causal
tracking is the weak spot).

**How.** Rule of thumb: **infix for fixed-meaning primitives, named for
type-dependent meaning.**

| Infix | Named form | Why |
|---|---|---|
| `a + b` (generic) | `a.add(b)` | `+` means sum/concat/append depending on `T` |
| `a * b` | `a.mul(b)` | multiply vs repeat vs scale is type-dependent |
| `a == b` | `a.equals(b)` | equality semantics differ (float vs decimal vs set) |
| `a < b` | `a.lt(b)` | ordering differs (lexicographic vs numeric vs date) |
| `a && b` | `a.and(b)` | short-circuit vs strict is visible at the call |
| `x?`, `for`, `if` | keep | ubiquitous, meaning fixed — the exception |

- Operators remain available as sugar; the *formatter and docs* normalize:
  machine-readable output (`quasi map --sig`, signature files, guide cards)
  always uses named forms, so an agent reading signatures never sees an
  ambiguous symbol (→ 05-agent-workflow.md §2, → 07-stdlib-ecosystem.md §1).
- `quasi lint --named-ops` warns on ambiguous infix in agent-facing output;
  the mapping table ships in `quasi guide naming` (→ 05-agent-workflow.md §2).
- Eval hypothesis (→ 05-agent-workflow.md §5): measure turns-to-done and
  form-consistency with named vs infix in generated code; the policy is kept
  or rejected by eval results, not opinion.

**Links.** → 13-ai-native-design.md (§2), → 03-language-design.md (§8),
→ 14-human-vs-ai-coding.md (§3), → 10-pseudocode.md.

## 12. Causal diagnostics

**What.** Errors explain expected-vs-actual *and the derivation chain* — what
derived what — not just a location. Every diagnostic is a small proof of why
the checker is right.

**Why beyond.** Blood's diagnostics name the fix (→ 05-agent-workflow.md §4);
Rattle prints goals with known facts (→ 04-verification-system.md §3b).
Neither gives the *derivation graph* view: which derived fact led to the
violation, and where the chain first diverged. → 14-human-vs-ai-coding.md §4
#9: AI reasons about derivation, not call stacks. Quasi makes the causal trace
the default diagnostic shape, with stack traces as an opt-in.

**How.** Anatomy of a violation diagnostic (machine-readable, stable
`QUASI####` codes — ranges allocated in → 05-agent-workflow.md §4.1):

```
QUASI2031 contract-violation: `ensures` failed in `paginate`
  expected:  result.len() <= rows.len() / per_page + 1
  actual:    result.len() = 7   (rows.len() = 10, per_page = 2)

  derivation (what derived what):
    rows.len() = 10                       [fact: caller]
    chunks    = ceil(10 / 2) = 5          [derived: from rows.len(), per_page]
    ⚠ result  = 7 pages                   [derived: from chunk loop —
                                           violates the +1 bound]
    cause:    the loop appends an empty final page when
              rows.len() % per_page == 0

  fixes:
    1. skip empty pages: `if !page.is_empty() { pages.push(page) }`
    2. strengthen the contract: `ensures { result.len() == ceil(...) }`
```

- **Mechanism.** Every obligation carries a derivation graph over MIR facts
  (→ 06-compiler-architecture.md §1/§3: facts → derived facts). On violation,
  the checker walks the graph backward to the earliest divergent step and
  prints the chain with named steps + 1–3 concrete fixes (→
  05-agent-workflow.md §4 policy, generalized).
- **Same shape everywhere.** Budget violations (→ 11 §4) and taint leaks (→ 11
  §3) use the same causal-trace anatomy — one diagnostic language for every
  verdict kind, so an agent learns one format.
- `--trace=stack` remains available for humans who want the call stack; the
  default output is causal because the reader is usually an agent in a loop
  (→ 00-overview.md principle 6).

**Links.** → 05-agent-workflow.md (§4), → 14-human-vs-ai-coding.md (§4 #9),
→ 06-compiler-architecture.md (§1, §3), → 04-verification-system.md (§3b).

## 13. ML-native stdlib (later phase)

**What.** Tensor types, model services, inference-as-a-service with explicit
determinism caveats, and training-data provenance — the ML surface built on
Quasi's own primitives rather than bolted on.

**Why beyond.** Neither source language has an ML surface. Quasi's service
model (`needs`/`fails`/`provide`) extends to models naturally: a model *is* a
service with a contract, and its non-determinism is a contract fact, not a
testing inconvenience. Phase placement: after the self-hosting basics (→
08-roadmap.md), alongside the GPU backend (→ 06-compiler-architecture.md §1
already lists PTX/SPIR-V/StableHLO).

**How.**

- **Tensor types with shape refinements.** `Tensor<f32, [B, H, W]>` — shape is
  a refinement (→ 03-language-design.md §2, tier-5 opt-in dependent
  extensions); shape mismatches are compile-time obligations, not runtime
  crashes. Float semantics stay explicit (`@nan`, → 03-language-design.md §2).
- **Model service + deterministic double.** `std.ml.Infer` as a service with
  `provide { std.ml.Infer.Fixed(seed, weights_hash) }` — fixed seed, hashed
  weights, replayable inference (→ 03-language-design.md §6 determinism). The
  service contract carries `deterministic: bool`: non-deterministic doubles
  must satisfy the contract with tolerance refinements (`ensures { |result -
  expected| <= tol }`, → 04-verification-system.md §3a) — the caveat is
  written into the spec, not into a README.
- **Provenance for weights and data.** Model weights are `Pure<Weights>`
  (hashed; taken as axiom if given, registered in `quasi axioms`, →
  04-verification-system.md tier 5); training data is `Tainted` until curated
  (→ 11 §3), and `std.ml.Dataset` tracks lineage — corpus, license, transform
  — as ghost fields (→ 04-verification-system.md tier 5) with every curation
  decision logged (→ 11 §5).
- **Cost budgets.** `@budget(cost: 0.002)` — per-call advisory upper bound
  (→ 11 §4) — covers inference spend: tokens × price as a *measured* store
  verdict, so an agent knows the cost envelope of a model call before it
  makes it.

**Links.** → 07-stdlib-ecosystem.md, → 03-language-design.md (§2, §3, §6),
→ 06-compiler-architecture.md (§1), → 04-verification-system.md,
→ 08-roadmap.md.

## 14. Labels-as-structure (bonus)

**What.** Any block may carry a label: `act fetch_data { ... }`, `verify
invariants { ... }`. Labels turn documentation into structure the model and
tooling can reference — the anchor for `intend` blocks (→ 11 §1), decision-log
entries (→ 11 §5), and causal traces (→ 11 §12).

**Why beyond.** Blood/Rattle label nothing: blocks are anonymous. →
13-ai-native-design.md §3 already proposes self-labeling; the *mechanism* here
is what's new: labels are stable handles — `quasi show --block fetch_data`,
`quasi log --about fetch_data`, diagnostics name the label, not just the line.

**How.** Labels are optional (a plain function is still valid, →
13-ai-native-design.md §4), drawn from the cognitive-loop vocabulary
(`observe`/`intend`/`plan`/`act`/`verify`/`reflect`, or any domain name). The
formatter keeps them aligned; `quasi map --outline` lists them as structural
handles (→ 05-agent-workflow.md §2); the eval harness measures whether labeled
code reduces turns-to-done (→ 05-agent-workflow.md §5). Full syntax in →
10-pseudocode.md §11.

**Links.** → 13-ai-native-design.md (§3, §4), → 10-pseudocode.md (§7, §11),
→ 05-agent-workflow.md (§2).

---

## 15. Hot-reload / in-place replacement

**What.** Recompile only the parts that changed, retest only what could break,
and extend that to modifying the memory of a *running* program — replacing code
(and migrating state) in place, without a restart, in tests and in production.

**Why beyond.** Blood and Rattle both re-verify incrementally, but neither
describes replacing code inside a *live* program. Hot-reload turns Quasi's
changed-parts discipline into a live-swap story: verified new code lands in a
running heap via indirection, with in-place state migration and a pre-swap
verification gate.

**How.** The canonical mechanism is **indirection** (a reload-table slot swapped
by CAS), with code patching and module reload as opt-in profiles; the safety
criterion is **contract preservation**; state migrates in place via a versioned
header + `migrate` contracts; the pre-swap gate (`quasi hot --check`) composes
incremental re-verification + contract-delta + selective testing. Full design in
→ 17-hot-reload.md.

**Links.** → 17-hot-reload.md (full design), → 06 (runtime tiers/profile),
→ 04 (pre-swap gate), → 05 (inner loop), → 11 §4 (`@budget`), → 11 §5 (decision log).

---

## 16. Consolidation ideas (50-lens fold lenses — → 18 §9)

The discovery pass's fold lenses extend the ideas above; each lands in an
existing note or the map, with its decision range in → 18 §2a. The beyond-both
ideas they contribute:

- **Context layer — `focus`** (context-workspace, D28–D32): a declared working
  set over the store; `--context-delta` reports drift. Extends §5
  (store-as-memory).
- **Identity & roles** (identity-roles, D33–D36): `#[role(...)]` + identity/role
  obligation families; the language declares what a role may do.
- **Typed feedback / reward** (feedback-reward, D42–D47): `std.feedback` signals
  with an objective axis + `on_feedback`; extends §1 (intent) and §8 (debt).
- **Performance posture** (performance, D75–D82): `#[perf(...)]` / `bench`
  surface + cost obligations; extends §4 (@budget).
- **Economic modeling** (cost, D83–D89): `std.cost` + `@budget` cost units;
  extends §4 (@budget cost).
- **Memory / state lifecycle** (memory-state, D137–D142): state scope/
  persistence as a declared layer; extends §5 (store-as-memory).
- **Contract-derived versioning, extended** (versioning, D22–D27): stability
  levels + `evolve`/`migrate` + `@since`; extends §2 (contract-derived
  versioning).

(These fold into existing notes per → 18 §9; the standalone area lenses get
notes 19–42.)

## Phase 0 sync — where each idea lands (→ 47, → 09)

Phase 0 is frozen (spec v0, Layer S grammar, 30-contract corpus, syntax-eval
harness, reproof spike — → 08-roadmap.md). Nothing above is absorbed
silently: each idea maps below to the phase-1 preview that consumes it
(→ 47-preview-phase1.md) and the open question that tracks it
(→ 09-open-questions.md; consolidation decisions D19–D355 live in
→ 18-consolidation-ledger.md, the SSOT). Status vocabulary: **frozen** =
decided by D18 / harness iteration, ships as specced · **in MVP** = inside
the phase-1 v1 cut line (→ 47 §3) · **eval-gated** = hypothesis, kept or
rejected by the syntax-eval harness (→ 05 §5, D14) · **deferred** = later
phase, not v1-blocking.

| Idea | Status | Phase-1 landing (→ 47) | Tracked by |
|---|---|---|---|
| §1 `intend` block | frozen | D18 canonical keyword (`intent` abolished); harness iter-02 WARN-NORMALIZE — formatter/lint normalization; the phase-1 parser/CLI surface honors it (→ 47 §2 syntax-governance row, §1 onboarding surface) | D18 (resolved), D14 (coverage matrix incl. `intend`) |
| §2 Contract-derived versioning | in MVP | version bumps ride the pkg surface (→ 47 §1 trust/vocab/versioning row; §3 item 7 `pkg` verbs); the derivation table above is the phase-1 rule set | D15 (open until pkg surface ships) |
| §3 Taint / provenance | eval-gated | not in the v1 cut line (→ 47 §3 cut line); the taint probe validates it through the eval corpus (→ 47 §1 harness row) | D14 (coverage matrix) |
| §4 `@budget` | frozen | key set frozen by D18 (time/memory/allocs/io/tasks/wall_clock/cost, all upper bounds); budget obligations ride the contracts + totality work (→ 47 §3 items 5–6); `bench --compare` is a later CLI extension | D18 (resolved) |
| §5 Store-as-memory / decision log | in MVP | the store-backed incremental engine is a phase-1 core deliverable (→ 47 §3 item 2; stage-0 host `quasi-store`, → 47 §1); decision/attempt verdicts ride the store schema | D6/D7 verdicts → `decisions/` + `PHASE0-REPORT.md` (→ 47 §2, §5) |
| §6 Fleet verification | deferred | later phase; the leases-by-hash model must be answered before the phase-2 async proof track ships (→ 09 D17, → 08 Phase 2); the obligation cache it rides on is a phase-1 deliverable (→ 47 §2 D7 row) | D17 (open) |
| §7 Living examples | in MVP | example extraction rides the phase-1 test surface — selective tests, `quasi test <filter>` (→ 47 §3 items 2, 7; §4 "Done when"); `quasi check --docs` gate is a later extension | D9/D14 |
| §8 Verification-debt metric | in MVP | phase 1 reports the tier mix via `--grades` (→ 47 §4; ladder vocabulary frozen in → 04); the `debt` score/trend/ceiling is a later CLI extension — coverage-rides-debt stance (→ 18 §1 L2) | → 18 ledger |
| §9 `@newtype` | frozen | canonical `type Name : Base where pred` (D18); `@newtype(...)` is sugar; core type work (→ 47 §3 items 1, 3); the name-prefix vocabulary stays eval-gated | D18 (resolved), D14 |
| §10 Speculative proof generation | in MVP | the proposal layer rides the contracts work — SMT auto-discharge + open-goal printing (→ 47 §3 item 6); proof-object IR per D2 (`quasi prove --check`); acceptance rate measured by the harness | D2, D14 (~30% acceptance threshold) |
| §11 Named operators | eval-gated | not in the v1 cut line; turns-to-done / form-consistency in the harness decide, not taste (→ 47 §3 CLI + format surface) | D12 (open) |
| §12 Causal diagnostics | frozen | range-allocation scheme landed (→ 05 §4.1 families; → 18 §3 SSOT registry); phase 1 implements diagnostics that name the fix (→ 47 §3 item 3, §4) | D13 (landed) |
| §13 ML-native stdlib | deferred | later phase — after the self-hosting basics, alongside the GPU backend; not v1-blocking (→ 47 §3 cut line) | → 08 phase placement |
| §14 Labels-as-structure | eval-gated | optional sugar on the phase-1 parser surface; turns-to-done for labeled code is measured by the harness before commitment | D14 |
| §15 Hot reload | deferred | Phase 2+; the pre-swap gate rides the phase-1 store/incremental engine (→ 47 §3 item 2) and the D7 obligation mechanism; full design in → 17-hot-reload.md | D7 (mechanism), → 17 |
| §16 Consolidation lenses | frozen | D19–D355 in the ledger (SSOT); phase 1 inherits the ledger discipline — verdicts or logged fallbacks, never silence (→ 47 §2, §5) | → 18 §2 |

## See also

- → 00-overview.md — vision, principles, and the inheritance map these ideas extend.
- → 03-language-design.md — where each idea's syntax lands (types, effects, dialects).
- → 04-verification-system.md — the ladder every idea here prices a rung of.
- → 05-agent-workflow.md — the eval harness that validates every hypothesis above.
- → 06-compiler-architecture.md — the store and MIR substrate these ideas ride on.
- → 07-stdlib-ecosystem.md — package/versioning and stdlib policy these ideas extend.
- → 08-roadmap.md — phase placement (fleet verification and ML stdlib are later-phase).
- → 09-open-questions.md — decisions these ideas raise should be logged there.
- → 10-pseudocode.md — the concrete syntax realization.
- → 13-ai-native-design.md — the stance these ideas serve.
- → 14-human-vs-ai-coding.md — the research findings these ideas answer.
- → 17-hot-reload.md — the full hot-reload design (§15's mechanism, migration, gate).
- → 18-consolidation-ledger.md — SSOT for the consolidation decisions (D19–D355) the §16 fold lenses extend.
- → 47-preview-phase1.md — phase-1 preview; the landing map each idea above feeds (see the Phase 0 sync table).
