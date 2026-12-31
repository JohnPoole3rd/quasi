# quasi guide proofs

> One screen. Offline: works with no network, no project.
> Deep dive: `docs/04-verification-system.md` (the ladder + obligation
> pipeline), `docs/10-pseudocode.md` §6/§13, `docs/05-agent-workflow.md` §1.
> Codes: QUASI2### (2031 contract-violation, 2100 axiom registration, 2110
> rationale lint).

## The proof loop (Rattle's, kept whole)

1. Write the spec — types, effects, `requires`/`ensures`.
2. Write the code.
3. Run the incremental checker after **each edit** (`quasi check` →
   `quasi test` → `quasi prove`); re-verification is < 1 s per edit.
4. Answer open goals **one at a time**, copying goal names from the output —
   never guessing. Open goals print with the facts known at that point in
   the code.
5. Expect twenty runs or more. First-time deep proofs run on the async proof
   track (background workers); the interactive loop never blocks.
6. **Never pass by weakening a contract or adding an axiom unless asked.**

## The two spec layers

- **Layer S (spec core)** — first-order + equality + user-defined predicates,
  quantifiers, induction over declared datatypes. Decidable-ish fragments map
  straight to SMT (Z3-style) for auto-discharge. This is what 90% of agent
  contracts need (`result ≡ larger x y`, `index < length self`).
- **Layer D (dependent extensions, optional)** — path quantification,
  length-indexed vectors, type-level predicates, for tier 5. AnTT-family:
  proofs are values; `record { ... }` per obligation; `λ known.` binds facts
  at the obligation site.

## The obligation pipeline (per function)

1. Compiler lowers to MIR (formal semantics).
2. Contract → proof obligations over MIR: preconditions (caller side),
   postconditions (callee side), operator obligations (overflow/div/index/
   cast), invariant preservation, law satisfaction, concurrency obligations
   (lock levels, scheduler termination).
3. **Auto-discharge pass:** borrow-checker facts + solver-decidable goals are
   discharged silently.
4. Remaining **open goals print with known facts** — answer one at a time.
5. **Obligation identity:** structural hash of statement + dependency set;
   an edit re-proves only the invalidated subgraph (narrow contract edit →
   narrow re-proof, not the package).
6. **Proof cache + async track:** content-addressed; first-time deep proofs
   (tier 4/5) go to background proving workers.

## Canonical example

```quasi
#[total]
pub fn at(self: Vec<T>, index: u64) -> &T
    requires { index < self.len() }        // caller proves
    ensures  { result == self[index] }     // callee proves; never runs
{
    self[index]                            // scope-anchored borrow — no lifetimes
}

pub axiom net_transport_is_lossless : <proposition>   // declared assumption;
                                                       // quasi axioms lists it
```

Contract text is a proposition in the spec language; it **never executes** —
zero runtime cost, proofs replace runtime checks. Ghost fields
(`ghost in_range: { 1 <= n && n <= 12 }`) and interface laws ride tier 5.

## Hygiene rules (encoded in tooling)

- Specs can't depend on proofs; proofs can't add axioms silently.
- Weakening a contract or adding an axiom is a **review event** (diff
  annotation + `quasi check --contract-delta`); strengthening is always safe.
- `quasi axioms [--package P]` lists every assumption — the audit surface.
- Quantitative triggers: auto-discharge rate on the Layer-S corpus < 60%
  forces a Layer S redesign (D6); a reproof-gate miss logs the D7 fallback
  (solver-only tier 3) — decisions are logged, never silently absorbed.

## Commands

- `quasi prove` — open goals, one at a time; cached per obligation.
- `quasi prove --goals` — open proof obligations with known facts.
- `quasi check --contract-delta` — what your edit weakened/added.
- `quasi axioms` — every assumption accepted.
- `quasi laws --trait Ord` — what a law-carrying trait requires.

## Common mistakes

- Guessing goal names — copy them from `quasi prove --goals` output.
- Weakening instead of answering — a looser `ensures` hides the obligation;
  answer it or justify the change (QUASI2110 rationale lint).
- Expecting the interactive loop to absorb first-time deep proofs — it
  doesn't; they run on the async track and land in the store when ready.
- Forgetting axiom registration — every assumption (including C-FFI
  contracts) is a first-class `pub axiom` item, registered per package.
