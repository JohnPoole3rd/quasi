# Quasi: Collaboration & Workflows

**Thesis: collaboration is a compile-time fact.** A handoff, a role binding, a
delegation, a store-branch merge — each is a declared store artifact the checker
holds you to, exactly as a contract or an axiom is. Quasi has the primitives
(store branches `--store-branch`, `intend` blocks, the decision log, review
events, fleet verification D17) but lacked a **unifying named layer** making
*how collaborators share a store, hand off work, bind roles, and delegate
reviews* declared, content-addressed, drift-verifiable. This note names that
layer — **the Collaboration Surface** — built entirely by extending existing
seams (decision-log record family, store, obligation pipeline, CLI registry,
ladder table); no new subsystem.

Boundary rule (L7): Quasi owns *"is this collaboration artifact well-declared,
consistent, drift-verifiable?"*; the harness owns *"who does what, when, at
what autonomy?"*.

## 1. The named layer

Five coordinated pieces, each grounded in an existing KB seam:

| Piece | Extends | New? |
|---|---|---|
| Record shapes `handoff` / `role_binding` / `delegation` | 11 §5 decision-log family (`decision`/`attempt`) | record shapes only — **no new slot-pattern kind** |
| Obligation families | 04 §3b pipeline + 06 §3 invalidation graph | 2 named families (ledger §5) |
| Store-branch discipline (base + merge classification) | 06 §2 store + `--store-branch` | declared facts |
| Drift flags + query surface | 06 §6 CLI registry (L6 drift convention) | `--collab-delta` / `--collab-drift` |
| Verdicts + ladder column | 06 §2 / 05 §4.2 + L5 tier×dimension | envelope verdicts + `COL1–COL5` column |

## 2. Language surface — record-only default

**Stance: record-only.** Collaboration adds three record shapes to the 11 §5
decision-log family (content-addressed store records, auto-recorded, queryable)
— no new kinds, no ordinal claim staked.

```text
handoff {
  id:      hof-9e2b…                       // content-addressed (06 §2)
  actor:   agent:session-42 | human:jane   // identity vocabulary — referenced, not re-declared
  about:   page.api                        // stable symbol IDs / module paths
  branch:  collab/page-redesign            // --store-branch value (06 §2)
  state:   { tier: contracted, open: [ob-3f…, ob-9a…] }  // verdict snapshot — MUST match store
  why:     "paginate law proof — see intend block + dec-8f3a…"  // pointer, never restatement
  next:    "finish PageApi.laws; ob-3f…, ob-9a… open"    // non-vacuous
  to:      role:reviewer                   // role binding (identity vocabulary)
}
```

```text
role_binding {
  id:      rb-4c1d…
  actor:   agent:session-42
  role:    author | reviewer | approver | integrator   // FROM identity vocabulary — never re-declared here
  branch:  collab/page-redesign
  surface: [page.api, page.mod]            // items/kinds the role may touch
}
```

```text
delegation {
  id:       del-77aa…
  from:     agent:session-42               // must HOLD the role per role_binding (validity)
  to:       agent:session-99
  role:     reviewer
  about:    page.api
  branch:   collab/page-redesign
  approval: appr-…                         // POINTER to governance approval record — reference, not duplication
}
```

Composition discipline: `handoff.why` **points into** the `intend` block
(→ 11) + decision log; `*.role` **references** the identity vocabulary (→ 03,
identity fold); `delegation.approval` **points at** the governance approval
record (→ 29-governance-audit.md). The layer declares *binding* and *transfer*,
never *identity* or *approval mechanics*.

**Optional source hook** (ergonomic, not mandated): a `handoff` clause slots at
the tail of the INTENT zone — after `intend`, before `requires` — declaring a
surface's handoff expectation. No new L4 zone, no new kind:

```quasi
pub fn paginate(rows: Vec<Row>, per_page: u8) -> Vec<Vec<Row>>
    intend  { goal: "split rows into page-sized chunks" }
    handoff { next: "finish law proof; ob-3f…, ob-9a… open" }
    requires { per_page > 0 }
    ensures  { result.len() <= rows.len() / per_page + 1 }
{ … }
```

Handoffs are about *work sessions*, not single items, so record-only stays the
default.

## 3. Store-branch discipline — the keystone

`--store-branch` makes the cache branch-aware (06 §2), but branch naming/base/
merge discipline was unspecified — parallel work was unverifiable at the
collaboration level. Three declared-fact additions close the gap, reusing
landed classification machinery:

1. **Branch as declared fact.** A collaboration branch declares (in the store):
   its **base** (the default-branch state forked from), its **role_bindings**,
   its **merge intent**. Store records, not harness state — the compiler records
   them; the harness decides which branch to work on.
2. **Merge classification — additive vs breaking.** Classified by the same diff
   machinery powering `--contract-delta` and `--version-impact`:

| Merge signal | Classification |
|---|---|
| New items/verdicts only; no contract weakening; no axiom added; no role-surface change; no base divergence | **additive** |
| Any contract weakening, axiom addition, role-surface change, or base divergence | **breaking** |

Additive merge → no review event required. Breaking merge → review event
(04 §3c) + decision entry (11 §5), exactly as a contract weakening. Composes
with the distribution (→ 21-distribution-registry.md) and streaming
schema-evolution (→ 27-event-streaming.md) additive/breaking vocabulary — same
discipline, lifted from package/schema level to branch level. No new
classification system.
3. **Branch-consistency obligation (D276).** Two collaborators' verdicts on the
   same input hash **must agree** — author-agnostic verification (→ 11 §6
   fleet) lifted to the branch level. A proof is valid iff it checks against
   the same MIR hash, whoever produced it, on whichever branch. This extends
   **D17** (store concurrency: leases by obligation hash, first-writer-wins,
   hash dedupe) with the verification counterpart its mechanism currently
   lacks. A violation is a `branch-consistency` obligation failure
   (QUASI3036), not a managed conflict.
## 4. Obligation families

Ledger §5 registers two named families entering the 04 §3b pipeline with
structural-hash identity (06 §3): **`branch-consistency`** and
**`collab-handoff`**. Seven check facets:

| # | Facet | Family | Holds you to |
|---|---|---|---|
| 1 | handoff-completeness | collab-handoff | record carries what/state/why/next/to; `next` non-vacuous |
| 2 | handoff-consistency | collab-handoff | claimed `state` matches the store's verdicts at handoff time |
| 3 | handoff-continuity | collab-handoff | every open obligation addressed in `next` or explicitly deferred with a decision entry |
| 4 | role-conformance | collab-handoff | branch work matches bound role's `surface`; verdicts attribute to the bound role |
| 5 | delegation-validity | collab-handoff | delegator holds role; approval pointer exists where policy requires |
| 6 | branch-consistency | branch-consistency | same input hash ⇒ agreeing verdicts across branches |
| 7 | merge-discipline | branch-consistency | merge classified; breaking merges carry review event + decision entry |

Invalidation graph (06 §3): collaboration records become nodes — editing a
`role_binding` invalidates that branch's role-conformance; editing a `handoff`
invalidates its completeness/consistency/continuity; a merge invalidates
merge-discipline for the affected surface. Narrow edit re-proves narrow
subgraph. Auto-discharge posture (04 §3b step 3): completeness/continuity/
consistency are structural (field presence, snapshot-vs-store equality) and
discharge silently; only genuine mismatches surface as open goals.

## 5. Drift & coverage

L6 convention: `--<area>-delta` = what changed; `--<area>-drift` = what
diverged. Area = `collab`. Coverage rides the debt machinery (L2) — no third
verdict kind.

| Surface | Job |
|---|---|
| `quasi check --collab-delta` | what changed since last check: new/edited handoffs, role-binding changes, delegations, branch merges |
| `quasi check --collab-drift` | what diverged: state mismatch, role-conformance violation, branch-consistency violation, unlogged collaboration change |
| `quasi debt --collab` | coverage view: handoff-completeness rate, role-binding coverage, delegation-validity rate; named gaps with prices ("handoff hof-9e2b lacks `next`"); ceiling `quasi debt --collab-budget N%` |
| `quasi log --handoffs` | query surface (ledger §4b) — no new verb; `quasi review --pr` folds handoff continuity into the review packet |

Composition, not duplication: `--intent-drift` stays intent-specific; a handoff
whose `why` points at a drifted `intend` block fires **both** flags — they
cross-link, they don't overlap. `quasi check --next` becomes
collaboration-aware: *"handoff hof-9e2b lacks `next`; adding it costs 1 field"*.

## 6. Machine-readable verdicts

L1 generic envelope — two kinds, area discriminator, one parser:

```json
{ "kind": "delta_verdict", "area": "collaboration", "artifact": "handoff",
  "entries": [ { "change": "new", "id": "hof-9e2b…", "branch": "collab/page-redesign" } ] }

{ "kind": "drift_verdict", "area": "collaboration", "artifact": "role_binding",
  "entries": [ { "code": "QUASI3033", "detail": "work on branch outside bound role's surface", "fixes": [ … ] } ] }
```

`artifact` ∈ `handoff` | `role_binding` | `delegation` | `branch`. Ledger §6b
allocates **no per-area collab store verdict kind** — collaboration is exactly
the area the envelope was built for (four heterogeneous artifacts; the
`artifact` discriminator preserves per-artifact granularity without kind
proliferation). Verdicts are store-recorded per structural hash (L1
storage/invocation split): *storage* = delta/drift verdicts in the store
(06 §2, schema-versioned, additive minor bump); *invocation* = the `--collab-*`
flags on `check` (06 §6).

## 7. Completeness ladder — COL1–COL5

L5: collaboration is a **cross-cutting column**, reported alongside the 5-tier
ladder on `quasi check --grades` and `quasi debt` — not a rung set, not folded
into governance or debt. Ledger §7 prefix: `COL1–COL5`.

| Rung | Property |
|---|---|
| COL1 — declared | `handoff` record declared for the surface (what/state) |
| COL2 — bound | `role_binding` recorded; delegation validity where responsibility transfers |
| COL3 — consistent | handoff state snapshot matches store verdicts |
| COL4 — branch-verified | branch-consistency (parallel verdicts agree) + merge classification |
| COL5 — merge-disciplined | breaking merges carry review events + decision entries; `--collab-drift` clean |

Reporting shape (L5): `tier1: 62%  tier3: 31%  tier5: 7%  |  collab: COL2 40%,
COL4 15%, COL5 6%`. Why a column: collaboration artifacts are not verification
tiers — they're a concern every tier's verdict participates in (a handoff
snapshots tier-mix state; role-conformance checks verdict attribution;
branch-consistency checks verdict agreement). Folding into governance would
lose the handoff/role/branch artifacts; folding into debt would lose the
declared-artifact quality. The column composes with both: delegation references
approval records (governance), coverage rides `debt --collab`.

## 8. Diagnostic bands

Ledger §3b: primary **3030–3039** (sits inside the 3### ownership family —
collaboration is structurally adjacent to ownership: handoff = transfer of
responsibility, role binding = scope, delegation = authorized transfer);
dormant fallback **16xx** (promote only if 3030s taken, per the allocation
convention — ledger §11 item 4: re-run the §3 collision audit before
promotion).

| Code | Diagnostic |
|---|---|
| QUASI3030 | handoff-incomplete (record lacks what/state/why/next/to) |
| QUASI3031 | handoff-state-mismatch (claimed state ≠ store verdicts at handoff) |
| QUASI3032 | handoff-continuity (open obligations unaddressed, no deferral decision) |
| QUASI3033 | role-binding-violation (branch work outside bound role's surface) |
| QUASI3034 | role-unbound (branch has work but no role_binding record) |
| QUASI3035 | delegation-unauthorized (delegator lacks role, or approval missing where required) |
| QUASI3036 | branch-consistency-violation (verdicts disagree on same input hash) |
| QUASI3037 | merge-unclassified / breaking-merge-without-review |
| QUASI3038 | collab-drift (collaboration state changed without a decision-log entry) |
| QUASI3039 | collab-coverage-gap (handoff/role/delegation lacking required properties — warning) |

Codes assigned once, never reused; causal-trace anatomy (11 §12) for all.

## 9. Worked example — one branch, end to end

```text
branch collab/page-redesign
  base:  main@sh-4f21…                          (declared at branch creation)
  role_binding rb-4c1d: agent:session-42 = author, surface [page.api, page.mod]

work:   paginate gains a law proof; verdicts land (tier-3, ob-3f… discharged)

handoff hof-9e2b:
  state: { tier: contracted, open: [ob-9a…] }   ← matches store ✓ (COL3)
  next:  "finish PageApi.laws; ob-9a… open"     ← non-vacuous ✓

merge to main: new items + verdicts only, no contract weakened, no axiom added
  → additive ✓ — no review event required (COL5 discipline satisfied by absence)

drift case: agent:session-99 commits on the same branch without a role_binding
  → QUASI3034 role-unbound — work exists, no role declared; --collab-drift surfaces it
```

## 10. Language-vs-harness boundary

| Concern | Quasi (compiler) declares/checks/records | Harness owns (orchestration) |
|---|---|---|
| Handoff | record shape + completeness/consistency/continuity checks | when to hand off; which collaborator |
| Role binding | surface × branch × role declaration + conformance check | which role an agent holds; assignment |
| Delegation | validity check (authorized? approval pointer present?) | whether to delegate; autonomy level |
| Store branch | base + merge classification as declared facts | branch-creation strategy; conflict policy |
| Branch consistency | verification that verdicts agree on same input | which branch to work on; fleet scheduling |
| Fleet (D17) | lease/dedupe mechanism + collaboration verdict records | fleet coordination; supervisor driving |

The compiler never decides *who does what*; it holds collaboration artifacts to
the same declared-fact standard as contracts and axioms.

## 11. Phase-0 collaboration surfaces — where the layer lives in the repo

The Collaboration Surface is not a future-tense design: phase 0 already wires
its declared-fact discipline into the repo's contribution surfaces. The map
below is the sync contract — when any of these files moves, this table moves
with it (doc-sync travels with the change, CONTRIBUTING §4).

| Surface piece | Phase-0 repo surface | Sync fact |
|---|---|---|
| `handoff` discipline | [CONTRIBUTING.md](../CONTRIBUTING.md) §1 (branch & PR flow) | one PR = one idea, focused branch, PR body carries what/why/checks + decision record — the human-side `handoff` record: `why` points at evidence, never restates it |
| `role_binding` | CONTRIBUTING §1 branch naming | agent lanes use Kongchi naming `kongchi/<run>/<lane>`; human branches free-form (`feat/…`, `fix/…`, `docs/…`) — the branch *is* the declared role surface |
| `delegation` + review | [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) §1/§3 | role pairing (human reviews specs/contracts, checker reads proofs); disputes are recorded as decision entries (date · decision · rationale · evidence · status), not resolved in thread |
| decision log | CONTRIBUTING §3 (decision-record convention) | **decisions are recorded, not absorbed** — syntax/form: reject / warn-normalize / accept computed mechanically by `harness/run.sh` from [harness/protocol.md](../harness/protocol.md) §5 thresholds (evidence in `harness/results/`, ≥ 3 iterations, never hand-edited into proposal files); gate decisions: `decisions/` ledger mirroring [18-consolidation-ledger.md](18-consolidation-ledger.md) §12; spec/stance: ledger wins over note — fix the note, outcomes logged in [09-open-questions.md](09-open-questions.md) |
| merge classification (§3) | CONTRIBUTING §1.3–4 + repo gates | additive ↔ **accept/warn-normalize** (ship as-is or normalize via formatter + lint); breaking ↔ **reject** posture (review event + decision entry). Same mechanical vocabulary, branch level |
| diagnostics (3030–3039, §8) | guide-card system (docs-as-data) | every diagnostic code lands in its topic guide card (`guides/NN-<topic>.md`, served by `quasi guide <topic>`, registered in the [SKILL.md](../SKILL.md) §9 registry); codes assigned once, never reused |
| harness decision conventions | [harness/protocol.md](../harness/protocol.md) §5/§7 | reject / warn-normalize / accept at task level, REJECT / WARN-NORMALIZE / ACCEPT at iteration level, computed from recorded metrics — the exact decision posture §2 and D279 adopt for collaboration verdicts |

Two invariants the phase-0 surfaces enforce that this layer inherits:

1. **Mechanical, not editorial.** Harness decisions are computed from
   thresholds, not written by hand; likewise a collaboration verdict
   (additive/breaking merge, `--collab-drift` finding) must be derivable from
   recorded store facts — a hand-written verdict with no backing evidence is a
   CoC §2 "evidence-free assertion" failure.
2. **Record, then merge.** Both CONTRIBUTING and this layer require the
   decision record to exist *before* merge: failing checks do not merge, and a
   breaking merge without a review event + decision entry is QUASI3037.

## 12. Decisions (ledger §2 renumbered)

| ID | Decision |
|---|---|
| **D274** | Collaboration Surface as named layer: `handoff`/`role_binding`/`delegation` extend the 11 §5 record family; no new slot-pattern kind; optional `handoff` clause flagged; composition = reference, never re-declare (identity/governance/intend) |
| **D275** | Store-branch discipline: branch declares base + role_bindings + merge intent; merges classified additive/breaking via existing diff machinery; breaking merges require review event + decision entry |
| **D276** | Branch-consistency obligation: author-agnostic verification lifted to branch level — same input hash ⇒ agreeing verdicts; extends D17 mechanism with its missing verification counterpart |
| **D277** | Collaboration obligation families: `branch-consistency` / `collab-handoff` (ledger §5) enter 04 §3b with structural-hash identity in the 06 §3 invalidation graph; seven check facets |
| **D278** | Drift/coverage surface: `--collab-delta` / `--collab-drift` on `check`; `debt --collab` coverage (rides debt, L2); `--handoffs` on `log`; diagnostic band 3030–3039 (fallback 16xx dormant) |
| **D279** | Verdict stance + ladder column: generic envelope `delta_verdict`/`drift_verdict` with `area`+`artifact` discriminators, snake_case kind / kebab-case prose, store-recorded (additive minor bump); `COL1–COL5` cross-cutting column (L5), composes with governance + debt without being absorbed |

## See also

- → [CONTRIBUTING.md](../CONTRIBUTING.md) (branch & PR flow, checks, decision-record convention, house rules) · → [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) (expected behavior mapped to the contribution flow) · → [harness/protocol.md](../harness/protocol.md) (reject / warn-normalize / accept thresholds, §5)
- → [SKILL.md](../SKILL.md) §9 guide registry (docs-as-data: every 3030–3039 code documented in its guide card)
- → 18-consolidation-ledger.md (L1/L2/L5/L6/L7; §4a/§4b flags, §5 families, §7 COL column)
- → 04-verification-system.md §3b (obligation pipeline), §3c (review events)
- → 06-compiler-architecture.md §2 (store), §3 (invalidation), §6 (CLI registry)
- → 11-new-ideas.md §5 (decision log), §6 (fleet verification)
- → 29-governance-audit.md (approval records) · → 32-embedding-sdk.md (handoff packets carry embed state) · → 33-structural-evolution.md (merge classification shares additive/breaking vocabulary) · → 34-reflection-learning.md (handoffs replay learned lessons)
