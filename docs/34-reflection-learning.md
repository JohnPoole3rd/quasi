# Quasi: Reflection & Learning

**Thesis: reflection completes the cognitive loop.**
observe → intend → plan → act → verify → **reflect** — every step now carries a
declared, content-addressed, drift-verifiable artifact. The KB named the loop
step (`reflect` body scaffold, 10 §11) but had no artifact column: no record
shape, no obligation, no drift flag, no verdict kind. This note supplies the
layer by extending two landed seams — the `reflect` block (authoring surface)
and the 11 §5 store record family (storage surface). **No new item kind, no
ordinal claim, no new CLI verb.**

Boundary rule (L7): Quasi owns *"is this reflection artifact well-declared,
consistent with verification outcomes, and drift-verifiable?"*; the harness owns
*"what should the agent learn?"*.

## 1. Language surface — reflection artifacts

**Artifact 1 — reflection record** (third shape of the 11 §5 family, after
`decision`/`attempt`; a store fact, not a source item). Mirrors the
decision/attempt envelope exactly (same `id`/`actor`/`about`/`verified` slots),
adding reflection-specific slots:

```text
reflection {
  id:         ref-4c91…              // content-addressed (hash of about+learned+changes+pays_down+reflects)
  actor:      agent:session-42 | human:jane
  about:      pub fn paginate        // stable symbol ID — same slot as decision/attempt
  reflects:   [ob-77b2…, tst-1a04…]  // REQUIRED: verdict hashes being reflected on
  learned:    "empty final page when rows % per_page == 0 — the +1 bound needs a guard"
                 // or "none — verdict batch confirmed the contract as stated" (a valid declared outcome)
  changes:    [hu-5e27…]             // heuristic-update artifacts proposed (may be empty)
  pays_down:  [{ gap: "std.http.Router", close: "add ensures to 3 of 6 fns",
                 cost: "~3 obligations, auto-dischargeable" }]   // debt-paydown slot family
  supersedes: ref-2b08…              // optional — replaces an earlier reflection on the same about
  verified:   tier-3 recheck passed, 2026-12-30T09:14Z
}
```

**Authoring seam — extend the `reflect` block with a `learned` clause** (fixed
position, formatter-normalized):

```quasi
reflect learn_pagination {
    learned: "empty final page when rows % per_page == 0 — the +1 bound needs a guard"
    if report.events < window_hours * 60 {
        log.schedule_retry(minutes: 5)?      // runtime adaptation (landed role, unchanged)
    }
}
```

This closes the loop in code: a `learned` clause pre-fills the record's
`learned` slot when the verdict batch lands — exactly the 11 §5 decision
pattern ("rationale is pre-filled from the `intend` block and confirmed or
edited"). A verdict batch with no `reflect` block still gets an auto-emitted
**reflection candidate** (compiler drafts, author approves — 11 §10).
Unconfirmed candidates = open reflection obligations.

**Artifact 2 — heuristic-update artifact** (declared rule change proposed after
reflection; composes with the constraints/policy rule vocabulary):

```text
heuristic_update {
  id:       hu-5e27…
  actor:    agent:session-42
  rule:     lint.cognitive.verify-required   // rule ID — constraints vocabulary
  change:   tighten | loosen | amend | retire
  proposal: "require an anchor on every intend block at contracted+ (was: proved only)"
  rationale:"3 reflection records cited missing anchors as the top cause of contract drift"
  from:     ref-4c91…        // REQUIRED — no rule change without a reflection
  status:   proposed | adopted | rejected | superseded
}
```

Lifecycle composes with 11 §10's speculative-proof pattern: `proposed` is
compiler-recorded and a flagged review event (04 §3c) until accepted;
`adopted`/`rejected` are **harness write-backs** the compiler records but does
not decide. Mirrors "no decision happens without a logged why" → **no rule
change happens without a logged reflection**.

**Artifact 3 — debt-paydown** is a **slot family on the reflection record, not
a record kind** (cheaper; the debt ledger already exists): each `pays_down`
entry cites a debt-ledger gap name + declared close + price; the ledger tracks
`declared → landed → redeclared/superseded`. Flag: if consolidation wants
independent paydown lifecycle, the envelope is compatible.

**Declared vs ad-hoc:** the RL0–RL4 ladder (§5) is the discriminator — RL0 =
ad-hoc (verification happens, nothing recorded/learned); RL1+ = declared (a
record cites the verdict batch). `"none"` is a valid `learned` value — a
verification that confirmed the design without teaching anything new is still
a *declared* fact, preventing ambient-memory false negatives.
## 2. Obligation families

Ledger §5 registers **`reflection-trace`** / **`heuristic-update`** entering the
04 §3b pipeline with structural-hash identity (06 §3: dependency set = cited
verdict hashes / rule IDs / gap names). Four check facets:

| Facet | Family | Holds you to | Failure mode caught |
|---|---|---|---|
| reflection-completeness | reflection-trace | every verdict batch is cited by exactly one current reflection record (or an approved no-lesson record) | ad-hoc post-verification (RL0) |
| reflection-consistency | reflection-trace | record claims match cited store verdicts; cited verdicts exist and belong to `about` | "record exists but lies" (→ 29-governance-audit.md) |
| heuristic-validity | heuristic-update | proposed rule change is conflict-free vs the declared rule set (`policy_conflict`) **and** carries provenance (`from`) | rule change without a lesson; conflicting rules |
| debt-paydown-landing | heuristic-update | declared paydowns are landed or explicitly re-declared/superseded | silent commitment decay |

**Key unification:** reflection records are **dependencies in the invalidation
graph**. A record citing verdict hashes `ob-77b2…` means an edit that
invalidates those verdicts invalidates the record's consistency obligation →
**stale-reflection** drift is detected *structurally*, not by polling — the
06 §3 mechanism applied verbatim ("an edit recomputes hashes transitively and
re-proves only obligations whose statement-or-dependency hash changed").

**Budget posture:** all four facets are pure store lookups + structured
rule-set comparisons — **no solver**, comfortably under the < 1 s loop. Keep
`policy_conflict` decidable (rule changes are declarative, compared against
the declared rule set) so reflection never becomes the loop's bottleneck.

## 3. Drift & coverage

Per-area invocation, area-generic storage (L1/L6): flags on `quasi check`,
coverage rides the debt machinery (L2).

| Surface | Job |
|---|---|
| `quasi check --reflect-delta` | what changed in reflection state since base/`--since`: new/edited records, heuristic updates, paydowns |
| `quasi check --reflect-drift` | what diverged: stale lessons, rule conflicts, unlanded paydowns, coverage holes |
| `quasi check --reflect-coverage` | coverage **view** over the reflection debt dimension (ledger §4a) — invocation convenience, not a third verdict kind (L2) |
| `quasi debt --reflect` | reflection-coverage section: score, trend, named gaps with prices; opt-in ceiling `quasi debt --reflect --budget 80%` (default off, same posture as the debt ceiling) |
| `quasi log` / `show` / `map` | record queries — rides existing verbs; no new verb, no unregistered flag |

`quasi check --next` becomes reflection-aware (proposes the cheapest reflection
close with a price), composing with 11 §8's debt-aware `--next`.

## 4. Machine-readable verdicts

Generic envelope (L1) + per-area store kinds `reflection_verdict` /
`heuristic_verdict` (ledger §6b; additive minor bump, no migration). Store
record kinds `reflection` / `heuristic_update` are additive records in the
11 §5 family.

```json
{ "kind": "drift_verdict", "area": "reflection", "artifact": "reflection_record",
  "entries": [ { "id": "ref-4c91…", "drift": "stale_lessons",
                 "detail": "record cites 2 verdicts invalidated by the 2026-12-30 edit to paginate",
                 "code": "QUASI7603" } ] }

{ "kind": "delta_verdict", "area": "reflection", "artifact": "heuristic_update",
  "entries": [ { "id": "hu-5e27…", "change": "new", "code": "QUASI7610" } ] }
```

`artifact` ∈ `reflection_record` | `heuristic_update` | `debt_paydown`. JSON
`kind` snake_case / prose kebab-case (L6). Coverage never becomes a verdict
kind (L2) — it rides `debt_verdict` with `area: "reflection"`.

## 5. Completeness ladder — RL0–RL4

**Re-anchor (ledger L5/§7, mandatory):** reflection's rungs were briefed
`R0–R4`, which collides with the runtime tiers `R0–R2` (06 §8) →
**`RL0–RL4`**. Cross-cutting measurement column — not a 6th verification tier
(the 5-tier ladder grades *code promises*; a package can be fully proved with
poor reflection). Reflection grades the *learning loop's output* on a
different axis, reported via the debt machinery, opt-in ceiling, not a default
gate.

| Rung | Name | Property |
|---|---|---|
| RL0 | ambient | verification happens, nothing recorded (ad-hoc post-verification) |
| RL1 | reflected | a reflection record cites the verdict batch (`learned` slot; "none" valid) |
| RL2 | adapted | the record proposes ≥1 change (heuristic update or paydown) |
| RL3 | tracked | changes have lifecycle status; paydowns landed or re-declared |
| RL4 | looped | the record cites prior reflections (`supersedes`/`follows`) — learning from learning history |

RL4 is the unification payoff: the agent demonstrably builds on its own
learning history rather than logging in isolation. The ladder is the *metric
vocabulary*; the debt machinery is the *surface*; `--next` prices the cheapest
close. Reporting shape (L5): `tier1: 62%  tier3: 31%  tier5: 7%  |
reflection: RL1 58%, RL3 22%, RL4 8%`.

## 6. Diagnostic bands

Ledger §3b: primary **760x–769x** (reflection & learning, within the 7###
toolchain/quality family — reflection records are store/toolchain artifacts);
dormant fallback **4020x–4049** (reflection as a learning/effort-budget concern
within 40xx budgets; clear of streaming 4050–4059 and query 406x–409x).
Promote the fallback only if 76xx is taken — re-run the §3 collision audit
first (ledger §11 item 4).

| Code | Meaning |
|---|---|
| QUASI7601 | reflection-record completeness — verdict batch without a current record |
| QUASI7602 | reflection-record consistency — claims don't match cited verdicts (lies) |
| QUASI7603 | stale reflection — cited verdicts invalidated by edit |
| QUASI7610 | heuristic-update provenance — no `from` reflection record |
| QUASI7611 | heuristic-update conflict — `policy_conflict` with declared rule set |
| QUASI7612 | heuristic-update lifecycle — adopted without rationale / broken supersession |
| QUASI7620 | debt-paydown mismatch — gap name not in debt ledger |
| QUASI7621 | unlanded paydown — declared but not landed/re-declared |
| QUASI7630 | reflection coverage gap — RL0 surface |
| QUASI7631 | lesson without rule change — same lesson cited ≥N×, 0 heuristic updates (re-learning waste) |
| QUASI7632 | reflection drift — delta/drift divergence beyond the above |

Codes assigned once, never reused; causal-trace anatomy (11 §12) for all.

## 7. Worked example — one verdict batch, end to end

```text
verdict batch lands:  tier-3 checks on pub fn paginate (ob-77b2…, tst-1a04…)

candidate:  compiler auto-emits a reflection candidate (no reflect block in source)
            → open reflection obligation until confirmed (RL0 → RL1 gate)

record:     ref-4c91… cites ob-77b2…, tst-1a04…
            learned: "empty final page when rows % per_page == 0 — the +1 bound needs a guard"

changes:    hu-5e27… — tighten lint.cognitive.verify-required: require an anchor on
            every intend block at contracted+ (status: proposed → flagged review event)

pays_down:  { gap: "std.http.Router", close: "add ensures to 3 of 6 fns",
              cost: "~3 obligations, auto-dischargeable" }   (status: declared → landed)

debt view:  quasi debt --reflect
              reflection-coverage: 62% (was 55% last session, +7)
                covered: 19 of 31 verdict batches cited by a reflection record
                gap: pub fn handle_request — tier-3 verdicts landed, no reflection record
                     cheapest close: 1 reflection record (learned + changes; ~2 lines)
                gap: 3 lessons without heuristic updates — "always bound the chunk loop"
                     (3× cited, 0 rule changes)                     → QUASI7631
                     cheapest close: 1 heuristic update on rule lint.loop-bound
                     (or mark no-change with rationale)
```

## 8. Language-vs-harness boundary

| Quasi (compiler) | Harness (orchestration) |
|---|---|
| Defines the reflection/heuristic_update record schema | authors lesson *content* |
| Auto-emits reflection candidates on verdict batches (drafts, 11 §10) | decides which lessons to apply |
| Checks completeness/consistency/validity/paydown as obligation families | decides heuristic **adoption** (compiler records `adopted`, doesn't decide) |
| Stores records as content-addressed verdicts; invalidation graph over cited hashes | commits to paydowns; sets reflection-coverage ceilings |
| Reports delta/drift/coverage | adjusts autonomy per learning trajectory |

Rule of thumb: *"what should the agent learn?"* → harness; *"is this reflection
artifact well-declared, consistent with verification outcomes, and
drift-verifiable?"* → Quasi. **No new CLI verb** — reflection rides `check`
(delta/drift), `debt` (coverage), `log`/`show`/`map` (queries), `review --pr`
(handoff packet — the collaboration surface's handoff carries `reflections:` /
`heuristic_updates:` / `paydowns:` slots so a compacted session replays what
was *learned*, not just what was chosen, → 31-collaboration.md).

## 9. Decisions (ledger §2 renumbered)

| ID | Decision |
|---|---|
| **D295** | Reflection record = third shape of the 11 §5 store record family; `reflect` block gains a `learned` clause; auto-candidate emission on verdict batches; `"none"` is a valid learned value |
| **D296** | Heuristic-update artifact + lifecycle (`proposed → adopted/rejected → superseded`); adoption is a harness write-back; `policy_conflict` check |
| **D297** | Debt-paydown = slot family on the reflection record + reflection-coverage section in the debt machinery (ride-debt stance, L2 — no dedicated coverage verdict kind) |
| **D298** | Reflection obligation families `reflection-trace` / `heuristic-update` (ledger §5) in 04 §3b — completeness/consistency/heuristic-validity/paydown-landing facets — with structural-hash identity + invalidation-graph dependency over cited verdict hashes |
| **D299** | `--reflect-delta` / `--reflect-drift` / `--reflect-coverage` on `check` (ledger §4a); coverage scores ride the debt machinery (view, not verdict kind); record queries ride existing `log`/`show`/`map` — no new verb |
| **D300** | Reflection ladder **RL0–RL4** as cross-cutting measurement column (re-anchored from `R0–R4`, ledger §7 — collision with runtime tiers `R0–R2` dissolved); reported via debt machinery; opt-in ceiling; not a 6th verification tier |
| **D301** | Diagnostic band **760x–769x** primary (reflection & learning), fallback **4020x–4049** dormant (record both per allocation convention); promotion re-runs the §3 collision audit |

## See also

- → 18-consolidation-ledger.md (L1/L2/L5; §3b bands, §4a flags, §5 families, §6b verdict kinds, §7 RL column + mandatory re-anchor)
- → 04-verification-system.md §3b (obligation pipeline) · → 05-agent-workflow.md §5 (eval probe: verdict batch → record → heuristic update → paydown) · → 06-compiler-architecture.md §2/§3 (store, invalidation)
- → 11-new-ideas.md §5 (decision log), §8 (debt machinery), §10 (compiler drafts, author approves) · → 10-pseudocode.md §11 (`reflect` scaffold)
- → 31-collaboration.md (handoff packets replay learned lessons) · → 33-structural-evolution.md (refactor sessions cite learned lessons) · → 29-governance-audit.md (rule vocabulary, "record exists but lies")
