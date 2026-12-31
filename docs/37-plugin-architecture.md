# Quasi: Plugin & Extension Architecture

Thesis: Quasi's extension story must be **declared and compile-time
verified**, not a runtime registry. The KB today defines plugins only
negatively ("no plugin ABI before 1.0; stability comes from the store +
rewrite tooling" — → 00 §Non-goals). This note supplies the affirmative
architecture: **seams** (`@extension` attribute on `service`/`trait`),
**plugins** (a support form binding N seams), registration as a declared
fact, and the obligation/verdict/ladder machinery that makes extension
surface verifiable and drift-checkable. No new base item kind — the slot
pattern already covers the shapes.

Ledger ground: → 18-consolidation-ledger.md — L1 (envelope verdicts), L2
(coverage rides debt), L3 (support forms: `plugin` joins `impl`/`layer`/
`use`), L4 (zoned clause order), L7 (compiler not platform); decisions
**D314–D319** (§2b, renumbered from D332–D337).

## 1. Premise — gaps the architecture fills

| KB has (landed) | KB lacks (this note designs) |
|---|---|
| `service` + `layer` (→ 10 §4), `trait` + `impl` + `laws` (→ 03 §2), `provide` (→ 10 §4) — extension-*shaped* primitives | Nothing says "this service/trait is an **open seam**"; no hook policy (cardinality, order, totality) |
| Build lens's `std.build.Lint`/`Checker`/`Stage` via `layer` + `[extensions]` (→ 24-build-graph.md) | No **multi-seam binding artifact** — a `layer` binds one impl to one service, carries no compatibility/registration fact |
| Manifest `[deps]` (→ 10 §15) | No general **`[extensions]`** section subsuming build-specific entries |
| Store verdict kinds (→ 06 §2), obligation families (→ 04 §3b), drift-family CLI (→ 06 §6) | No plugin concern anywhere: no seam-conformance obligations, no `--plugin-delta`/`--plugin-drift`, no rung measuring extension completeness |

## 2. Language surface

### 2a. Seam — `@extension(...)` attribute on an existing `service` or `trait`

A seam is a declared hook where external code plugs in. Quasi already has the
two seam shapes — **capability seams** (`service`) and **behavior seams**
(`trait`, with `laws` as the conformance substrate). The attribute marks a
seam as open to third-party binding:

```quasi
// Host package declares an open capability seam.
@extension(cardinality: many, order: declared, total: per_invocation)
pub service Lint {
    fn check(item: SourceFile) -> Vec<Finding> fails { LintError }
}

// Behavior seams work too.
@extension(cardinality: one, order: arbitrary)
pub trait Formatter {
    fn format(item: Item) -> str
    laws { format_preserves_content }
}
```

Attribute keys (all optional, sane defaults — low choice entropy):

| Key | Values | Meaning |
|---|---|---|
| `cardinality` | `one` \| `many` \| `optional` | how many bindings a seam accepts (default `many`) |
| `order` | `declared` \| `arbitrary` | host invokes bindings in declaration order (deterministic) or confluent (default `declared` — Quasi is deterministic-by-default) |
| `total` | `per_invocation` \| `per_input` | hook-totality expectation the plugin must discharge (§3) |

Purely additive: a `service`/`trait` without `@extension` is just a normal
one; adding the attribute opens it as a seam. The build lens's
`Lint`/`Checker`/`Stage` become **instances** (carrying
`@extension(cardinality: many, order: declared)`), so the general layer
subsumes → 24-build-graph.md rather than competing with it.

### 2b. Plugin — new slot-pattern **support form** (not a base kind; ledger L3)

A plugin is a declared artifact binding one or more seams with a contract
(slot-pattern invariant `attributes → keyword → name → structure`):

```quasi
plugin MarkdownLint {
    binds {
        Lint      => Lint.Markdown      // seam => layer
        Formatter => Formatter.Gfm
    }
}
```

- `binds { seam => layer }` maps each seam to a concrete `layer` (or `impl`)
  satisfying it; a plugin may bind **zero or more** seams; one layer may be
  bound by multiple plugins (each binding a separate declared fact).
- The plugin is the **contract-bearing unit**: what it provides (bound
  layers) and what it satisfies (seams' contracts).
- Why a support form earns its place over `layer`: a `layer` binds one impl
  to one service and carries no compatibility/registration fact; a plugin
  binds N seams, carries a compatibility classification, and is a
  registered/discovered artifact. Strictly more than `layer`.

### 2c. Declared extension vs ad-hoc hook (the key distinction)

- **Declared extension**: a `plugin` artifact whose `binds` entries name
  existing `@extension` seams and conforming layers — the only verified path.
- **Ad-hoc hook**: a `layer` bound to a seam with no `plugin` record, or a
  seam marked `@extension` never bound by any declared plugin — these are
  **diagnostics**, not silent passes (§7).

### 2d. Discovery, registration, lifecycle

Resolution is **compile-time**, mirroring `provide`'s "no registry, no mock
object, no runtime lookup" philosophy (→ 10 §4):

- The checker cross-references every `plugin.binds` entry: the seam must
  exist and be `@extension`-marked; the bound layer must exist and conform.
- A **registration record** is written to the store + lockfile (compose →
  21-distribution-registry.md lockfile/registry discipline): `quasi pkg
  lock` writes/refreshes; `--frozen` keeps it hermetic.
- Manifest (→ 10 §15; generalizes the build lens's `[extensions]`):

```toml
# package.quasi
[extensions]
Lint      = { plugin = "markdown-lint", layer = "Lint.Markdown", version = "0.1.0" }
Formatter = { plugin = "markdown-lint", layer = "Formatter.Gfm", version = "0.1.0" }
```

- Discovery composes with landed `pkg` verbs (→ 06 §6): `quasi pkg search`
  learns seam bindings in catalog entries; `quasi pkg info` shows bindings +
  conformance summary. No new verb — a `quasi map --plugins` inspector is a
  **flag**, not a verb.
- **Versioning/compatibility** (→ 11 §2 contract-derived versioning):
  a plugin's version is contract-derived; `quasi check --version-impact`
  must agree; a binding that weakens a contract is flagged MAJOR.
- **Deprecation lifecycle** (→ 07 §3): `pkg yank` / `pkg deprecate
  --successor X` apply to plugins; `quasi lint` warns on deprecated plugin/
  seam usage. Post-1.0: deprecate → keep ≥ 2 minor → remove in MAJOR with
  `quasi rewrite` migration notes (→ 33-structural-evolution.md).

## 3. Obligation families (→ 04 §3b step 2; structural-hash identity)

Ledger §5 registers **`plugin-seam-conformance`** as the plugin family,
step 2, structural-hash identity (obligation ID = hash of statement +
seam-contract hash + plugin-contract hash + bound-layer MIR hash + solver/
toolchain version + config). The finer lens concerns enter as named
**sub-obligations** beneath it:

| Sub-obligation | What it proves | Composes with |
|---|---|---|
| `seam_conformance` (family core) | each bound layer satisfies the seam's hook contract (`requires`/`ensures` over the hook) | generalizes double-vs-service conformance (→ 07 §1) to external plugins and traits |
| `hook_totality` | plugin handles **all declared hook invocations** — total over the seam's input domain, no panic on undeclared inputs, `fails` set complete | totality attributes (→ 04 tier 2) + the `total:` key on `@extension` |
| `plugin_invariants` | guarantees hold **under any conforming host** — ∀ hosts H satisfying seam contract S, plugin P bound to S satisfies P's contract | host-invariant family; composes with → 32-embedding-sdk.md; checker quantifies over the seam's `requires`/`ensures` as assumptions |
| `registration_completeness` | every declared binding is registered; no ad-hoc hooks | declared-fact pattern (→ 11 §5) |

These enter the pipeline exactly like contract/operator/law obligations:
auto-discharge pass first, remaining open goals printed with known facts
(→ 04 §3b steps 3–4). **Compatibility is a classification, not an
obligation**: additive-vs-breaking is *derived* from the contract diff via
→ 11 §2 (weakened requires/ensures or added axiom = MAJOR; strengthened or
additive = MINOR; refactor-only = PATCH) — a computed, stored fact, keeping
the obligation pipeline clean.

## 4. Drift & coverage (ledger L2, §4a)

**Flags for change detection** (register in 06 §6 SSOT):

- `quasi check --plugin-delta` — *what changed*: new seams, new plugins,
  changed bindings, version bumps, new/removed `@extension` markers.
- `quasi check --plugin-drift` — *what diverged*: seam contract weakened
  without a version bump; plugin bound to a seam it no longer conforms to;
  registration mismatch (lockfile vs source); deprecated plugin/seam still
  referenced; an ad-hoc hook (unregistered binding).

**Coverage rides the debt machinery** (L2 — events get flags, metrics ride
debt): plugin coverage *is* verification debt applied to the extension
surface. Adding weights — **extension seam ×3, plugin binding ×2** (alongside
public fn ×2, service ×3, trait impl ×2, axiom ×4; → 11 §8) — makes plugin
gaps appear automatically in `quasi debt` with prices, and `quasi check
--next` proposes the cheapest close (e.g. "seam Lint has no binding — declare
a plugin, ~1 obligation, auto-dischargeable"). The registered
`--plugin-coverage` flag is a thin projection over the same debt-gap data.

## 5. Machine-readable verdicts (ledger L1, §6b)

Drift surface: the two generic envelope kinds (L1) — `delta_verdict` /
`drift_verdict` with `area: "plugin"`, payload `{ area, artifact, entries }`
(artifact = seam-or-plugin name). The registered store kinds
**`plugin_delta_verdict`** / **`plugin_drift_verdict`** carry the identical
envelope-shaped payload — so a per-area-triplet vs generic-envelope
consolidation outcome is a **mechanical re-wrap** (L1 envelope-compatible
payload clause); either way one parser reads every area. JSON snake_case /
prose kebab-case (L6). Coverage produces **no dedicated verdict kind** (L2) —
plugin gaps surface as named debt gaps in the existing `debt_verdict` shapes.

```json
{ "kind": "plugin_drift_verdict", "area": "plugin", "artifact": "MarkdownLint",
  "entries": [
    { "kind": "registration-mismatch", "seam": "Lint",
      "declared": "binds Lint => Lint.Markdown", "lockfile": "absent",
      "fixes": ["quasi pkg lock", "or remove the binding"] } ] }
```

New **store record type** (joins → 06 §2's verdict list as a declared-fact
record, additive minor bump, queryable with `--json`):

```
plugin_registration {
  id:          reg-…            (content-addressed)
  plugin:      MarkdownLint     (stable symbol)
  version:     0.1.0
  seams:       [Lint, Formatter]
  conformance: [ob-…, ob-…]     (discharge verdict hashes)
  compatible:  additive         (derived, → 11 §2)
}
```

All entries ride the causal-trace anatomy (→ 11 §12). Under fleet
verification (→ 11 §6), conformance proofs are leased by hash like any
obligation.

## 6. Completeness ladder — PL1–PL5 (ledger L5, §7)

Plugin extension completeness is a **cross-cutting column** — orthogonal to
the 5-tier verification ladder (a plugin can sit at any tier) — reported on
`quasi check --grades` + `quasi debt`
(`tier1: 62%  tier3: 31%  tier5: 7%  |  pl: PL2 40%, PL5 8%, …`). Not folded
into the services axis (plugins also bind traits and carry
registration/compatibility facts) nor the build-extension axis (build is one
instance). Prefix `PL` collision-audited against R0–R2 runtime tiers (→ 06
§8), SE/RC/CH/RES/CE/TI/SC (ledger §7).

| Rung | Extension-completeness guarantee |
|---|---|
| **PL1** | seam declared — `service`/`trait` carries `@extension(...)`, hook contract present |
| **PL2** | plugin declared — `plugin` artifact; `binds` entries name existing seams + conforming layers |
| **PL3** | conformance proved — `seam_conformance` + `hook_totality` obligations discharged |
| **PL4** | invariants proved — `plugin_invariants` under any conforming host (tier-5 ghost/laws depth) |
| **PL5** | registration + compatibility verified — `plugin_registration` record, derived version classification, drift-free |

`quasi check --grades` / `quasi debt` / `quasi check --next` report PL-rung
gaps as named, priced gaps (rides §4).

## 7. Diagnostic bands (ledger §3b)

**Primary: `32xx`** — plugin & extension, re-anchored within the 3###
structure/ownership family (extension seams are structural). Sub-bands,
clear of the in-flight error-recovery claim in 4011–4019:

| Sub-band | Topic | Example diagnostics |
|---|---|---|
| **320x** | seam declaration | missing hook contract; bad cardinality/order; seam without any binding |
| **321x** | plugin declaration | bad `binds` entry; seam not found / not `@extension`-marked; layer missing |
| **322x** | conformance/totality/invariant obligations | hook-totality gap; host-invariant unproven |
| **323x** | registration/compatibility/drift | ad-hoc hook; registration mismatch; version disagreement with `--version-impact` |

**Dormant fallback: `90xx`** (900x–909x, a new 9### architecture & extension
family) — promote only if 32xx is taken; promotion re-runs the §3 collision
audit (ledger §3b, §11.4). Codes assigned once, never reused; guide card per
code (→ 05 §4.1).

## 8. Decisions (ledger §2b — renumbered D314–D319)

| # | Decision |
|---|---|
| **D314** | Plugin extension architecture: `@extension(cardinality, order, total)` attribute on `service`/`trait` (seam); `plugin` as a new slot-pattern **support form** (multi-seam binding artifact, ledger L3); registration as a compile-time declared fact (store record + lockfile + `[extensions]` manifest, → 10 §15); build-lens entries become instances. |
| **D315** | Plugin obligation family `plugin-seam-conformance` enters 04 §3b step 2 with structural-hash identity; sub-obligations `hook_totality` / `plugin_invariants` / `registration_completeness` hash-keyed beneath; compatibility is a **derived classification** (→ 11 §2), not an obligation. |
| **D316** | Drift/coverage CLI: `--plugin-delta` / `--plugin-drift` on `quasi check` (06 §6 registry); coverage rides `--grades`/`debt` with new weights (seam ×3, plugin binding ×2; L2). |
| **D317** | Verdict kinds: `plugin_delta_verdict` / `plugin_drift_verdict` store kinds with envelope-shaped `{area, artifact, entries}` payload (L1 envelope-compatible); new `plugin_registration` store record; coverage never becomes a verdict kind (L2). |
| **D318** | Ladder: PL1–PL5 cross-cutting column (collision-audited; L5), reported via `--grades`/`debt`/`--next`. |
| **D319** | Diagnostic bands: `32xx` primary (320x–323x); `90xx` dormant fallback (promote only on collision, re-audit). |

## 9. Language-vs-harness boundary (ledger L7)

| Quasi (compiler) declares & checks | Harness decides & orchestrates |
|---|---|
| seam declarations, plugin contracts, bindings | plugin **strategy**: which plugins to load, which extensions to expose per product |
| discovery/registration as compile-time declared facts | plugin **approval** lifecycle; runtime selection/orchestration |
| compatibility classification (derived, stored) | trust decisions beyond classification |
| conformance/totality/invariant obligations + drift detection | which seams to open per product line |

Rule of thumb: "is this seam/plugin well-declared, contract-bearing,
compatible, and drift-verifiable?" → **Quasi**. "which plugins should the
agent/system load/approve/expose?" → **harness**. **No plugin ABI before
1.0** (→ 00 §Non-goals): stability comes from the store + rewrite tooling —
the language verifies bindings at compile time; it never freezes a binary
interface. No approval lifecycle, autonomy level, or trust scoring is built
into the language.

Composes with: → 24-build-graph.md (`[extensions]` instances,
`std.build.*`), → 21-distribution-registry.md (lockfile, `pkg` verbs,
deprecation), → 32-embedding-sdk.md (host-invariant family),
→ 33-structural-evolution.md (`quasi rewrite` migration for removed
plugins), → 29-governance-audit.md (approval records are harness-side,
audited), → 40-multi-tenancy-isolation.md (per-tenant plugin bindings).

## 10. Phase-0 extension surfaces — landed instances

Phase 0 landed three concrete extension surfaces plus the shared check-gate
contract. Each is a **seam** (§2a) with a declared **contract**, bound by
**plugin**-shaped artifacts (§2b) and checked for **drift** (§4): the
"declared, contract-bearing, drift-verifiable" thesis already has working
instances before the `@extension`/`plugin` language surface ships.

| Surface | Seam (open hook) | Contract (conformance substrate) | Plugin-shaped bindings | Conformance / drift |
|---|---|---|---|---|
| `tools/` — signature files | the machine-readable API surface | `quasi-sig v1` grammar: fixed field order, omit-empty, grep-friendly line records; committed + versioned with the compiler (→ guides/16-signature-files.md) | `tools/quasi-sig.rs` generator; the future `quasi sig` CLI wraps the same grammar | `scripts/check-docs-as-data.sh` (QUASI7010) gates record grammar, embedded blocks, and sig ↔ source cross-check |
| `scripts/` — validation gates | the repo check-gate seam | the **check-script contract**: exit `0` pass / `1` drift / `2` usage; POSIX sh + awk, offline, deterministic; the report-writing gates add `--report`/`--log`/`-q` with reports under `target/quasi/<name>/` | `check-format`, `check-links`, `check-corpus`, `check-docs-as-data` bind the gate seam; `new-package.sh` scaffolds packages idempotently | the gates are the drift detectors; a check returning the wrong exit code or output shape is a conformance gap |
| `editors/` — editor support | the `.quasi` highlighting/UX seam | one canonical highlighting vocabulary (TextMate grammar) mirrored by every front end; data-only — no build step, no new deps | Emacs major mode landed (`editors/emacs/quasi-mode.el`); VS Code/Vim assets follow the `editors/README.md` index; Sublime consumes the shared grammar directly (no separate asset) | frontends mirror the shared grammar's scope/keyword vocabulary; phase 0 is stub-level (convention-enforced, no automated gate yet) |

Reading against the architecture above:

- **Declared, not runtime.** Each surface is a committed, versioned artifact
  (sig files, check scripts, editor assets), not a runtime registry —
  registration-as-declared-fact (§2d) at repo scale.
- **Contract-bearing.** Every binding must satisfy its surface's contract; a
  check script with the wrong exit code, or a front end that diverges from
  the shared grammar, is a conformance gap (§3) surfaced as drift (§4), not a
  silent pass.
- **Compatibility is derived.** The `quasi-sig v1` format version (additive
  field = minor; remove/rename = major) is the contract-derived versioning
  rule (§2d; → 11 §2) applied to the sig surface.
- **Harness-side.** All three are wrapping-harness tooling (§9): Quasi stays
  compiler/language; these are where the harness plugs in without touching
  the language core.

These are the **first** extension surfaces; the `@extension`/`plugin`
language surface (§2) generalizes the same shape so third-party bindings get
the same declared, contract-checked treatment.

## See also

- → 18-consolidation-ledger.md (L1–L7, §2b D314–D319, §3b bands, §4a flags, §5 obligations, §6b verdicts, §7 rungs)
- → 03-language-design.md §2 (traits + laws), §7 (`@derive`)
- → 04-verification-system.md §3b (obligation pipeline)
- → 06-compiler-architecture.md §2/§6 (store records, CLI registry)
- → 07-stdlib-ecosystem.md §3 (package system, lifecycle)
- → 10-pseudocode.md §2 (slot pattern), §4 (service/layer/provide), §15 (manifest)
- → 11-new-ideas.md §2 (contract-derived versioning), §5 (declared facts), §6 (fleet proofs)
- → 12-glossary.md (`seam`, `plugin`, `plugin_registration`, `PL1–PL5`)
- → guides/16-signature-files.md (quasi-sig v1 grammar — the `tools/` signature-file surface)
