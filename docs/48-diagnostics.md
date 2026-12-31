# Quasi: Diagnostics (Phase 0)

> Note 48 of the Quasi knowledge base. The **Phase-0 diagnostics surface** —
> error-message style, the `QUASI####` code scheme, and the suggestion
> conventions every verdict kind shares. This is a consolidation note: it adds
> no new rules to the SSOT and names each rule's source. Sources:
> → 05-agent-workflow.md §4 (diagnostics & verdict shapes, from Blood),
> → 11-new-ideas.md §12 (causal diagnostics), → 18-consolidation-ledger.md §3
> (diagnostic-band registry, SSOT), → 09-open-questions.md D13, and the frozen
> vocabulary of → 44-glossary.md ("causal diagnostic", "diagnostic code",
> "guide card").
>
> Boundary rule (→ 00-overview.md "Scope"): diagnostics are a
> compiler/language surface. Scoring, eval iterations, and repair loops around
> diagnostics are harness-side tooling (→ 05 §5, `harness/protocol.md`).

---

## 1. Scope: what "frozen" means in Phase 0

Phase 0 is the spec & syntax freeze (→ 08-roadmap.md): the rules below ship as
*spec text*, not as Rust. The stage-0 host is a stub; this diagnostics design
is validated on agents through the eval harness (≥ 3 recorded iterations with
reject / warn-normalize / accept decisions — → 05 §5, `harness/protocol.md`)
before any implementation depends on it.

**Frozen in this note (Phase 0):**

- the diagnostic **anatomy** — one shape for every verdict kind (§2.1);
- the **message-style** rules for the tty one-liner and detail block (§2.2);
- the **severity vocabulary** (§2.3);
- the **code format, family table, and allocation rules** (§3);
- the **suggestion conventions** — `fixes`, `--next`, contract-delta flag
  (§4);
- the **machine-readable JSON shape** (§5, schema per → 05 §4.2).

**Deferred past Phase 0:** concrete sub-band allocations beyond the registry,
`--trace=stack` rendering, message-body i18n, plugin-emitted diagnostics —
each with a landing spot in §6.

## 2. Error-message style

### 2.1 One shape everywhere

Every verdict kind — types, effects, ownership, contracts, budgets, taint,
lint, toolchain — speaks one diagnostic language: the **causal diagnostic**
(→ 11 §12; → 44-glossary.md "Diagnostics & tooling"). An agent learns one
format, and the repair loop scripts against it. The default output is causal
because the reader is usually an agent in a loop (→ 00-overview.md principle
6); `--trace=stack` remains available as an opt-in for humans who want the
call stack.

The frozen anatomy (full worked transcripts: → 05 §4.3):

1. **Headline** — code, severity, fault label, span.
2. **Context** — the item's signature: which declaration the diagnostic is
   about.
3. **expected vs actual** — the two sides of the mismatch, each tagged with
   where it comes from.
4. **derivation** — what derived what: named steps, each tagged `[fact: …]`
   or `[derived: …]`; the earliest divergent step is marked `⚠`, optionally
   followed by a `cause:` line.
5. **fixes** — 1–3 concrete repair options (§4).

Rules that make a message a diagnostic rather than prose:

- **Name the exact fix, not just the fault** (Blood's policy;
  → 04-verification-system.md cross-cutting #4): every refusal includes the
  obligation, the known facts at that point in the code, and 1–3 concrete
  repair options.
- **Show the derivation, not the call stack**: every diagnostic is a small
  proof of why the checker is right (→ 11 §12). The checker walks the
  obligation's derivation graph backward to the earliest divergent step and
  prints the chain with named steps.
- **Known facts inline** (Rattle): obligations print with the facts known at
  that point, so the reader can answer without re-reading the whole module.

### 2.2 tty form (frozen)

```
QUASI1004  error  type mismatch    src/pages.quasi:14:9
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

The two worked examples in → 05 §4.3 (QUASI1004 type error, QUASI2203 effect
error) are the canonical instances of this form. Style rules frozen on them:

- **One-liner:** `<code>  <severity>  <headline>  <span>` — the headline is a
  noun-phrase fault label (sentence case, ≤ 6 words, no trailing period); the
  span is `file:line:col`.
- **Detail block:** two-space indent; `expected:` / `actual:` each carry a
  parenthetical provenance tag; derivation lines align on the tag column;
  `⚠` marks exactly one divergent step.
- **Derivation vocabulary is frozen:** `[fact: …]`, `[derived: …]`, `⚠`,
  `cause:`. New tags require a ledger entry (→ 18-consolidation-ledger.md).

### 2.3 Severity vocabulary (frozen)

| Severity | Meaning | Blocks `quasi check`? |
|---|---|---|
| `error` | the program violates a checked rule; fails until fixed | yes |
| `warning` | advisory — valid but suboptimal; the formatter normalizes, lint warns (→ 05 §5.4 warn-normalize) | no |
| `note` | informational context attached to a diagnostic (e.g. a fact that shaped the derivation) | no |

Severities are diagnostic severities — a different axis from the harness's
*form decisions* (reject / warn-normalize / accept — → 05 §5.4,
`harness/protocol.md` §5), which decide syntax candidates, not messages. The
JSON `severity` field takes exactly these three values (consistent with
→ 05 §4.2 and → 41-scheduling-automation.md).

### 2.4 Cascade control

- Default is **fix-first-fault ordering**: the root-cause fault leads;
  downstream symptoms stay suppressed until the first fault is fixed.
- `quasi check --all-errors` shows the full cascade instead of
  one-at-a-time (→ 05 §4; guides/13-traps.md).
- Cascade context is `callee_facts`-style: a symptom cites the callee facts
  that produced it, so an agent can triage without opening the callee.

## 3. Code scheme

### 3.1 Format & allocation rules (frozen)

- Every diagnostic carries a **diagnostic code** (→ 44-glossary.md):
  `QUASI` + four digits, e.g. `QUASI1004`. First digit = family; the rest =
  sub-band + topic. Codes are stable identifiers so agents can grep, branch,
  and file on them.
- Codes are **assigned once and never reused**; a retired code stays retired.
- **Every code is documented in its guide card** (→ 05 §2; the guide lane owns
  `guides/`), and every diagnostic JSON carries a `guide` link (§4.3).
- Sub-band claims go through the band registry → 18 §3 (SSOT): one range per
  family, sub-ranges by topic; a dormant fallback is promoted only if its
  primary is taken, and promotion re-runs the collision audit. This note does
  not re-allocate bands.

### 3.2 Family table

Top-level families per → 05 §4.1 (unchanged; sub-band SSOT is → 18 §3):

| Range | Family |
|---|---|
| `QUASI0###` | syntax, formatting, parser |
| `QUASI1###` | types, generics, refinements, newtypes |
| `QUASI2###` | contracts, effects, intent governance |
| `QUASI3###` | ownership, borrowing, cancellation |
| `QUASI4###` | budgets & resource cost (`@budget`) |
| `QUASI5###` | taint & provenance |
| `QUASI6###` | lint, naming, style, cognitive loop |
| `QUASI7###` | toolchain, packages, docs |
| `QUASI8/9###` | reserved (experimental; diagnostics-on-diagnostics) |

The canonical Phase-0 code set is the example-codes column of → 05 §4.1
(0010, 0020, 1004, 1012, 1030, 2031, 2100, 2110, 2203, 3002, 3015, 3021,
4002, 4005, 4010, 5002, 5005, 6003, 6010, 7002, 7005, 7010) plus `QUASI2310`
(deprecation without a successor — → 45-deprecation-policy.md §1 rule 3).
New codes in Phase 1+ follow the §3.1 rules; → 18 §3 is the only place bands
move.

## 4. Suggestion conventions (frozen)

Every diagnostic ends in suggestions — the part that makes it actionable for
an agent in a loop (→ 00-overview.md principle 6).

### 4.1 `fixes`

- **1–3 fixes, always** (→ 04 cross-cutting #4; → 11 §12). A diagnostic with
  zero fixes is not finished.
- Each fix is an **imperative action** tied to the divergent step it
  resolves, with a copy-pasteable patch where one exists:
  `<n>. <imperative action>: <patch or concrete step>` (the → 05 §4.3
  examples are canonical).
- **Recommended fix first**; alternatives are genuine forks (e.g. "keep page
  structure" vs "flatten deliberately"), not rewordings of the same fix.
- A fix that **weakens a contract or adds an axiom** is flagged
  `contract_delta: true` and routed as a review event
  (`quasi check --contract-delta`, registered in → 18 §4a); contract-delta
  fixes are never presented as silent defaults.
- In JSON each fix is `{ "action": …, "patch": … }` with `patch` optional
  (→ 05 §4.2).

### 4.2 `--next` suggestions (debt-aware)

Beyond per-diagnostic fixes, `quasi check --next` suggests the cheapest rung
that would close a named gap (→ 04 cross-cutting #3; the `next_suggestions`
shape is → 05 §4.2): each suggestion names the gap, current → target tier, an
action, and the estimated obligations. `--next` reads the same fixes
vocabulary — accepting a `--next` suggestion gets the same `contract_delta`
treatment as a manual fix.

### 4.3 Guide-card linkage

Every code's `guide` field points at its guide-card anchor (e.g.
`quasi guide types#mismatch`); the guide card is where a code's full
documentation lives (→ 05 §2; → 12-glossary.md "Diagnostics & tooling"). A
code without a guide-card entry is not shippable — the docs gate
(`QUASI7010` family, → 05 §4.1) is the mechanical check.

## 5. Machine-readable shape (frozen for Phase 0)

`--json` is promised on every verb (→ 00-overview.md principle 1); the
diagnostic schema of → 05 §4.2 is the frozen shape an agent's repair loop
scripts against — no prose scraping.

- **Required fields:** `kind` (`"diagnostic"`), `code`, `severity` (§2.3),
  `message`, `span`, `item`, `obligation` (nullable), `expected`, `actual`,
  `derivation` (list of `{ fact, from }`), `fixes` (list of
  `{ action, patch? }`), `contract_delta`, `guide`.
- **Every verdict kind emits this shape**; verdict-specific payloads (test
  verdicts, debt verdicts, drift verdicts — → 05 §4.2, → 18 §6) ride
  alongside it, never replace it.
- **Stability:** the schema is stable for Phase 0. Phase 1+ may add fields
  additively; renames or removals require a harness iteration with recorded
  decisions (→ 05 §5, `harness/protocol.md`).

## 6. Change policy & the freeze boundary

**Change policy (frozen).** Changes to syntax, formatting, or diagnostics go
through the agent-eval harness before merge (Blood's policy — → 00-overview.md
principle 7; → 05 §5; → 01-research-blood.md). The harness scores
**diagnostic-comprehension** — the fraction of presented diagnostics where
the agent's next edit addresses the named root cause and re-verification of
that family passes (→ 05 §5.3) — plus the **ownership-diagnostic** watch
metric (→ 09-open-questions.md D5: ownership comprehension < 70% triggers the
Copy-default fallback). Decisions are recorded as reject / warn-normalize /
accept in `harness/results/`; a diagnostics change that skips the harness is
not a Phase-0-compliant change.

**Deferred past Phase 0** (registry-allocated, implemented later):

| Surface | Phase-0 status | Lands |
|---|---|---|
| Sub-band allocations beyond → 18 §3 | registry claims only | Phase 1+ per §3.1 rules |
| `--trace=stack` rendering | opt-in promised, rendering unspecified | Phase 1 (→ 06-compiler-architecture.md) |
| Message-body i18n | English only in Phase 0 | a11y lens, 66xx band (→ 18 §3b) |
| Plugin-emitted diagnostics | conformance via 32xx band | Phase 1+ (→ 37-plugin-architecture.md) |
| Diagnostics-on-diagnostics (meta) | `QUASI8/9###` reserved | experimental (→ 05 §4.1) |

**Links.** → 05-agent-workflow.md (§4, §4.1, §4.2, §4.3, §5),
→ 11-new-ideas.md §12, → 18-consolidation-ledger.md (§3, §4a, §6),
→ 09-open-questions.md (D13, D5), → 04-verification-system.md (cross-cutting),
→ 44-glossary.md, → 08-roadmap.md (Phase 0), `harness/protocol.md`.
