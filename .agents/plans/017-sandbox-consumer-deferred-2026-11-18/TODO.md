# 0.17 sandbox consumer

Base: `4f60bc3d4d2edb42c7d75f91d5dc6e8bae02d02a`

Status: Linux mount scope complete and published. See [design](README.md).

## Committed

### AW `aa145910` + `f711e95c` — shared prerequisites

- [x] Use AW's target-keyed merge, layout checks, readable directory pins,
      effective authority binding and Bubblewrap descriptor planning.

### `a1c4fe8` — profile v13 and shell-only mounts

- [x] Migrate v12 without new access. Merge optional caches, profile entries,
      `DOTLINK_MOUNTS`, then `--mount`. Replace the entire entry per target.
- [x] Preserve protected paths, denies and fixed integrations. Derive the
      guest environment and Job authority from the same pinned survivors.
- [x] Keep unavailable required directories retryable, invalid configuration
      actionable and inactive mounts out of execution authority.
- [x] Update NixOS, configuration, architecture and security guidance.
      Match the mount contract through `ae4d623`, `d855672` and `0983d39`.

## Uncommitted

None for mounts. No deployment or native cross-host claim.

## Tests and verification

- [x] `a1c4fe8` with unrelated Rust edits masked: isolated
      `DOTLINK_TEST_BWRAP=1 cargo test --locked --all-features` with focused
      filters passed 62 unit tests (including the reviewed AW fixture),
      `child_env` 2/2 and `exit_status` 16/16. Actual stdio MCP checked
      RO/RW, replacement precedence and surviving environment.
- [x] Disposable CLI smoke passed: v12 migration, profile mutations, setup
      cancellation, inactive mounts, exits 2 and 78, same-process retry
      when a required source appears.
- [x] Working tree: `cargo test --locked --all-features` with and without
      `DOTLINK_TEST_BWRAP=1` passed 716 unit and 44 integration tests each.
      Final Bubblewrap run with `--include-ignored` passed all 761, using
      `aw_tools::conformance::fixture_json()` from AW `f711e95c`.
- [x] `cargo fmt --check`, `cargo clippy --locked --all-targets --all-features -- -D warnings`,
      `git diff --check`, `alejandra --check flake.nix nix` and `markdownlint-cli2` passed.
- [x] `nix eval --offline --no-write-lock-file` on signed `a1c4fe8` evaluated
      the x86_64-linux module assertions and test derivation using a
      process-local Git mapping to AW. No build or service activation.
- [x] Pushed AW `9e4d0610` then dotlink `696ec0d`; verified both GitHub
      `main` refs with `git ls-remote`. Repeated the same targeted Nix
      evaluation at `696ec0d` without Git overrides. AW fetched from
      GitHub; both derivation paths matched the local evaluation.

**Clean-source limitation:** the full isolated Bubblewrap run including
the differential passed 715 unit and 44 integration tests, with two
[baseline Job failures](../017-main-shared-consumer-backport-2026-11-18/TODO.md#job-baseline-outside-the-mount-scope).
Both reproduce on unmodified `c054bcc`. The working tree's separate Job
fixes are not in the mount commit.
