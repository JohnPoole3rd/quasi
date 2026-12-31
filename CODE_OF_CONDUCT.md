# Code of Conduct

Quasi is built by humans and AI agents working side by side — the agent is the
primary author, the human is the reviewer of specs and contracts. This document
sets the behavioral expectations that make that pairing work. It is written to
mirror the contribution flow in [`CONTRIBUTING.md`](CONTRIBUTING.md): each
expectation below maps to a step of that flow, so following the process
*is* following the conduct.

## 1. Expected behavior

These expectations track the five sections of `CONTRIBUTING.md`.

### Branch & PR flow (§1)

- **Keep branches focused and reviewable.** One PR = one idea; file-disjoint
  from parallel work. A focused change is easier to review and easier to
  revert — respect your reviewers' time.
- **Run the checks before pushing** (`cargo build --workspace`,
  `cargo test --workspace`, plus the repo gates). A PR with failing checks
  does not merge; do not ask others to review what you have not verified.
- **Describe the change in the PR body**: what and why, which checks you ran,
  and the decision record behind it when the change touches syntax,
  contracts, or a phase gate. An undocumented change is an unreviewable one.
- **Accept review as normal work, not verdict on you.** The human reviews
  specs and contracts; the checker reads proofs. Push back with evidence or
  accept the call — both are fine, stonewalling is not.

### Checks (§2)

- **Report gate results honestly.** Harness runs, spike gates, and fixture
  idempotence checks are measured, not estimated. A missed gate is reported
  with its numbers; never round a miss into a pass.
- **Keep generated artifacts generated.** If your change touches signature
  files, guide cards, or embedded blocks, edit the source of truth and let
  generation do the rest. Hand-editing between `BEGIN GENERATED` /
  `END GENERATED` markers undermines everyone downstream.

### Decision-record convention (§3)

- **Decisions are recorded, not absorbed.** Reject / warn-normalize / accept,
  gate fallbacks, and spec stances all land in a ledger entry with
  date · decision · rationale · evidence · status. Silence is a decision
  nobody can review.
- **Disagree in the record, not in the thread.** If you contest a decision,
  propose the counter-entry with evidence (eval results, gate numbers, ledger
  citations) rather than re-litigating in chat. Where a note and the ledger
  disagree, the ledger wins — fix the note.

### House rules (§4)

- **Respect the compiler/harness boundary.** Propose orchestration for the
  harness and language constructs for Quasi; when an idea straddles both,
  keep the language construct minimal and push the rest outward.
- **Keep tooling simple.** Rust + shell only — no Python tooling. Plain
  scripts beat frameworks; a new dependency needs a rationale in the PR.
- **Honor the license split.** Project code is GPL-3.0-or-later; code
  *written in* Quasi is license-neutral. Do not import licensed material into
  examples without noting its terms.

### Scaffolding (§5)

- **Start from the scaffold, then verify.** New packages begin at
  `scripts/new-package.sh` and keep its deterministic shape — a hand-rolled
  layout that skips the canonical skeleton makes the next contributor's
  (or agent's) job harder. Idempotence is the bar: re-running the generator
  must produce no diff.

## 2. Not acceptable

- **Evidence-free assertions.** Claims without checks, gates, or eval
  evidence — "it works" without a run behind it is not a contribution.
- **Silent scope drift.** Expanding a focused branch or PR beyond its one
  idea without saying so in the body.
- **Unrecorded decisions.** Absorbing a trade-off into code without a ledger
  entry, or hand-editing decisions into proposal files the runner computes.
- **Boundary violations in review.** Rewriting others' harness concerns into
  the language (or vice versa) without engaging the recorded stances.
- **Dismissing agent-authored work on style alone.** Judge agent and human
  contributions by the same gates: checks, evidence, and decision records.
  Both sides of the human/agent pairing are held to the same standard, and
  neither gets a pass for "it's just a draft".
- **Harassment in any form** — in issues, PRs, review comments, or agent
  prompts: insults, dismissiveness, or condescension toward a contributor
  or the agent that authored the change.

## 3. Enforcement

- **First instance:** a direct note in the thread (or PR review) pointing at
  the expectation above that was missed, with the specific observation.
- **Repeated or significant instance:** the change is held at review until
  the expectation is met or a decision record explains the exception.
- **Escalation:** disputes about conduct or about which expectation applies
  are resolved by recording the dispute as a decision entry (date · decision ·
  rationale · evidence · status) — the same convention as §3 of
  `CONTRIBUTING.md`. Conduct decisions are reviewable like any other.

## 4. Scope

This code of conduct covers contribution to the Quasi repository — issues,
pull requests, reviews, corpus/harness/spike contributions, and the prompts
and policies agents operate under here. It complements, and does not replace,
`CONTRIBUTING.md` (process), `AGENTS.md` (repo policy), and the license terms
in `LICENSE`.
