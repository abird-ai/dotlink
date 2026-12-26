# 0.17 sandbox consumer

Author: Prasanna Loganathar
Co-authors: ChatGPT GPT-5.6 Sol
Owner: @pvl

See [work and verification](TODO.md). The directory name preserves the original plan ID.

Shared sandbox design in the sibling AW checkout:

- `../../../../aw/.agents/plans/017-sandbox-mount-convergence-2026-11-18/`

Dotlink consumes AW's mount API. Dotlink owns:

- config v13 migration;
- profile `mounts`;
- `DOTLINK_MOUNTS`;
- repeatable `--mount`;
- developer-cache discovery;
- product layout/configuration;
- Nix/service integration;
- product diagnostics/docs.

Reference release semantics are the final v0.17.2/v0.17.3 mount state through
`ae4d623 + d855672 + 0983d39`; mount core did not drift through v0.17.4.
