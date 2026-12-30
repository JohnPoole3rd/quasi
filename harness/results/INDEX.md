# Syntax-eval harness — iteration index

Rebuilt by harness/run.sh from harness/proposals/ on every run (protocol.md §7).
Decisions are computed mechanically from the thresholds in protocol.md §5 —
never hand-edited. This index reflects the current planned proposal set;
recorded iterations accumulate as individual records.

| Iter | Slug | Accept | Warn-normalize | Reject | Iteration decision | Record |
|------|------|--------|----------------|--------|--------------------|--------|
| 01 | named-binding | 8 | 0 | 0 | **ACCEPT** | [iter-01-named-binding.md](iter-01-named-binding.md) |
| 02 | intend-blocks | 6 | 1 | 1 | **WARN-NORMALIZE** | [iter-02-intend-blocks.md](iter-02-intend-blocks.md) |
| 03 | contract-delta | 8 | 0 | 0 | **ACCEPT** | [iter-03-contract-delta.md](iter-03-contract-delta.md) |
| 04 | dialect-escalation | 5 | 1 | 2 | **REJECT** | [iter-04-dialect-escalation.md](iter-04-dialect-escalation.md) |

Phase 0 requirement: ≥ 3 recorded iterations with reject / warn-normalize /
accept decisions (protocol.md §7). Current planned set: 4 iterations.
Rerun harness/run.sh to rebuild.
