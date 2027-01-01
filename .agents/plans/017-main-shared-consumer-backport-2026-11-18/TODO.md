# 0.17 main shared-consumer backport

Base: `4f60bc3d4d2edb42c7d75f91d5dc6e8bae02d02a`

AW owner plan:
`../../../../aw/.agents/plans/017-shared-runtime-convergence-2026-11-18/TODO.md`

Release reference (read-only in this workstream):
`release/0.17 @ 3995448d7bf33794ef84c7bb51150d77cc260ada`,
`origin/release/0.17 @ 3995448d7bf33794ef84c7bb51150d77cc260ada`,
and `v0.17.5` resolves to that same commit.

## Committed

Signed pre-repin checkpoints:

- `8a3ed9d` — Nix service environment ownership hardening;
- `a36e976` — best-effort lifecycle logging;
- `690cfb5` — pre-repin runtime/MCP compatibility hardening;
- `8e14ee2` — 0.17 consumer plans/handoff.

The pre-0.17 shared convergence remains committed at `4f60bc3`.

## Fresh-review parity checkpoints

The pre-repin parity fixes are committed in `46215fe` and their owning consumer
handoff/docs in `0aea1f4`: zero-byte `jobs_read` rejection, receipt-object
merge/validation, mandatory truncation markers, post-fit visible timestamp
preservation and v0.17.5 hard-deadline wording. They remain the compatibility
oracle while D4-D7 delete the corresponding generic local helpers.

### D0 — dependency boundary

- [x] AW final implementation is signed/published at
      `b8a46a942a56a5ae5cb7e2a8fad47010fde4d65b`; AW docs/main are published
      through `4234447612421069a746c925c76a25e3ba27774a`.
- [x] AW publish authorized and completed in the current turn.
- [x] Repin the complete direct AW set atomically to `b8a46a94...`: existing
      `aw-tools`, `aw-tools-fs-unix`, `aw-tools-fs-win` plus `aw-platform` and
      lightweight `aw-mcp-protocol`. Every transitive AW Git package in
      `Cargo.lock` resolves to that same SHA, and the registry package/version
      set is unchanged by the repin.
- [x] No temporary path/sibling dependency introduced.
- [x] Revalidated dotlink main/release refs and preserved unrelated work.
- [x] D1-D3 shared process-semantic hookup completed against `b8a46a94...`.
- [x] D7 shared progress hookup complete; the local heartbeat scheduler is
      removed and lightweight `aw-mcp-protocol` is the sole generic owner.

### D1 — process provenance thin consumer

Exact post-repin edit/deletion/test order is frozen in
[D1-D3-SOURCE-CUTOVER-MAP.md](D1-D3-SOURCE-CUTOVER-MAP.md). The source inventory
found one pre-publish AW API gap only: shared physical Unix signal extraction
from `ExitStatus`. That gap is now resolved in the AW working tree via
`aw_platform::exit_signal(&ExitStatus)`, and AW's process adapter consumes the
same helper; current main now consumes it rather than duplicating cfg logic.

- [x] Replace dotlink-private stop semantics with AW shared values; retain only
      product-only `CancelOrigin::{Caller,Connector}` beside the cancellation token.
- [x] Use AW `ManagedProcessGuard` for evidence-preserving process containment.
- [x] Map reaped launcher status to shared `ProcessExit::Signal(n)` via
      `aw_platform::exit_signal`.
- [x] Remove the parallel `stop_proven -> Cancelled/DeadlineExceeded` model.
- [x] Map shared `StopRecord`/terminal `StopReason` to v0.17.x `stopped_by` spellings.
- [x] External signal => signal number, no `stopped_by`; when physical exit is
      `Signal(n)` and the final stop record has no semantic reason, render the
      v0.17.5 product-only outside-exit line exactly once. A reasoned connector
      stop sequence suppresses `from=outside` even when stop evidence is
      NoTarget/Unknown because direct-child fallback may have delivered the
      physical signal.
- [x] Retain only dotlink-owned cancellation origin needed to map shared
      `Cancelled` to product `cancel` vs `shutdown`.
- [x] Cleanup/Drop are attempt paths, not stop reasons; reasonless housekeeping
      never produces `stopped_by` or an operator stop line.
- [x] NoTarget and Unknown remain distinct; shared `StopTracker` preserves an
      original reason across Unknown retry without reconstructing evidence.
- [x] Preserve actual execution deadline/race semantics through local v0.17.5.

### D2 — final stop/exit records -> operator logs; lifecycle events -> diagnostics

- [x] Attempt-level stop evidence is not mapped one-for-one to operator output;
      dotlink logs only the final assembled completion record.
- [x] Render exact fixed-order `LOG job stop id=... reason=... outcome=...`
      exactly once from the final shared `StopRecord` plus product-only
      cancel-vs-shutdown context. Reasonless housekeeping emits no stop line.
- [x] Establish an always-visible `LogConfig::lifecycle` channel used by
      production notices today; focused coverage proves identical LOG output at
      quiet, TOOL, TOOL+REQ and REQ-only verbosity.
- [x] Prove stop/outside-exit lines are mutually exclusive, always-visible and
      survive default, verbose and quiet modes with real-binary tests.
- [x] Port non-panicking structured logger writes: LOG/TOOL/REQ lines and
      progress continuations use locked best-effort stderr writes; focused tests
      prove BrokenPipe is returned/ignored and Drop-time logging is safe during
      an active unwind.
- [x] Real-binary timeout test: exactly one stop line and no outside-exit line
      at quiet/default/verbose.
- [x] v0.17.5 real-binary external SIGKILL test at quiet/default/verbose:
      exactly one `LOG job exit id=<id> signal=<token> from=outside`, no stop
      line, no `stopped_by`; signal token is platform name or bare number with
      no whitespace.
- [x] Focused projection tests cover reasonless housekeeping plus
      delivered/gone/failed stop evidence without changing `stopped_by` rules.

### D3 — Job/Task terminal projection

- [x] Remove private duplicate process termination types/booleans; host
      completion retains shared `ProcessExit` and `StopRecord` facts directly.
- [x] Project shared compact `TaskTerminalDetail { exit, stop }` into MCP error `data`.
- [x] Preserve reaped exit/signal behind later internal/spool failure.
- [x] Preserve prior deadline through `stop=Timeout` behind later Task failure.
- [x] Use one dotlink compatibility mapper for signal/stopped_by/prose across
      synchronous result, `jobs_get` and Task failure.
- [x] Compact handoff remains a handle, not a second process verdict.

### D4 — typed refs, diagnostics and shared receipts

Exact post-repin D4-D7 edit/deletion/test order is frozen in
[D4-D7-SOURCE-CUTOVER-MAP.md](D4-D7-SOURCE-CUTOVER-MAP.md).

- [x] Replace local raw flat Job ref parsing with
      `aw_tools::execution_ref::JobRef`; do not flatten AW's hierarchical
      ownership/Agent-routing identity.
- [x] Consume shared typed `JobStatus/NodeStatus/Handoff/Cancel/Ack` receipts
      and `render_handoff(...)` rather than rebuilding control wording.
- [x] Remove local `ControlReceipt`/duplicate grammar after parity.
- [x] Use shared `bounded_diagnostic` plus the product transport-boundary
      backstop where needed.
- [x] Compatibility boundary locked: a 32 KiB caller-controlled Job ref is
      rejected compactly over both real stdio and local HTTP without reflecting
      the supplied identifier into the response.
- [x] Narrow-budget replay preserves the same typed Job/effect and stored
      receipt metadata/timestamp. Graph handoff re-reads the authoritative same
      retained Job rather than parsing cached prose; cancel replay remains
      claim-first and never rechecks revision before an exact replay.

### D5 — shared page/result budget semantics

- [x] Consume shared raw-page budget resolver and carry `RawPageBytes` through
      the finite Job read boundary.
- [x] Consume independent `SerializedResultBytes` for response projection.
- [x] Fix current `jobs_read` raw-page boundary: schema/runtime accept a
      one-byte page, reject `limit=0`, and local/stdio fallback uses the
      profile-derived serialized response capacity instead of the raw page size.
      End-to-end stdio proves rejection at zero plus 1-byte page -> ACK through
      1 -> absolute offset 1 next page without changing delivery proof.
- [x] Schema/default/max and runtime derive from the same effective `JobProfile`;
      lowering the configured output ceiling lowers both advertised and runtime
      raw-page default/max consistently.
- [x] Raw offsets/EOF/delivery/ACK proof are unchanged under response fitting:
      source reads use only `RawPageBytes`, projection uses only
      `SerializedResultBytes`, and only the fitted prefix receives delivery
      credit.

### D6 — shared MCP protocol receipt metadata and fitter

- [x] Consume only lightweight `aw-mcp-protocol` and replace local receipt
      helpers with shared `stored/has_visible/set_stored_receipt_timestamp`,
      `validate_complete_result` and `decorate_and_fit_complete_result`; full
      `aw-mcp` remains absent.
- [x] Preserve immutable stored replay timestamp: a pre-stamped replay keeps its
      original `ts`, while fresh selected results still receive a new host UTC
      Unix timestamp. Focused coverage locks stored-wins replay behavior.
- [x] Preserve bounded `_meta["io.abird/receipt"]` and visible `ts=` without
      duplication: result metadata is transactionally capped at **16 KiB**;
      unrelated keys and fields inside the reserved receipt object survive;
      malformed/non-object reserved metadata and oversized metadata fail
      transactionally; a visible stored marker is rechecked after fitting and
      never pays a duplicate sidecar reserve.
- [x] Replace the local generic serialized `CallToolResult` fitter with shared
      `fit_complete_result`; the duplicate text fitter is deleted.
- [x] Preserve the non-semantic shared fitting contract: only **text** may
      shrink, while structured content, typed media/resources, block order,
      annotations, per-block/result metadata and error status remain unchanged.
      Truncation always carries an explicit marker; if the factual minimum plus
      marker cannot fit, shared `fit_complete_result` returns an explicit limit
      error instead of silently shortening immutable facts.
- [x] Compatibility-preservation matrix locked before shared-helper swap: real
      stdio + hosted `bread(format=mcp)` prove exact Image/Audio/Resource block
      type, MIME and base64/blob payload identity; decorator coverage preserves
      synthetic `structured_content`, typed blocks and replay metadata; existing
      stdio/hosted receipt tests preserve `_meta["io.abird/receipt"].ts` + visible
      `ts=`. No live tool currently emits `structuredContent`, so that invariant
      belongs at the decorator boundary rather than a fake transport route.

### D7 — shared MCP protocol heartbeat

- [x] Replace local generic `ProgressHeartbeat` / `await_with_heartbeat` with
      shared `ProgressHeartbeat::from_token` and
      `await_with_progress_heartbeat`; the local timer/counter/send-budget
      scheduler and Drop summary are deleted.
- [x] Extract request-scoped rmcp progress token/peer only at the dotlink boundary
      and pass `peer.notify_progress(...)` as the shared send closure.
      `aw-mcp-protocol` remains the only MCP helper dependency; full `aw-mcp` is
      absent.
- [x] Pre-repin compatibility locked: production defaults remain 10 s / 100 ms;
      real hosted shell coverage proves token-gated monotonic heartbeats with no
      fake total/message. The shared cutover must preserve those values/shape.
- [x] Adopt the stronger backpressure behavior locally before repin: once a tick
      fires, pending progress delivery is raced against the same pinned operation
      future, so a blocked notification cannot add send-budget latency after the
      result is ready. Deterministic coverage uses a permanently pending delivery
      and proves it is dropped when the operation wins (no detached/post-return
      send); real hosted `jobs_get` + shell heartbeat regressions remain green.
- [x] Implement the product log sink as `ProgressHeartbeatObserver`: shared
      attempted/delivered summary maps to existing `progress_done(...)`, including
      cancellation/drop; per-tick send closure preserves `progress_mark(...)`.
- [x] Audit for real semantic progress sources: none exist in current dotlink.
      Therefore no synthetic total/percentage/message is projected. When a real
      cumulative AW known/unknown value exists, shared
      `semantic_progress_notification` / `notify_semantic_progress_bounded` is
      the required boundary.

### D8 — product-only Nix hardening

- [x] Port v0.17.4 `30099aa` module-owned environment rejection into current main.
- [x] Loop-test every reserved key:
      `DOTLINK_PROFILE`, `DOTLINK_CONFIG_FILE`, `DOTLINK_API_KEY_FILE`,
      `NGROK_AUTHTOKEN_FILE`, `DOTLINK_STDIO`, `DOTLINK_COLOR`,
      `DOTLINK_SUPERVISOR`, `DOTLINK_SSH_AGENT_SOCKET`.
- [x] Preserve allowed non-owned environment; regression covers
      `DOTLINK_VERBOSITY`, `RUST_LOG`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`.
- [x] Update Nix service documentation with ownership/source-of-truth rule.
- [x] NixOS module derivation evaluates/builds green with command-local verified
      CA bundle; Alejandra and `git diff --check` green.

### D9 — v0.17.x operational docs and equivalence

- [x] Add/adapt runtime-health-check to current `jobs_*` surface:
      30 s `jobs_get/jobs_read` waits, forward `jobs_read` paging, explicit
      ACK/Finish, compact same-Job/no-rerun handoffs and current progress logs.
- [x] Document and implement stop-line/evidence semantics from shared AW facts;
      D1-D3 now make this a current-main contract rather than a future one.
- [x] Document current receipt timestamp semantics and the roughly 30-minute
      implementation-turn guidance as workflow, not a runtime timeout.
- [x] Full semantic disposition matrix written and finally qualified in
      `V0174-EQUIVALENCE.md`; D1-D7 release behavior is Done/Superseded/
      Product-only on current main, with only explicitly deferred sandbox work
      and unavailable external runtime/deployment smokes excluded.
- [x] Pre-repin full binary/integration baseline green after fresh-review parity fixes:
      main binary **698 passed / 0 failed / 1 intentional ignored**;
      integrations **40/40** across child-env, exit-status, OAuth rotation,
      private generations and stdio tool suites.
- [x] Pre-repin strict all-target/all-feature `cargo check` + Clippy green.
- [x] Pre-repin rustfmt + `git diff --check` green.
- [x] Nix module + Alejandra + repo-wide Markdown lint green using the existing
      command-local immutable NSS CA bundle.
- [x] Post-repin D1-D3 + existing D4/B6/pre-0.17 regressions are green in the
      full current-main suite; the mandatory post-D4-D7 closing rerun is now
      complete and green.
- [x] Port v0.17.5 hard-deadline tool/schema wording: `timeout_secs` explicitly
      stops the command tree and is distinct from the caller/transport response
      wait; `background:true` changes waiting only. Focused schema regression
      passes. The v0.17.5 outside-signal line is now implemented from shared
      physical exit/final-stop facts without a duplicate local signal provenance model.
- [x] Post-repin/D1-D3 qualification: main binary **701 passed / 0 failed /
      1 intentional ignored**; integrations **42/42** including real external
      SIGKILL and timeout lifecycle tests at quiet/default/verbose; locked
      all-target/all-feature check + strict Clippy, rustfmt/diff, Markdown lint
      and NixOS module check are green.
- [x] D4 consumer checkpoint: focused Jobs receipt/ref/replay suite **17/17**;
      mandatory huge-ref stdio/HTTP, Graph no-rerun replay and cancel
      replay-before-revision regressions green.
- [x] D5 consumer checkpoint: shared budget/profile/page regressions plus real
      stdio zero/one-byte/ACK/absolute-offset tests are green.
- [x] D6 consumer checkpoint: shared result fitter/receipt replay tests, native
      Task exact-replay/fallback tests, and real stdio + hosted typed
      Image/Audio/Resource and receipt-timestamp paths are green.
- [x] D7 consumer checkpoint: all four frozen progress regressions are green;
      full second main-binary run is **701 passed / 0 failed / 1 intentional
      ignored** and integrations are **42/42**. One first-pass zero-window shell
      handoff assertion race passed **3/3** isolated without source changes.
      Locked all-target/all-feature check, strict Clippy, rustfmt and
      `git diff --check` are green.

### DS — sandbox/config-v13

The owner promoted the [sibling consumer plan](../017-sandbox-consumer-deferred-2026-11-18/TODO.md).
Implementation and verification live there.

## Tests and verification

- [x] physical-exit/final-stop-record matrix, including timeout/cancel/shutdown product projection.
- [x] real stop/outside-exit mutual-exclusion integration test at every verbosity.
- [x] failed native Task terminal-detail parity, including prior timeout + signal retention.
- [x] huge Job ref/error bound over stdio/local HTTP.
- [x] zero-byte rejection + one-byte jobs_read page inside normal response envelope.
- [x] receipt metadata typed-media/structured replay tests.
- [x] heartbeat backpressure/deadline tests.
- [x] Nix reserved-environment evaluation tests.
- [x] Full dotlink v0.17.x semantic equivalence gate through local release
      0.17.5: final main **701/0/1**, integrations **42/42**, strict Rust/static
      gates green, real NixOS flake module check green, and executable Linux
      native gates green. The connector blocked nested Bubblewrap then;
      see the later trusted launcher verification below.
- [x] Initial pre-commit review removed one unnecessary token-checked heartbeat
      `expect` and archived stale handoff material. Signed D4-D7 implementation:
      `fa01e18e3bb023dfe1d60b8ed45fd0ce53bfc0f7`.
- [x] Fresh independent review found and fixed two D4/D5/D6 integration defects:
      canonical Remote Start Job/Graph receipts are now stamped+cached before
      request-specific projection, and Jobs fit/preflight checks now measure the
      final shared decorated MCP envelope. `jobs_send` refuses stdin unless the
      complete timestamped minimal receipt fits; D5 `jobs_read` regression proves
      D6 decoration leaves credited page text unchanged. Fresh focused suite
      **8/8**, full **701/0/1 + 42/42**, locked check/strict Clippy/fmt/diff green.
      Signed remediation:
      `d32a3196ec18ada7f85176a9feed42667e5f2d6b`.
- [x] Post-commit fresh review hardened `jobs_get` Process-tail fitting:
      the Job layer now accepts a host final-response fit predicate, so D6
      receipt/timestamp overhead is included before choosing optional tail bytes.
      One private monomorphized search helper returns the exact admitted
      projection (never re-reading a winner), keeps logarithmic search for ASCII,
      and uses a bounded exact fallback for non-ASCII lossy-UTF8 boundaries.
      Adversarial 512/513-byte coverage proves largest-fit behavior. D5/D6
      `jobs_read` is exhaustively checked for every ceiling **1..=1024** where a
      page can be produced, proving decoration leaves credited text unchanged.
      The hardening is now included in signed source checkpoint
      `648519add3d174b9e13de81aeca62431591dac6d`; final repinned gate is
      **706/0/1 + 42/42** with strict Clippy/fmt/diff green.

## Post-equivalence process/control hardening — 2026-11-20

Canonical current handoff:
../../../../aw/.agents/docs/AW-DOTLINK-FULL-COMPREHENSIVE-HANDOFF-2026-11-20.md

D4-D7 and v0.17.5 semantic equivalence are complete. Do not reopen them without
a reproduced regression.

### Implemented and signed in `648519add3d174b9e13de81aeca62431591dac6d`

- [x] Canonical replay result is cached before request-specific projection.
- [x] Jobs fit/preflight checks measure final D6-decorated MCP envelope.
- [x] jobs_send proves the complete timestamped minimal receipt before
      irreversible stdin acceptance.
- [x] jobs_read page credit remains byte-identical after D6 decoration for every
      tested ceiling 1..=1024 where a page can be produced.
- [x] jobs_get Process-tail fitting uses a host final-envelope predicate.
- [x] Tail search returns the exact admitted candidate; ASCII uses logarithmic
      search and non-ASCII uses bounded exact fallback for lossy-UTF8 boundaries.
- [x] Full working-tree Rust/equivalence gates recorded in CURRENT_HANDOFF and
      the canonical cross-repo handoff.

### Process/control + trusted issuer batch — complete and signed

- [x] Ordinary waited-child exit immediately closes the remaining managed
      process group / Windows Job Object through the existing
      `ManagedProcessGuard` as **reasonless housekeeping**. No synthetic
      Cleanup/Dropped stop reason was introduced.
- [x] Inherited stdout/stderr drains have one short **250 ms post-exit grace**
      created only after the child wait resolves; the Process execution deadline
      no longer controls post-exit pipe draining.
- [x] An unsandboxed `setsid`-escaped writer that retains an inherited FD past
      grace preserves the factual command exit and marks output incomplete.
      Shared settlement now uses the existing `ProcessSettlement` API with
      `Status.incomplete` as an orthogonal output-coverage fact, so known
      `Code(0)`, nonzero and signal exits are not rewritten to `Unknown`
      solely because output is incomplete.
- [x] Model-visible revision-fenced cancel requires canonical shared Job
      ownership before compare-and-act. The public non-shared cancel CAS fallback
      is gone; a focused negative regression proves failed owner verification
      does not signal the runner.
- [x] Process stdin authority is linearized at the per-Job transition boundary:
      channel capacity is reserved effect-free, then the shared tool/shell
      generation is re-derived, the host-supplied synchronous verifier runs,
      the shared revision CAS is checked/advanced, and only then are bytes
      accepted.
- [x] The duplicate static MCP server-instruction copy was removed. `get_info`
      remains the single instruction owner and the existing one-occurrence
      regression is green.
- [x] Control-plane wait/read/cancel tests no longer depend on child-process
      sleeps or host utility discovery. They use deterministic canonical shared
      Running Process fixtures with real shared output writers and notifications.
- [x] Focused process/control regressions are green, including immediate
      descendant cleanup, escaped-`setsid` incomplete output, stdin
      revoke-before-bytes, shared-owner cancel, replay-before-revision cancel,
      Job wait/read wake behavior and single instruction ownership.
- [x] Published AW repin + final process/control/issuer-trust gate:
      AW source `b8a46a942a56a5ae5cb7e2a8fad47010fde4d65b`, signed dotlink
      source `648519add3d174b9e13de81aeca62431591dac6d`. Main binary
      **706 passed / 0 failed / 1 intentional ignored**, integrations **42/42**,
      strict all-target/all-feature Clippy `-D warnings`, rustfmt,
      `git diff --check`, Alejandra and repo-wide Markdown lint (**0 issues /
      86 files**) are green.
- [x] Trusted AW Remote Start issuer enforcement is live on the dotlink
      OAuth/client side. Ordinary OAuth and AW-bridge authority are separate:
      owner `trust-aw-bridge` / `untrust-aw-bridge` controls persist a
      monotonic per-client trust epoch; lease issuance is 401 unauthenticated,
      403 authenticated-but-untrusted, and issuer-bearing for trusted clients.
- [x] Exact committed Remote Start replay is resolved before current issuer
      trust; revoke blocks a genuinely new claim, while replay of the exact
      committed effect remains factual. Re-trust increments the epoch and cannot
      revive an older lease.
- [x] The temporary `shared_process_status` compatibility projection is
      removed; dotlink consumes the corrected shared
      `ProcessTerminal::status()` directly from the published AW pin.

### Local Job follow-up — 2026-12-27

- [x] `c840dc4`: signed immediate `jobs_read` tails for Process, Graph
      nodes and Graph results. Absolute offsets and contiguous ACK rules
      still apply. Positive waits require a non-negative offset.
- [x] `db6eea9`: hosted shell and Batch replay keep the original timestamp, handoff
      and protocol shape through settlement or a changed input parent.
      Foreground Batch receives the authenticated wait budget. Unknown
      synchronous outcomes remain listed after delivery.
- [x] Linux working tree with the existing Job changes: ordinary and
      `DOTLINK_TEST_BWRAP=1` runs each passed 716 unit and 44 integration
      tests; one opt-in differential ignored. Formatting,
      strict all-target Clippy, Alejandra and Markdown passed. Loopback only;
      no live tunnel, process-restart or non-Linux evidence.

### Published AW filesystem update — 2026-12-27

- [x] Move six manifest and nine locked sources to published AW
      `20f42f2d8e3a2e64af306f84400eb101aa6fc9da`. Linux stdio grep:
      an omitted side inherits context, zero overrides, null is invalid.
      An excluded ancestor wins for an exact file; a named directory
      starts its own walk. Relative globs preserve the absolute root.
- [x] With the five unrelated Rust edits masked, 20 shared consumer,
      policy and Bubblewrap tests plus the stdio grep journey passed.
      Both differential checks used the linked implementation; the external
      fixture came from the matching AW Tools and Control sources.
- [x] Linux working tree, locked/offline after fetch, all features with
      the reviewed differential enabled: 717 unit and 44 integration tests
      passed both normally and with `DOTLINK_TEST_BWRAP=1`.

### Job baseline outside the mount scope

- [x] Reproduced both failures on `bac8df5` with AW `f711e95c` and again
      with the filesystem update. Same failures as the earlier
      [consumer checks](../017-sandbox-consumer-deferred-2026-11-18/TODO.md).
      An unproven stop request is not a terminal cause: shared
      `ProcessTerminal::status()` reports Unknown and incomplete, not Fail.
      The first Graph shell seals writer registration for the entire Job,
      so a sibling cannot reserve its drains and the root settles early.
- [x] Both fixes are included in the [consumer update](#shared-consumer-apis)
      below. The historical checks did not qualify a release.

### Trusted launcher verification — 2026-12-27

- [x] `31c4959`: exercise production interpreter and Bubblewrap preparation
      instead of synthetic launcher trust. Keep the output-ceiling test
      independent of Bash; inspect the platform's exact shell tool name
      separately. Unix descendant checks require a real child to start and
      verify its delayed write never reaches the granted directory.
- [x] Linux working tree, `cargo test --locked --all-features --no-fail-fast`
      ordinary and with `DOTLINK_TEST_BWRAP=1`: each 716 unit + 44 integration
      passed, one differential ignored. Nested Bubblewrap 0.12.0 used the
      build-pinned Nix executable. Checked RO/RW, denied and protected paths,
      cache grants, source replacement and managed descendants. Formatting,
      strict all-target/all-feature Clippy, Alejandra and Markdown passed.
      This supersedes the connector's procfs limitation for these tests,
      not the native-platform, hardware or stronger containment gates.

### Shared consumer APIs

`7ff01c4` — adopt AW 0.17 consumer APIs on `6df23fac`. No release.

- [x] Pin seven direct and eleven locked AW crates to published
      `02ad6798b324604efe872c666daf72bf93e57f60`. Align Serde with AW
      (1.0.228, serde_json 1.0.145). Keep conformance test-only.
- [x] Use finite Job parsing, pinned reads, exact MCP projection, shared
      Process drains, mutation checks and bounded tunnel encoding.
      Keep grants, replay, transport deadlines and retention in Dotlink.
- [x] Reject null ACKs; retain the exact stdin confirmation across delivery.
      Leave Graph drain admission open for sibling shells. Distinguish an
      unproved launch or stop from a known terminal outcome.

Verification on x86_64 Linux, locked Rust 1.98.1 development shell:

- [x] `cargo build --locked --offline --all-features`, strict all-target,
      all-feature Clippy and formatting passed. Linux Cargo metadata and
      production trees for Linux and all five distribution targets resolve
      one AW revision without Agent Core, Host, Store or AW's MCP transport.
      Target resolution is not a cross-build.
- [x] `cargo test --locked --offline --all-features --no-fail-fast`:
      716 unit + 44 integration passed both ordinarily and with
      `DOTLINK_TEST_BWRAP=1` (build-pinned Bubblewrap 0.12.0).
      The one ignored differential passed separately using
      `fixture_json()` exported from the signed AW checkout.
- [x] AW `cargo test -p aw-mcp --lib live_dotlink_stdio -- --ignored`:
      both tests passed against the production-feature Dotlink debug binary.
      Typed media survived; a tail could not ACK an unread prefix, and a
      contiguous read allowed ACK.
- [x] `nix flake check --offline --no-build` passed after evaluating the
      module test's generated JSON fixture. No release build or deployment.
- [x] Alejandra, `git diff --check` and `markdownlint-cli2 --no-globs`
      on all 86 tracked Markdown files passed. The default glob also picks
      up two older, ignored files in `.agents/runs/` (18 issues).

### Consumer review

- [!] [Push CI on `578e5e1`](https://github.com/abird-ai/dotlink/actions/runs/53193061416):
      Linux checks and native macOS passed. Windows tests and the ARM64
      cross-build failed to compile the obsolete Graph `tool()` call.
      Artifact validation, upload and installer testing did not run.
- [x] Select the Windows gate from the prepared request. Consume nodes
      and result bodies once. Fence ACK lookup and commitment under one
      admission; keep incomplete legacy stream totals unknown.
- [x] Require published handles for public status and controls. Take Graph
      node state and revision together; distinguish sealed tails from EOF.
      Fit a single list snapshot outside the lock. Preserve the original
      stdin channel and recheck custody before reserving a revision.
- [x] Repin all targets to published AW `6af45d4c` and remove the legacy
      UTF-8 pre-cut. Production trees exclude conformance and Agent Core.
- [x] At that pin: formatting, strict Linux Clippy and both locked Linux
      suites (761 passed, one ignored each). The ignored differential
      passed separately against the signed AW checkout. Both AW stdio
      cases passed with the production-feature peer. Real stdio also
      confirmed UTF-8 resumption and rejection of unread ACKs after Finish.
- [x] Windows ARM64 `cargo check --all-targets --all-features` and debug
      link passed with warnings on Linux. This is not native execution.
- [ ] Verify native tests and release artifacts in push CI. Installer
      execution requires a separate manual workflow.

### Remaining external / deferred boundaries

- [!] Native Windows Job Object and macOS runtime/deployment validation remain
      external to this Linux checkpoint.
