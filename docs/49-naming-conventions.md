# Quasi: Naming Conventions (Phase 0)

> Note 49 of the Quasi knowledge base. The **casing & wording rules** for the
> phase-0 surface — packages, modules, types, contracts, dialects — plus the
> machine-readable surface that rides on them. This is a consolidation note:
> it adds no new vocabulary and names each rule's source. Sources:
> → 18-consolidation-ledger.md L1/L6 (naming, locked), → 44-glossary.md §6
> (frozen spellings), → 09-open-questions.md D16 (service naming, resolved)
> and D18 (canonical keyword forms), → 23-cli-tooling-registry.md D218
> (canonical machine-readable naming rule), → guides/12-naming.md (the
> one-screen card).
>
> Boundary rule (→ 00-overview.md "Scope"): naming is a compiler/language
> surface — how code, contracts, and verdicts are *spelled*. How naming
> decisions are *made* (eval iterations, lint budgets, review) is harness-side
> tooling (→ 05 §5, `harness/protocol.md`).

---

## 1. Scope: what "frozen" means in Phase 0

Phase 0 is the spec & syntax freeze (→ 08-roadmap.md): the rules below ship as
*spec text*, not as Rust. They are validated on agents through the eval
harness (≥ 3 recorded iterations with reject / warn-normalize / accept
decisions — → 05 §5) before any implementation depends on them.

**Freeze rule.** One concept, one spelling. → 44-glossary.md decides *which
words exist* (the phase-0 vocabulary); this note decides *how they are
spelled* (casing, word shape, and the kebab↔snake mapping). Where this note
and another note disagree during phase 0, → 18-consolidation-ledger.md wins;
record the reconciliation in → 44 §6.

---

## 2. The five casings

Every Quasi surface uses exactly one of five casings. Nothing else ships in
phase 0.

| Casing | Used for | Examples |
|---|---|---|
| **kebab-case** | packages, directories, file slugs, CLI flags, prose verdict names, harness decisions | `raced-replicas`, `--contract-delta`, "delta verdict", `warn-normalize` |
| **snake_case** | functions, fields, parameters, JSON keys, obligation families, store kinds | `page_size`, `per_page`, `delta_verdict`, `ob-cache-correctness` |
| **PascalCase** | types, structs, enums, traits, services, enum variants, layers, axiom names | `User`, `NotFound`, `PageApi`, `Store.Memory`, `MemFs` |
| **SCREAMING_SNAKE_CASE** | constants | `PAGE_SIZE` |
| **lowercase single word** | dialects, tiers, keywords, clause names, primitives | `quick`, `proved`, `requires`, `intend`, `str` |

Supporting rules:

- **One-to-one hyphen↔underscore mapping** between prose kebab and JSON
  snake (→ 18 L1/L6, D185): "delta verdict" ⇔ `delta_verdict`. No third
  spelling of a kind ships.
- **Identifier grammar:** Unicode letters, digits, and `_`; may not start
  with a digit (→ guides/12-naming.md).
- **Quoted prose** — test names, model names, guide topics — is sentence-case
  prose, no trailing period: `test "every row lands on exactly one page"`.

---

## 3. Packages & modules

- **Package names are kebab-case**, one or two words, no version or tier
  suffix: `paginate`, `cli-service`, `raced-replicas`. The `name` field in
  `package.quasi` matches the directory name exactly (→ 10 §15).
- **Module paths are dotted and module-shaped:** `page.api.load_page` — files
  and directories are modules; the path names what crosses the boundary
  (→ guides/12-naming.md rule 6). Module segments in code are lowercase.
- **Fixed surface file names:** `lib.quasi` (package surface), `main.quasi`
  (binary), `mod.quasi` (module re-exports), `<topic>.quasi` (topic file,
  kebab slug) — the convention all reference examples follow (→ 10 §1).
- **No stutter:** `csv.parse`, not `csv.parse_csv`; `http.get`, not
  `http.http_get`. The module path already carries the context
  (→ guides/12-naming.md rule 1; checked by QUASI6010, §8).
- **Numbered slugs** for knowledge-base and deliverable artifacts:
  `docs/NN-<slug>.md`, `guides/NN-<topic>.md`, `corpus/layer-s/NNN-<slug>.quasi`,
  `harness/proposals/iter-NN-<slug>.prop` — zero-padded number, kebab slug.

---

## 4. Types & declarations

- **Types, structs, enums, traits, services: PascalCase**, singular noun:
  `User`, `Page`, `NotFound`, `Show`, `PageApi`.
- **Enum variants: PascalCase**; use-site shorthand `.Some(v)` / `.Ok(v)`
  (→ 44 §6). Struct-variant fields snake_case: `BadPage { index: u64 }`.
- **Fields, parameters, locals: snake_case:** `per_page`, `rows`, `text`.
- **Primitives are lowercase single words:** `bool`, `u8..u128`, `i8..i128`,
  `f32`, `f64`, `str`, `char`, `void` (→ 03 §2).
- **Refinement / newtype canonical form:**
  `type Name : Base where pred` (`type Month : u8 where 1..=12`);
  `@newtype(NonEmpty)` is sugar synthesizing that declaration (D18, → 03 §2).
- **Services: `std.sys.*` for OS-level, `std.<domain>.*` for domain**
  (D16, RESOLVED) — each segment a PascalCase capability noun:
  `std.sys.Fs`, `std.sys.Clock`, `std.http.Server`, `std.tasks.Tasks`,
  `std.testing.TempDir`.
- **Layers: `<Service>.<Impl>`** — `Store.Memory`, `Store.Sqlite`,
  `PageApi.Live`. Doubles follow the same convention under the service's own
  module (`std.sys.Clock.Fixed`, `std.sys.Net.Loopback`); every service ships
  at least one deterministic double (→ 10 §4, → 07 §1).
- **Constants: SCREAMING_SNAKE_CASE** — `pub const PAGE_SIZE : u64 = 25`
  (→ 10 §3).
- **Generics: single uppercase letters** `T`, `E`; bounds `+`-joined traits
  (`fn f<T: Eq + Show>`) (→ 03 §2).
- **Conversion verbs are checked, not suggested** (QUASI6010): `as_` for
  borrow-shaped views, `into_` for ownership transfers, `to_` for
  string/format conversions, `from_*` for constructors from a foreign shape
  (→ guides/12-naming.md rule 2).
- **Builders live on the companion:** `Owner.Companion.new(...)` — not a free
  function per type (→ guides/12-naming.md rule 3).
- **Attribute spellings split by role, both preceding the keyword**
  (→ 44 §6): behavior/totality attributes use `#[snake_case]`
  (`#[total]`, `#[never_panics]`, `#[unconfined]`, `#[measure(expr)]`,
  `#[wrap]`); shape/codegen attributes use `@lowercase`
  (`@derive(http.Api)`, `@newtype(NonEmpty)`, `@budget(...)`, `@nan`).

---

## 5. Contracts & proofs

- **Clause keywords are lowercase single words:** `requires`, `ensures`,
  `intend`, `on_fail`, in the zoned order intend → promise → concern →
  effect → recovery (→ 18 L4, D18; `intent` as a keyword is abolished).
- **Contract text is Layer S prose**; spec equality ships one spelling, `==`
  (formatter normalizes `≡`; → 44 §6); spec arithmetic is unbounded — no
  overflow obligations inside contract text (→ 10 §6).
- **Test names** are quoted sentence-case prose naming the behavior, not the
  mechanism: `test "every row lands on exactly one page"`,
  `test "GET /pages/2 serves the right window"`. Property tests carry the
  generator signature `(seed: u64, mut random: std.rand.Tape)` (→ 10 §13).
- **Model names** ride the same rule: `model "cache never exceeds capacity"
  (…)` (→ 10 §14).
- **Contract corpus files:** `corpus/layer-s/NNN-<slug>.quasi` — kebab slug
  naming the contract's shape (quantifier, induction, predicate-library
  case); per-contract decidability and discharge verdicts in
  `corpus/layer-s/MANIFEST.md` (→ 44 §5, → 04 §3a).
- **Axioms:** `pub axiom Name : <proposition>` — PascalCase name, registered
  per package; adding one is a flagged review event (→ 04 §3c).
- **Obligation IDs:** `ob-<family>-…`, family names kebab from the registry
  (→ 18 §5): `ob-cache-correctness`, `ob-macro-hygiene`,
  `ob-temporal-determinism`. Identity is the structural hash of statement +
  dependency set, not the name.
- **Verdict kinds:** JSON `kind` is snake_case (`delta_verdict`,
  `cache_verdict`, `debt_verdict`); prose is kebab-case ("delta verdict",
  "cache verdict") — one-to-one hyphen↔underscore mapping (→ 18 L1/L6,
  D185; registry → 18 §6).
- **Drift-family flags:** `--<area>-delta` = *what changed* (intra-area
  diff); `--<area>-drift` = *what diverged* (cross-artifact /
  declared-vs-actual). Registration in → 06 §6 is mandatory for every area
  (→ 18 L6, D197).

---

## 6. Dialects & tiers

- **Dialects are exactly three, lowercase single words:** `quick`,
  `contracted`, `proved` (frozen; other dialect names are abolished —
  → 44 §4, → 03 §9). Declaration: `#![dialect(proved)]`.
- **Manifest default:** `dialect = "contracted"` in the `package.quasi`
  `[project]` section (→ 10 §15).
- **Tiers are exactly five, number + lowercase word:** `1 typed`,
  `2 promised`, `3 contracted`, `4 explored`, `5 proved` (→ 04). Grade-mix
  report keys are snake_case: `tier1: 62%` (→ 18 L5).
- **Dialect escalation is written `quick → contracted → proved`** — arrow
  form, frozen names only (harness T3/T7, → `harness/protocol.md` §6).
- **Drift flagged (record here, reconcile in the owning lane's file):**
  `harness/protocol.md` §6 writes the escalation target as `verified` once;
  the frozen third dialect is `proved` (→ 44 §4). The harness lane's file is
  the place to fix it — this note does not edit other lanes' files.

---

## 7. Machine-readable surface

- **CLI flags kebab ⇔ JSON keys snake**, one-to-one mapping generated from
  the registry (D218, → 23): `--contract-delta` ⇔ `contract_delta`,
  `--all-errors` ⇔ `all_errors`. No flag or key ships without its mapped
  counterpart.
- **Emitted-verdict schema versioning** rides the store schema (→ 06 §2):
  adding a field = minor bump; removing/renaming = major (D218).
- **Store kinds are additive** — minor schema bump per addition
  (→ 18 §6b).
- **Diagnostic codes:** `QUASI####` — four digits, assigned once and never
  reused; every code documented in its guide card (→ 48 §3, → 18 §3). The
  naming/style family is `QUASI6###` (QUASI6010 = naming vocabulary).
- **Harness artifacts:** task IDs `T1`–`T8` (→ `harness/protocol.md` §1);
  proposal files `iter-NN-<slug>.prop`; decisions are kebab-case single
  words: `reject` / `warn-normalize` / `accept`.

---

## 8. Enforcement

- **The vocabulary is checked, not suggested.** `quasi lint` flags off-canon
  names under QUASI6010 and names the fix, same as every other diagnostic
  (→ guides/12-naming.md rule 4, → 48).
- **Fix the first fault:** the first violation names the fix; intra-package
  drift is flagged by the same code (→ guides/12-naming.md).
- **Shape inspection:** `quasi map --outline --kind fn|type|trait` — see the
  naming shape of a package at a glance (→ guides/12-naming.md).
- **Card vs. note:** `quasi guide naming` (→ guides/12-naming.md) is the
  one-screen offline card; this note is the full rule set. Where the card
  and this note disagree, this note — and → 18 — wins.

---

## 9. Frozen spellings (naming subset)

One spelling ships per concept. The full freeze table lives in → 44 §6; the
naming-specific rows are:

| Concept | Frozen form | Abolished / not used |
|---|---|---|
| Intent block | `intend { goal / rationale / rejects / anchor }` | `intent` as a keyword |
| Builders | `Owner.Companion.new(...)` | free-function builders per type |
| Service modules | `std.sys.*` / `std.<domain>.*` (D16) | flat or ungrouped service names |
| Layer names | `<Service>.<Impl>` (`PageApi.Live`) | anonymous or verb-shaped layers |
| Dialects | exactly `quick` / `contracted` / `proved` | other dialect names (incl. `verified`) |
| Verdict surface | prose kebab ⇔ JSON snake, one-to-one | mixed spellings in one artifact |
| Package/dir slugs | kebab-case, matching `package.quasi` `name` | snake_case package dirs |
| Module paths | dotted, lowercase, no stutter | stuttering (`csv.parse_csv`) |
| Conversion verbs | `as_` / `to_` / `into_` / `from_*` by ownership event | ad-hoc conversion verbs |
| Verdict kinds | `delta_verdict` / `drift_verdict` envelopes (L1) | per-area bespoke envelopes |

---

## See also

- → 00-overview.md — vision, design principles, scope boundary
- → 03-language-design.md — the fused language (types, effects, contracts)
- → 04-verification-system.md — the five-tier ladder, Layer S
- → 07-stdlib-ecosystem.md — services, doubles, stdlib package layout
- → 10-pseudocode.md — the canonical surface (slots, layers, manifests)
- → 12-glossary.md — the full knowledge-base glossary
- → 18-consolidation-ledger.md — SSOT: locked stances L1–L7, registries
- → 23-cli-tooling-registry.md — D218 canonical machine-readable naming rule
- → 44-glossary.md — phase-0 frozen vocabulary (which words exist)
- → 48-diagnostics.md — the `QUASI####` code scheme
- guides/12-naming.md — the one-screen `quasi guide naming` card
