# Plan queue

## Active

- [~] P1 DL-060 — @pvl — implementation + in-repo maintenance complete; remaining work is explicit-owner release actions, external interoperability/schema refresh, or optional native/signing/module-split hardening — [details](dotlink-handoff-2026-10-01/TODO.md)
- [~] P1 017-main-shared-consumer-backport-2026-11-18 — @pvl — D1-D7 + v0.17.x equivalence + process/control + trusted Remote Start issuer cutover complete in signed source `648519a`, pinned to published AW `b8a46a9`; only external native/Bubblewrap gates and frozen sandbox/config-v13 remain — [details](017-main-shared-consumer-backport-2026-11-18/README.md)
- [!] P2 DL-110 — @agent — Remediation committed; native Windows/macOS and Bubblewrap smoke checks blocked in connector — [details](dotlink-reliability-2026-10-26/README.md)
- [!] P2 DL-120 — @agent — All seven review fixes committed; native Windows/macOS and Bubblewrap smoke gated — [details](dotlink-recovery-2026-10-26/README.md)
- [!] P2 DL-130 — @agent — Runtime/OAuth fixes committed; native Windows/macOS and Bubblewrap smoke gated — [details](dotlink-live-credentials-2026-10-26/README.md)
- [!] P2 DL-140 — @agent — Four review fixes committed; native platform smoke tests remain gated — [details](dotlink-postreview-2026-10-26/README.md)

- [x] P2 pre-017-main-convergence-2026-11-18 — @pvl — Shared-first pre-v0.17 timestamp/page/default convergence complete; 0.17.x remains deferred — [details](pre-017-main-convergence-2026-11-18/README.md)

## Icebox

- [ ] 017-sandbox-consumer-deferred-2026-11-18 — @pvl — Designed/frozen dotlink config-v13/generic-mount consumer; do not implement until explicitly promoted — [details](017-sandbox-consumer-deferred-2026-11-18/README.md)
- [ ] P2 DL-150 — AI-native, token-efficient tool core; v1 + v2 canonical Job/Graph/runtime design fully sealed after a second correctness/security/edge-case review, implementation not started — [details](dotlink-ai-native-filesystem-2026-10-31/README.md)

- [ ] P2 aw-job-output-grep-convergence-2026-11-15 — Dotlink MCP/Job/grep adapter after AW shared checkpoint — [details](aw-job-output-grep-convergence-2026-11-15/README.md)

## Closed

- [x] DL-100 — `716ad06` + follow-ups through `dc7f59b` — 2026-10-26 — MCP modularization, safe writes, transport hardening, and regression coverage — [details](../archive/2026-q4/plans/dotlink-tool-review-2026-10-26/README.md)
- [x] DL-090 — `00e45db` — 2026-10-25 — Tunnel tuning: one validated `TunnelTuning`, concurrency `8 -> 16`, poll batch `25 -> 32` — [details](../archive/2026-q4/plans/dotlink-tunnel-tuning-2026-10-25/README.md)
- [x] DL-080 — `9c4a65e` — 2026-10-25 — Tool surface v2: `grep`, multi-file `edit`, Codex `patch`, `bedit`, `bread`/`bwrite` renames — [details](../archive/2026-q4/plans/dotlink-tool-surface-2026-10-25/README.md)
- [x] DL-050 — `v0.9.0` — 2026-10-18
- [x] DL-070 — `v0.9.0` — 2026-10-18
