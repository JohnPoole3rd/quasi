# Quasi: Agent-First Workflow

Both source languages converge on the same insight: **the agent is the primary
author, the human is the reviewer of specs.** Everything in this doc serves
that division — and makes the language operable by an agent that has never
seen it before (the "paste this prompt" test).

---

## 1. The shipped skill file (from Blood + Rattle)

`skills/quasi/SKILL.md` lives in the repo, versioned with the compiler, and is
the agent's API manual. Contents (both languages prove each of these works):

- **Write/Not-write table** — canonical forms vs banned alternatives
  (Blood's table is the model: `pub`/`priv`, `let i: u64 = 0` not `let mut`,
  `f(mut x)`/`f(move x)`, `.Some(x)` not `Option.Some { value: x }`, ...).
- **Everyday signatures** — generated block kept in sync with `quasi guide std`
  (Blood ships ~26,900 lines of machine-readable std/package signatures).
- **Already Exists catalog** — "do not hand-roll, even small helpers":
  retry/backoff, LRU/TTL, rate limiting, pools, HTTP/router, SQL, logs/metrics,
  data formats, archives, crypto, MCP, ... with the search commands to verify.
- **Ownership rules** — the 6-line version (owner frees; borrow/mut/move at
  call site; linear by default; sharing kit; views don't keep alive).
- **The proof loop** (from Rattle's skill): write spec → code → contracts →
  run the incremental checker after *each edit* → answer open goals one at a
  time, **copying goal names from the output instead of guessing** → expect
  twenty runs or more → **never pass by weakening a contract or adding an
  axiom unless asked**.
- **Red-test decision tree** — on a failing property test, three branches, in
  order: (1) **fix the code** — the default branch: the impl violates the
  existing contract, so bend the code to the spec; (2) **fix the test's
  expectation** — if the test asserts something the contract never promised
  (over-specific fixture, seed-tuned), change the test, not the contract; the
  fix must keep the test-quality floor (non-trivial asserts, → §5.3) and log
  an attempt entry (→ 11 §5); (3) **change the contract** — if the spec itself
  disagrees with intent; *weakening* (`requires` looser, `ensures` looser,
  axiom added) is a review event: `quasi check --contract-delta` flags it and
  a decision-log entry with rationale is mandatory (→ 11 §5); *strengthening*
  is always safe to apply directly.
- **Pitfalls** — the traps list (Blood's `traps.md` style): what the checker
  accepts that shouldn't pass, cascade ordering ("fix first fault"),
  unseeded-hash caveats, closure-capture limits.
- **Install** — a paste-able prompt: *"Set up Quasi from <repo> and read its
  skill."* plus the verified archive install script (SHA-256 checked, no root).

## 2. Offline intelligence inside the binary

No network, no project, no guessing:

| Command | Gives the agent |
|---|---|
| `quasi guide` | one-screen start card |
| `quasi guide <topic>` | one-screen card: language, ownership, effects, bytes, packages, concurrency, testing, ui, perf, ffi, style, naming, traps, upgrading, **proofs** |
| `quasi guide std` | everyday std signatures (exact) |
| `quasi pkg search <kw>` | offline package catalog (check before hand-rolling) |
| `quasi map --sig 'std.*<kw>*'` | matching signatures across std + loaded packages |
| `quasi map --outline --kind fn\|type\|trait\|impl\|test` | structure of a file/project |
| `quasi show --docs --callers SYM` | one definition, its docs, and who calls it |
| `quasi check --grades` | tier mix of the package (verification coverage) |
| `quasi prove --goals` | open proof obligations with known facts |
| `quasi axioms [--package P]` | every assumption accepted |
| `quasi debt` | verification-debt score, trend, named gaps (→ 11 §8) |
| `quasi log --since SESSION` | decision + attempt log from the store (→ 11 §5) |

Design rule (Blood): **check before you write.** The skill file opens with the
search commands, not the syntax.

## 3. The inner loop (CLI contract)

```
edit → quasi check        (incremental; types/effects/ownership/obligations; < 1 s per edit)
     → quasi test         (only tests whose results can't have changed; selective)
     → quasi prove        (open goals, one at a time; cached per obligation;
                           deep first-proofs run on the async proof track)
     → quasi verify       (tier 4: model-check services — opt-in per dialect)
     → quasi lint         (style/naming/dead code; --fix for mechanical repairs)
     → quasi hot          (optional: swap the change into a running program
                           without a restart — state migrates in place, → 17)
ship → quasi check && quasi test && quasi prove && quasi lint   (default finish gate)
     + quasi verify            (joins the gate at tier 4+ / `verified` dialect)
     + quasi debt --budget N%  (opt-in debt ceiling; off until one is set)
build → quasi build/run/bench/profile                        (measure with the same CLI)
```

Ship-gate completeness: the gate reflects the tier a package claims. `prove`
joins the gate automatically at tier ≥ 3 (`contracted`+); `verify` joins at
tier ≥ 4; `debt --budget` is an opt-in ceiling (default off — set a ceiling
and it gates CI); `bench` is a measurement tool, not a gate (optional
`bench --compare` regression checks in CI). See → 04-verification-system.md
and → 11 §8; the same gate is summarized in → 00-overview.md's loop diagram.

Hard-won rules from Blood to keep:

- `check`/`test`/`build` **never edit files**; only `lint --fix` and `rewrite` do.
- Test selection is bounded by default (> 500 tests needs `--all-reaching` or
  the env var) — agents get a safe default and an explicit escape hatch.
- `--json` / `--format=tty|compact|json` on every verb; `--all-errors` to see
  the full cascade instead of one-at-a-time.
- Cache lives outside the project (`~/.cache/quasi`), prunable
  (`cache prune --max-gb N`), no usage data, no auto-update — sandbox-safe.
- Deterministic test doubles are **standard services**, not a framework:
  `std.sys.MemFs`, `std.sys.Clock.{Test,Fixed}`, `std.{tasks,sim}.SimClock`,
  `std.tasks.Tasks.Deterministic`, `std.sys.Stdio.Capture`, `std.sys.Env.Fixed`,
  `std.sys.Process.Scripted`, `std.sys.Net.Loopback`, `std.log.Log.Capture`,
  `std.testing.TempDir` — each a named, tier-3 conformance double (→ 07 §1) —
  plus `@budget(allocs: 0)` for hard resource limits in test wrappers.

## 4. Diagnostics & verdict shapes (from Blood)

- Every diagnostic **names the exact fix**, not just the fault.
- Obligations print with **known facts at that point in the code** (Rattle),
  so an agent can answer without re-reading the whole module.
- Cascade control: fix-first-fault ordering; `callee_facts` style context.
- Contract-delta annotations: any edit that weakens a contract or adds an
  axiom is flagged for review (`quasi check --contract-delta`).
- Diagnostics are stable identifiers (`QUASI####`) so agents can grep/branch on
  them; codes documented in the guide cards.
- Every verdict kind shares one anatomy — the causal trace of → 11 §12
  (expected vs actual + derivation + fixes) — so an agent learns one format.

### 4.1 Diagnostic-code ranges

One range per family, sub-ranges by topic. Codes are assigned once and never
reused (a retired code stays retired); every code is documented in its guide
card.

| Range | Family | Example codes |
|---|---|---|
| `QUASI0###` | syntax, formatting, parser | 0010 named-binding rule (3+ params named), 0020 formatter drift |
| `QUASI1###` | types, generics, refinements, newtypes | 1004 type mismatch, 1012 uninferred generic, 1030 refinement violation |
| `QUASI2###` | contracts, effects, intent governance | 20xx obligations/verification (2031 contract-violation); 21xx intent/decision governance (2100 axiom registration, 2110 rationale lint); 22xx effects/services (2203 undeclared service) |
| `QUASI3###` | ownership, borrowing, cancellation | 3002 move required, 3015 borrow escape, 3021 cleanup obligation |
| `QUASI4###` | budgets & resource cost (`@budget`) | 4002 time bound, 4005 allocs bound, 4010 nesting violation |
| `QUASI5###` | taint & provenance | 5002 leak path, 5005 missing validation boundary |
| `QUASI6###` | lint, naming, style, cognitive loop | 6003 agent-shaped fn without `verify`, 6010 naming vocabulary |
| `QUASI7###` | toolchain, packages, docs | 7002 publish validation, 7005 catalog drift, 7010 docs gate |
| `QUASI8/9###` | reserved (experimental; diagnostics-on-diagnostics) | — |

The full sub-band allocation registry — every `QUASI####` sub-range claimed by
a lens, with collision resolutions and dormant fallbacks — is → 18 §3 (SSOT).
The table above names the top-level families; the ledger assigns the sub-bands
(e.g. cache → 91xx, tenant → 93xx, schedule → 94xx, edge → 92xx).

### 4.2 Machine-readable verdict shapes

`--json` is promised on every verb; these are the shapes an agent's repair
loop scripts against — no prose scraping.

**Diagnostic** (every verdict kind):

```json
{
  "kind": "diagnostic",
  "code": "QUASI1004",
  "severity": "error",
  "message": "type mismatch at call site",
  "span": { "file": "src/pages.quasi", "line": 14, "col": 9 },
  "item": "pub fn paginate",
  "obligation": null,
  "expected": "Vec<Vec<Row>>",
  "actual": "Vec<Row>",
  "derivation": [
    { "fact": "paginate's signature returns Vec<Vec<Row>>", "from": ["signature"] },
    { "fact": "call site binds the result to Vec<Row>", "from": ["let pages = paginate(...)"] }
  ],
  "fixes": [
    { "action": "keep page structure", "patch": "let pages: Vec<Vec<Row>> = paginate(rows, per_page: 2)" },
    { "action": "flatten deliberately if page boundaries are unneeded", "patch": "paginate(rows, per_page: 2).flatten()" }
  ],
  "contract_delta": false,
  "guide": "quasi guide types#mismatch"
}
```

**Test verdict** (`quasi test --json` — property and normal tests):

```json
{
  "kind": "test_verdict",
  "test": "pagination covers every row",
  "result": "fail",
  "failed_assert": { "id": "assert-2", "expr": "pages[i].len() <= per_page", "line": 31 },
  "code": "QUASI2031",
  "obligations": ["ob-77b2…"],
  "counterexample": {
    "shrunk": { "rows": 3, "per_page": 2 },
    "shrink_trace": [
      "rows: 10 → 5 → 3 (halve while failure persists)",
      "per_page: 4 → 2",
      "elements reduced to plain usize"
    ],
    "seed": 8817263341,
    "replay_token": "rt-9f2c…"
  },
  "fixes": [
    { "action": "bound the chunk loop at ceil(rows / per_page)" },
    { "action": "if empty trailing pages are legal, strengthen the contract — review event" }
  ],
  "replay": "quasi test --replay rt-9f2c…"
}
```

Shrinking is specified, not vibes: vector/structured inputs shrink by
length-halving first (bounded by the failure), then element simplification
toward the smallest failing prefix, then dropping unused fields; every step
re-runs to confirm the failure persists, and the seed + `replay_token` make
the counterexample deterministic to replay (`quasi test --replay …`).

**`--next` suggestions** (`quasi check --next`, debt-aware — → 11 §8),
multi-gap example:

```json
{
  "kind": "next_suggestions",
  "debt": { "score": 0.34, "trend": -0.07 },
  "suggestions": [
    {
      "gap": "std.http.Router",
      "current_tier": 1, "target_tier": 3,
      "action": "add ensures to 3 public fns",
      "estimated_obligations": 3, "auto_dischargeable": true
    },
    {
      "gap": "pkg:sql axioms",
      "current": 2, "target": 0,
      "action": "register axioms + one-line rationale each (QUASI2100)",
      "estimated_obligations": 2
    },
    {
      "gap": "pub fn build_index",
      "current_tier": 2, "target_tier": 3,
      "action": "add @budget + requires/ensures",
      "estimated_obligations": 1
    }
  ]
}
```

**Delta/drift envelope** (consolidation — → 18 L1/L6): the two generic envelope
kinds carry every `--<area>-delta` / `--<area>-drift` result. JSON `kind` is
snake_case, prose kebab-case; payload `{ area, artifact, entries }`, with
per-area granularity preserved in `entry.kind` (one parser reads every area):

```json
{
  "kind": "drift_verdict",
  "area": "cache",
  "artifact": { "name": "pub fn paginate", "hash": "sha256:9f2c…" },
  "entries": [
    { "kind": "staleness", "concern": "freshness bound", "change": "TTL widened 60s → 300s without re-check" },
    { "kind": "invalidation", "concern": "invalidation completeness", "change": "key omits `locale` — stale hits on locale change" }
  ],
  "code": "QUASI9101",
  "guide": "quasi guide caching#staleness"
}
```

`delta_verdict` is the same envelope for *what changed* (intra-area diff);
`drift_verdict` for *what diverged* (declared-vs-actual / cross-artifact).
Coverage never becomes a verdict kind — it rides `debt_verdict` with an `area`
discriminator (→ 18 L2).

### 4.3 Worked examples (tty form)

**Type error** — QUASI1004:

```
$ quasi check
QUASI1004  error  type mismatch                          src/pages.quasi:14:9
  pub fn paginate(rows: Vec<Row>, per_page: u8) -> Vec<Vec<Row>>
  expected: Vec<Vec<Row>>     (return type)
  actual:   Vec<Row>          (call site: let pages = paginate(rows, per_page: 2))
  derivation:
    rows.len() = 10                    [fact: caller]
    paginate yields 5 pages of rows    [derived: signature + loop]
    ⚠ call site binds a flat Vec<Row>  [derived: let binding — drops page structure]
  fixes:
    1. keep page structure:  let pages: Vec<Vec<Row>> = paginate(rows, per_page: 2)
    2. flatten deliberately (if boundaries are unneeded): paginate(...).flatten()
```

**Effect error** — QUASI2203:

```
$ quasi check
QUASI2203  error  undeclared service                     src/handler.quasi:8:5
  fn handle(req: HttpRequest) -> HttpResponse
  actual:   calls std.sys.Stdio.println(...)
  expected: every service call is declared in needs { ... } (or fails { ... })
  derivation:
    handle calls Stdio.println             [call]
    Stdio is a service: std.sys.Stdio      [registry, → 07 §1]
    ⚠ needs { } omits Stdio                [signature]
  fixes:
    1. add `needs { std.sys.Stdio }`  (recommended — the side effect is real)
    2. return the formatted string instead (pure — caller prints)
```

**Full `quasi test` failure transcript** (annotated; the shapes above are the
`--json` form of this same output):

```
$ quasi test
test "pagination covers every row" ............ FAILED   (seed 8817263341, trial 1/200)

  failing assert (line 31):
    assert pages[i].len() <= per_page
  QUASI2031  contract-violation                (obligation ob-77b2…)
    expected: every page holds at most `per_page` rows
    actual:   page 2 holds 3 rows with per_page = 2

  shrunk counterexample (vector input):
    rows = 3, per_page = 2
    shrink trace: rows 10 → 5 → 3 (halve while failure persists);
                  per_page 4 → 2; elements reduced to plain usize
    replay: quasi test --replay rt-9f2c…       (deterministic; seed stored)

  derivation:
    rows = 3                             [fact: shrunk input]
    chunk loop appends once per iteration [derived: impl]
    ⚠ iteration 2 emits a 3rd page       [loop bound off by one at the tail]

  suggested repairs (→ §1 decision tree):
    1. code:  bound the loop — for i in 0..ceil(rows / per_page)
    2. test:  expectation is right; keep it (weakening would hide the bug)
    3. contract: if empty trailing pages are legal, add
       ensures { result.len() == ceil(...) || last_page_empty }
       — contract delta flagged for review (QUASI2100)

summary: 1 failed, 14 passed, 6 skipped (selective — unchanged results)
```

## 5. Syntax governance: evals, not opinions (from Blood's AGENTS.md)

Blood's repo policy, adopted whole:

> Changes to syntax, formatting, and diagnostics must be **tested on agent
> evals**. The compiler can reject an unwanted form, or warn and normalise it.
> The project chooses between them by weighing the trouble the form causes in
> the evals against the cost to the compiler.

Quasi operationalizes that policy with a **shipped harness** — synced with
→ 09-open-questions.md D9/D14 and → 08-roadmap.md Phase 0 (one corpus list,
three notes):

- `harness/protocol.md` — the operational protocol (SSOT for harness
  mechanics: task schema, scoring, thresholds, coverage matrix, runner
  contract). This §5 is the policy surface; the protocol is what `run.sh`
  enforces.
- `harness/tasks.tsv` — the canonical 8-task list in machine-readable form
  (§5.2); `harness/baseline.tsv` — baseline turns per task.
- `harness/proposals/iter-NN-<slug>.prop` — one candidate syntax form per
  iteration (§5.5).
- `harness/run.sh` — the mechanical scorer: computes every decision from the
  thresholds in §5.4; decisions are never hand-written (§5.5).
- `harness/results/` — recorded iteration verdicts + `INDEX.md`.

Boundary rule (→ 03-language-design.md): Quasi is strictly compiler/language;
all orchestration lives in the harness. The harness never edits language
files; it decides syntax-form candidates and records the decisions.

### 5.1 Task schema

Every eval task is a data object (stored, versioned with the harness):

```json
{
  "id": "T3-paginate",
  "brief": "scaffold a paginated list API with contracts and tests",
  "start_dialect": "quick",
  "escalation_target": "contracted",
  "services": ["std.sys.Fs", "std.rand.Tape"],
  "hypotheses": ["intend-blocks", "named-binding", "contract-delta"],
  "acceptance": {
    "gate": ["quasi check", "quasi test", "quasi lint"],
    "tier_gates": { "contracted": ["quasi prove"] }
  },
  "scoring": ["turns-to-done", "form-consistency", "diagnostic-comprehension"],
  "budget": { "max_turns": 12, "wall_clock": "10 min" }
}
```

The machine-readable form is `harness/tasks.tsv` — the same fields in TSV
(`id ⇥ slug ⇥ brief ⇥ start_dialect ⇥ escalation_target ⇥ hypotheses`),
versioned with the harness; `hypotheses` is a semicolon list over the → 11
vocabulary used by the coverage matrix (§5.2). `harness/run.sh` scores
against this list, not the prose table.

### 5.2 Corpus (the canonical 8 — synced with → 09 D9)

One list, three synced surfaces: this table (policy), `harness/tasks.tsv`
(machine-readable — what the runner scores), and → 09 D9 (the decision
record). T5 draws its contract obligations from `corpus/layer-s/NNN-<slug>.quasi`
when the spec lane's corpus is present; the harness stays runnable without it.

| # | Task | Primary hypotheses exercised |
|---|---|---|
| T1 | scaffold a CLI | named binding, guide/map usage, living examples |
| T2 | add a service + test | provide/doubles, taint boundary, test quality |
| T3 | paginate a list | `intend` blocks, contracts, anchors, dialect escalation (quick → contracted) |
| T4 | race two requests | `Tasks.Deterministic`, cancellation, budgets |
| T5 | prove a contract | Layer S, proof loop, speculative proofs |
| T6 | fix a failing property test | budgets, shrinking, causal diagnostics |
| T7 | migrate a package version | contract-derived versioning, pkg lifecycle |
| T8 | read-under-specification | couplet-style contract-quality review |

Coverage matrix — every hypothesis in → 11 must be exercised by ≥ 1 task or a
dedicated probe; gaps get probe tasks derived from the hypothesis:

| Hypothesis (→ 11) | Exercised by | Probe if uncovered |
|---|---|---|
| §1 `intend` layer | T3, T8 | probe: drift a contract, `quasi check --intent-drift` |
| §2 contract-derived versioning | T7 | — |
| §3 taint/provenance | T2 | probe: `Tainted` → `Pure` validator crossing |
| §4 `@budget` | T4, T6 | probe: budget-violation diagnostic comprehension |
| §5 store-as-memory | all tasks | probe: compacted-session replay from the log |
| §6 fleet verification | — | probe: 2-worker prove lease + reclaim |
| §7 living examples | T1 | probe: `quasi check --docs` gate |
| §8 verification debt | T3, T7 | probe: `quasi debt --budget` ceiling enforcement |
| §9 `@newtype` vocabulary | T3 | probe: ambiguous-shape derive confirmation |
| §10 speculative proofs | T5 | metric: proposal-acceptance rate |
| §11 named operators | T1, T3 | metric: form-consistency with named vs infix |
| §12 causal diagnostics | T6 | metric: diagnostic-comprehension |
| dialect escalation | T3, T7 | probe: start `quick`, escalate to `contracted` |
| FFI | — | probe: `@ffi`/`@export` boundary task |

**Scenario probes (simulation lens, D19–D21).** Beyond the corpus, the harness
runs scenario model-check probes: declare a state-machine scenario, check it
with `quasi verify`, and report `--scenario-delta` drift. These exercise the
tier-4 scenario surface (→ 04 "Scenario model-check") and the `scenario_verdict`
kind.

### 5.3 Scoring definitions

Who counts what — no metric is scored by feel. The harness splits metrics by
what Phase 0 scores mechanically (→ `harness/protocol.md` §3):

**Scored mechanically per task per iteration:**

- **turns-to-done** — the harness counts *agent turns*, not tokens or model
  calls: one turn = one agent message that either edits a file or runs a CLI
  verb. Done = the task's acceptance gate passes. Phase 2's "< 5 agent turns
  per rung" (→ 08-roadmap.md) is measured exactly this way: turns per rung's
  acceptance gate.
- **failed-verify rate** — fraction of tasks whose final state fails any
  acceptance verb. Scope is per tier: `check` (types/effects/ownership),
  `test` (selective suite), `prove` (counted only when the task's tier
  requires it — never for quick-dialect tasks).
- **form-consistency** — fraction of generated items matching the canonical
  form, scored from the checker's canonical-form verdicts in the store (not
  by regex on source).

**Telemetry (recorded, not gated in Phase 0):**

- **diagnostic-comprehension rate** — fraction of presented diagnostics where
  the agent's *next* edit addresses the named root cause and re-verification
  of that diagnostic family passes (the harness re-runs the family; no human
  read).
- **ownership-diagnostic comprehension rate** (→ 09 D5 watch metric) —
  fraction of ownership errors (QUASI3###) the agent fixes correctly on the
  first attempt: re-check passes with no new ownership debt and no lifetime-ish
  workaround smuggled in. If this stays low, D5's fallback
  (`@derive(Copy)`-everywhere default) is triggered.
- **test quality** (guards reward hacking — extends the contract-hygiene rules
  of → 03 §5 to tests) — per task: assertion density per public fn, mutation
  score (mutants killed by the generated suite) on changed code, and
  anti-triviality checks: no bare `assert true`, no blanket `_` arms unless
  the test is explicitly a catch-all, and the suite must pass on ≥ 3 *fresh*
  seeds without regeneration (catches seed-tuning).
- **token spend** — tokens per successful edit (harness telemetry); feeds the
  cost rows in → 13 §6–7.

### 5.4 Thresholds (reject vs warn-normalize vs accept)

Decisions are two-tier and **mechanical** — `harness/run.sh` computes them
from integer arithmetic; they are never hand-written into proposal files or
result records (→ `harness/protocol.md` §5).

**Per-task decision** (`base` = baseline turns from `harness/baseline.tsv`):

- **reject** — turns-to-done worsened ≥ 10% relative (`cand·10 ≥ base·11`),
  or ≥ 1 blocking acceptance gate failed (failed-verify, per verdict kind —
  `prove` counts only when the task's tier requires it).
- **warn-normalize** — not rejected, but form-consistency < 90%: the form is
  used inconsistently yet verdicts are unaffected — the formatter
  normalizes, lint warns.
- **accept** — not rejected and form-consistency ≥ 90%: metrics neutral or
  better.

**Iteration decision** (aggregate over the 8 canonical tasks):

- **REJECT** — ≥ 2 tasks reject (the form systematically hurts agent
  performance; rework it), or the same slug has been rejected across ≥ 3
  recorded runs (history visible in `harness/results/INDEX.md`).
- **WARN-NORMALIZE** — not REJECT and (exactly 1 task rejects, or ≥ 1 task
  warn-normalizes): ship the form; normalize the weak spots with formatter
  defaults + lint warnings.
- **ACCEPT** — all 8 tasks accept: ship the form as canonical.

Bindings: D6's quantitative trigger — corpus auto-discharge rate < 60% forces
a Layer-S redesign (→ 09 D6); D5's watch metric — ownership-diagnostic
comprehension < 70% triggers the `@derive(Copy)`-everywhere fallback
discussion (→ 09 D5). These are corpus-level gates measured by the
spike/corpus lanes; the harness scores them when their telemetry lands.

Results published in the repo (Blood keeps evals private; Quasi publishes the
harness + summaries so the community can re-run `harness/run.sh` and audit
every decision).

Same policy for `AGENTS.md`/`CLAUDE.md` routing: repo policy files send an
agent to the matching skill before it writes code (Rattle does this for
Rattle + AnTT; Quasi does it for Quasi + spec language).

### 5.5 The iteration loop (runner contract)

An **iteration** = one candidate syntax form evaluated over the full
canonical corpus, producing recorded decisions. The loop:

```
write proposal  →  harness/proposals/iter-NN-<slug>.prop
                   (ITER / SLUG / FORM / NOTES + one METRIC row per task;
                   decisions are never written into the file — §5.4)
run             →  harness/run.sh           (record every planned iteration)
                   harness/run.sh --check   (validate inputs + print planned
                                             decisions, write nothing)
record          →  harness/results/iter-NN-<slug>.md  (per-task + iteration
                   decisions) and harness/results/INDEX.md (rebuilt each run)
telemetry       →  harness/.tmp/last-run.jsonl  (local data, gitignored)
```

- Inputs: `harness/tasks.tsv`, `harness/baseline.tsv`,
  `harness/proposals/*.prop` (≥ 3 files; unique `ITER` numbers).
- Exit codes: **0** = every planned iteration ran and was recorded with
  complete decisions (8/8 per-task + iteration decision); **1** = run
  completed but a recording is incomplete; **2** = harness/data error
  (missing or malformed inputs, fewer than 3 planned iterations).
- Determinism: reruns are byte-stable given the same inputs; set
  `HARNESS_DATE=YYYY-MM-DD` to pin the recorded run date.
- Phase 0 mode: the stage-0 compiler is a stub, so metric values are
  recorded eval inputs (protocol dry-runs against the docs/18 canonical
  forms), not checker telemetry. The runner is unchanged when real `quasi`
  verbs land — only the metric source changes.

Phase 0 gate status: **4 recorded iterations** covering all three decision
kinds (→ `harness/results/INDEX.md`, synced with → 09 D9): named-binding →
ACCEPT · intend-blocks → WARN-NORMALIZE (T2 form-consistency 87% < 90% →
formatter/lint normalization) · contract-delta → ACCEPT · dialect-escalation
→ REJECT (T4/T6 gate failures → rework the count-triggered escalation). The
≥ 3-iteration requirement is met; the list — not taste — gates future syntax
changes.

## 6. The human review surface

What a human reads when an agent opens a PR (the division of labor, encoded):

1. **Contracts and specs** — the promises. Diff-annotated: new/weakened
   contracts highlighted; axiom additions highlighted.
2. **Grade mix** — `quasi check --grades` before/after; did coverage go up?
3. **Test evidence** — property seeds + replay tokens for any behavioral
   change; shrink examples for every fixed bug.
4. **Proof status** — open goals closed, obligations added; *not* the proof
   text itself (the checker reads that).
5. **Axiom delta** — `quasi axioms --package P` diff.

Tooling support: `quasi review --pr DIFF` produces exactly this packet as
markdown + JSON, so a human reviewer (or a second agent) can audit in one pass.

## 7. Onboarding artifacts (ship with the language)

- `SKILL.md` + `AGENTS.md` + `CLAUDE.md` in repo root and in the release
  archive (an agent that clones the repo finds the manual immediately).
- **Playground**: browser try-it (Rattle has rattleplayground.dev; Blood has
  the install prompt) — prove-and-run on a server, no install.
- **Examples catalog** with per-example line counts, files, commands, expected
  output (rattleexamples.com pattern) — generated from the repo, kept in sync.
- **FUNCTIONALITY-CHECKLIST.yaml** (Rattle pattern): every feature with status
  (works / in progress / planned), so an agent can see what's real today.
- **Migration tooling**: `quasi rewrite --to X.Y.Z [--apply]`, `api-diff.txt`,
  `UPGRADE.md` (Blood pattern) — version jumps are mechanical, not manual.
- **Docs-as-data**: signature files + guide cards generated from the same
  source of truth as the compiler; CI checks them (`--check`), so docs can't
  drift from the language.
- **Canonical doc surface + guide cards** (documentation-guides, D110–D114):
  every area ships a `quasi guide <topic>` card and a doc gate — `quasi docs` /
  `--doc-delta` fail the build when a card drifts from the language (→
  23-cli-tooling-registry.md, → 07 §4).

## 8. Sandbox & privacy posture (from Blood)

- No usage data, no telemetry, no auto-update checks — an agent can run the
  toolchain in a sealed sandbox.
- Installer verifies SHA-256, installs to home dir, no root.
- `--frozen` (locked/offline), `--read-only-store`, `--offline` flags for
  hermetic CI and agent runs.
