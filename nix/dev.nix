{native}: let
  inherit (native) pkgs;
  worktree = import ./worktree {inherit pkgs;};
in {
  shell = native.craneLib.devShell {
    # Keep package checks in nix/checks.nix; shell entry needs no Cargo sources.
    shellHook = worktree.shellHook;
    packages =
      [
        worktree
        pkgs.rsync
        pkgs.zstd
        pkgs.alejandra
        pkgs.markdownlint-cli2
      ]
      ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
        pkgs.bubblewrap
      ];

    RUST_BACKTRACE = "1";
    DOTLINK_BUILD_BWRAP = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux "${pkgs.bubblewrap}/bin/bwrap";
  };
  formatter = pkgs.writeShellApplication {
    name = "dotlink-fmt";
    runtimeInputs = [pkgs.alejandra];
    text = ''
      exec alejandra --exclude ./.git --exclude ./target --exclude ./.kilo \
        --exclude ./.direnv --exclude ./node_modules --exclude ./dist "$@"
    '';
  };
}
