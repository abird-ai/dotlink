# dotlink-handoff-2026-10-01 — checklist

Plan `DL-060`. Implementation is complete; the open items below are operational,
external, or optional maintenance work. [Planning rules](../README.md#todo-spec).

## Operational (owner or external action required)

- [x] **DL-061** The original handoff history reached GitHub `main`.
      The approved 2026-12-27 push and independent `ls-remote` check
      confirmed `bac8df5`. Both the checklist commit `6cafc63` and
      `v0.9.0` (`6838a88`) are ancestors. A branch push does not cut a release.
- [ ] **DL-062** Publish the single release tag and GitHub Release — build `release-all`, validate, attach each platform asset and checksum — since `v0.9.0`
- [!] **DL-063** Refresh the live ChatGPT MCP App tool schema after deployment — external service — since `v0.9.0`
- [!] **DL-064** Claude.ai remote OAuth interoperability smoke against a stable ngrok domain — external service — since `v0.9.0`

### Release preparation

- [x] [Unreleased notes](../../../CHANGELOG.md#unreleased) compare `main`
      to the common ancestor of `main` and `v0.17.9`: `v0.14.3` (`84cd9b7`).
      The manifest still says 0.14.3. That tag is taken; `release/0.17`
      and `v0.17.9` point to `576d0a1`. Neither is the head of `main`.
- [!] Choose the release line and a new version before tagging. Update
      Cargo metadata and verify the resulting `VERSION` and binary together.
      Resolve the [two clean-source Job failures](../017-main-shared-consumer-backport-2026-11-18/TODO.md#job-baseline-outside-the-mount-scope)
      and run the full checks on that exact source. Working-tree passes
      that include the separate Job changes are not a release gate.
- [x] `e2c102d`: `nix flake check --offline --no-build` passed on x86_64
      Linux. The module test reads a generated JSON fixture, so disabling
      import from derivation failed even with the fixture present. Rechecked
      with the cached fixture and all builders disabled.
- [!] `nix build --offline --no-link --dry-run` for `release-all` at
      `e2c102d` still required Rust 1.98.1 target standard library
      archives for both Linux musl targets, both Windows targets and Apple
      Silicon. No dist output was present. Build and verify all sidecars,
      then test the actual assets on their target hosts.

## Hardening (in repository, optional)

- [!] **DL-065** Run the Windows x64 installer check against the Nix artifact on Windows.
- [!] **DL-066** Run the macOS ARM64 installer check against the Nix artifact on Apple Silicon.
- [ ] **DL-067** Release signatures, SBOM, provenance, and notarization on top of the reproducible Nix + checksum flow — since `v0.9.0`

### Native installer verification

- [x] Added a manual-dispatch job consuming the same run's `dotlink-binaries`
      artifact. [Probe and limits](../../docs/release-install.md#native-installer-check).
      No change to release triggers, prerequisites or toolchains.
- [x] Linux x86_64: `actionlint` and `python3 -B scripts/test-native-install.py BUNDLE`
      passed. Used the local v0.14.3 debug executable and a disposable
      sidecar, not a release build. Verified install, exact version, no-op
      reinstall and checksum refusal without replacement. No hosted job,
      native Windows/PowerShell or macOS execution.

## Structural (optional, maintenance only)

- [x] **DL-068** Separate JSONC syntax (`0887f6a`), OAuth HTML responses
      (`c8e138c`) and the MCP catalog (`e067370`). No change to profile
      migration, consent, prepared interpreter selection, tool order or
      replay policy.
      Linux, locked/offline: 57 setup tests after `setup/jsonc.rs`, 83 OAuth
      tests after `oauth/pages.rs`, then 139 MCP, differential and hosted
      transport tests after `mcp/catalog.rs`. All 761 working-tree tests
      passed normally and with Bubblewrap, including the reviewed fixture.
      Strict Clippy, formatting, Alejandra, Markdown, setup cancellation
      and a disposable v12 profile migration, mutation and deletion passed.
      At `e067370`, `nix eval` resolved the Linux module and test
      derivations. The test source matched all three extracted modules
      and both Cargo files, excluding the five local Job edits. Evaluation
      only, not a Nix build or clean-source test pass.
      [Separate Job baseline](../017-main-shared-consumer-backport-2026-11-18/TODO.md#job-baseline-outside-the-mount-scope).

## Known limitations (tracked, not open gates)

The authoritative list is `11-VALIDATION-AND-KNOWN-LIMITATIONS.md`. These are
accepted boundaries of the current design, not unfinished work.

## Maintenance (in repository)

- [x] Client-controlled shell limits are complete under the current hard-deadline design: `max_shell_timeout_secs` is a pure execution-policy ceiling and omitted `timeout_secs` uses that ceiling; `max_output_bytes` is a ceiling while omitted ordinary shell output uses `min(256 KiB, ceiling)`. Authenticated transport `response_timeout`/delivery reserve narrows only the synchronous response window and never rewrites Process execution lifetime. Advertised schemas expose the real ceilings, shell waits emit bounded progress heartbeats, and timed-out shells return `isError` with retained partial output. Focused current-head contract tests **6/6** green (`shell_tool_schema_reports_configured_ceilings`, timeout/output ceiling tests, response-window separation, hosted heartbeat, timeout partial output). The older note that `response_timeout` supplied the shell execution default is superseded by the v0.17 hard-deadline contract. — since `v0.9.1`
