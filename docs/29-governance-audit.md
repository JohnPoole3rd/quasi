# Quasi: Governance & Audit

Design center: **policy-as-contract.** The KB has strong governance
*primitives* scattered across five seams — review events (→ 04 §3c), the
decision log (→ 11 §5), the axiom register (→ 04 tier 5), verification-debt
ceilings (→ 11 §8), contract-delta triggers (→ 03 §5) — but **no unifying
named layer**: nothing declares *what rule* a change satisfies, *who approved
it*, or whether the record is complete and consistent with the change it
claims. This note unifies them: governance rules declared as contract-bearing
items, enforced by named obligation families, recorded as content-addressed
store facts, measured by the existing debt machinery. The compiler declares,
checks, and records; the harness owns the decisions (L7, → 18 §1).

## 1. Language surface

### 1a. `policy` — a base item kind (L3; slot pattern → 10 §2)

A policy is a **named, contract-bearing rule about changes**, not about one
item's behavior — so it cannot be a clause on fn/struct; it is a package-scope
declaration. `policy` is one of the 16 base kinds (→ 18 §1 L3). It **specializes
the constraints-policies rule vocabulary** (D37–D41, → 18 §2a): constraint +
governance effect (review-event wiring + decision-log recording), *not* a
parallel system — the general rule taxonomy and scoping vocabulary belong to
the constraints lens; this note stakes only the governance-specific member.

```quasi
// src/page/policies.quasi — governance artifacts are declared items
pub policy migration_needs_review
    when    { contract_delta weakens }                  // trigger — Layer S predicate over change facts
    ensures { migration carries: what, why, decision_ref }
    gate    { approval: human | agent:lead }            // blocks until an approval record exists
    ceiling { unresolved_review_events <= 0 }           // debt-style ceiling (→ 11 §8)

pub policy public_api_tier3_floor
    when    { item is pub fn in pub service }
    ensures { tier >= 3 }                               // no gate → hard enforcement at the ship gate

pub policy axiom_addition_registered
    when    { axiom added }
    gate    { approval: agent:lead }
    ensures { axiom_record registered + rationale }     // composes QUASI2100
```

Fixed clause order (low choice entropy, → 10 §2): `when` (trigger) →
`requires` (optional precondition — rare; a policy governs a *change class*,
not a caller) → `ensures` (postcondition) → `gate` (optional approval
checkpoint) → `ceiling` (optional metric ceiling).

### 1b. Approval gate — a `gate` clause, not a kind

`gate { approval: <kind> }` declares the **kind** of approver (`human`,
`agent:lead`, `auto`). The compiler checks *presence and shape* of the approval
record; the harness resolves *identity and authority*. A gated policy violation
**is** a review event (→ 04 §3c); the gate is what makes the review event
**blocking** — "cannot land without approval" vs merely "flagged". Today
`--contract-delta` *flags* a weakening but nothing declares *what must happen
next*; the `gate` clause is that declaration.

### 1c. Audit trail as store facts (→ 06 §2 machinery)

Audit records are **generated** store entries — no source syntax. They join
`decision`/`attempt` (→ 11 §5) as a third store fact class: content-addressed,
keyed by input hash, schema-versioned, branch-aware (`--store-branch`),
prunable with the cache. `why` is pre-filled from the `intend` block (same
auto-fill the decision log uses, → 11 §1), then confirmed/edited:

```
audit_record {
  id:       aud-9c1f…                 (content-addressed)
  about:    pub fn paginate           (stable symbol ID)
  change:   ensures weakened: "result.len() > 0" → "result.len() >= 0"
  why:      "last page may be empty — callers filter; see intend block"
  decision: dec-8f3a…                 (→ decision log: the why-chosen narrative)
  approval: app-2e7d…                 (→ approval_record, when a gate fired)
  policy:   pol-migration-needs-review (which policy triggered)
  verified: tier-3 recheck passed, 2026-12-30T09:14Z
}

approval_record {
  id:     app-2e7d…
  gate:   pol-migration-needs-review
  change: <hash of the gated change — content-addressed>
  by:     human:jane                  (kind + identity; harness resolves identity)
  when:   2026-12-30T09:14Z
}
```

The audit trail is the *what-changed* spine; the decision log is the
*why-chosen* narrative; they cross-link by content-addressed id. An axiom
addition fires `axiom_addition_registered` → produces an `audit_record` →
enumerates in `quasi axioms`: the audit trail is the *history* behind the
register's *current state*.

**Declared-governed vs ad-hoc-convention:** a change is *declared-governed*
iff a `policy` item's `when` trigger matches it and the resulting obligation
discharges (or an approval record satisfies a gate). Everything else is
*ad-hoc convention* — legal but invisible to the checker, unenforceable,
un-auditable. `--governance-drift` (§3) is what surfaces the difference.

## 2. Obligation families (→ 04 §3b; registered names → 18 §5)

Two registered families with entry kinds; identity = structural hash of
(policy statement + governed-surface hash + solver version/config) — an edit
re-proves only obligations whose statement-or-dependency hash changed, not the
package (→ 04 §3b step 5, → 06 §3):

| Family (registered) | Entries | Fires when | Discharges when |
|---|---|---|---|
| `policy-conformance` | `policy-discharge`, `audit-completeness`, `approval-presence` | a policy's `when` trigger matches the current change; a review event / breaking change / axiom addition occurs; a `gate` clause is active on a matching policy | the policy's `ensures` holds over the change; a complete `audit_record` exists (what/why/decision_ref, non-trivial); a valid `approval_record` exists for the change hash |
| `policy-precedence` | `policy-coverage`, `policy-conflict` | a change class has no matching policy; two policies' `ensures` are mutually unsatisfiable | at least one policy covers the class, or a deliberate exemption is declared; the conflict is resolved (one policy yields, or scope narrowed) |

These slot into → 04 §3b step 2 alongside precondition/postcondition/operator/
invariant/law obligations — **no new subsystem**, just new named obligations
over the existing MIR substrate.

**Composition stance (composes with constraints-policies D37–D41):** policies
compose **conjunctively** (all declared policies must hold — no implicit
precedence); tension is surfaced as a named `policy-conflict` obligation, never
silently resolved. Precedence/scoping levers stay out of the clause vocabulary
(the constraints lens owns the general rule-precedence vocabulary; cross-project
policy inheritance is harness scope per → 00). Policy scoping is **in-source**
(declared items + their `when` predicates); a manifest-level selection section
is *not* among the registered → 18 §10c sections, so it stays a harness
concern.

**Review-event vs hard-error wiring** (declared per-policy, modulated by
dialect, → 03 §9):

| Wiring | Behavior |
|---|---|
| no `gate` + `contracted`/`proved` dialect | **hard error** at the ship gate (the policy must hold) |
| `gate { approval: … }` present | **review event**: the change is *blocked* until a matching `approval_record` lands |
| `quick` dialect | **advisory** (warning, not gate) — a prototype isn't held to production governance |

## 3. Drift & coverage (→ 18 §4; L2 — coverage rides debt)

| Flag | Verb | Meaning |
|---|---|---|
| `--governance-delta` | `quasi check` | *what changed*: policy edits, gate changes, audit-requirement changes since baseline |
| `--governance-drift` | `quasi check` | *what diverged*: policy violations, missing/stale approvals, incomplete/inconsistent audit records, uncovered change classes, policy conflicts |
| `--audit` / `--audits` | `quasi log` / `review` | replay the audit trail (`quasi log --audits`, `quasi show --audit paginate`) — composes with the landed `--since`/`--about` flags |
| `--approve <change-hash> --by <actor>` | `quasi review` | the store-write path for an `approval_record` (compiler stores; harness surfaces the action) — extends the landed `review --pr` verb |

All registered in the → 06 §6 SSOT. Coverage rides the debt machinery (L2):
governance-coverage = weighted fraction of change classes covered by
policy + audit + approval — scored, trended, named gaps with prices. A
governance ceiling reuses the existing `--budget` convention
(`quasi debt --governance --budget 20%`) — not a new ceiling flag. `quasi check
--next` becomes governance-aware: it proposes the cheapest policy/audit/
approval addition that closes a named gap.

**Audit drift (the record exists but lies)** — the subtle failure mode the KB
didn't name; detected by re-deriving the delta and comparing it to the recorded
fact. Content-addressing makes this cheap (the change hash is part of the
record's identity):

- `audit_record.change` says "ensures strengthened" but the actual delta
  *weakens* → `audit-inconsistent`.
- `audit_record.why` is a bare change verb ("update") → fails the rationale
  lint (QUASI2110).
- `approval_record.change` hash no longer matches the landed change (the change
  was re-edited after approval) → **stale approval**.

## 4. Machine-readable verdicts (L1; → 18 §6)

One consistent stance: **generic envelope for verdicts, named kinds for
facts.** Check-time output uses the two envelope kinds with an `area`
discriminator; store facts are named by *what they are* (JSON snake_case /
prose kebab-case, L6):

```json
{
  "kind": "drift_verdict",
  "area": "governance",
  "artifact": { "name": "pub fn paginate", "hash": "sh-2e7d…" },
  "entries": [
    { "kind": "missing_approval", "policy": "pol-migration-needs-review",
      "change_hash": "…",
      "expected": "approval_record (gate: approval human)",
      "actual": "none in store", "code": "QUASI6041" }
  ]
}
```

Entry `kind`s (snake_case, grep-able): `policy_violation`, `missing_approval`,
`stale_approval`, `audit_incomplete`, `audit_inconsistent`, `policy_conflict`,
`uncovered_change_class`. Store kinds appended to → 06 §2: record kinds
**`audit_record`** / **`approval_record`** (prose: audit-record,
approval-record) joining `decision`/`attempt`, and area check results under
**`governance_verdict`** / **`audit_verdict`**. Per-area top-level verdict
kinds (`policy_verdict`, `approval_verdict`, …) are rejected: they proliferate
and break the "every verdict kind shares one anatomy" rule (→ 05 §4, causal
trace → 11 §12). Facts are named by what they are; verdicts by what they
measure (→ 18 §6a).

## 5. Completeness ladder (L5 — tier × dimension; → 18 §7 `GOV1–GOV5`)

Cross-cutting column folded into the debt machinery. Governance measures
*artifact completeness* (is the change governed, recorded, approved?) —
orthogonal to verification *depth*: a `quick` function can be perfectly
governed (advisory policies) without climbing tiers, and a `proved` function
can be ungoverned. Policies generate obligations that enter → 04 §3b at
whatever tier the item sits; governance adds **no rungs to the ladder**:

```
tier1: 62%  tier3: 31%  tier5: 7%  |  gov: GOV1 55%, GOV2 40%, GOV3 35%, GOV4 20%, GOV5 8%
```

| Rung | governance (`GOV`) |
|---|---|
| 1 | declared — policy items exist over the change classes |
| 2 | enforced — policy-conformance obligations discharged |
| 3 | recorded — audit records complete (what/why/decision_ref) |
| 4 | approved — gates satisfied; approvals fresh (no stale approvals) |
| 5 | trend-guarded — coverage trend gated in CI; rising ungoverned surface carries a recorded decision |

(Rung names allocated here under the → 18 §7 prefix.) Measured by coverage
score + trend + named gaps + ceilings, all through existing debt machinery
(→ 11 §8) — `quasi debt --governance --trend` shows governance debt per
commit/session, mirroring the debt-trend rule.

## 6. Diagnostic bands (→ 18 §3; assigned once, never reused)

Primary **60xx (602x–605x)** — governance & audit; sub-allocation starts at
602x to avoid the already-illustrated 6003/6010 (→ 05 §4.1). Hard enforcement
errors that are contract-shaped may extend 21xx (intent/decision governance —
governance *extends* 21xx, never replaces it):

| Sub-band | Topic | Example codes |
|---|---|---|
| 602x | policy declaration & enforcement | 6021 policy-violation · 6022 policy-conflict · 6023 uncovered-change-class |
| 603x | audit records | 6031 audit-incomplete · 6032 audit-inconsistent · 6033 rationale-trivial (composes QUASI2110) |
| 604x | approval gates | 6041 missing-approval · 6042 stale-approval |
| 605x | coverage/drift advisories | 6051 governance-coverage-gap · 6052 governance-delta-unreviewed |

Example causal-trace diagnostic (→ 11 §12 anatomy):

```
QUASI6041  missing-approval: `migration_needs_review` gate unmet
  expected: approval_record for change <hash> (gate: approval human)
  actual:   no approval record in store; change weakens `ensures` (contract-delta)
  derivation:
    paginate.ensures weakened              [delta: → 03 §5 contract-delta]
    policy migration_needs_review fires    [when: contract_delta weakens]
    ⚠ gate { approval human } unsatisfied  [no app-* record for this change hash]
  fixes:
    1. record approval: quasi review --approve <hash> --by human:jane
       (harness surfaces the action; compiler stores the record)
    2. strengthen instead of weaken: add `ensures { ... }` — no gate triggered
    3. declare the gate advisory: `gate { approval: auto }` if review is optional
```

## 7. Decisions (→ 18 §2, renumbered)

- **D257** — policy as slot-pattern item kind (base kind per L3; fixed clause
  order when/requires/ensures/gate/ceiling; specializes the constraints-policies
  rule vocabulary D37–D41, no parallel system).
- **D258** — policy-as-contract enforcement: `policy-conformance` +
  `policy-precedence` families enter → 04 §3b with structural-hash identity;
  review-event-vs-hard-error wiring via `gate` presence + dialect.
- **D259** — audit trail as store facts: `audit_record` + `approval_record`
  join `decision`/`attempt` as content-addressed store kinds; completeness +
  consistency (drift) obligations; audit-drift detection re-derives the delta.
- **D260** — approval gate as a `gate` clause: compiler checks
  presence/shape/freshness of the approval record (content-addressed change
  hash); harness owns identity, roles, autonomy, escalation.
- **D261** — governance CLI surface: `--governance-delta`/`--governance-drift`
  on `check`; `--audit`/`--audits` on `log`/`review`; `--approve` on `review`;
  `debt --governance` reuses `--budget` — all registered in → 06 §6.
- **D262** — verdict stance: generic `delta_verdict`/`drift_verdict` envelope
  with `area: "governance"` for check output; named store record kinds
  `audit_record`/`approval_record`; area check kinds `governance_verdict`/
  `audit_verdict`; snake_case JSON / kebab-case prose; per-area top-level
  verdict kinds rejected.
- **D263** — governance ladder stance: `GOV1–GOV5` cross-cutting column folded
  into the debt/coverage machinery; no new rungs; coverage score + trend +
  named gaps + ceilings.
- **D264** — diagnostic band claim: 60xx (602x–605x), avoiding 6003/6010;
  hard enforcement may extend 21xx.

## 8. Language vs harness (L7)

| Concern | Quasi (compiler) | Harness |
|---|---|---|
| Policy | declares `policy` items; checks `when`/`ensures`; emits `policy-*` obligations | decides *which* policies a project needs; sets autonomy/approval policy |
| Approval gate | declares `gate` clause; checks presence/shape/freshness of `approval_record` | resolves *who* the approver is; roles, authority, escalation; surfaces the approve action |
| Audit trail | generates `audit_record`/`approval_record` store facts; checks completeness/consistency | decides *when* to escalate a review event to a human; orchestrates the approval workflow |
| Coverage | computes governance-coverage score; reports named gaps + prices | decides whether to pay down governance debt, set ceilings, accept exemptions |
| Drift | detects divergence via `--governance-drift`; causal diagnostics | decides how to resolve a drift finding in the workflow |

Rule of thumb: "is this governance artifact well-declared, enforceable, and
audit-trail-consistent?" → Quasi. "who decides, when, and with how much
autonomy?" → harness.

## 9. Phase-0 governance surface (landed artifacts)

Phase 0 ships governance as **repo convention**: the primitives above exist
as declared rules with human + CI enforcement, not yet as compiler-checked
`policy` items (the host is stubs, → 15). The mapping below is the phase-0
instantiation — and the declaration list the first `policy` items (§1a)
will compile once the host lands. House rule underneath all of it:
*decisions are recorded, not absorbed* (`CONTRIBUTING.md` §3, echoed by
`CODE_OF_CONDUCT.md` §1).

### 9a. Surface → primitive map

| Landed artifact | Phase-0 form | Primitive this note owns | Enforcement today |
|---|---|---|---|
| `.github/CODEOWNERS` | path-pattern → reviewer-team routing; last-match-wins, `*` catch-all last | approval gate (§1b), policy coverage (§2) | GitHub review requirement blocks merge until approval |
| `SECURITY.md` | disclosure policy: report → decision entry → fix → threat-model update → credit | audit trail (§1c), decision log (→ 11 §5) | recorded decisions; fixes ride the PR flow + gates (§4) |
| `CODE_OF_CONDUCT.md` | conduct expectations mirroring the CONTRIBUTING flow steps | review events (§1b), audit completeness (§2) | review held until the expectation is met or a decision record explains the exception |
| `RELEASE.md` | five channels, REL1–REL5 rungs, contract-derived version bumps | obligation families (§2), gate + ceiling wiring (§2 table) | promotion recorded as a decision-log entry; phase 0 ships no tags |
| `.github/workflows/ci.yml` + `scripts/` | rust / harness / docs gates; `check-links` / `check-format` / `check-corpus` | `policy-conformance` family (§2), hard-error wiring (§2 table) | CI failure blocks merge (CoC §1: "a PR with failing checks does not merge") |

### 9b. Review routing as approval gate (CODEOWNERS)

CODEOWNERS is the phase-0 form of §1b: the **path pattern is the `when`
trigger**, the **reviewer team is the `gate { approval: <kind> }` kind**
(`@quasi/spec` / `@quasi/compiler` / `@quasi/verification` /
`@quasi/tooling` / `@quasi/docs`, with `@quasi/maintainers` as the
catch-all). Last-match-wins plus the trailing `*` means **every change
class is routed** — the `policy-coverage` obligation (§2) holds by
construction: no class lands unrouted. What phase 0 does *not* yet have:
approvals live in the review UI, not as content-addressed `approval_record`
store facts (§1c) — the PR + review thread *is* the audit trail, and
stale-approval detection (§3) has nothing to re-derive against until the
store lands.

### 9c. Audit gates (CI + scripts/)

The landed gates are the `policy-conformance` family (§2) over repo change
classes — each a policy whose `ensures` holds over the change:

| Gate | Change class governed | Discharges when |
|---|---|---|
| `cargo build` + `cargo test` (ci.yml `rust`) | workspace compiles + tests pass | baseline checks exit 0 |
| `harness/run.sh` (ci.yml `harness`) | syntax-eval protocol | every planned iteration recorded (exit 0) |
| `scripts/check-docs-as-data.sh` (ci.yml `docs`) | guide cards / signature files vs source | docs-as-data consistent |
| `scripts/check-links.sh` | markdown cross-links | every link + anchor resolves |
| `scripts/check-format.sh` | formatting per `.editorconfig` | no error-severity violations |
| `scripts/check-corpus.sh` | Layer-S corpus shape | corpus ≥ 30 contracts (roadmap floor), MANIFEST consistent |

Wiring follows the §2 table's **hard-error** row: a miss fails CI, which
blocks the merge — blocking without a `gate` clause, because at phase 0 the
harness *is* the enforcement surface. Run records (CI logs,
`harness/results/`, `target/quasi/*/report.txt`) are the phase-0 form of
`audit_record`: they exist, but are not yet content-addressed store facts
keyed by change hash.

### 9d. Disclosure & conduct as recorded trail

`SECURITY.md` §4's five steps map onto the `audit_record` anatomy (§1c):
**what** (report + severity class), **why** (rationale), **decision_ref**
(the decision-log entry mirroring the fix), **approval** (reporter +
maintainer embargo agreement), **verified** (fix + threat-model
promotion/demotion landed). The audit-*drift* failure modes (§3) have
phase-0 analogs too: an embargo window that outlives its fix, or a decision
entry whose rationale is a bare change verb ("update"), is the same
record-exists-but-lies problem — caught by re-derivation instead of by the
checker. `CODE_OF_CONDUCT.md` applies the same discipline to behavior:
"an undocumented change is an unreviewable one" is `audit-incomplete` in
prose; escalation resolves disputes by recording a decision entry — the
gate-satisfaction path of §1b, human-resolved.

### 9e. Release channels as gated change classes (RELEASE.md)

Channel promotion is the §1a policy shape landed as process: a cut is
`release-ready` only when the REL1–REL5 rungs discharge (§2 obligation
families), promotion is recorded as a decision-log entry with actor +
delta + rationale (§1c audit shape), and version bumps are
**contract-derived** — a weakened `ensures` or an added axiom forces MAJOR,
exactly the §1a `when { contract_delta weakens }` trigger. "Tags are never
moved or deleted" is content-addressed immutability (§1c) applied to
release artifacts. Phase-0 stance: **no tags** (hypothesis phase);
nightly/canary run continuously with no stability promise — the *advisory*
wiring row (§2 table) — while beta cuts require the phase gate to pass or a
logged fallback, the *deliberate exemption* path of `policy-precedence`
(§2).

### 9f. GOV ladder posture at phase 0 (§5)

| Rung | Phase-0 status |
|---|---|
| GOV1 declared | ✓ routing + policy docs exist (CODEOWNERS, SECURITY, CoC, RELEASE) — as prose, not `policy` items |
| GOV2 enforced | ✓ CI gates discharge conformance over the change classes of §9c |
| GOV3 recorded | ✓ decision log + harness results + CHANGELOG; ✗ no content-addressed audit facts yet |
| GOV4 approved | ✓ PR review via CODEOWNERS routing; ✗ no approval-record freshness check (stale-approval detection is store-side) |
| GOV5 trend-guarded | partial — harness iterations are recorded and trended; governance-coverage scoring awaits the debt machinery (→ 11 §8, stubs) |

Every ✓ is a **harness/repo-convention** landing, not compiler enforcement:
phase 0 is docs-only (→ 15). The compiler-side half — `policy` items,
`approval_record` freshness, `--governance-drift` — stays as designed in
§1–§8 for phase 1+.

## See also

- Landed phase-0 surface (§9): `.github/CODEOWNERS` (review routing) ·
  `SECURITY.md` (disclosure) · `CODE_OF_CONDUCT.md` (conduct) ·
  `RELEASE.md` (channels) · `.github/workflows/ci.yml` + `scripts/`
  (audit gates)
- → 26-data-persistence.md (schema weakening fires `migration_needs_review`)
  · → 27-event-streaming.md (breaking schema change = review event) ·
  → 30-query-access.md (query-surface changes governed by policy)
- → 03-language-design.md (§5 contract changes as review events) ·
  → 04-verification-system.md (§3b obligations, §3c hygiene) ·
  → 06-compiler-architecture.md (§2 store, §6 CLI registry) ·
  → 11-new-ideas.md (§5 decision log, §8 debt) ·
  → 23-cli-tooling-registry.md (flag registration discipline)
- → 18-consolidation-ledger.md (SSOT)
