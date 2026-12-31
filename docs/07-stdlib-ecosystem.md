# Quasi: Standard Library & Ecosystem

Policy from both sources: **batteries included, same repo, versioned together**
(Blood), and **every library item carries its contract** (Rattle: "contracts"
are an open std-lib work item — Quasi makes them mandatory from the start).

---

## 1. Std core (core services + pure helpers)

Services (effectful, swappable via `provide` at compile time — no runtime DI,
no mock framework; OS-level under `std.sys.*`, domain services/helpers under
`std.<domain>.*` — vocabulary frozen in → 44-glossary.md §2, canonical
registry: → 06 §6):

| Service | Named doubles (each ships a tier-3 conformance contract) |
|---|---|
| `std.sys.Fs` | `std.sys.MemFs` (in-memory), `std.testing.TempDir` (temp-dir fixture) |
| `std.sys.Clock` | `std.sys.Clock.{Test,Fixed}`, `std.{tasks,sim}.SimClock` |
| `std.sys.Stdio` | `std.sys.Stdio.Capture` — records stdin/stdout/stderr to a stream tape; replays captured streams for regression tests |
| `std.sys.Env`, `std.sys.Process` | `std.sys.Env.Fixed` (fixed-env snapshot), `std.sys.Process.Scripted` (scripted stdout/exit code/timing) |
| `std.sys.Net` | `std.sys.Net.Loopback` (in-process socket pair — no real ports) |
| `std.tasks.Tasks` | `Tasks.Deterministic` (reproducible concurrency) |
| `std.log.Log` | `std.log.Log.{Null,Capture}` (drop / buffered-sink assertion) |
| `std.rand.Tape` | seeded tape generators — the determinism seam for property tests |

**Every double is a service with a tier-3 conformance contract** — it must
satisfy its service's `requires`/`ensures` (→ 04-verification-system.md), so
the `provide` story is testable by construction. Concretely: `Stdio.Capture`
ensures *replayed output ≡ recorded output for identical inputs*;
`Process.Scripted` ensures *spawn returns the scripted (stdout, exit, timing)*;
`Env.Fixed` ensures *lookups are pure reads of the fixed snapshot*. All
doubles ship in Phase 1 (→ 08-roadmap.md): no service goes effect-only without
at least one deterministic double (rule 2 below).

Pure helpers (Blood's everyday set, kept): `std.text`/`std.bytes` (UTF-8
safe, char-boundary aware), `std.num` (parse/min/max/clamp — `std.num.clamp`),
`Vec`/`Map`/`Set` (+ `OrderedMap`, `SecureMap` for untrusted keys),
`Option`/`Result` with `?`/`??`/`catch`, `std.json` (+ cursor API,
`std.json.decode`), `std.path`, `std.time`, `std.url`, `std.mime`,
`std.enc` (hex/base64), `std.compress.{gzip,deflate,zstd}`, `std.sort`,
`std.sync.{Mutex,SingleFlight,Channel,Waker}`, `std.Redacted`.

**Every std item ships:** exact signature (machine-readable), docs, a
contract (tier-3 minimum), a law pack where applicable, and a test double
where it's a service. Signature files are generated and CI-checked — docs can't
drift (Blood's `BEGIN GENERATED` block pattern).

**Consolidation surfaces (50-lens pass — → 18 §10d).** New stdlib domains, each
with a deterministic double per rule 2 below: `std.flow` (data-transformation
pipelines — → 26-data-persistence.md), `std.feedback` (typed feedback/reward —
D42–D47), `std.perf.*` (performance posture — D75–D82), `std.cost` (economic
modeling — D83–D89), `std.quality` (data-quality dimensions — D90–D95),
`std.comm.*` (communication protocols — D143–D150), `std.a11y` (accessibility/
i18n — D129–D136), `std.build.*` (build graph — → 24-build-graph.md),
`std.store.*` (store access), `std.units` (units/precision — →
28-units-precision.md), `std.stream` (streaming — → 27-event-streaming.md),
`std.schedule` (scheduling — → 41-scheduling-automation.md), `std.tenant`
(multi-tenancy — → 40-multi-tenancy-isolation.md), `std.env` (constrained env —
→ 39-edge-constrained.md).

## 2. First-party packages (same repo)

The repo root is a workspace (`[project] kind = "workspace"`, → §3): member
packages — the phase-0 reference examples `examples/cli-service`,
`examples/paginate`, `examples/raced-replicas` — each carry their own
`package.quasi` + `src/` skeleton and stay versioned together with the root
(→ 10-pseudocode.md §15). Inherited catalog (Blood's matrix, extended with
Rattle's stack surfaces):

| Area | Packages |
|---|---|
| Apps & terminals | `ui` (native GPU: windows, controls, layout, text, animation), `tui`, `terminal`, `vt`, `motion` |
| Databases | `sql` (maps rows to structs), `bsqlite` (SQLite in-language), `pg`, `redis`, `kv` |
| Networking | `http` (+ router/client derive, `Call.Loopback` for socket-free tests), `grpc`, `jsonrpc`, `quic`, `tls`, `jwt`, `mcp`, `otel`, `metrics`, `log` (built on the `std.log.Log` service, §1) |
| Data formats | `toml`, `yaml`, `csv`, `cbor`, `msgpack`, `proto`, `md`, `xml`, `semver`, `html`, `pdf`, `svg`, `mermaid`, `binfmt` |
| Archives | `zip`, `tar`, `brotli`, `lz4`, `xz`, `snappy` (+ std.compress) |
| Text | `regex`, `diff`, `fuzzy`, `syntax`, `grammar`, `tree_sitter`, `ansi`, `text.font` |
| UI/media | `image`, `audio`, `flac`, `ffv1`, `color`, `gpu`, `shader`, `materials`, `noise` |
| Math/crypto/time | `math`, `blas`, `uint`, `kmeans`, `bls`, `crypto`, `kzg`, `merkle`, `secp256k1`, `time`, `timeline`, `decimal`, `rational` |
| Infra | `schedule` (retry/backoff/jitter/cron), `cache` (LRU/TTL/single-flight), `config` (dotenv+TOML), `ratelimit` (GCRA), `pool`, `walk`, `watch`, `verify` (model checking), `lua` (embedding) |
| FFI/ABI | `@ffi` (generated bindings from headers/IDL), `@export` (host-visible entry points), `abi`, `objc`, `jni`, C-calls |

**Quasi additions (fusion):**

- `refine` — the refinement-workflow toolkit (reference impl + N optimized
  impls against one contract; `04` tier 4).
- `laws` — law packs for common traits (Ord, Monoid, Functor, Semigroup,
  Eq/Hash consistency) with proved-or-auto-discharged obligations.
- `axioms` — axiom register tooling per package.
- Cloud/deploy surface (Rattle's stack): deploy files, health checks,
  container-friendly small images — later phase, same repo.
- **Consolidation surfaces (→ 18 §10d):** `flow` + `quality` (data pipelines +
  quality, → 26-data-persistence.md), `feedback` (typed feedback/reward),
  `perf` + `cost` (performance + economic modeling), `comm` (protocol
  endpoints), `a11y` (accessibility/i18n). Each is a stdlib domain (§1) with a
  deterministic double; deployment/release engineering folds in here too (→
  21-distribution-registry.md).

## 3. Package system (from Blood)

- `package.quasi` / `workspace.quasi` manifests; `pkg add|remove|update|lock|
  fetch|why|info|search|publish|refresh|yank` (canonical verb registry → 06
  §6; deprecation lifecycle → 45-deprecation-policy.md); official deps pinned
  to the store, `std` pinned like any dep (→ 10 §15). Dep ranges are
  contract-compatibility ranges — `^1.4` (MINOR/PATCH), `~2.1.0` (PATCH
  within a MINOR), `=0.3.2` (exact), `{ path = "../…" }` (workspace/path
  dep) (→ 21-distribution-registry.md §1a).
- **Module model (phase-0 skeleton, → 10 §1–§2, → 49-naming-conventions.md):**
  files and directories are modules — `src/page/api.quasi` is `page.api`;
  dotted paths map to directories, and a directory's `mod.quasi` is its
  surface. Fixed surface file names: `main.quasi` (binary entry), `lib.quasi`
  (the package's public surface), `mod.quasi` (module re-exports),
  `<topic>.quasi` (topic file, kebab slug). `use` imports by dotted path;
  `pub` exports, `priv` keeps internal. Package/module names follow
  no-stutter (`csv.parse`, not `csv.parse_csv`; → 44 §6).
- **Manifest sections (→ 10 §15, → 20-test-and-lifecycle.md §1b, → 21 §1a):**
  `[deps]`, `[project]` (`kind = lib|bin|workspace`, `dialect` — frozen set
  `quick`/`contracted`/`proved`, → 44 §4 — `surface = "lib.quasi"`),
  `[registries]`, `[release]` (`channel`, `floor`, `debt_budget`,
  `artifacts`). Package identity = (name, version, registry, content-hash):
  the first three are declared in the manifest; the content-hash (SHA-256) +
  publisher signature are derived by `pkg publish`. Declared packages
  participate in resolution/lockfile/publishing; ad-hoc directories are
  local-only until declared — `quasi new` promotes ad-hoc → declared
  (→ 21 §1a, checker rule QUASI4801/4803).
- **Publishing & deprecation lifecycle:**
  - **Registry model (decision D15, logged → 09; detail → 21 §1a):** v1 is
    **same-repo-only** (batteries-included; open until Phase 1 ships the pkg
    surface) — published packages live in the Quasi repo or org repos.
    External registries are supported from day one via the `[registries]`
    manifest section — a registry entry is **name + url + verification key +
    snapshot pin** (declared, keyed, verified, never ambient); the v1 policy
    stays same-repo-only, revisited at 1.0. Registry trust is a trust
    surface: adding/changing a registry or publisher key is a **review
    event** (like an axiom, → 04-verification-system.md §3c), flagged by
    `--package-delta` and recorded as a decision (→ 11-new-ideas.md §5).
  - **`pkg publish`:** validates (tier-3 contracts present, signature files
    regenerated, docs gate passes), derives the version from the contract
    diff (→ 11 §2 contract-derived versioning), signs the artifact, uploads
    to the catalog. CI gate: `quasi check --version-impact` must agree with
    the derived version.
  - **Signing & provenance:** every published version is signed (project
    release key); the registry entry records build provenance — toolchain
    version, inputs hash, reproducible-build check — so an agent can verify
    it is installing what the catalog says.
  - **Yank & deprecate:** `pkg yank NAME@VERSION` unlists a version (existing
    locks keep resolving); `pkg deprecate NAME --successor X --note "..."`
    marks items deprecated in the catalog + guide cards; `quasi lint` warns
    on use of deprecated items. Post-1.0 policy: deprecate → keep ≥ 2 minor
    versions → remove in a MAJOR release, with migration notes via
    `quasi rewrite` (contract-derived versioning makes the removal a derived
    MAJOR when contracts change — → 11 §2).
  - **Catalog refresh:** `pkg refresh` pulls signed catalog snapshots;
    offline-first — `pkg search` never needs the network (canonical verb →
    06 §6; decision → 09 D15).
- **Offline catalog**: `pkg search` works with no network (Blood's key agent
  affordance — check before hand-rolling).
- **`quasi.lock`** + toolchain pinning: `quasi pkg lock` writes the lockfile
  pinning the full transitive closure *and* the catalog snapshot hash (→ 21
  §1b, → 10 §15); `quasi check` verifies it (drift detectable lock-vs-
  manifest, lock-vs-fetched, lock-vs-catalog). `toolchain
  install <ver>|list|default|use`; the tool auto-downloads the pinned
  compiler version if missing.
- `--frozen` for hermetic/offline CI and agent runs.
- Migration: `quasi rewrite --to X.Y.Z --apply` + `api-diff.txt` + `UPGRADE.md`.

## 4. Ecosystem artifacts (ship alongside the language)

- **Playground**: browser prove-and-run (Rattle pattern) — zero-install agent
  and human onboarding.
- **Examples catalog**: generated from repo; per example: line count, files,
  commands, expected output, contract if any (rattleexamples.com pattern).
- **FUNCTIONALITY-CHECKLIST.yaml**: every feature with status
  (works/in-progress/planned) — Rattle's public completeness table; agents can
  see what's real today.
- **Independent-book pattern**: Rattle spawned *Proofs All the Way Down*;
  Quasi's equivalent is a "contracts-first" tutorial generated from the
  examples catalog.
- **Neighbor-project pattern**: Rattle's ecosystem shows the value of
  compatible neighbors (package manager, contract-finder tool like Couplet,
  domain reimplementations like RattleSQL). Quasi ships `couplet`-style tooling
  in-repo: finds contracts that say too little and shows two answers that both
  pass — keeps agent-written specs honest.
- **Guide-card family + doc gate** (documentation-guides, D110–D114): every
  area ships a `quasi guide <topic>` card; `quasi docs` / `--doc-delta` gate the
  build so docs can't drift (→ 05 §7, → 23-cli-tooling-registry.md).

## 5. Library design rules (the fusion, stated as policy)

1. Every public library function has `needs`/`fails` + a contract (tier 3
   minimum) — libraries are composed by agents that never read implementations.
2. Every service has at least one deterministic double in-repo.
3. Every trait implementation proves its laws (or auto-discharges them).
4. Derives (`@derive`) are contract-aware: derived code inherits invariants.
5. Signature files + guide cards are generated from source and CI-checked.
6. Small WASM output is a library metric: benchmark modules tracked per
   release (Blood: 25–27% smaller than Rust gz — Quasi tracks the same).

## See also

- → 03-language-design.md — effects/services vocabulary (`needs`/`fails`/
  `provide`, capability model)
- → 04-verification-system.md — the five-tier ladder the contracts reference
- → 06-compiler-architecture.md §6 — canonical CLI/verb registry
- → 09-open-questions.md D15 — registry-model decision
- → 10-pseudocode.md §15 — `package.quasi` / `workspace.quasi` surface
- → 21-distribution-registry.md — registry plan, package identity, lockfile
- → 44-glossary.md — phase-0 frozen vocabulary (services, doubles, dialects)
