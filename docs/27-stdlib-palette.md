# Quasi: Stdlib Palette (Phase-0 Frozen Surface)

Design center: **one canonical catalog of what the stdlib stub surface *is* at
the phase-0 freeze.** The stdlib policy (→ 07-stdlib-ecosystem.md) says
batteries included, every item contract-carrying, every service doubled; this
note is the **palette** — the frozen, by-name surface phase 0 (spec & syntax
freeze, → 08-roadmap.md) commits to, on three axes:

1. **Effect vocabulary** — services + deterministic doubles (§1);
2. **Predicate library** — the Layer S user-predicate surface (§3, → 04 §3a);
3. **Guide palette** — the one-screen cards that teach the surface (§4).

At phase 0 the stdlib ships as **stubs**: names, clauses, and contracts are
frozen (machine-readable signature files, generated + CI-checked, §5);
implementations and double bodies land in phase 1 (→ 47-preview-phase1.md).
One concept, one spelling: the phase-0 glossary is the authority
(→ 44-glossary.md); where this note and another note disagree, the
consolidation ledger wins (→ 18-consolidation-ledger.md).

## 1. Effect vocabulary — services & doubles

The frozen effects model (→ 03-language-design.md §3, → 44 §2): every
function declares `needs { services }` + `fails { errors }`; tests swap
services with `provide { ... }` — resolution at compile time, no runtime DI,
no mock framework. Naming rule: `std.sys.*` = OS-level services;
`std.<domain>.*` = domain services/helpers. Implementations are
`layer <Service>.<Impl>: <Service>` (→ 10-pseudocode.md §4). Empty
`needs { }` is legal and meaningful — pure.

| Service (palette) | Named doubles (each a tier-3 conformance double) |
|---|---|
| `std.sys.Fs` | `std.sys.MemFs` (in-memory), `std.testing.TempDir` (temp-dir fixture) |
| `std.sys.Clock` | `std.sys.Clock.{Test,Fixed}`, `std.{tasks,sim}.SimClock` |
| `std.sys.Stdio` | `std.sys.Stdio.Capture` (stream-tape record/replay) |
| `std.sys.Env` | `std.sys.Env.Fixed` (fixed-env snapshot) |
| `std.sys.Process` | `std.sys.Process.Scripted` (scripted stdout/exit/timing) |
| `std.sys.Net` | `std.sys.Net.Loopback` (in-process socket pair) |
| `std.tasks.Tasks` | `std.tasks.Tasks.Deterministic` (reproducible concurrency) |
| `std.log.Log` | `std.log.Log.{Null,Capture}` (drop / buffered-sink assertion) |
| `std.rand.Tape` | seeded tape generators — the determinism seam for property tests |

Rules (→ 07 §1/§5, → 44 §2):

1. **Every service has at least one deterministic double** — no service goes
   effect-only without one; doubles ship in phase 1.
2. **Every double is a service with a tier-3 conformance contract** — it must
   satisfy the same `requires`/`ensures` as the real service; the checker
   proves double-vs-service conformance at tier 3+ (→ 04-verification-system.md).
3. **Doubles are standard services, not a framework** — name the double, keep
   the contract; `provide { std.sys.MemFs } { ... }` is the whole test story.
4. **Totality interacts:** a `#[total]` function may not need IO services
   unless marked `#[unconfined]` (→ 04 tier 2).

The phase-0 reference examples exercise exactly this surface
(`examples/cli-service`, `examples/paginate`, `examples/raced-replicas`:
`std.sys.{Fs,Stdio,Net}`, `std.tasks.Tasks`, `std.rand.Tape`,
`std.sys.MemFs`, `std.tasks.Tasks.Deterministic`,
`std.{tasks,sim}.SimClock`) — palette and examples are one set.

## 2. Pure helper palette

Everyday pure helpers (→ 07 §1): `std.text`/`std.bytes` (UTF-8 safe,
char-boundary aware), `std.num` (parse/min/max/clamp — `std.num.clamp`),
`Vec`/`Map`/`Set` (+ `OrderedMap`, `SecureMap` for untrusted keys),
`Option`/`Result` with `?`/`??`/`catch`, `std.json` (+ cursor API,
`std.json.decode`), `std.path`, `std.time`, `std.url`, `std.mime`, `std.enc`
(hex/base64), `std.compress.{gzip,deflate,zstd}`, `std.sort`,
`std.sync.{Mutex,SingleFlight,Channel,Waker}`, `std.Redacted`.

Consolidation surfaces (→ 18 §10d) — new stdlib domains, each with a
deterministic double per rule 1 above: `std.flow` (data-transformation
pipelines), `std.feedback` (typed feedback/reward), `std.perf.*`
(performance posture), `std.cost` (economic modeling), `std.quality`
(data-quality dimensions), `std.comm.*` (communication protocols),
`std.a11y` (accessibility/i18n), `std.build.*` (build graph), `std.store.*`
(store access), `std.units` (units/precision), `std.stream` (streaming),
`std.schedule` (scheduling), `std.tenant` (multi-tenancy), `std.env`
(constrained environments).

Boundary: the palette is the **stdlib core**. First-party packages (UI, SQL,
HTTP, formats, archives, …) live in the same repo and version together but
are cataloged in → 07 §2 — they *consume* the palette, they are not it.

## 3. Predicate library — Layer S user predicates

The frozen minimal Layer S grammar (→ 04-verification-system.md §3a) is
first-order + equality + user-defined predicates, quantifiers, induction over
declared datatypes; decidable-ish fragments map straight to SMT (Z3-style)
for auto-discharge. The palette's predicate surface:

- **Spec types:** `Int` (the numeric spellings `u64`/`i64`/`u32`/`i32`/`u8`/
  `usize`/`isize` all map to `Int`), `List` (inductive datatype
  `nil | cons(item, next)`), `Bool`/`bool`.
- **Quantifiers:** `forall x: T. …`, `exists x: T. …` (binder names are
  capture-safe; the encoder renames binders as needed).
- **Core predicate library** — declared with **structural defining axioms**,
  so quantifier-free and constructor-level goals auto-discharge:
  `length`, `append`, `take`, `nth`, `head`, `sorted`, `mem`. (`nth` is
  total: the index clamps at the empty-list default.)
- **Division:** `a / b` encodes as Euclidean `qdiv` with per-occurrence
  quotient/remainder instance axioms (`a = q*b + r`, `0 <= r < |b|`, guarded
  by `b != 0`) — Z3's built-in `/` is uninterpreted (measured).
- **Extension rule:** an unknown application name becomes an uninterpreted
  function symbol — extend the library by *declaration* (with defining
  axioms), never by naming convention.
- **Induction:** datatype induction over declared datatypes (the `List`
  nil/cons step cases are the shape the corpus exercises); deep induction
  goals may fall to manual proof (Layer D depth, → 04 §3a).
- **Domain additions ride existing seams:** the temporal predicates
  `eventually` / `followed_by` / `within(Duration)` (streaming, →
  27-event-streaming.md) are a **dependency** on the temporal types
  (→ 03 §10e), not a duplication.

Corpus coverage requirement: arithmetic, quantifier, datatype-induction, and
predicate-library cases must all be represented across the 30-contract
Layer-S corpus (→ 51-corpus-guide.md, → 08-roadmap.md); per-fragment
decidability is recorded per contract in `corpus/layer-s/MANIFEST.md`.

## 4. Guide palette — one-screen cards

Every surface area ships a `quasi guide <topic>` card — offline, one screen
(→ 05-agent-workflow.md §7, → 07 §4). The phase-0 card set is 16 cards at
`guides/NN-<topic>.md` (the roadmap requires ≥ 15 topics incl. proofs, →
08-roadmap.md / → 44 §5):

| Card | Palette slice it teaches |
|---|---|
| `01-language` | item kinds + slot pattern — where stdlib items are declared |
| `02-ownership` | linear-by-default values crossing service boundaries |
| `03-effects` | §1 surface: needs/fails/provide, doubles, QUASI22xx codes |
| `04-bytes` | byte-level data + encodings (`std.bytes`, `std.enc`) |
| `05-packages` | the module/manifest model the palette lives in (`package.quasi`) |
| `06-concurrency` | structured scopes + `Tasks.Deterministic` |
| `07-testing` | property tests, seeds, `std.rand.Tape`, doubles |
| `08-ui` | first-party UI surface (packages, not std core) |
| `09-perf` | `std.perf.*` posture + budget vocabulary |
| `10-ffi` | service boundaries crossing FFI |
| `11-style` | formatting / canonical-form rules |
| `12-naming` | no-stutter names (`csv.parse`), `as_`/`to_`/`into_` conventions |
| `13-traps` | common agent mistakes on the palette |
| `14-upgrading` | contract-derived versioning + migration |
| `15-proofs` | tier ladder + Layer S predicates in contracts |
| `16-signature-files` | the stub-surface format spec (§5) |

Discovery commands: `quasi guide std` (everyday signatures, exact),
`quasi map --sig 'std.*<kw>*'` (matching records across std + loaded
packages), `quasi show --docs SYM` (definition + docs + callers).

## 5. What every palette item ships

The stub-surface promise (→ 07 §1/§5, guides/16-signature-files.md):

1. **Exact signature** — machine-readable sig file (`std.sig`), generated
   from the store, committed, versioned with the compiler, CI-checked.
2. **Docs** — one-line `///` doc rides in the sig record.
3. **Contract** — tier-3 minimum (`requires`/`ensures` in Layer S).
4. **Law pack** where applicable (trait/service laws; the `laws` first-party
   package, → 07 §2).
5. **Test double** where the item is a service (§1 table).

Phase-0 posture: items ship as **frozen-name stubs** — signature, clauses,
and contract text are the freeze; bodies + doubles land in phase 1
(→ 47-preview-phase1.md). Extending the palette: a new stdlib domain enters
through the consolidation surfaces (§2) with a deterministic double; naming
is no-stutter (→ 49-naming-conventions.md); dialects stay
`quick`/`contracted`/`proved` (→ 44 §4); weakening a contract or adding an
axiom is a review event (→ 04 §3c, `quasi check --contract-delta`).

## See also

- → 03-language-design.md §3 — effects: needs/fails/provide, capability model
- → 04-verification-system.md §3a — frozen Layer S grammar + predicate library
- → 07-stdlib-ecosystem.md §1–§2 — std policy, doubles, package catalog
- → 10-pseudocode.md §4 — `service`/`layer` canonical syntax
- → 18-consolidation-ledger.md §10d — consolidation-surface decisions
- → 44-glossary.md §2 — frozen effects & doubles vocabulary
- → 47-preview-phase1.md — what the stubs become in phase 1
- → 49-naming-conventions.md — palette naming rules
- → 50-quickref.md · → 51-corpus-guide.md — one-page cheat sheet + corpus guide
- guides/03-effects.md · guides/16-signature-files.md — cards for §1 and §5
- SKILL.md — agent API manual (embedded sig blocks, `quasi guide std`)
- → 27-event-streaming.md — temporal predicate additions (§3)