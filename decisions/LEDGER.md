# Quasi: phase-0 decision ledger

Append-only record of Phase-0 gate verdicts and syntax-freeze decisions
(conventions: [README.md](README.md)). Mirrors
[docs/18-consolidation-ledger.md](../docs/18-consolidation-ledger.md) §12a–12d
with the measured verdicts that landed after the 2026-12-30 sync.

---

## D-001 · D6 · Layer S surface gate

- **Date:** 2026-12-31 · **Status:** PASSED — no redesign · **Mirrors:**
  docs/18 §12b, docs/09 D6.
- **Decision:** the frozen minimal Layer S grammar
  ([docs/04-verification-system.md](../docs/04-verification-system.md) §3a-i)
  is the corpus's grammar of record: quantifiers + equality + user predicates
  + datatype induction at tier 3; Layer D (dependent) stays opt-in tier 5.
  The **< 60% auto-discharge redesign trigger does not fire**.
- **Evidence (measured, not asserted):**
  - Corpus gate: `corpus/layer-s/` — 30 contracts, **28 auto / 2 manual /
    0 FAIL**, auto-discharge rate **28/30 = 93% ≥ 60%**; per-contract
    decidability + discharge verdicts in `corpus/layer-s/MANIFEST.md`
    ("D6 measurement (the gate)"), measured by `sh corpus/layer-s/check.sh`
    (provisioned z3, 30 s per-contract timeout).
  - Spike corroboration: reproof spike measured **32/33 = 97.0%** obligation
    discharge on the 20-contract mini-corpus
    ([spikes/reproof/RESULTS.md](../spikes/reproof/RESULTS.md)).
- **Manual-track expectations (not failures):** 012 (bounded ∀ over Seq with
  composite `.set` update) and 016 (induction-shaped law, closed by the
  auto-generated structural induction principle, docs/04 §3a-ii) land on the
  manual track by design; F6 instances (e.g. 018) may too.
- **Revisit if:** corpus auto-discharge drops below 60% and the redesign
  options (fewer auto-dischargeable shapes, richer predicate library,
  tactic-language investment) are exhausted — docs/09 D6.

---

## D-002 · D7 · incremental-reproof gate

- **Date:** 2026-12-31 · **Status:** PASSED — no fallback fired · **Mirrors:**
  docs/18 §12c, docs/09 D7.
- **Decision:** both Phase-0 reproof gates pass with evidence; the logged
  fallback (tier 3 degrades to solver-only checking, tier-5 proofs cached
  separately) was **not** triggered. The Phase-2 blocking named-demo gate
  (edit a contract → only affected obligations re-prove, < 1 s) is unchanged.
- **Evidence (measured, not asserted):**
  - Auto-discharge: **97.0%** — 32 of 33 obligations `unsat` in Z3
    (gate ≥ 60%).
  - Re-prove clock: **56 ms** wall-clock after a single contract edit
    (gate < 1000 ms); 31 of 33 verdicts cache-hit, 2 obligations re-proved.
  - Re-verification (fresh run, 2026-12-31, `REPEAT=3`): deterministic
    results identical across three fresh runs
    (`STATS contracts=20 obligations=33 discharged=32 rate=97.0` every run);
    re-prove wall-clock 53/58/59 ms — machine-load variance, far under the
    1 s gate. Sanity: breaking a contract's `ensures` drops the rate to
    93.9%, so the numbers are measured, not recorded constants
    ([spikes/reproof/RESULTS.md](../spikes/reproof/RESULTS.md)).
  - The single open obligation is `page_nth.post.1` (deep induction goal →
    manual proof, Layer D) — expected, not a gate miss.
- **Encoding decisions recorded from the spike** (reusable for the stage-0
  encoder; evidence in [spikes/reproof/README.md](../spikes/reproof/README.md)):
  - **On-demand qfree SMT preamble:** only the datatype + defining axioms for
    the library symbols an obligation actually depends on enter the script;
    a full quantified preamble turns trivial linear goals into ~2 s MBQI
    churn (measured).
  - **Euclidean `qdiv` encoding of `/`:** per-occurrence quotient/remainder
    instance axioms (`a = q*b + r`, `0 <= r < |b|`, guarded by `b != 0`) —
    Z3's built-in `/` is uninterpreted (measured).
  - **Validity-check encoding:** `assert R, assert (not E), expect unsat`
    — i.e. `(and R (not E))`, not `(=> R (not E))`, which is trivially sat.
    Same shape as `corpus/layer-s/check.sh`.
- **Revisit if:** the Phase-0 spike or the Phase-2 blocking demo misses
  (auto-discharge < 60% or re-prove ≥ 1 s) — then log the solver-only tier-3
  degradation as a decision here, not silently — docs/09 D7.

---

## D-003 · syntax freeze · Phase 0

- **Date:** 2026-12-31 · **Status:** FROZEN · **Mirrors:** docs/18 §12a,
  §12d (D9/D14), docs/09 D9.
- **Decision:** Phase-0 syntax freeze achieved. The Layer S grammar is frozen
  (docs/04 §3a-i–v: minimal grammar, datatype induction, predicate library,
  SMT mapping); spec v0 is
  [docs/03-language-design.md](../docs/03-language-design.md); the canonical
  8-task eval list is frozen and machine-readable
  (`harness/protocol.md` §1, `harness/tasks.tsv` T1–T8). Future syntax
  changes are gated by that task list — not taste.
- **Iteration decisions** (≥ 3 required; computed mechanically by
  `harness/run.sh` from `harness/protocol.md` §5 thresholds, never
  hand-edited — [harness/results/INDEX.md](../harness/results/INDEX.md)):
  **4 recorded iterations**, covering all three decision kinds:

  | Iter | Candidate form | Decision | Stance impact |
  |---|---|---|---|
  | 01 | named-binding (3+ params bind by name, QUASI0010) | **ACCEPT** | ships as canonical (confirms D12 named-vs-infix split) |
  | 02 | `intend { goal / rationale / rejects / anchor }` | **WARN-NORMALIZE** | ships; T2/T6 normalized via formatter defaults + lint warnings — validates the L4 INTENT zone |
  | 03 | contract-delta review flag (QUASI2100) | **ACCEPT** | ships as canonical — `--contract-delta` confirmed as a review-event flag |
  | 04 | dialect-escalation (count-triggered quick→contracted→verified) | **REJECT** | count-triggered escalation reworks; the coverage-matrix dialect row (docs/05 §5.2) stays exercised, the mechanism is not yet canonical |

- **Revisit if:** an eval iteration against the frozen task list shows a
  systemic failure mode — decisions are then re-run through the harness, not
  hand-amended into proposal files.
