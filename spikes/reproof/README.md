# Incremental-reproof spike (Phase 0)

Self-contained cargo package (not a member of the root workspace) verifying
the two Phase-0 reproof gates from `docs/08-roadmap.md` and `docs/09` §D7:

1. **Auto-discharge ≥ 60%** — Z3 discharges the majority of proof
   obligations generated from a ~20-contract Layer-S mini-corpus.
2. **< 1 s re-prove** — after a single contract edit, only obligations
   whose *identity* changed are re-proved; the re-prove phase stays under
   one second wall-clock.

## Run

```sh
./run.sh          # build + unit tests + both gates; prints the gate numbers
REPEAT=5 ./run.sh # 5 fresh gate runs must agree (default 3)
```

`REPEAT` (default 3) controls how many fresh gate runs must agree: each run
uses a fresh work dir (`.work/verify-N/`), and the deterministic results
(obligation verdicts + STATS, wall-clock number normalized) must be
identical across all of them; wall-clock varies by machine load by design
and is only checked against the gate threshold. A reproducibility failure
exits non-zero — the D7 solver fallback cannot paper over nondeterminism.

`run.sh` exits non-zero only if a gate is missed **and** the D7 fallback
could not be logged. A miss appends the fallback decision (docs/09 §D7:
tier 3 degrades to solver-only checking, tier-5 proofs cached separately)
to `.work/d7-fallback.log` — a miss is never silence.

Manual modes (the binary also runs standalone):

```sh
cargo run --release -- prove     # full proof of contracts/ → auto-discharge rate
cargo run --release -- reprove   # baseline cache + one contract edit → re-prove clock
```

## Layout

- `contracts/NNN-<slug>.quasi` — 20-contract Layer-S mini-corpus
  (pagination example, arithmetic, `List` datatype, predicate library,
  quantifiers, uninterpreted predicates).
- `src/grammar.rs` — mini Layer-S parser (subset of docs/04 §3a).
- `src/obligations.rs` — obligation generation (post + `operator.div` +
  `operator.index`; docs/04 §3b step 2).
- `src/smt.rs` — SMT-LIB2 encoding: `L` datatype, predicate library with
  structural defining axioms, quantifiers (docs/04 §3a mapping). The script
  preamble is **on-demand**: only the datatype + defining axioms for the
  library symbols an obligation actually depends on enter the script, so
  pure-arithmetic obligations get quantifier-free scripts (measured: a full
  quantified preamble turns trivial linear goals into ~2 s MBQI churn).
- `src/main.rs` — driver: encode → Z3 → verdict; obligation identity =
  FNV-1a hash of statement + dependency set + solver config
  (docs/04 §3b step 5); verdicts cached in `.work/proof-cache.txt`.

## Surface rules (mini Layer-S subset)

- Types: `Int` (and `u64`/`i64`/`u32`/`i32`/`u8`/`usize`/`isize` spellings
  map to `Int`), `List` (inductive datatype `nil | cons(item, next)`),
  `Bool`/`bool`.
- One `pub fn` per contract file; `requires`/`ensures` blocks; optional
  body block. In a clause, `result` refers to the return value (defined by
  the body when present).
- Clause blocks accept comma-separated conjuncts, conjoined with `and`.
- Connectives accept symbol or word spellings: `&&`/`and`, `||`/`or`,
  `==>`, `=>`, or `implies`, `!`/`not`.
- Comparison chains (`0 <= n <= 100`) are sugar for conjunctions.
- Division `a / b` encodes as Euclidean `qdiv` with per-occurrence
  quotient/remainder instance axioms (`a = q*b + r`, `0 <= r < |b|`,
  guarded by `b != 0`) — Z3's built-in `/` is uninterpreted (measured).
- Quantifiers: `forall x: T. …`, `exists x: T. …` (binder names are
  capture-safe; the encoder renames binders as needed).
- Predicate library: `length`, `append`, `take`, `nth`, `head`, `sorted`,
  `mem` — declared with structural defining axioms, so quantifier-free and
  constructor-level goals auto-discharge; deep induction goals fall to
  manual proof (Layer D, → docs/04 §3a). Unknown application names become
  uninterpreted function symbols.
- `nth`/`head` on `nil` default to `0` (total-function convention for the
  spike; the full language adds explicit nil handling → docs/04 §3a).

## Gates & fallback

| Gate | Threshold | Measured by |
|---|---|---|
| auto-discharge | ≥ 60% of obligations `unsat` in Z3 | `prove` STATS line |
| re-prove clock | < 1000 ms after one edit | `reprove` STATS line |
| reproducibility | identical deterministic results across `REPEAT` (default 3) fresh runs | `run.sh` fingerprint diff |

The edit simulated by `reprove` bumps the first integer literal in code of
the first contract (comments skipped); unchanged contracts keep their
cached verdicts, only the edited contract's obligations go back to Z3.
Generated artifacts live in `.work/` (scripts, cache, edited corpus copy)
and `target/` — both gitignored.
