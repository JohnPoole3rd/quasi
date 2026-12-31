# Security Policy

> Phase-0 revision of Quasi's vulnerability-disclosure policy, aligned with
> the phase-0 threat model (`docs/43-threat-model.md`): every surface below
> carries one of its three statuses — **trusted**, **trusted-tested**,
> **proved** — and a security finding is a promotion/demotion *event* under
> that file's update protocol (§5), never a silent patch. House rule:
> *decisions are recorded, not absorbed* (`CONTRIBUTING.md` §3).
>
> Honest pre-alpha posture (→ 01 §10): known gaps are published up front
> (§5), not buried. Scope follows the threat model's boundary rule
> (→ 43 §6): Quasi is the compiler / language surface; orchestration around
> it belongs to the wrapping harness and is out of scope here.

## 1. In-scope surfaces

| Surface | What it is | Threat-model anchor |
|---|---|---|
| `quasi` binary + verbs | stage-0 Rust host (`crates/`, 8 crates): `check` / `test` / `prove` / `run` / `build` / `lint` / `rewrite` / `axioms` / `guide` | → 43 §2 trust chain |
| Runtime sandbox | `quasi run` default-deny: the `needs` set *is* the permission set; no ambient authority (design at phase 0, enforcement phase 1) | → 43 §3 |
| Incremental store | content-addressed verdicts (`crates/quasi-store/`); schema versioning from day one | → 43 §3 |
| Verification pipeline | parser → HIR → MIR → obligations → proof store; SMT auto-discharge (Z3-class) | → 43 §2 |
| FFI boundary | foreign contracts taken as axioms; `quasi check --ffi-delta` flags boundary changes | → 43 A6, → 25 |
| Install / release artifacts | SHA-256-verified installer, home-dir install, no root; channel cuts per `RELEASE.md` | → 05 §8, → 21 |
| Docs-as-data pipeline | guide cards / signature files cross-checked by `scripts/` CI | → 43 §3 |

## 2. Reporting a vulnerability

**Channel:** email `security@quasi-lang.example` *(placeholder — replace with
the canonical contact once the repo remote is confirmed; tracked as an open
decision-log item)*, or a private security advisory once the remote exists.
Do not open a public issue for an unpatched vulnerability; low-severity
findings are fine as public issues.

**What helps us triage fast** — the toolchain ships with no telemetry
(→ 05 §8), so the report is the only signal:

- the affected surface (verb, crate, artifact) and the Quasi channel/version
  (`nightly` / `canary` / `alpha` / `beta` / `stable`, `RELEASE.md` §1);
- a minimal reproduction: a `package.quasi` + source fragment, or a contract
  that mis-discharges;
- expected vs. observed behavior in the threat model's vocabulary — which
  status or trust assumption broke;
- a suggested fix, if any.

**Response targets:** acknowledgement within 2 business days; severity
assignment within 5.

## 3. Triage & severity

| Severity | Meaning | Examples |
|---|---|---|
| critical | silent wrong verdicts; sandbox escape; supply-chain compromise of install artifacts | a contract discharges while violating its `ensures`; `run` grants ambient authority |
| high | soundness holes in a trusted surface; unsound store invalidation | ownership facts (A1) broken; obligation-hash collision makes a stale verdict look fresh |
| medium | robustness / DoS in the toolchain; misleading diagnostics on security-relevant paths | parser hangs on pathological input; `--ffi-delta` misses a boundary change |
| low | hardening; register inconsistencies | a phase-0 surface lacks its `A#` entry; guide card drifts from the axiom register |

Severity feeds the decision log (§4). A fix that changes a surface's status
is a recorded promotion/demotion event (→ 43 §5); a fix that adds or weakens
a trust assumption gets an `A#` entry plus, where language-level, a
`quasi axioms` register entry (QUASI2100 / QUASI2110, `CONTRIBUTING.md` §3).

## 4. Fix & disclosure process

1. **Record.** The report becomes a decision-log entry — *date · decision ·
   rationale · evidence · status* (open / landed / superseded) — mirrored in
   `docs/18-consolidation-ledger.md` (the SSOT).
2. **Fix.** Through the normal branch/PR flow (`CONTRIBUTING.md` §1) with the
   baseline checks (`cargo build` / `cargo test`) and the repo gates; a fix
   touching syntax or contracts also carries harness evidence
   (`harness/results/`).
3. **Update the threat model.** Promotion/demotion is a recorded event
   (→ 43 §5): the affected §2/§3 row changes with evidence, and new holes get
   `A#` entries. Holes stay visible.
4. **Coordinate disclosure.** Reporter and maintainers agree an embargo;
   default window is 90 days from acknowledgement, shorter for critical. The
   public write-up (advisory + decision-log entry) lands with the fix.
5. **Credit.** The reporter is credited in the advisory and in the next
   channel cut's derived changelog (`RELEASE.md` §4) — unless they prefer
   anonymous.

## 5. Known gaps at phase 0 (published up front)

Phase 0 ships docs, corpus, and harness results — the stage-0 host is stubs
(→ 15). The registered hole list lives in `docs/43-threat-model.md` §4; the
security-relevant ones:

| # | Gap | Mitigation today |
|---|---|---|
| A1 | ownership facts assumed sound (VER-12) | registered, not hidden; diagnostics name the fix |
| A2 | SMT solver correctness trusted — answers are models, not proof terms | solver version+config captured in obligation hashes; re-check path is P1-2 |
| A6 | FFI contracts taken as axioms | per-package `quasi axioms` allow-list; `--ffi-delta` |
| — | runtime sandbox is design-only at phase 0 | enforcement + profile verdicts land in phase 1 |
| — | installer signing/verification not yet shipped | SHA-256 checksum policy committed (→ 05 §8) |

## 6. Out of scope

- **Harness side** — orchestration, approval flows, autonomy policy around
  Quasi (→ 00, → 43 §6). Report those to the harness project.
- **Third-party FFI code** — the foreign contract *is* the axiom; report the
  boundary, not the foreign internals (→ 43 A6).
- **Hardware / OS semantics** — the documented bottom of the trust chain
  (→ 43 A5).
- **Crypto** — the phase-0 toolchain embeds none; if a cut adds any, it gets
  an `A#` entry and an audit note here first (→ 01 §10).

## 7. Security-relevant commitments

- **No telemetry, no auto-update checks** — an agent can run the toolchain in
  a sealed sandbox (→ 05 §8).
- **Hermetic runs** — `--frozen` (locked/offline), `--offline`,
  `--read-only-store` (→ 05 §8).
- **Default-deny runtime** — the `needs` set is the permission set; profile
  grants are recorded in the store (→ 06 §6, P2-11).
- **Install hygiene** — SHA-256-verified installer, home dir, no root
  (→ 05 §8).

## 8. Supported versions

Phase 0 ships no tagged toolchain (docs only, `RELEASE.md` §1); fixes land on
`main` and flow through nightly/canary. From phase 1, security fixes follow
the channel table in `RELEASE.md` §5 — `stable` always carries them;
`beta` / `alpha` carry them at the next cut.

---

*Links: → 43-threat-model.md (statuses, trust chain, A1–A9, update protocol) ·
→ 01-research-blood.md §10 (honest pre-alpha posture) · → 05-agent-workflow.md
§8 (sandbox & privacy) · → 06-compiler-architecture.md §6 (permissions) ·
→ 18-consolidation-ledger.md (decision-log SSOT) · → 21-distribution-registry.md ·
→ 25-ffi-interop.md · `RELEASE.md` (channels).*
