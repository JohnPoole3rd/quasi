# 51 — Layer-S corpus guide

How to read the Layer-S benchmark corpus, interpret `MANIFEST.md` verdicts, and
add a contract. Companion to the frozen Layer S grammar (→ 04 §3a), the
obligation pipeline (→ 04 §3b), and the phase-0 gates (→ 08).

## 1. What the corpus is

- **Location:** `corpus/layer-s/` — 30 committed contracts as
  `NNN-<slug>.quasi` plus `corpus/layer-s/MANIFEST.md`.
- **Purpose:** the quantitative D6 measurement — the corpus auto-discharge rate
  is the trigger for "below 60% forces a redesign" (→ 09 §D6, → 04 §3a item 2).
- **Coverage requirement:** quantifier and datatype-induction cases must be
  included alongside arithmetic and predicate-library cases; the MANIFEST's
  per-contract fragment tags are how coverage is audited.
- **Relation to the spike:** the 20-contract mini-corpus in
  `spikes/reproof/contracts/` is the gate-driving subset for the
  incremental-reproof spike (→ spikes/reproof/README.md); the 30-contract
  corpus is the phase-0 benchmark the D6 rate is measured against.

## 2. How to read a contract file

One property per file. Anatomy (contract `001` from the spike corpus, same
surface as `corpus/layer-s/`):

```
// 001 — pagination example: page count covers all rows.
// Arithmetic + variable divisor (operator.div obligation).
pub fn page_count(rows: u64, per_page: u64) -> u64
    requires { rows >= 0, per_page > 0 }
    ensures  { result >= 0, result * per_page >= rows }
{
    (rows + per_page - 1) / per_page
}
```

Surface rules (mini Layer-S subset of the frozen grammar, → 04 §3a; exercised
by `spikes/reproof/src/grammar.rs`):

- **Shape:** one `pub fn` per file; `requires` (caller side) / `ensures`
  (callee side) blocks; optional body block. In a clause, `result` refers to
  the return value (defined by the body when present).
- **Conjuncts:** comma-separated inside a clause, conjoined with `and`;
  multiple `ensures` blocks are allowed.
- **Connectives:** symbol or word spellings both accepted — `&&`/`and`,
  `||`/`or`, `==>`/`=>`/`implies`, `!`/`not`. Comparison chains
  (`0 <= n <= 100`) are sugar for conjunctions.
- **Types:** `Int` (the numeric spellings `u64`/`i64`/`u32`/`i32`/`u8`/
  `usize`/`isize` all map to `Int`), `List` (inductive datatype
  `nil | cons(item, next)`), `Bool`/`bool`.
- **Quantifiers:** `forall x: T. …`, `exists x: T. …` (binder names are
  capture-safe; the encoder renames binders as needed).
- **Predicate library:** `length`, `append`, `take`, `nth`, `head`, `sorted`,
  `mem` — declared with structural defining axioms, so quantifier-free and
  constructor-level goals auto-discharge. An unknown application name becomes
  an uninterpreted function symbol.
- **Division:** `a / b` encodes as Euclidean `qdiv` with per-occurrence
  quotient/remainder instance axioms (`a = q*b + r`, `0 <= r < |b|`, guarded
  by `b != 0`) — Z3's built-in `/` is uninterpreted (measured).
- **Induction:** datatype induction over `List` (nil/cons step cases) is the
  induction shape the corpus must exercise; deep induction goals may fall to
  manual proof (Layer D depth, → 04 §3a).

## 3. How to read MANIFEST verdicts

`corpus/layer-s/MANIFEST.md` records, per contract, the **decidability**
(which Layer S fragment the contract's shape lands in) and the **discharge
verdict** (→ 08 phase-0 deliverable 2). The verdict comes from the obligation
pipeline (→ 04 §3b): contract → obligations → SMT-LIB2 script → Z3 → verdict
line:

| Z3 verdict | Meaning | Corpus kind |
|---|---|---|
| `unsat` | negated goal unsatisfiable — obligation valid | `auto-discharged` |
| `sat` | a model/counterexample exists — obligation false as written | `open` |
| `unknown` / `timeout` | solver could not decide | `open` |

Reading the verdicts:

- **`auto-discharged`** means the obligation was closed silently by the
  solver — quantifier-free and constructor-level shapes are the common case.
- **`open`** means the obligation is a manual goal: it needs Layer D depth or
  an author-supplied argument. An `open` verdict is not a failure by itself —
  the corpus is expected to mix both kinds.
- **D6 measurement:** the corpus auto-discharge rate is
  `discharged / total obligations`. Gate: **≥ 60%** (→ 09 §D6); below it, the
  Layer S surface is redesigned rather than patched. The spike's STATS line
  shows the measurement format:
  `STATS contracts=… obligations=… discharged=… rate=…`.
- **A miss is never silence:** a missed gate with no loggable fallback fails
  the run; the D7 fallback (→ 09 §D7) is the logged alternative.

## 4. How to add a contract

1. **Pick the next id:** `NNN` is a zero-padded three-digit sequence; the slug
   is kebab-case and names the property (e.g.
   `021-order-preserving-insert.quasi`). Never reuse or renumber an id —
   obligation identities and cache keys cite them (→ 04 §3b step 5).
2. **One property per contract.** Lead with a header comment stating the
   intent and the fragment it exercises (arithmetic / quantifier / induction /
   predicate library).
3. **Stay in a decidable fragment where possible:** prefer quantifier-free,
   constructor-level shapes; reach for `forall`/`exists` or induction only
   when the property demands it.
4. **Balance coverage:** keep arithmetic, datatype induction, quantifiers, and
   the predicate library represented across the corpus (→ 04 §3a); check the
   MANIFEST fragment tags before adding a fifth case of the same kind.
5. **Record measured verdicts, not guesses:** add the MANIFEST row (id,
   fragment/decidability, discharge verdict) after running the discharge
   measurement. Reference implementation: `spikes/reproof/run.sh`
   (`prove` mode) drives the auto-discharge gate and prints per-obligation
   verdicts.
6. **Re-check the gate:** a corpus edit that drops the auto-discharge rate
   below 60% triggers the D6 redesign decision (→ 09 §D6) — log it rather
   than quietly trimming contracts.
7. **Treat weakening as a review event:** editing a `requires`/`ensures` to be
   weaker, or adding an axiom (`pub axiom Name : <proposition>`), is flagged
   by `quasi check --contract-delta` (→ 50 quickref, → 03 §5).

## 5. Related

| Path | What it is |
|---|---|
| `docs/04-verification-system.md` §3a/§3b | frozen Layer S grammar + obligation pipeline |
| `corpus/layer-s/MANIFEST.md` | per-contract decidability + discharge verdicts |
| `spikes/reproof/README.md` | mini-corpus surface rules + gate mechanics |
| `docs/09-open-questions.md` §D6/§D7 | redesign trigger + incremental-proof fallback |
| `harness/protocol.md` | syntax-eval decisions (reject / warn-normalize / accept) — harness verdicts, distinct from corpus verdicts |
| `docs/50-quickref.md` | one-page phase-0 cheat sheet |
