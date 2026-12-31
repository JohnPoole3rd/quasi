# Quasi: CLI & Tooling Registry

Thesis: **the tool's own interface is a designed, verifiable artifact.** A
governed registry — verbs, flags, verdict kinds, diagnostic bands, allocation
claims — is the CLI SSOT, held to the same completeness rules as a package API
(→ 07 §5). Quasi already owns the verb list (→ 06 §6) and the verdict shapes
(→ 05 §4.2); this note upgrades the registry from a prose list to a
machine-readable authority with claim-and-fallback allocation, a drift-review
family convention, and a tooling ladder column.

Ledger ground: → 18-consolidation-ledger.md — L1 (generic verdict envelope),
L2 (coverage rides debt), L6 (naming + drift family), L7 (compiler, not
platform); decisions **D216–D221** (§2b, renumbered from D196–D201).

## 1. Premise — what the KB has, what it lacks

| KB has (landed) | KB lacks (this note designs) |
|---|---|
| 06 §6 registry — a *list* grouped by category, declared SSOT (P0-4) | No **machine-readable record** of band/flag/verb/obligation-family/verdict-kind/note-number allocations — claims drift between notes silently; D13 (diagnostic scheme) still open |
| Drift flags in use: `--intent-drift`, `--version-impact`, `--contract-delta` (03 §5/04 §3c/05 §4) | `--contract-delta` is **absent from the 06 §6 registry** — the exact "informal flag claim never registered in the SSOT" failure mode; no unifying convention |
| Verdict shapes (→ 05 §4.2), store schema versioning (→ 06 §2) | No canonical machine-readable **naming rule**; emitted verdict JSON has no versioning/compatibility contract — harness scripts break silently |
| Package-API library rules (→ 07 §5) | No **discoverability layer**: no `help`/`man` in the registry; no CLI-as-API completeness rule |
| Debt machinery (→ 11 §8) | No CLI drift/coverage mechanism; the tool surface itself is un-scored |

## 2. Language surface — the tool-surface registry (declared artifact = registry entries)

### 2a. Registry-entry schema

Each registry entry is a record with required fields, mirroring the slot
pattern's regularity policy (→ 10 §2 — every item has the same skeleton; every
*verb* has the same fields):

```
verb:    check
class:   verify               # closed group: start/learn | verify | ship | packages | integration
edits:   never                # never | files | store | network
verdict: check_verdict        # verdict kind(s) emitted (→ 05 §4.2 / → 06 §2) — snake_case
gate:    ship-gate-default    # default | opt-in | measurement-only
flags:   [grades, next, all-errors, derive-delta, ...]   # registered flags only
docs:    quasi guide verify#check                        # guide card (generated)
```

### 2b. Taxonomy & discipline

- **Verb taxonomy:** single lowercase word per operation class; subcommands for
  lifecycle groups (`pkg`, `toolchain`, `cache`). The existing 5 groups in
  06 §6 stand. **Admission test for a new verb:** (1) a compile/verify/inspect/
  build/act operation on the tool surface, (2) not duplicate an existing verb's
  class, (3) register all required fields. *"If an agent can't name the verdict
  this verb emits, it's not a verb."*
- **Flag taxonomy (three scopes):** **global** (any verb): `--json`, `--format`,
  `--db`, `--color/--no-color`, `--frozen`, `--read-only-store`, `--offline`,
  `--all-errors`, `--verbose`; **per-verb**: registered per verb; **family**:
  the drift family (§4), display family.
- **Declared surface vs ad-hoc invocation:** *declared* = registered with
  required fields, discoverable via `quasi help --json`, drift-checked via
  `--cli-delta`; *ad-hoc* = an agent inventing a flag/verb — `--cli-delta`
  flags it as registration drift (omission class); fix: register it or use a
  registered one.
- **Composition:** `@derive(cli.Command)` (→ 19-derivation-pipeline.md built-in
  family) generates a CLI from Quasi signatures — a *derived* CLI must still
  conform to the registry schema. Docs-as-data (→ 05 §7) generates guide cards +
  help from the registry, never hand-written. **Discoverability verbs** (start/
  learn group, register in 06 §6): `quasi help [verb]`, `quasi man [topic]`,
  `quasi registry --json` — all generated from the registry; `--json` emits the
  full surface as data (verbs, flags, verdict kinds, schema versions).

### 2c. Formalized band/flag allocation registry (D221)

A single machine-readable **allocation registry** — one file (e.g.
`toolchain/allocations.yaml`, or a data section of the 06 §6 registry) recording
every claimable namespace with **claim AND fallback**, so collisions are
detectable at allocation time (this cycle's 34xx code-gen/concurrency and
66xx/67xx collisions would have been caught):

```yaml
diagnostic_bands:
  - { band: 84xx, family: tool-surface-and-cli, claim: D216, status: claimed, fallback: 47xx }
  - { band: 37xx, family: macros, claim: D209, status: primary, fallback: 85xx }
flag_namespaces:
  - { flag: "--cli-delta", area: cli, claim: D220 }
verdict_kinds:
  - { kind: cli_verdict, claim: D219 }
note_numbers:
  - { note: 23-cli-tooling-registry.md, claim: cli-tooling-lens }
```

**Properties:** claim-and-fallback recording; machine-readable —
`quasi registry --json` emits it; CI (docs-as-data, → 05 §7 / 16 P0-4)
cross-checks notes/signature files/guide cards against it — extending the
existing cross-check from "verbs/flags/service names" to
"bands/flags/verbs/obligation-families/verdict-kinds/note-numbers"; the
registry is itself verdict-bearing (content-addressed; checked via
`--cli-delta`). This unifies the converging scaffolding/distribution/macros
registry proposals into one authority. The registry is **compiler-facing** (it
records language-surface allocations); macro/verb *selection policy* is harness.

## 3. Obligation families (→ 04 §3b step 2; structural-hash identity)

The CLI area's obligations enter 04 §3b (proposed for ledger §5 registration),
each keyed by structural hash (→ 06 §3):

| Family | What it holds | Identity (hash keys on) |
|---|---|---|
| `cli-surface` | every verb/flag registered with required fields; every verb names its verdict kind; guide cards generated (not hand-written) | item-stable-id + registry-entry hash + rule version |
| `drift:cli` | the surface can't weaken silently — every verb/flag change classified and, where weakening, reviewed | `hash("drift", "cli", item-stable-id, guarantee-before-hash, guarantee-after-hash, rule-version)` |

Auto-discharge (→ 04 §3b step 3): strengthening/record-only deltas discharge
silently. Open goals (step 4 + §3c): weakening/omission/contradiction become
review events. Invalidation graph (→ 06 §3): an edit re-drift-checks only items
whose guarantee hash changed — one verb edit re-drift-checks that verb + its
citing guide cards, not the whole surface.

## 4. Drift & coverage (ledger L2, §4a)

**Flags for change detection** on `quasi check` (register in 06 §6 SSOT):

- **`--cli-delta`** (registered, ledger §4a) — *what changed* in the tool
  surface itself: verb/flag added, removed, renamed, or re-scoped without a
  registry update or decision-log entry. The drift family turns on itself: the
  **contradiction** class catches exactly the P0-4 failure mode (flag used in
  prose but not registered), so `--cli-delta` *enforces* the §2a registration
  discipline.
- **Change classes** (uniform across the drift family, D217): **weakening** — a
  guarantee removed/loosened ⇒ **review event** (→ 04 §3c) + mandatory
  decision-log entry with rationale (→ 11 §5) + diff annotation (→ 05 §6);
  **omission** — exists but no intent/rationale/contract attached (generalizes
  "silent intent"); **contradiction** — inconsistent with itself or its anchor
  (generalizes "anchor unsatisfiable"; absorbs the manifest≠derived check);
  **strengthening** — always safe to apply directly (→ 05 §1 red-test tree);
  *recorded* (decision log, additive) but **not** a review event.
- **Umbrella:** `quasi check --drift` expands to all registered `--<area>-delta`
  pairs; `--drift-areas=<list>` selects a subset (registry-generated) — avoids
  invocation-site proliferation across ~40 areas.
- **Coverage rides the debt machinery** (L2 — no dedicated coverage flag):
  tool-surface debt is a named-gap family (verbs/flags lacking a verdict kind,
  gate membership, guide card, docs-as-data check), scored with the same
  score/trend/named-gaps shape as verification debt (→ 11 §8). The ceiling
  stays `debt --budget N%` (existing), now area-selectable
  (`debt --budget 20% --areas=cli`). `quasi check --next` becomes tool-aware:
  *"verb `hot` has no registered verdict kind — add one"* (cheapest rung to
  close a named tool-surface gap).

## 5. Machine-readable verdicts (ledger L1, §6b; D218)

Generic envelope (L1): `delta_verdict` / `drift_verdict`, payload `{ area,
artifact, entries }` — `area: "cli"`; per-artifact granularity via `entry.kind`.
Store verdict kind (ledger §6b): **`cli_verdict`** — the content-addressed
surface snapshot (verbs, flags, verdict kinds, schema versions), so surface
drift is detectable like code drift.

**Canonical naming rule** (D218, generalizing L6 / D185): **kebab-case** flags &
CLI surface (`--contract-delta`, `--all-errors`) ⇔ **snake_case** JSON keys,
verdict `kind` values, obligation-family names, guide-card names. One-to-one
mapping, **generated from the registry** (docs-as-data), never hand-written —
`--contract-delta` ⇔ `drift_verdict{area:"contract"}`. Agents never guess the
translation. This beats snake-everywhere (which would break CLI convention) and
beats "no rule" (the current drift state).

**Output stability/versioning** — tie emitted verdict schemas to store schema
versioning (→ 06 §2): every verdict JSON carries `schema_version`; adding a
field = **minor** (consumers ignore unknown fields); removing/renaming =
**major** (ships with `quasi rewrite` migration + `api-diff.txt`, → 05 §7).
`--format=tty|compact|json` variants share one `schema_version`; `compact`
elides `derivation` (display concern); `--json` ⇔ `--format=json` alias. The
verdict schema itself is registered (every verdict kind + its schema version in
06 §6), docs-as-data CI-checked, and drift-checked via `--cli-delta` (a verdict
kind added/renamed without registration = cli drift).

```json
{
  "kind": "drift_verdict",
  "schema_version": "1.0",
  "area": "cli",
  "artifact": { "name": "check", "hash": "b3f0…" },
  "entries": [
    {
      "kind": "cli-surface",
      "change": "omission",
      "item": "--hot-swap flag (ad-hoc, unregistered)",
      "expected": "every flag registered with scope/type/default",
      "actual":   "flag used in docs, absent from registry",
      "review_event": true,
      "decision_required": true,
      "obligations": ["ob-drift-cli-77b2…"],
      "fixes": [ { "action": "register --hot-swap on check (per-verb scope)", "patch": "…" } ],
      "guide": "quasi guide verify#check"
    }
  ]
}
```

## 6. Completeness ladder — cross-cutting column (ledger L5)

The tool surface is orthogonal to the verification tiers (a verb serves all
tiers), so per the cross-cutting-column precedent (L5): a **"tool-surface
completeness" column** on `quasi check --grades` + `quasi debt`, with 5 rungs
mirroring the 5 verification tiers (→ 04) — same low-choice-entropy policy.
Column (proposed `CLI1–CLI5` for §7 registration, collision-audited):

| Verification tier | Tool-surface rung | What's guaranteed |
|---|---|---|
| T1 typed | **CLI1 declared** | every verb/flag registered in 06 §6 (the registry is the "type" of the tool surface) |
| T2 promised | **CLI2 contracted** | every verb has a contract (purpose, verdict kind, edits, gate) |
| T3 contracted | **CLI3 governed** | every flag documented + docs-as-data CI-checked |
| T4 explored | **CLI4 measurable** | coverage/debt metrics exist (debt machinery scores tool-surface gaps; `debt --budget --areas=cli`) |
| T5 proved | **CLI5 drift-guarded** | `--cli-delta` enforces the surface can't weaken silently |

Composes with the debt machinery (→ 11 §8): tool-surface debt is a named gap
family; `--next` proposes the cheapest rung to close a named gap.

## 7. Diagnostic bands (ledger §3b)

Band **84xx + 86xx–89xx — CLI & tooling** (primary); **47xx/49xx** dormant
fallback (promote only if 84xx is taken; re-run the §3 collision audit). Sits
in the reserved QUASI8### range (→ 05 §4.1: "reserved — experimental;
diagnostics-on-diagnostics") — the most semantically neutral open space for a
meta-concern. Codes assigned once, never reused; causal-trace anatomy
(→ 11 §12).

| Sub-band | Topic | Example fires-when |
|---|---|---|
| 840x | CLI surface | unregistered verb/flag (registration drift) · verb missing required registry field · flag missing scope/type/default |
| 841x | drift family | weakening detected (review event) · silent omission · contradiction (self-inconsistent / anchor unsatisfiable / manifest≠derived) · strengthening (record-only) |
| 842x | registry/allocation | band/flag/verb/obligation-family/verdict-kind/note-number collision or unregistered claim |
| 843x | format/output | verdict schema version mismatch · naming convention violation (kebab/snake mapping) · tool-surface rung gap |
| 86xx–89xx | reserved | future CLI expansion (claim-and-fallback recorded in the allocation registry) |

## 8. Decisions (ledger §2b — renumbered)

| # | Decision |
|---|---|
| **D216** | **Tool Surface Registry as governed CLI SSOT** — extend 06 §6 from a list to a per-entry-schema registry (verb class, edits, verdict kind, gate membership, flags); docs-as-data CI cross-check. |
| **D217** | **Drift-review family convention** — L6 pair (`--<area>-delta` = what changed / `--<area>-drift` = what diverged) with uniform 4-class change semantics (weakening/omission/contradiction/strengthening); `drift_verdict` envelope; `drift:<area>` obligation family with structural-hash identity; scaling = registration, not invention. |
| **D218** | **Canonical machine-readable naming rule** — kebab flags ⇔ snake JSON/kind/guide, one-to-one mapping generated from the registry; emitted-verdict schema versioning tied to store schema (06 §2): add = minor, remove/rename = major. |
| **D219** | **CLI-as-API discoverability** — tool surface held to package-API completeness rules; `quasi help`/`quasi man`/`quasi registry` registry verbs, `--json` self-description; surface is a content-addressed `cli_verdict`. |
| **D220** | **CLI drift & coverage + tooling ladder** — `--cli-delta` on `quasi check`; tool-surface debt in the debt machinery (`debt --budget --areas=cli`); `CLI1–CLI5` cross-cutting column (proposed §7). |
| **D221** | **Formalized band/flag allocation registry** — machine-readable allocation authority (diagnostic bands, flag namespaces, verdict kinds, D-numbers, note numbers) recording claim + fallback, CI-cross-checked by the docs-as-data gate; unifies the converging scaffolding/distribution/macros registry proposals. |

## 9. Language-vs-harness boundary (ledger L7)

| Compiler/CLI (Quasi) declares & checks | Harness decides & orchestrates |
|---|---|
| verb/flag taxonomy + its registration discipline | **when** to invoke which verb (CI scheduling, loop orchestration) |
| drift-family convention + `drift_verdict` shape | **which** area-flag to run; how to sequence the inner loop (→ 05 §3) |
| output naming/versioning rules | ship-gate policy (which verbs gate CI) |
| `quasi help`/`man`/`registry` self-description | approval flows, autonomy levels |
| `--cli-delta` detection; `cli_verdict`; allocation registry | raising debt ceilings (`debt --budget` is compiler-enforced; *when to raise* is harness) |

Rule of thumb: the CLI guarantees the toolchain is operable and
machine-readable with non-colliding allocations; the harness decides verb
invocation order, flag selection, and gate policy. Concretely: `quasi help`
emits the surface (compiler); "the agent should read help before writing code"
is harness policy (the skill file, → 05 §1, is the bridge).

## See also

- → 18-consolidation-ledger.md (L1/L2/L6/L7; D216–D221; §3b 84xx/47xx-49xx; §4a `--cli-delta`; §6b `cli_verdict`)
- → 06-compiler-architecture.md §6 (CLI registry — the seam this note upgrades), → 05-agent-workflow.md §4/§7 (verdict shapes, docs-as-data)
- → 04-verification-system.md §3b/§3c (obligation pipeline, review events), → 11-new-ideas.md §5/§8 (decision log, debt machinery)
- → 19-derivation-pipeline.md (`@derive(cli.Command)` built-in family), → 20-test-and-lifecycle.md (scaffolding registry convergence), → 21-distribution-registry.md (`[registries]` manifest section)
- → 10-pseudocode.md §2 (slot-pattern regularity policy), → 12-glossary.md (drift family, delta vs drift, allocation registry, claim-and-fallback)
