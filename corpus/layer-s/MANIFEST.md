# Layer-S Corpus MANIFEST

Benchmark corpus for the frozen Layer S spec grammar (docs/04 §3a-i) and the
D6 auto-discharge instrument (docs/04 §3a-v). 30 contracts, `NNN-<slug>.quasi`,
one obligation each, spanning fragments F0–F6 including quantifier and
induction cases. Grammar, datatype-induction rules, the predicate library, and
the SMT mapping are frozen in docs/04 §3a; the language spec v0 is
docs/03-language-design.md.

## How to run

```sh
sh corpus/layer-s/check.sh          # exit 0 iff no failures and rate >= 60%
```

`check.sh` is a self-contained POSIX shell + awk Layer S → SMT-LIB2 translator
driving the provisioned `z3` binary. It checks `requires ⇒ ensures` validity
per contract (`assert R, assert (not E), expect unsat`) and prints one verdict
line per contract plus the D6 measurement. **No files are written** — results
go to stdout only; solver temp files live in `/tmp` and are removed on exit.

## Verdict vocabulary (frozen)

| Verdict | Meaning |
|---|---|
| `auto` | z3 decided the contract valid (unsat) — auto-discharged silently |
| `manual` | z3 returned unknown/timeout — open goal for the manual track (agent answers, or Layer D / induction principle closes it; expected for F6 shapes and deep-induction goals, docs/04 §3a-iv) |
| `FAIL` | z3 found a counterexample (sat) — the contract is not valid |
| `TRANSLATE-FAIL` / `PARSE-FAIL` | awk translation or z3 parse error — the contract file or a lowering needs a fix (never silently dropped) |

## Per-contract table

Decidability per the fragment table in docs/04 §3a-iv (F0–F5 decidable; F6 not
in general — instances may still be decided by the solver). Verdicts are
*measured* by `check.sh` against the provisioned z3, not asserted.

| id | file | fragment | SMT theory | decidability | verdict |
|---|---|---|---|---|---|
| 001 | `001-page-ceil.quasi` | F0 | LIA (ceil division) | yes | auto |
| 002 | `002-clamp-branches.quasi` | F0 | LIA + ite | yes | auto |
| 003 | `003-range-window.quasi` | F0 | LRA + ranges (`x in lo..=hi`) | yes | auto |
| 004 | `004-parity-step.quasi` | F0 | LIA (mod) | yes | auto |
| 005 | `005-real-midpoint.quasi` | F0 | LRA | yes | auto |
| 006 | `006-color-distinct.quasi` | F1 | EUF + datatype constructors | yes | auto |
| 007 | `007-vec-last-idx.quasi` | F1 | EUF + Seq (len/nth) | yes | auto |
| 008 | `008-vec-update-member.quasi` | F1 | EUF + Seq (update + membership) | yes | auto |
| 009 | `009-vec-reverse-len.quasi` | F1 | EUF + Seq (axiomatized reverse) | yes | auto |
| 010 | `010-vec-cat-len.quasi` | F1 | EUF + Seq (append) | yes | auto |
| 011 | `011-first-member.quasi` | F2 | LIA + ∃-prefix (QF body) | yes | auto |
| 012 | `012-bump-nonneg.quasi` | F3 | bounded ∀ over Seq + composite update | yes | manual |
| 013 | `013-double-sign.quasi` | F4 | LIA + unbounded ∀, linear body | yes | auto |
| 014 | `014-list-sum-unfold.quasi` | F5 | datatypes + structural recursion | yes | auto |
| 015 | `015-nadd-step.quasi` | F5 | datatypes + structural recursion | yes | auto |
| 016 | `016-nadd-induction.quasi` | F5 | datatypes + induction principle | yes (with principle) | manual |
| 017 | `017-pred-axiom.quasi` | F1 | EUF + user predicate + asserted axiom | yes | auto |
| 018 | `018-spread-witness.quasi` | F6 | ∃∀ alternation, mixed domains | not in general | auto |
| 019 | `019-shape-area.quasi` | F1 | datatype match (non-recursive) | yes | auto |
| 020 | `020-sorted-window.quasi` | F3 | Sorted desugaring (bounded ∀ over Seq) | yes | auto |
| 021 | `021-div-floor.quasi` | F0 | LIA (integer division) | yes | auto |
| 022 | `022-mod-bound.quasi` | F0 | LIA (modulo) | yes | auto |
| 023 | `023-max3-ite.quasi` | F0 | nested ite | yes | auto |
| 024 | `024-refined-month.quasi` | F0 | ranges + ite | yes | auto |
| 025 | `025-vec-set-nth.quasi` | F1 | EUF + Seq (update/nth) | yes | auto |
| 026 | `026-vec-cat-member.quasi` | F1 | EUF + Seq (append + nth) | yes | auto |
| 027 | `027-real-threshold.quasi` | F0 | LRA + declared real constant | yes | auto |
| 028 | `028-option-match.quasi` | F1 | datatype match (non-recursive) | yes | auto |
| 029 | `029-euf-congruence.quasi` | F1 | EUF (bodyless fn, congruence) | yes | auto |
| 030 | `030-scale-order.quasi` | F0 | LRA | yes | auto |

Sample row format: `| 001 | \`001-page-ceil.quasi\` | F0 | LIA (ceil division) | yes | auto |`

## D6 measurement (the gate)

Measured by `sh corpus/layer-s/check.sh` (provisioned z3, per-contract
30 s timeout):

- contracts: **30** · auto: **28** · manual: **2** · failed: **0**
- **auto-discharge rate: 28/30 = 93%** (count/ratio)
- **D6 trigger (< 60% forces a Layer S redesign): PASSED** — no redesign note
  required (docs/04 §3a-v, → 09).

Manual-track expectations (not failures):

- **012** (F3): bounded ∀ over a Seq with a composite `.set` update — the
  quantified seq-nth goal is an open goal for the manual track per §3a-iv.
- **016** (F5): induction-shaped law (`nadd(n, .Zero) == n` at every depth) —
  solver-alone returns unknown by design; the auto-generated structural
  induction principle (§3a-ii) is what closes it. This is the measured
  gradient §3a-ii predicts, not a defect.
- **018** (F6): the fragment is undecidable in general, but this instance
  happens to be decided by z3; F6 contracts may land on the manual track.

## Adding a contract

1. Name it `NNN-<slug>.quasi` (next free number), one obligation per file,
   with a first-line comment `// NNN — F<fragment> — <shape>` that carries
   the file number, its fragment (F0–F6), and the shape of the obligation.
2. Write the contract in the frozen Layer S grammar (docs/04 §3a-i):
   `requires`/`ensures` blocks, `forall`/`exists` binders with optional `|`
   guard and `.` body separator, ranges `..`/`..=`, library predicates
   Empty/NonEmpty/Sorted/NoDup, `.len()`/`[i]`/`.set(i, v)`/`.cat(ys)`/
   `.reverse()`, datatype `match` arms.
3. Run `sh corpus/layer-s/check.sh`; record the measured verdict in the table
   above (id, fragment, SMT theory, decidability, verdict) and re-check the
   D6 ratio line.
4. Guide for reading and extending the corpus: docs/51-corpus-guide.md.
