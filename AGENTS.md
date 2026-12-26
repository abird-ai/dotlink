# AGENTS.md

<!-- BEGIN common -->

## Common

### Shared conventions

- **Source of truth.** Live source, tests and executed results outrank dated
  prose. Follow the repository's planning entry point where it has one.
- **Design.** Keep primitives small, clear and composable. Put them in the
  owning layer; reuse across libraries and consumers. Prefer direct APIs and
  zero-cost abstractions where practical. Avoid parallel implementations.
  Generalize to simplify design or accommodate likely extensions without
  needless complexity.
- **Performance.** Prefer simple, intuitive high-performance designs. Take easy
  allocation, copy and dispatch wins where they matter. Otherwise choose the
  simplest correct design; optimize measured hot paths without compromising
  maintainability.
- **Batch substantial changes.** Assemble related work, including parallel
  contributions, before combined gates. Reuse tests and fixtures; select a few
  meaningful behavioral, numerical and lifetime regressions as applicable. Run
  narrow checks for concrete blockers or risks, not separate build, test,
  review, evidence or acceptance cycles per binding, reader, helper, layer or
  commit. After fixes, rerun affected coverage; repeat broad checks when
  warranted or required.
- **Don’t overengineer tests, checks, pins, or evidence.** Prefer simple, direct
  tests that exercise real behavior. Reuse existing end-to-end checks, fixtures,
  and results where they still apply. Add coverage for a concrete bug, changed
  behavior, or uncovered contract; don’t build new harnesses, fixture matrices,
  or per-helper proofs unless simpler checks can’t cover a real gap. Record what
  ran, what passed, what failed, and what remains unverified. Don’t create
  snapshots, hashes, pins, or receipts just to document progress; pin exact
  identities when correctness, reproducibility, or a fair comparison depends on
  them.
- **Artifact claims.** Verify actual outputs for the exact revision. Distinguish
  build, runtime, signing and deployment.
- **Product and organization namespaces.** Use the product name for its
  executables, packages, libraries, environment prefixes, service/unit names and
  product-owned system paths: `/etc/<product>`, `/run/<product>`,
  `/var/lib/<product>`, `/var/cache/<product>` as applicable. Do not prefix a
  product with the organization name. Use `abird` only for shared organization
  namespaces (including structured configuration such as
  `services.abird.<product>`) and actual organization-owned identities. Preserve
  versioned and durable identities unless their explicit migration is qualified.
- **XDG paths.** User-scoped config, data, cache and state use
  `$XDG_*_HOME/abird/<product>`, with an absolute XDG base or the appropriate
  absolute `HOME` fallback when unset/empty. System services use explicit
  product-owned system paths, not a synthetic user XDG hierarchy. No implicit
  legacy/alternate root or automatic migration; a bounded transition may bind
  existing durable state explicitly until a fenced migration is verified.
- **Shared `.gitignore`.** Keep shared blocks mechanical; place repo-specific
  entries after them.
- **Preserve other work.** Never revert or overwrite changes you did not make.
- **Owned changes only.** Commit only the paths you changed for the request.
  Before committing, inspect `git diff --cached --stat`; if it lists files you
  did not touch, stop and ask — unless the user explicitly asked you to include
  them.
- **Ownership.** Do not edit another owner's plan or worktree unless the user
  explicitly asks. Follow the repository's rules for reconciling shared plans.
- **Clean pushes.** Do not push from a dirty worktree unless the user explicitly
  asked to include those changes; otherwise commit/stash your own change first,
  or push from a clean temporary worktree.
- **Writing.** Keep comments and docs succinct. Prefer symbols and fragments in
  comments unless explaining complex or design-level decisions or explicitly
  asked to elaborate. Prefer engineering-focused bullets over prose in docs.
- **Replies.** Short, direct, preferably bulleted. Avoid prose unless asked to
  explain. Be terse without dropping detail.
- **Git safety.** Commits are signed; never disable signing. Never push,
  force-push, tag, publish, deploy, or run destructive operations — history
  rewrite, `reset --hard`, branch deletion, or touching another agent's staged
  or uncommitted work — without explicit user confirmation for each action. A
  request to "commit" or "apply" is not authorization to push.

### Working material and commit hygiene

- **Do not commit generated evidence.** Logs, profiles, captures, dumps,
  comparison outputs, experiment exports, per-run manifests and hash receipts
  belong in ignored `.cache/` from creation. Remove them after the decision. A
  tool reading a generated candidate does not make it a source asset.
- Keep maintained code, selected product assets, original source/provenance and
  minimal reusable test fixtures with their normal source owners. Experiments
  take explicit input/output paths; builds and CI must not know plan phases,
  dated run directories or special exclusions for abandoned experiments.
- Update the owning README/TODO in place with current decisions, remaining work
  and brief relevant results. Git holds implementation history. Do not create
  checkpoint receipts, copied evidence inventories or executable pins merely to
  record progress. Functional content hashes and dependency locks remain part of
  their actual contracts.
- Before staging, inspect new files as well as the diff: distinguish maintained
  inputs from disposable outputs. A general request to commit completed work
  does not authorize adding diagnostics or intermediate artifacts. Stage only
  intended source, documentation and product assets; never force-add scratch.
- These rules govern older plans and shared templates. Do not reinterpret
  requests for continuity, verification or comprehensive context as permission
  to retain run output or create another evidence system.

### Worktrees and scratch

- Add linked worktrees only when isolation is needed and repository rules
  permit. Share immutable inputs and download caches; isolate writable outputs,
  generated projects, profiles, ports, device state and credentials.
- Scratch: gitignored `.cache/` in either checkout; short real temp paths only
  when necessary. Check host headroom. Budget 100 GB per repo across checkouts;
  measure free-space delta (`du` overcounts shared extents).
- Verify exact path, ownership and inactivity before cleanup; check for
  surviving processes and unexpected links. Preserve needed results and primary
  build outputs. Clear your disposable scratch at closeout even below budget.
  When retiring a handed-off worktree without unique work, remove its dedicated
  scratch/build tree under repo rules.
- Any agent may remove whole named `.cache/` trees idle >7 days after verifying
  path and inactivity (mtime alone isn't proof). Never prune individual files,
  `.cache/` itself or active, retained or project-managed state. If nothing is
  safe, stop adding scratch and report it.

### Common language and tooling

#### Linked builds

Where linked checkouts are permitted, enter the root development shell in the
checkout you build. Re-enter when switching checkouts. Use normal build commands
there. For scripts, `worktree exec -- COMMAND …` prepares the current checkout
automatically. `worktree prepare [checkout]` is optional.

Use Git’s worktree ID for managed outputs under
`<primary>/.cache/build/<git-id>/`. Keep primary defaults. No separate
registration, ownership tokens or command leases.

#### Store hygiene (Nix)

- **Tooling.** In trusted checkouts prefer pinned file entries where available
  (`nix develop -f dev.nix <shell>`). Even subflakes can acquire the enclosing
  tracked tree, including large assets, before package filesets apply. File
  entries may see untracked inputs.
- **Integration.** Use Git-aware CLI refs: `.#attr`, `/abs/repo#attr`,
  `git+file:///abs/repo` (pin `rev` for exact snapshots), or the flake's `self`
  in Nix. Keep lock updates explicit; use `--no-write-lock-file` for read-only
  flake automation.
- **Acquisition.** Never use CLI `path:` on live checkouts or pass them to
  `builtins.getFlake` (`"/abs/repo"`, `"path:/abs/repo"`, `(toString ./.)`). The
  path fetcher copies the entire tree, including ignored and generated files,
  even offline or in dry runs. Reserve `path:` for prepared inputs.
- **Retention.** Use `--no-link` when retaining nothing. No result links in
  build/cache directories; they pin store paths.

#### Rust

Prefer direct, composable APIs. Borrow when callers need not own data. Reuse
existing Rust types where suitable; favor static dispatch and zero-cost
abstractions where clear. Avoid needless indirection and allocations.

For repo-owned Cargo projects:

- **Primary.** Plain `cargo`, normal warm `target/`. Never set
  `CARGO_TARGET_DIR` or other build-dir overrides there. Never prune primary
  outputs to retire worktrees.
- **Linked.** Use repository tooling for isolated targets and seeding. Never
  share `CARGO_BUILD_BUILD_DIR` or override managed paths.
- **Manual fallback.** Only in linked worktrees without such tooling, set an
  absolute `CARGO_TARGET_DIR=<primary>/.cache/build/<worktree-id>/` under the
  primary, never the worktree. Relative paths resolve against CWD. The same
  filesystem enables reflinks from `<primary>/target`; one `.cache/` simplifies
  inspection and pruning.
- **Manual seeding.** Without a helper, seed matching registry `deps/`,
  `.fingerprint/` and `build/` entries together from the idle primary target,
  preserving relative paths with `cp --reflink=always -a`. Without reflink
  support, copy within the 100 GB budget or skip. Never seed workspace-crate
  fingerprints or `incremental/`, hardlink files or clone the whole target.
- **Reuse.** Maximize reuse. Cargo matches per unit: identical inputs are Fresh;
  others rebuild. Toolchain, profile, triple or feature differences only reduce
  reuse — seed anyway. An rlib without its fingerprint is never Fresh; `build/`
  outputs are what kache cannot cover.
- **Verification.** Check `fresh: true` in `cargo build --message-format=json`.
  Keep kache where configured. Don’t assume it’s active in every shell or that a
  reflink hits.

### Plans and parallel work

- Follow the [TODO spec](.agents/plans/README.md#todo-spec). Use
  `.agents/plans/TODO.md` for the index and `<plan>/TODO.md` for live work and
  verification. Only the coordinator reconciles shared plan state.

### Agent material

- Keep current repo-wide architecture, design, UX, contracts and runbooks in
  `.agents/docs/`. Keep useful working notes in `.agents/docs/notes/`, organized
  by subject or owner; promote durable conclusions into the owning doc.
- Keep plan-specific design, research and concise results in `.agents/plans/`.
  Put transient coordination, diagnostic scripts and run output in ignored
  `.cache/`; `.agents` is not a scratch or build-output directory.

### Archive consolidation

- `.agents/archive/` is the only archive root. Keep the archive tracked in Git.
  Consolidate only on explicit user request, not at closeout or on a schedule.
  Keep legacy paths readable until an authorized migration; do not add other
  archive roots.
- Verify the actual checklist, required gates and owning design before moving a
  plan. A Closed label or an accepted checkpoint is not proof of full
  completion. Do not archive an incomplete, blocked or paused plan without
  explicit user authorization for that plan. Keep current guidance and concise
  conclusions with the owner. Archive a completed checkpoint or superseded
  snapshot from unfinished work only if remaining scope stays visible with the
  live owner.
- Archive durable design, decisions and provenance, not raw run output. Use Git
  for previous implementations and experiment history.
- Use `.agents/archive/<year>-q<n>/{plans,docs,notes}/` (e.g. `2026-q4`). File
  by plan closure, document supersession or the events a note records, not by
  the move date. Create only populated buckets: `plans/` for plan records and
  standalone checkpoints, `docs/` for superseded standalone docs, and `notes/`
  for retired notes and handoffs.
- Preserve stable plan IDs, multi-file plan directories and exact verification
  details needed to support the conclusions. Update Closed index links and other
  references in the same change. When reopening an archived plan, restore it to
  the live layout and repair references.

<!-- END common -->

<!-- BEGIN repo-specific -->

## Repository

Use `AGENTS.md` as the first agent-facing entrypoint for the repository.
All paths and validation commands below are relative to the repository root.

- **XDG project:** `abird/dotlink`.

### Read first

1. `.agents/plans/README.md` for the entry and spec.
2. `.agents/plans/TODO.md` for plan status and the tick rule.
3. `.agents/plans/dotlink-handoff-2026-10-01/TODO.md` for the current plan's checklist.
4. `.agents/plans/dotlink-handoff-2026-10-01/HANDOFF.md` for the comprehensive current state/design handoff.
5. `README.md` for the product surface and user workflow.
6. `docs/ARCHITECTURE.md` for runtime boundaries.
7. `docs/SECURITY.md` for authority and sandbox invariants.
8. `.agents/docs/configuration.md` for schema-v13 profiles, OAuth/ngrok behavior, and CLI precedence.
9. `.agents/docs/release-install.md` for release/install details.
10. `.agents/docs/nixos-service.md` for declarative service/module and systemd-credential semantics.
11. `.agents/archive/2026-q3/notes/handoffs/dotlink-handoff-2026-09-30/` only when historical implementation context is specifically needed; it is not current-state authority.

### Current invariants

- Config schema is currently **v13**. Compatible older schemas migrate forward through explicit versioned steps (v9 → v10 → v11 → v12 → v13), with strict decoding after migration; newer and unsupported older schemas fail closed. OAuth state is separate from JSONC under the Abird XDG state namespace. All nested profile structs (including OAuth) reject unknown fields. Resolve CLI > `DOTLINK_PROFILE` once before selecting config, credentials, Job-session identity or AW bridge target; never fall back on malformed environment bytes. NixOS uses only the typed `profile` option for service identity; reject raw `environment.DOTLINK_PROFILE` and align name validation with Rust. Explicit stdio/serialization CLI choices skip corresponding environment parsing; `--no-tunnel` skips inactive OpenAI environment settings.
- The launch directory is the internal relative-path base and is read-allowed by default unless `default_allow=false` or `--no-default-allow` is used. An empty-permission saved profile is intentionally valid; `setup::validate_config_structure` checks only persisted structure. `main::Policy::from_args` alone enforces effective minimum capabilities after merging CLI grants and denies (including the readable-directory requirement for shell). `--no-default-allow` and a truly ungranted run must continue failing closed.
- Profile transports start automatically. `--stdio` / `--http` add local transports for one run; `--no-stdio` / `--no-http` / `--no-ngrok` / `--no-tunnel` suppress profile defaults; `--no-tunnel` must stop credential loading before it begins. Setup is transactional/default-aware, and `dotlink profile` owns persistent profile mutation. Any externally reachable HTTP is OAuth-protected by default: ngrok is protected automatically, direct non-loopback binds require OAuth + an explicit HTTPS public origin, and only the one-run `--allow-public-no-auth` escape hatch permits unauthenticated public ingress.
- Linux shell execution is Bubblewrap-sandboxed by default. Network is off unless explicitly granted.
- Filesystem denies win over allows. Shell mounts, including caches, never expand MCP filesystem authority. Deny and protected paths retain lexical and kernel-order resolved identities (`mcp::guard_identities`), including dangling-symlink targets; each sandboxed command re-resolves them. Native MCP filesystem tools always reject dotlink-protected paths. Linux Bubblewrap permits broad ordinary grants such as `$HOME` when a guard names an existing canonical object. The eventual leaf mask/read-only rebind makes that file/directory itself a mountpoint, and every mutable directory entry between the user bind root and that leaf is self-bound from a pinned FD as a namespace anchor. Anchors preserve effective RO/RW semantics inside the directory but make rename/unlink by the sandboxed child fail with `EBUSY`, so the guarded pathname stays stable for the command lifetime. A guarded canonical directory covers redundant protected/read-denied descendants beneath it. Missing guard names and symlink spellings remain fail-closed because there is no stable mountpoint at the configured leaf. Read-denied files/directories use masks; write-denied files/directories use read-only rebinds. An explicit root read+write grant (`--allow-rw=/`) intentionally opts out of enforced private-path isolation for the sandboxed shell; explicit user deny rules still fail if impossible under `/`. `--unrestricted` is the one-flag unsandboxed full-host mode and is exactly equivalent to the legacy `--allow-all --no-sandbox` pair. Saved/CLI sandbox-only host, hardware and mount grants become inert in this full-host mode; the direct shell keeps normal host access without redundant mounts/discovery. Cache/host/runtime remapping keeps stricter overlap rules; runtime aliases become sandbox symlinks to one canonical bind. The runtime layout validated by `shell_guards` must be exactly the one used for Bubblewrap assembly; every anchor/mount source is FD-pinned. The sandbox threat boundary is the child namespace: another already-running process with the same Unix uid is outside dotlink's shell sandbox and already has that user's host authority.
- Linux native file IO must stay descriptor-rooted with openat2 and fail closed on unsupported resolution. Shared traversal errno comparisons use OS-native libc constants, never Linux numeric literals. Directory discovery reads child metadata under the same descriptor and mount-resolution authority as actual opens (Linux `openat2` O_PATH nofollow; macOS `fstatat` plus device check). Pathname metadata or unchecked mountpoint metadata must never be reintroduced after pinning. Linux/macOS native tools are concurrent by default; `-s/--serialize` opts into one-at-a-time MCP calls. Windows retains a conservative operation gate. Never reintroduce pathname IO following authorization for Linux tools.
- Logging is quiet by default: `-v` = TOOL, `-vv` = TOOL + REQ. Interactive non-stdio runs support live `v` verbosity cycling, `V` full-command toggling, and `Ctrl+R` restart; stdio never shares stdin with runtime controls. Runtime controls must snapshot/restore the exact terminal state on every exit/error path. `--quiet -vv` is REQ-only. TOOL logs default to 256 rendered characters for escaped `c="..."`, including quotes and `…` when truncated. `V` permits full, still-escaped commands only while interactive stdin controls **and TOOL logging** are active; hide the key hint and ignore the modifier (without a notice) in quiet/REQ-only mode. Reset full mode when TOOL logging turns off and on shutdown/restart. `p=`, `d=`, and `paths=[...]` must never truncate path names: log all up to 64 distinct valid `edit` paths, without processing more than 512 operations or over-limit file sets. When interactive, with color enabled, style TOOL/REQ keys, values and outcomes separately; do not parse user-controlled log text for fields or put ANSI in noninteractive argument summaries. Keep bulk payloads as byte counts. Format `p`, `d`, `c` before other fields; render paths inside launch cwd as `./...` and outside as `/...` on Unix. Use `max_t`/`max_b` and aggregate payload bytes as `b="N"`. Multi-file `edit` logs bounded, distinct `paths=[...]` relative to the same cwd; the advertised schema has only `edits[].path`, with legacy default paths accepted at decode. The global `MAX_EDIT_OPS=512` and `MAX_EDIT_FILES=64` ceilings in `mcp::tools` govern the wire reader, planner, schema, and log preview. TOOL path labels resolve symlinks best-effort before deciding `./` vs absolute; this never authorizes access. The `MAX_MUTATION_PLAN_BYTES=64 MiB` shared budget applies to `edit`, `patch`, and `bedit`; one shared staged-commit engine and bounded receipt plan keep successful mutating-tool replies within `max_output_bytes` before any commit. `write`/`bwrite` use the same single-result preflight. Match ambiguities use constant-width previews, never unbounded offset vectors. Inline shell secrets in the visible command excerpt, or in interactive full-command mode, can enter journald. Other payloads (file bytes, stdin, patches, grep patterns) remain byte counts. Log scopes and network metadata labels stay bounded/sanitized. Never include control-plane response bodies or malformed protocol payloads in errors; rmcp tracing stays suppressed regardless of `RUST_LOG` because it renders complete MCP payloads.
- Linux KVM/GPU grants are independent opt-ins: vendor-check DRM devices, pin character-device FDs and use Bubblewrap `--dev-bind` rather than regular `--bind-fd`; read-only driver resources must not expand native MCP FS grants. NixOS hardware permissions affect only the corresponding systemd unit.
- Keep stdout protocol-clean for stdio; human output goes to stderr.
- **Intentional open concurrency.** Local HTTP and stdio tool requests have no shared admission/concurrency budget by design; the calling model/client directs parallelism. The OpenAI tunnel's own in-flight bound and per-tool byte/time limits remain. **Do not flag the absence of a global admission cap as an accidental omission in reviews** without a concrete independent issue.
- **Transport body limits:** OpenAI Secure MCP Tunnel has fixed 120 s request and 10 MiB serialized-envelope service limits in `limits.rs`; dotlink reserves 5 s for response delivery, caps complete embedded MCP messages at 9 MiB, and keeps raw/tool transfer ceilings at 8 MiB. `bread` must derive encoding-safe raw windows rather than relying on the outer body limiter. Never rewrite shell execution timeouts to fit a transport response window. Local HTTP request framing may still derive additional JSON/path headroom from profile/tool limits.
- **Mutation lock identity:** `src/mutation.rs` first holds sorted exact-path mutexes for pathname/topology ordering. On Unix it additionally derives one stable target key from the nearest existing ancestor `(dev, ino)` plus the remaining relative target, so lexical/bind aliases of the same directory entry converge on one in-process mutex. Unix ancestor `flock`s are coalesced by directory inode identity (upgrading to the strongest mode) and the opened inode is re-verified before locking; Windows uses native named mutexes plus its conservative operation gate. All guards last through commit and one 30-second deadline spans every local/OS lock. No hash shards or alias-dependent self-flocks.
- **Patch edit grouping and file creation:** `patch::visit_hunk` is the single allocation-free iterator for update-hunk preflight, final output and in-place splicing. Context boundaries split edit groups; match successive added lines to successive removed lines' separators, using the last removed style for excess additions or the actual insertion site for pure additions. Never derive style from an unrelated matched context line. `patch::add_file_line` is the single borrowed decoder for `*** Add File` byte accounting and content assembly, keeping bare and `+`-prefixed CRLF blank lines identical. Preserve both paths; no separate style chooser or duplicated grammar validation.
- **Shared sequence matching:** `mcp::tools::matching::scan_sequence` is the generic linear-time KMP matcher for ordered element sequences. `patch` uses it for exact-first context and trimmed-only-if-no-exact fallback *after* filtering `*** End of File` eligibility, retaining at most ten ambiguity preview positions and scanning in O(source lines + hunk lines) comparisons per pass. Context-free insertion is permitted only with an explicit EOF marker; a bare unanchored `+` hunk must remain rejected. The parser retains each update hunk as one borrowed body span; matching lazily decodes it and retains one `&str` per source-consuming line only after charging that matcher index plus the KMP failure table against the shared scratch plan. Context-only hunks advance the cursor without materializing and splicing an identical replacement vector. Do not recreate nested candidate×context comparisons, add a request-work limit to hide quadratic logic, or conflate two comparison policies.
- **Shared mutations:** `src/mcp/tools/mutation.rs` owns one `PlanBudget` (`MAX_MUTATION_PLAN_BYTES` = 64 MiB), pre-commit `MutationReceipt`, compact single-file replies, bounded serde arrays, and typed `MutationTarget::{Update, Create}` staging/commit used by both `edit` (strict) and `patch` (strict/best-effort). `bedit` shares the ledger and reply preflight, while `write`/`bwrite` precompute bounded success text. Parser limits are enforced at arrival (`patch` 32 sections, `bedit` 32 ranges, `edit` 512 operations/64 files); no stage may begin before response preflight. Match ambiguity scans are bounded diagnostic previews, not unbounded match-index vectors. Keep `largest_fitting_prefix` the single implementation used by listing/search and mutation-receipt trimming.
- **Streaming binary edits and borrowed patch lines:** `bedit` streams file hashing and original-offset replacement through `mutation::{digest_limited, stream_splice}` and the descriptor-rooted `LocalMachine::stage_update_with` writer. A source/result may be up to `min(max_write_bytes, 64 MiB)` without loading both into memory; decoded replacement bytes stay in the shared `PlanBudget`, and the backend rechecks the source SHA-256 before committing. Unix and Windows share staged-producer semantics with mode/DACL protection and cleanup. `patch` uses borrowed `WorkingLine` values for unchanged and added lines, with a trailing-CR flag when an LF patch must insert CRLF; its final assembler emits CR directly, never allocating an owned String per line. Match only real source lines via `split_terminator('\n')`, never the phantom element after terminal LF. Preserve the final newline state separately and remember which CR belongs to a CRLF delimiter (rather than literal content), especially when deleting or inserting at an unterminated EOF. The patch's header fixes LF vs CRLF syntax: a CR in an LF-formatted hunk is literal, while one syntactic CR is removed from CRLF-formatted hunk lines. `LineOutput` defers one line so an unterminated source line can gain a CRLF bridge before a new successor; count that byte in preflight and never strip a literal CR. If the source's unterminated text or a new line's logical content ends in a literal `\r`, append a distinct separator CR before LF to prevent that content byte becoming delimiter syntax. Clearing a former final separator also clears the line's `terminated` metadata for subsequent hunks. For the last mutating hunk, output is assembled directly from borrowed existing/patch lines without expanding the index. Earlier hunks copy only consumed source lines, shift their index with `copy_within`, and write their replacements in place. Both paths use `LineOutput` for final CRLF normalization and preflight output/matcher bytes against the existing plan budget. Do not reintroduce a duplicate replacement-sized Vec, per-line owned strings, or conflate write limits with scratch budgets.
- **Borrowed and low-copy request paths:** `patch` grammar nodes borrow from `PatchArgs.patch`; add-file sections retain one contiguous raw byte range and line/output counts, while each update hunk retains one borrowed body span and decodes lines lazily. Do not reintroduce per-line `String`s or even per-line add-file slice vectors. `Snapshot::verify` compares a pinned source with a 64 KiB buffer instead of reading another whole-file Vec. `edit` changes single matches in place, compacts non-growing `replace_all` using `memchr::memmem`, and keeps earlier replacement texts as borrowed references. HTTP known-tool preflight only deserializes borrowed method/name fields (the rest is skipped), while unknown tools retain rmcp-compatible canonicalization. Embedded OpenAI clones JSON only for unknown tools. Binary decoders consume encoded owned strings promptly; `bedit` proves byte-identical ranges without staging but verifies the current source before returning. Favor these simple shared low-copy primitives over unsafe in-place decoding or independent per-tool buffers.
- **Durable shell jobs / MCP Tasks:** `src/jobs.rs` is the single execution-lifetime owner for ordinary `bash`/`powershell`, native MCP Tasks and `job_start`/`job_list`/`job_get`/`job_output`/`job_ack`/`job_cancel`. Every shell call starts one durable execution; the transport only chooses how long to wait before returning the same handle. `timeout_secs` starts after queue/gate/path+mount preparation and is a hard execution deadline: reaching it stops the command tree; it never means the response window. Admission + runner registration + shutdown share one manager state lock. OpenAI exactly-once protection lives one layer higher in a process-lifetime request replay ledger declared explicitly by the central `ToolSpec.request_replay` table: every tool with `ToolSpec.request_replay = true` claims the tunnel request key before dispatch; concurrent copies wait/replay, and each `Ready`/`Uncertain` terminal POST holds a replay delivery lease so expiry cannot remove or transform that generation during the network await; successful delivery commits the outer 120-second tombstone before that lease is released or shell replay state is acknowledged/retired, while failed/cancelled delivery releases the lease and applies any deferred expiry, and the same ledger survives in-process runtime restarts. Replay keys are scoped by endpoint+tunnel+organization+request id while deliberately excluding the Runtime API key, and every record also binds a canonical SHA-256 of the complete semantic MCP request—the JSON-RPC body plus every effective forwarded MCP protocol/routing header normalized by the same validation path used for embedded dispatch; public MCP `_meta`, MRTR fields and future request parameters participate automatically, while only locally-derived `io.abird.dotlink/*` fields in the exact top-level `params._meta` object are excluded; nested lookalikes remain semantic. Reusing one hosted request id with different protocol/correlation semantics or a different side-effecting payload is rejected before dispatch. Replayable response bodies are additionally bound to the prepared execution-authority generation: filesystem/shell/network/cache/host capability changes, prepared object identity changes, shell timeout changes, or output/read/write/task-result ceiling changes drop cached bytes and keep the request fail-closed. Runtime API-key, ngrok-token, OAuth owner-password, and unrelated HTTP auth/bind changes do not alter execution authority. Job-session reuse separately binds the OpenAI endpoint+tunnel+organization namespace so hidden request keys cannot cross logical tunnels. OpenAI control-plane base URLs use one parsed canonical form: scheme/host spelling, default ports and dot segments are normalized and trailing slashes are removed. Tunnel request identity, job-session namespace and management/runtime URLs all use that form, so equivalent endpoint spellings cannot split exactly-once replay or revoke durable jobs. Linux sandboxed hidden shell executions additionally bind the live per-command guard generation captured from the exact deny/protected set used to build that command. Cached synchronous delivery and final hidden retirement both revalidate that same generation: a later guard retarget makes cached delivery fail closed, cancellation-requests still-running hidden work, and discards terminal hidden output instead of promoting it to a compatibility handle. Transport-only request constraints are derived by `ActiveTransports`; sync/result budgets and replay keys are trusted only when a redacted opaque per-runtime capability authenticates the private OpenAI `_meta`. The adapter must normalize missing/null `_meta` into an object, reject non-object metadata before dispatch, and clear every preexisting `io.abird.dotlink/*` field before inserting trusted values; public HTTP/stdio lookalikes stay inert. The trusted result budget applies to `tools/call` **and native Task RPCs**; Task success/error handlers must enforce it just like tool responses, and caller-controlled job/task ids must be bounded before becoming diagnostics. Embedded OpenAI requests also have a pre-rmcp reflected-routing ceiling: string `id`, method, protocol version, name/URI/taskId and schema-routed parameter values above 4 KiB are rejected compactly; oversized or malformed allowed routing-header groups are dropped before rmcp so mismatch diagnostics cannot exceed the response envelope. Keep that preflight allocation-free for ordinary requests and never normalize malformed routing into validity. The outer OpenAI replay ledger has a 65,536-entry identity ceiling plus a 256 MiB serialized-response budget; delivered tombstones are intentionally cheap enough that the 120-second protection window does not impose a low request-rate ceiling. A new side effect reserves the hosted 10 MiB worst case before execution, then shrinks to one cached serialized terminal `Bytes` buffer. A full undelivered body lives for at most one hosted 120-second replay horizon, then its bytes are released while a zero-byte `Uncertain` identity remains, or `RecoverableShell` when the exact inner job can reconstruct the response, for one additional 120-second safety grace. Final expiry removes non-shell identities; shell retirement first coordinates with `JobManager` and revalidates the stored live guard generation. Current authority may expose the same execution; revoked authority cancellation-requests still-running hidden work and discards it once terminal. A final zero-byte `Uncertain` outer tombstone remains for another hosted replay horizon before releasing the identity, so the retirement handoff cannot become a fresh execution. Retirement uses O(1) queue membership, handles at most 16 items per prune, and stops a batch at the first capacity-blocked handoff. Byte accounting is incremental and body/tombstone expiration uses one deadline FIFO, so ordinary claims do not scan the 65,536-entry map. An actively executing `InFlight` leader is never discarded merely by wall clock; once an attempt ends, `Uncertain`/`RecoverableShell` state follows the bounded safety grace above; switching endpoint/tunnel/organization performs the rare full-map transition, releases cached response bytes, and retains only 120-second fail-closed retired tombstones for the old namespace. The hosted dispatch deadline bounds the response attempt for replay-protected tools just as it does ordinary requests, so a stalled mutator cannot monopolize a tunnel permit past the response window. If that attempt ends after commit may have begun, its tiny `Uncertain` state fails closed with a bounded, explicit do-not-auto-retry 502 instead of re-executing. A timed-out/cancelled shell or `job_start` becomes `RecoverableShell`; redelivery may resume only while the current `JobManager` still owns that exact request key. If `Ctrl+R` or authority replacement destroyed the inner owner, the request becomes `Uncertain` and cannot execute again. Inner shell delivery explicitly distinguishes `Pending` from committed synchronous/durable response state: merely owning the request key never makes an outer error final. A redelivery admission/capacity error while pending is never published as that durable request's terminal response; the outer ledger returns to `RecoverableShell` and the original request key remains the dedupe authority. If embedded response collection fails after a committed response exists, the transport reconstructs it from that same `JobManager` owner; only positive delivery of the committed representation finalizes the inner key. Cached durable handles are replayed only while that owner still exists. For a hidden OpenAI shell request, stdout/stderr spools plus terminal metadata are the replay source of truth until terminal delivery is confirmed; failed/expired/ambiguous delivery keeps the request key and spools replayable, while only unambiguous successful delivery retires the key and removes hidden state once cleanup succeeds (or leaves bounded `CleanupOnly` state for retry). Response representation is one atomic `JobDisposition::{Pending,Synchronous,Compatibility,NativeTask}`: the first committed representation wins under the manager lock and every concurrent/redelivered caller must replay it rather than switching wire shapes. Each pending call owns a drop-based response-attempt lease; active attempts alone block pressure/TTL reclamation. When the last active keyed attempt drops while disposition is still `Pending`, the execution moves to `TransportOnly`, releasing the scarce 256-slot ordinary pool while preserving request-key dedupe, execution and spools for redelivery; a surviving concurrent attempt keeps the ordinary slot until it commits or also disappears. Dropping an unkeyed local attempt commits `Compatibility` so `job_list` can recover the otherwise lost side effect. A keyed synchronous result is likewise `TransportOnly` until delivery is confirmed. `TransportOnly` never consumes an ordinary retained-job slot; the first later live redelivery must atomically reacquire an ordinary slot before it can wait/render/choose a response, so a completed side effect never reaches handoff with capacity unreserved. Durable exposure then retains that slot; synchronous replay releases it back to transport-only state. Any entry that still owns a transport `request_key` is exempt from generic job TTL: positive delivery or final coordinated transport replay retirement may retire that dedupe authority; the 4096-entry transport-retention cap plus spool quota provide the resource bound. Positive delivery removes hidden synchronous state when cleanup succeeds (or leaves `CleanupOnly` retry state); for an exposed compatibility/native handle it instead starts a fresh full user-visible retention window, while execution completion remains separately anchored. Native Task TTL advertised during an ambiguous replay must cover the current delivery attempt so it cannot arrive already expired. `request_jobs + CleanupOnly` share the separate 4096-entry transport-retention cap, while exposed compatibility/native jobs remain `Ordinary`. Every transition that enters `Ordinary` must reserve capacity through the shared helper, which evicts reclaimable entries until room exists and skips cleanup-stuck candidates. Never create a duplicate persisted full task/result artifact. Tool-specific success paths should preflight their semantic result before side effects; `LocalMachine::call_tool` is the final trusted-transport serialized-size postcondition for every tool result and protocol error, truncating oversized error diagnostics explicitly and preserving success status if an invariant unexpectedly leaks an oversized success. Native MCP Tasks must reproduce the original shell `CallToolResult` from leased spools and may be exposed only when that exact result is worst-case safe for the **tightest active transport** sharing the runtime (and the current request); otherwise use the compatibility job surface. Under `--serialize`/Windows, acquire the operation gate before all policy-sensitive shell preparation. Executable discovery must select a runnable regular file using the OS effective-execution decision, not raw mode bits: Unix lookup uses effective-credential `X_OK` semantics so ownership classes, ACLs and mount execution policy cannot let an unusable PATH entry shadow later `bash`/`bwrap`. Resolved shell/Bubblewrap launchers become `PreparedExecutable` capabilities with concrete native identity. Linux pins the exact source object before applying effective `X_OK`, snapshots those bytes into a sealed executable `memfd` (requesting `MFD_EXEC` explicitly on modern kernels, with a pre-`MFD_EXEC` compatibility fallback; hardened kernels that prohibit executable memfds fail with an operator-facing startup error), executes Bubblewrap from that immutable descriptor with an empty inherited host environment, and materializes the sealed shell inside the namespace with `--perms 0500 --ro-bind-data`. Bubblewrap's exact pinned launcher source must have host-managed provenance before its sealed snapshot can execute. Ordinary launchers require a root-owned source with no group/other write bits beneath a canonical ancestor chain that is entirely root-owned and non-group/world-writable; FUSE sources are rejected. Nix store launchers are the explicit package-store exception: the canonical path must be a real `/nix/store/<hash>-...` item with a non-writable item/file chain on the exact same non-FUSE kernel mount as `/nix/store`. Traditional daemon-managed stores may be writable at the root only when that root is root-owned and non-writable or sticky and the complete selected item chain is root-owned; UID-remapped/rootless stores instead require the whole `/nix/store` view to be read-only. Nix-store immutability establishes eligible bytes, not selection authority: both root and unprivileged dotlink accept a Nix launcher only when the exact derivation is compiled into the dotlink build (`DOTLINK_BUILD_BWRAP`) or a root-owned final PATH symlink with root-owned non-group/world-writable resolved parent directories (for example a system-profile `bwrap` symlink) selected it. A direct user-selected `/nix/store/.../bwrap` is rejected unless it is the build-pinned derivation. UID-remapped/read-only Nix-store provenance remains unprivileged-only even after trusted selection; root requires traditional root-owned store provenance because a read-only mapped launcher view cannot establish provenance for the dynamic loader and shared-library closure. Bubblewrap discovery evaluates the complete provenance gate per executable PATH candidate and skips rejected shadows in favor of a later trusted candidate; user-controlled PATH entries cannot authorize arbitrary store code for host-side root execution. Linux execution consumes the pinned sealed snapshot rather than reopening that pathname. The system-managed native launcher's host loader/package closure is trusted host configuration, so sandboxed root-RW grants remain compatible with immutable package-store launchers. Setuid/setgid or Linux file-capability launchers and `#!` wrappers are also rejected; ordinary shell wrappers remain supported with child-only descriptor inheritance. Preparation itself does not execute a newly discovered Bubblewrap during recovery: authority is compared first, incompatible old jobs are revoked, and only then is a new launcher capability-probed. Non-Linux launchers revalidate prepared identity and SHA-256 immediately before pathname spawn. Bubblewrap preparation/probe failures are operator configuration failures. Feed stdin concurrently after output drains start; child-side `BrokenPipe` is a normal early-close signal that ends input delivery without killing/failing the command, while other stdin I/O failures remain fatal. Stdout/stderr retain at most 64 MiB each and all retained job state shares the configurable session quota (512 MiB default). The first omitted byte permanently switches that stream to drain-only, preserving one exact retained prefix even if session capacity later returns. Per-job atomic spool accounting owns every quota charge through cancellation; cleanup/compaction reconcile against retained bytes, and dropping the last job accounting handle releases any residual reservation. Spool-file writes use the shared cancellation-safe synchronous OS-operation boundary. Stdout/stderr writer slots are reserved atomically before task spawn and carry both lifetime and quota authority. Terminal publication and shutdown first seal the per-job writer account so no later registration is possible, then wait for every existing writer to quiesce before exposing terminal metadata or unlinking/reconciling spool state; this invariant is enforced centrally by `JobManager`, not only by the shell runner. Timeout/cancellation first seals writer registration, then aborts the drain tasks, then waits for the existing writers to quiesce. Terminal capture metadata remains immutable for replay and idempotent `job_ack`, while separate per-stream retained-byte and release state tracks what storage is still pageable after Task compaction or partial cleanup. `job_get` reports current retained bytes plus each stream's release state, `job_output` validates against that same current retained boundary, and Native Task rendering remains capped to the frozen terminal result prefix. `job_output` is pure/replayable and uses reader leases; only idempotent `job_ack` advances cleanup. After full acknowledgement, compatibility spools are deleted and their exposed metadata may be reclaimed under capacity pressure; native-task spools compact to the ordinary-result prefix and retain that prefix until task TTL so exact `tasks/get` remains possible. Filesystem cleanup/compaction failure must remain pending/retryable and must never mark output released prematurely. User-visible retention expiry is an availability boundary: once TTL expires, `job_get`/`job_output`/`job_ack`/native Task RPCs and `job_list` treat the handle as unknown even if internal cleanup metadata must remain temporarily to retry physical deletion. `job_list` recovers exposed ids before that expiry. Automatic runtime recovery uses `PreparedMachine` as the one authority snapshot. The lazily materialized per-JobManager spool root is authority-bound by its random session pathname (including lexical/resolved spellings through XDG symlink parents), not by a transient missing-vs-present inode; external protected paths remain object-identity-sensitive. Resolve/pin/snapshot without executing a newly discovered launcher, freeze the remaining fingerprint inputs—including shell/Bubblewrap canonical path, native source identity and prepared executable snapshot digest—and compare them with the existing session first. If authority changed, revoke the old job session before capability-probing the replacement Bubblewrap; unchanged authority reuses the previously validated bytes. Then construct `LocalMachine` from those exact prepared capabilities with no second authority traversal. Resolve optional caches → profile mounts → `DOTLINK_MOUNTS` → `--mount` by guest target. AW's `PreparedMounts` supplies the surviving environment, authority binding and Bubblewrap descriptors. Per-command guard validation rejects a mount whose canonical path or inode changed. Descriptor-backed authority identity is mandatory: use the shared fallible `secure_fs::file_identity`/native equivalent and fail preparation on `fstat`/identity failure—never serialize a pinned capability with null/unknown identity. User-controlled implicit runtime aliases require an explicit trusted-target policy (`~/.nix-profile` may resolve only below `/nix/store`); never pass arbitrary alias targets through the generic runtime bind path. Unix/macOS grant identities come from the pinned `SecureFs` root descriptors; Windows authority identity includes native volume/file index. If preparation fails, equality is unproven and the old session must be torn down. Binding intent/policy fingerprints is real release behavior—never hide a required side effect inside `debug_assert!`. Normal teardown cancels+awaits every owned runner; never reintroduce detached create→spawn→attach flows.
- **Low-copy grep pages:** retain the validated source `Vec<u8>` and borrow its UTF-8 view via shared `text_bytes`; do not clone the entire file to String. Discovery retains only `min(MAX_GREP_FILES, max_scanned_files)` lexically best paths (4096 in production), because a path beyond the scan budget can never affect this call. `content` mode collects only the selected hit page (up to 50 indices) and the previous/next match boundary; capture at most 50 × (2 × context + 1) borrowed lines near selected hits in one scan, then render any output-fit prefix from that compact cache. Never rescan a deep source from line 1 for each rejected prefix or allocate a vector for every line/match. Content path labels must stay one record: ordinary UTF-8 names remain plain, grammar-breaking names are JSON-quoted, and invalid-UTF-8 Unix names use explicit byte escapes. `content` budgets raw and escaped MCP-text bytes incrementally while reserving suffix markers; `files`/`count` and `ls` use the shared exact `trim_to_result_budget` prefix fitter. Local transports retain the raw profile ceiling; bounded transports must fit the complete serialized `CallToolResult`. `files`/`count` scan matches with iterators. Preserve hit offset/limit, whole-line truncation, context clipping, and incomplete/work-budget semantics.
- **Local work ceilings are separate:** directory discovery visits at most 100,000 entries; grep reads at most 32 MiB across 4,096 candidate files per call and reports incomplete coverage. Paged `read` limits actual source I/O to 32 MiB before its requested line offset, including buffered prefetch. Opt-in `.gitignore` scans fail explicitly above 64 KiB/1024 lines per ignore file or 4 MiB/256 non-absent file reads per walk; failed reads charge partial bytes, and denied rules are not read or charged. Denied/unreadable `.gitignore` rules are distinct from absent files, and surface `ignore_rules`; compatibility `incomplete_reason` reports the first cause while `incomplete_reasons` retains every concurrent cause. The same shared walker flags unreadable subtrees and metadata as `traversal_error`, and grep flags unreadable discovered candidates; explicit filtering remains intentional. Text tools share UTF-8/binary-control classification; byte-oriented work belongs to the binary tools.
- **Unsandboxed Unix shell:** cleanup kills the command's process group; `setsid` descendants may escape. Only Bubblewrap provides the default stronger PID-namespace lifecycle. Do not claim all unsandboxed descendants are contained.
- **Failure recovery:** `recovery::Recovery` is the one failure taxonomy (`Runtime` in-process restart, `Process` default, `Operator` = exit `CONFIG`/78, `Unconfigured` = exit `NOTCONFIGURED`/6, which is not a failure: first-run setup is still pending, so a supervisor stops cleanly). Classify at the source and never by elimination. `Operator` covers planning content (`recovery::config_failure`; I/O-caused planning errors restart), sandbox policy the shell cannot enforce and out-of-range limits (tagged in `LocalMachine::new`), and OpenAI key/tunnel rejections that persist for the confirmation window (60 s); one 401/403/404 keeps retrying. The process-wide `openai::ProcessState` owns both that rejection window and the non-idempotent request replay ledger across in-process runtime restarts; accepted polls resolve only rejection history, while replay authority is retired only by its own positive-delivery/tombstone transitions. Unreadable or absent explicit credential files restart. Unclassified or lost tags restart the process; cleanup failures override the primary class; one-shot commands and clap usage errors keep their conventional exit codes (1 and 2). Under NixOS, systemd 255 or newer uses `Restart=always` plus `RestartPreventExitStatus=2 CONFIG NOTCONFIGURED` and `SuccessExitStatus=NOTCONFIGURED`: exit 0, clean signals and all failures except 2/78 restart after 2 s doubling to 10 min, while an unconfigured service goes inactive as a success, and explicit stop/restart jobs remain authoritative. There is no start fuse; OOM handling stays at the systemd default. Ten minutes of uptime send `RESTART_RESET=1`; systemd 255–257 warn because only 258 or newer applies it. Ctrl+C and SIGTERM latch once for the process (`shutdown::Shutdown`), so a signal is never lost across runtime restarts. Supervisor variables are captured and removed before threads start; credential variables are hidden from every child via `credentials::hide_from_child`.
- **Credential lifecycle:** --print-id and --list-tools are configuration-only: neither may read Runtime keys, initialize transports, host services or private state. Resolve explicit env/file credentials before reading a saved Runtime key; active file credentials are read once and carry their descriptor-verified protected target into runtime construction. Never open dormant OpenAI/ngrok credential files. Active saved credentials fail closed when unusable, but explicit overrides and profile management/replacement remain recoverable. Credential generations are pruned only after durable rotation, retaining selected/prior generations through unrelated edits; interrupted deletion remains retryable. A running OAuth server selects the current committed owner generation on each password check, including a post-verify selection recheck; deleting a saved profile never falls back to legacy. Token/code validation precedes consumption; authorization-code redemption uses a short claim without holding its mutex across durable I/O, and temporary store failures return retryable HTTP 503 without burning the code. Argon2 workers retain permits after request cancellation until their uncancellable OS work exits; CIMD uses cancellable async system DNS, so timeout/cancellation releases its full lease immediately; missing system DNS disables CIMD without blocking registered-client OAuth. Public token exchanges have bounded admission and never hold the access-token mutex during durable state work; access-token poison recovery is consistent across publication/validation/revocation, and revocation has no anonymously exhaustible rolling-minute quota. A version-checked read-only index of refresh grants and registered DCR clients rejects definite unknown grants before expensive state work without rejecting fresh cross-process grants; contention/version races fall through to authoritative work, while stable malformed state returns retryable unavailability without repeated parsing. Public OAuth client IDs have separate DCR and HTTPS CIMD namespaces; public errors never expose private control-plane file paths or parser details. Private control-plane files use symmetric read/write ceilings through `bounded` (OAuth 16 MiB, profiles 4 MiB, credential files 16 KiB); serialize and validate before replacement, and reject Unix special files without blocking. Windows OAuth state cache invalidation uses native file identity, not timestamps alone. Pending OAuth clients/authorizations use shared non-evicting admission with every redirect/client share, a four-entry requester-within-redirect/client share, an eight-entry overall trusted-requester share, and explicit 429s. Trusted requester identity comes only from the direct TCP peer or authenticated ngrok tunnel metadata: ports are ignored, mapped IPv6 normalizes to IPv4, IPv6 groups by /48, loopback is one local identity, and forwarded headers remain untrusted. Owner consent POST claims remain reserved through async verification and automatically release on cancellation; password work admits six rolling-minute starts per trusted requester under two global workers, charges both consent-creation and POST source identities, and never evicts active requester history; terminal success/denial or expired/full DCR promotion consumes exactly once, while transient storage failures preserve the claim. Authorization-code, access-token and refresh-grant capacity prunes only expired entries and never evicts live grants; access tokens also have a per-client share, failed issuance preserves the original credential, and an authoritatively revoked DCR client consumes its terminal code. Untrusted client display names neutralize control, line-separator and bidi characters before UI/terminal output. CIMD admits at most two in-flight and 12 rolling-minute starts per requester plus four process-wide; its bounded requester table never evicts live history, and private literal IPs are rejected before admission. Pending owner authorization retries share one bounded insertion/recovery path. One outer Host allowlist covers MCP and every OAuth route, normalizes mapped IPs, returns 400 for malformed/conflicting authorities, and trusts only exact configured public/listener authorities. SEP-2243 HTTP/OpenAI calls reject unknown policy tool names before rmcp's negative schema cache; network preflight shares the exact request-body ceiling. Ngrok connections are served directly with their authenticated edge peer metadata; no forwarding header or loopback proxy establishes identity. HTTP route futures cancel first, accepted IO force-closes at the drain bound, and bounded ngrok tunnel/session close completes before restart; a drain timeout is a cleanup failure, and cleanup failure takes precedence over restart requests to prevent replacement-runtime overlap. Shell progress notification backpressure must not cross process deadlines.

### Checkout policy

- `main` is the only persistent local branch and checkout. Do not create
  additional branches or worktrees for routine implementation, profiling
  or review. Use bounded external scratch for exceptional isolation;
  reconcile or discard it before the checkpoint or closeout. Do not
  duplicate primary build caches.
- Use plain Cargo in the root development shell with the normal warm
  `target/`. Worktree tooling does not override the single-checkout policy.

### Repository language and tooling

#### Validation before commit

```bash
cargo fmt --check
cargo test --locked --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
git diff --check
alejandra --check flake.nix nix
markdownlint-cli2
```

Use `nix develop` for the pinned Rust, Alejandra, and Markdown lint tools.
`nix flake check` runs the reproducible build, test, and lint checks together.

For sandbox-affecting work, also run `DOTLINK_TEST_BWRAP=1 cargo test --locked --all-features`.
For a machine with configured GPU drivers, optionally run
`DOTLINK_TEST_BWRAP=1 DOTLINK_TEST_GPU_SMOKE=1 cargo test --locked --all-features discovered_gpu_and_kvm_nodes_are_visible_only_when_granted`
to exercise actual `nvidia-smi` and `vulkaninfo` within Bubblewrap (when installed). Profile/setup changes should also smoke `dotlink profile` lifecycle/mutations and transactional setup cancellation. For release/build changes, run the Nix flake checks and relevant dist outputs.

Do not weaken permissions, sandboxing, credential masking, or transport isolation to make a test pass.

<!-- END repo-specific -->
