# Quasi: Embedding & SDK

**Thesis: make the host a contract-bearing party.** FFI (→ 25-ffi-interop.md)
made the *foreign code* a party (axiom-registered); embedding makes the
*foreign host* a party — obligation-declared, conformance-checked. The embedding
contract is the existing `requires`/`ensures`/`needs`/`fails` vocabulary
re-scoped to the package↔host seam; the SDK surface is a declared `sdk`
projection, not an implicit `pub`-export projection. Every piece extends a
landed seam; exactly one construct is genuinely new: the `embed` item kind
(ledger L3).

Boundary rule (L7): Quasi owns *"is this embedded surface well-declared,
contract-bearing, compatible, drift-verifiable?"*; the harness owns *"which
host, which profile, which product?"*.

## 1. Language surface — the `embed` item

New base kind (L3; slot pattern 10 §2: `attributes → keyword → name →
structure`). A package may declare **multiple** `embed` items — one per host
shape / runtime tier (`WebHosted`, `CliTool`, `EmbeddedR0`). `<HostName>` names
the host *shape*; the host app is harness-side.

Clause set — mostly reused, four new names (each composing with a landed lens;
names, not new machines):

| Zone (mirrors L4 logic) | Clause | Status | Composes with |
|---|---|---|---|
| INTENT | `intend { … }` | reused | goal/rationale/rejects/anchor (→ 11 §1) |
| SURFACE | `sdk { … }` | **new** | declared SDK surface (api fold D151–D156) |
| SURFACE | `entry { … }` | **new** | host-callable entry points (`@export`) |
| EFFECT | `needs { … }` | reused | services the HOST must provide (→ 03 §3) |
| EFFECT | `fails { … }` | reused | host-visible error set entry points may raise |
| CONFIG | `config { … }` | **new** | embed-time config shape (config fold D157–D162) |
| CONFIG | `profile { … }` | **new** | named embed profiles + runtime tier (06 §8) |
| PROMISE | `requires { … }` | reused | HOST obligations (caller side) |
| PROMISE | `ensures { … }` | reused | artifact guarantees under ANY conforming host |

The embedding contract is literally the `requires`/`ensures` pair instantiated
at the host seam: `requires` = what the *host* must establish; `ensures` = what
the *artifact* promises to any conforming host.

**Declared vs ad-hoc.** Declared: the package carries an `embed` item — the
full obligation family is checked (host contracts, entry totality,
invariants-under-host, config split, sdk/profile consistency). Ad-hoc: a host
calls `pub` items with no `embed` declaration — only tier-1 facts
(types/effects/ownership) are checkable; no host obligation is verified.
Ad-hoc is *legal* (gradual, like `quick`) but *unverifiable past tier 1* —
that's the trade the declaration buys; a lint (rides the open 61xx lint
sub-band) suggests declaring an `embed` item.

Manifest (10 §15; ledger §10c):

```toml
# package.quasi
[embed]
item = "WebHosted"      # names the pub embed declaration — visible to pkg info without parsing Quasi
```

## 2. Worked example — paginate embedded by a web host

```quasi
pub embed WebHosted {
    intend { goal: "host-agnostic pagination API for any web host" }

    sdk {
        fn   page_count, load_page, paginate
        type PageQuery, Row
        service Store                     // host must supply a conforming layer
    }

    needs  { Store, std.sys.Clock }       // services the HOST provides (03 §3 vocabulary)
    fails  { PaginateError, StoreError }  // host-visible error set

    config { EmbedConfig }                // embed-time config shape

    entry {                               // host-callable operations (composes @export)
        fn handle_request(req: HttpRequest) -> HttpResponse
        fn render_page(query: PageQuery) -> str
    }

    // host-seam contract — Layer S user predicates (04 §3a), not new logic
    requires {
        host_bound(Store)                          // host binds a conforming Store layer
        && lifecycle(init_before_entry)            // host calls init before any entry
    }
    ensures {
        // holds under ANY conforming host (quantifier over hosts, Layer S)
        forall h: ConformingHost { handle_request(h, any_req).handled || any_req.fails != {} }
    }

    // embed profiles — feature/service subsets + runtime tier
    profile minimal  { sdk: [page_count, paginate],            needs: [Store],               runtime: R0 }
    profile standard { sdk: [page_count, load_page, paginate], needs: [Store],               runtime: R1 }
    profile full     { sdk: all,                               needs: [Store, std.sys.Clock], runtime: R2 }
}

pub struct EmbedConfig {                  // the config clause's named shape
    max_page_size: u64 = 100              // contract-defaulted (embed-time)
    ghost in_range: { 1 <= max_page_size && max_page_size <= 1000 }
}
```

`host_bound` / `lifecycle` / `ConformingHost` are user-defined predicates in
the Layer S spec core; `runtime: R0|R1|R2` reuses 06 §8's runtime tiers
verbatim.
## 3. Embedding contracts — obligation families

Ledger §5 registers **`embed-contract`** / **`embed-compat`** entering the
04 §3b pipeline with structural-hash identity (06 §3: hash over statement +
dependency set — MIR subgraph, cited spec text, embed-contract text, solver
version/config). Six check facets:

| Facet | Verifies |
|---|---|
| host-provides | host supplies a conforming impl of each `needs` service / `config` shape — discharged when the embedder binds a `layer` (conformance proof) or registers an axiom; shortfall → QUASI2621 |
| entry-totality | every entry fn: tier-3 floor (requires/ensures/needs/fails), closed `fails` set (all recoverable paths declared), panic-tolerant (`#[never_panics]` or declared abort policy), lifecycle-reachable |
| host-invariant | ghost invariants + refinement predicates preserved under ANY conforming host; proofs over MIR + the service *interface* — host-agnostic by construction; an unstated host assumption → open goal ("add to `requires`, or register as axiom") |
| config-split | every `EmbedConfig` field embed-time-supplied or contract-defaulted; no ambient run-time reads; host config tainted-by-default (→ 11 §3), crosses a validation boundary before sinks |
| sdk-surface | every sdk item `pub` + contracted (tier-3 floor); `sdk` clause agrees with actual public surface; `profile` ↔ `sdk` consistency |
| embedder-compat | delta events classified additive/breaking; deprecation lifecycle respected; classification feeds versioning derivation |

This is the inbound mirror of FFI: FFI registered the *foreign* contract as an
axiom; embedding registers the *host* obligation as a discharged (or
axiom-backed) fact. Invalidation: an edit to `sdk` invalidates sdk-surface +
affected compat facets; an edit to a host service invalidates host-provides +
host-invariant; an entry-fn edit invalidates that entry's totality + caller
proofs citing the changed predicate — narrow edits re-prove narrow subgraph
(< 1 s budget, 04 §3b). Verdicts are store-recorded (06 §2), so "what did this
embed verify" is queryable after the fact.

## 4. Embed-time config & profiles

Compose, don't reinvent: config vocabulary (config fold D157–D162) + runtime
tiers (06 §8); embedding adds only the *embedding scope* and the *embed-time
vs run-time split*:

| Phase | Fixed at | Carries |
|---|---|---|
| **Embed-time** | embed/link | profile selection, service bindings (one `layer` per host-provided service), `EmbedConfig` values, runtime tier, exposed SDK subset |
| **Run-time** | per invocation | entry-point parameters only — keep run-time config minimal so the split stays clean |

Profiles = named subsets of SDK surface + service/config requirements + runtime
tier, declared in the `profile { … }` clause. Profiles are **declared events**:
adding a profile is additive; changing requirements is a compatibility event
(breaking if it adds a required host obligation without a default). Host
capability declarations: the embedder declares what it can provide (services,
config, tier support); the compiler checks `host capabilities ⊇ embed contract
needs` — shortfall → QUASI2621. Runtime-tier coupling: `profile.full {
runtime: R2 }` opts the embedded surface into the reload table + state
migration (`@hot`, → 17-hot-reload.md); `runtime: R0` keeps zero-runtime/static
dispatch. The profile is where the embedder *chooses* the tier; the compiler
*checks* the choice is consistent with the declared surface.

## 5. Embedder compatibility

Three-way split, no duplication: embedding **classifies** embedder-impact
events; versioning **derives** the semver (fold, → 33-structural-evolution.md);
distribution **owns** publish/lifecycle (→ 21-distribution-registry.md).

| Event | Class |
|---|---|
| New sdk item / entry point / profile | additive |
| New *optional* host obligation (with default) | additive |
| New *required* host obligation without default | breaking |
| Removed/renamed sdk item or entry point | breaking — requires deprecation first (07 §3: deprecate → keep ≥ 2 minors → remove in MAJOR, with `quasi rewrite` migration notes; bare removal → QUASI2661) |
| Weakened host `ensures` / strengthened host `requires` | breaking (mirrors contract-weakening = MAJOR) |
| Changed entry signature / `EmbedConfig` shape | breaking — mechanical migration via `quasi rewrite` |
| Removed profile | breaking — deprecate → keep ≥ 2 minors → remove in MAJOR |

The classification **feeds** contract-derived versioning without duplicating
it: embedding declares the event and its embedder-impact class; versioning
computes the bump; `quasi check --version-impact` stays the owner of semver
agreement ("SDK-surface removal ⇒ MAJOR regardless of contract diff" is a
derivation rule versioning absorbs). Compat events are store-recorded as
decision-log entries — "why did the SDK shrink" stays auditable.

## 6. Drift & coverage

| Surface | Job |
|---|---|
| `quasi check --embed-delta` | what changed since baseline: sdk/entry/profile/config/host-obligation deltas, with compat classification + `version_impact_hint` |
| `quasi check --embed-drift` | what diverged: declared vs actual (sdk clause vs real public surface, unbound host services, profile drift, entry-totality gaps, ad-hoc-without-declaration) |
| `quasi check --embed-coverage` | coverage **view** over the `embed` debt dimension (ledger §4a) — invocation convenience, not a third verdict kind (L2) |
| `quasi debt --areas embed` | scoring: opinionated weights (entry point ×3, host obligation ×2, sdk item ×1, profile ×2, config field ×1, tier choice ×1); named gaps + cheapest-close; ceiling `--budget 15%`; trending store-recorded. Stage-0 registry vocabulary: `debt` carries `--budget` + `--areas` (crates/quasi-cli registry, mirroring 06 §6) |

## 7. Machine-readable verdicts

Generic envelope (L1) + per-area store kinds `embed_verdict` / `sdk_verdict`
(ledger §6b; additive minor bump, no migration):

```json
{ "kind": "delta_verdict", "area": "embedding", "artifact": "WebHosted",
  "entries": [
    { "facet": "sdk", "change": "added", "item": "render_page" },
    { "facet": "host_obligation", "change": "added", "obligation": "Store", "default": null },
    { "facet": "profile", "change": "added", "item": "standard" } ],
  "compat": "additive", "version_impact_hint": "MINOR" }

{ "kind": "drift_verdict", "area": "embedding", "artifact": "WebHosted",
  "entries": [
    { "code": "QUASI2681", "expected": "sdk lists paginate", "actual": "package exports paginate_v2",
      "fixes": [ {"action": "update sdk clause"}, {"action": "add re-export alias"} ] },
    { "code": "QUASI2621", "expected": "host binds conforming Store layer", "actual": "no layer bound at embed time",
      "fixes": [ {"action": "provide { Store.Memory } at embed"}, {"action": "register axiom if host is foreign"} ] } ] }
```

JSON `kind` snake_case / prose kebab-case (L6). Coverage never becomes a
verdict kind (L2) — it rides `debt_verdict` with `area: "embed"`.

## 8. Completeness ladder — EMB1–EMB5

L5 cross-cutting column ("embedding readiness"), not its own rung set, not
folded into existing axes. Ledger §7 prefix: `EMB1–EMB5`. Every rung maps onto
the existing 5-tier ladder (04):

| Rung | Property | Tier mirror |
|---|---|---|
| EMB1 — typed | entry points typed + effects declared + SDK surface declared | tier 1 |
| EMB2 — promised | entry-point totality (`#[total]`/`#[never_panics]` on entry fns) | tier 2 |
| EMB3 — contracted | embedding contracts discharged (host requires/ensures, entry contracts, config split) | tier 3 |
| EMB4 — explored | host-conformance property tests / model checking — artifact under generated conforming hosts | tier 4 |
| EMB5 — proved | embedding invariants proved — ghost invariants preserved under any conforming host | tier 5 |

Reporting shape (L5): `tier1: 62%  tier3: 31%  tier5: 7%  |  embed: EMB3 45%,
EMB4 21%, EMB5 12%`. `quasi check --grades` extends with the column;
`quasi check --next` proposes the cheapest rung with prices:

```text
gap: entry render_page — no contract; adding requires/ensures costs 2 obligations (auto-dischargeable)
gap: host Store — unbound; provide { Store.Memory } at embed time
```

## 9. Diagnostic bands

Ledger §3b: primary **260x–269x** (embedding & SDK, inside the 2###
contracts/effects family); fallback **280x–289x** dormant (recorded per the
allocation convention; promote only if 26xx contested). Ad-hoc-embedding lint
rides the open 61xx lint sub-band.

| Sub-band | Topic | Example codes |
|---|---|---|
| 2600–2619 | artifacts / declarations | 2601 missing sdk clause; 2602 embed name collision; 2603 sdk item not pub; 2604 profile references unknown item |
| 2620–2639 | contracts / host obligations | 2621 host obligation unmet; 2622 entry lacks contract; 2623 entry fails set incomplete; 2624 entry may panic undeclared; 2625 unstated host assumption (open goal) |
| 2640–2659 | embed-time config | 2641 field lacks default & not required; 2642 ambient run-time read; 2643 config value crosses sink unvalidated |
| 2660–2679 | embedder compatibility | 2661 breaking sdk change without deprecation; 2662 delta disagrees with derived version; 2663 renamed entry without rewrite guidance |
| 2680–2699 | drift / coverage | 2681 sdk clause drifts from public surface; 2682 profile drift; 2683 entry-totality gap; 2684 host service unbound; 2685 embed-debt ceiling exceeded |

## 10. Language-vs-harness boundary

| Quasi (compiler) owns | Harness/product owns |
|---|---|
| Declaring embedding artifacts: `embed` item + clause set; `[embed]` manifest pointer | Deciding which host to embed into; which SDK subset/profile per product |
| Checking the six contract facets | Embedding strategy: library vs script vs component; multi-host coordination |
| Classifying delta events (additive/breaking), feeding versioning | Host-capability negotiation at integration time; approving contract changes |
| Reporting drift/coverage verdicts; generating SDK-surface declarations (signature files / guide cards, docs-as-data) | Choosing runtime tier per deployment; deciding when to swap/embed (→ 17) |
| Checking config shapes + host-obligation satisfiability | Deciding which profile is "best"; embedding UX |

The compiler declares, checks, and verifies; it does not decide which
profile/host is optimal, run approval lifecycles, or coordinate multiple
embedders.

## 11. Phase-0 surfaces — where embedding lives in the stage-0 host

Phase 0 lands embedding's *carrier* surfaces before the `embed` checker is
wired; each maps onto a seam this note already defines.

| Surface | Phase-0 landing | Maps to |
|---|---|---|
| Item kind | `embed` is one of the base kinds — guide cards (`guides/01-language.md`, `guides/16-signature-files.md`) list it among declaration kinds | §1 |
| Editor protocol | `crates/quasi-lsp/` stage-0 scaffold (`scaffold()` stub; → 15 §4: editor-standard JSON protocol, matrix VS Code / Zed / Neovim / Sublime), served by the `lsp` verb (integration group, stdio) | §10 — harness consumes the SDK surface in-editor |
| Editor assets | `editors/` — static, offline-first support for `.quasi` sources + `package.quasi` manifests; `editors/README.md` is the asset index (shared TextMate-grammar vocabulary mirrored per front end). Phase-0 scope is stub-level highlighting, `embed` + clause keywords included; follow-ups (LSP wiring, tree-sitter grammar, `vsce` packaging, snippets) are documented there | §1 — sdk/entry visibility in-editor |
| CLI verb contract | `crates/quasi-cli/` registry mirrors 06 §6 (P0-4 SSOT): `check --grades` / `--next` (§8), area flags `--embed-delta` / `--embed-drift` / `--embed-coverage` registered in 06 §6 (§6), `debt --budget` / `--areas` (§6 ceilings), `rewrite --dry-run` (§5 mechanical sdk migration), `lsp` (§10). Stage-0 policy: verbs never edit files; cache lives outside the project (`~/.cache/quasi`); `--json` verdict envelope (§7) | §§6–8 |

The stage-0 registry ships a flag *subset* per the bootstrap plan (15 §4:
pure-data registry, stub verdicts; compiler crates wired in as they land) —
the embed area flags above are the registered target vocabulary, not yet
dispatched beyond stub verdicts.

## 12. Decisions (ledger §2 renumbered)

| ID | Decision |
|---|---|
| **D280** | Embedding artifacts & SDK surface: new `embed` slot-pattern base kind (multiple per package, one per host shape/tier) + `[embed]` manifest pointer; SDK surface = declared `sdk` clause, not implicit `pub`-export projection; growth/shrink = declared compatibility events |
| **D281** | Embedding contracts: `requires`/`ensures` instantiated at the host seam (host obligations / guarantees under any conforming host), reusing `needs`/`fails` effect vocabulary; families `embed-contract` / `embed-compat` (ledger §5) enter 04 §3b with structural-hash identity; six check facets |
| **D282** | Embed-time config & profiles: compose config vocabulary + runtime tiers; declared embed-time vs run-time split (`config` clause = embed-time, entry params = run-time); host config tainted-by-default, crosses validation boundaries; profiles = declared events |
| **D283** | Embedder compatibility: delta events classified additive/breaking, feeding (never replacing) contract-derived versioning; SDK shrink traverses the 07 §3 deprecation lifecycle + `quasi rewrite` migration; compat events store-recorded |
| **D284** | Drift/coverage surface: `--embed-delta` / `--embed-drift` / `--embed-coverage` on `check` (ledger §4a); coverage scores ride the debt machinery as the `embed` dimension (L2) — `--embed-coverage` is a view, not a verdict kind |
| **D285** | Embedding ladder: `EMB1–EMB5` cross-cutting column ("embedding readiness", ledger §7), reported via `--grades` extension + debt dimension + `--next` priced gaps; consistent with L5, no ordinal staked |
| **D286** | Diagnostic codes: 260x–269x primary (sub-bands per §9), 280x–289x dormant fallback; ad-hoc lint rides 61xx |

## See also

- → 18-consolidation-ledger.md (L3 `embed` kind; §4a flags, §5 families, §6b verdict kinds, §7 EMB column)
- → 03-language-design.md §3 (effects) · → 04-verification-system.md §3a/§3b (spec language, obligation pipeline)
- → 06-compiler-architecture.md §6/§8 (canonical CLI verb registry, runtime tiers) · → 07-stdlib-ecosystem.md §1/§3 (services/doubles, pkg lifecycle)
- → 15-rust-bootstrap.md §4 (stage-0 crate map incl. `quasi-lsp`) · → editors/README.md (editor asset index)
- → 10-pseudocode.md §2/§15 (slot pattern, manifest) · → 25-ffi-interop.md (outbound mirror) · → 21-distribution-registry.md (publish lifecycle)
- → 31-collaboration.md (handoff packets carry embed state) · → 33-structural-evolution.md (api-class refactors drive sdk evolution) · → 34-reflection-learning.md (embed lessons feed heuristic updates)
