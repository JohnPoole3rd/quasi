# Quasi: gate-decision ledger (`decisions/`)

> **What this is.** The append-only ledger where Phase-0 gate verdicts and
> syntax-freeze decisions are **recorded, never absorbed silently**
> ([docs/31-collaboration.md](../docs/31-collaboration.md) §decision log).
> Entries mirror the phase-0 decision entries in
> [docs/18-consolidation-ledger.md](../docs/18-consolidation-ledger.md) §12;
> where a note and the ledger disagree, the ledger wins — fix the note, and
> log outcomes in [docs/09-open-questions.md](../docs/09-open-questions.md).

## Conventions

- **One entry per decision**, in [LEDGER.md](LEDGER.md), appended — never
  rewritten in place once a gate has been measured.
- **Entry shape:** `D-NNN` id · date · status · decision · evidence (pointer
  + measured numbers) · revisit-if. Evidence must be a pointer to a measured
  artifact (corpus MANIFEST, spike RESULTS, harness index), not an assertion.
- **Pass-with-evidence vs fallback:** a gate that passes is recorded as a pass
  with its measured numbers; a fallback (e.g. the D7 solver-only tier-3
  degradation) is only recorded when the gate actually misses.
- **Mechanical decisions stay mechanical:** syntax-eval iteration decisions
  are computed by `harness/run.sh` from `harness/protocol.md` §5 thresholds
  and never hand-edited; this ledger records their summary, not new verdicts.
- **Scope:** compiler/language decisions only — orchestration belongs to the
  wrapping harness ([docs/00-overview.md](../docs/00-overview.md) §Scope).

## Index

| id | date | decision | status |
|---|---|---|---|
| [D-001](LEDGER.md#d-001--d6--layer-s-surface-gate) | 2026-12-31 | D6 Layer S surface gate: 93% corpus auto-discharge ≥ 60% — no redesign | PASSED |
| [D-002](LEDGER.md#d-002--d7--incremental-reproof-gate) | 2026-12-31 | D7 incremental-reproof gate: 97.0% discharge + 56 ms re-prove — no fallback | PASSED |
| [D-003](LEDGER.md#d-003--syntax-freeze--phase-0) | 2026-12-31 | Syntax freeze: grammar + canonical task list frozen; 4 iteration decisions | FROZEN |

End-of-phase audit: `PHASE0-REPORT.md` (wave-2 lane) consumes this ledger.
