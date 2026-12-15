{pkgs}: let
  inherit (pkgs) lib;
  runtime = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [./main.py ./cargo.py];
  };
  tool = pkgs.writeShellApplication {
    name = "worktree";
    meta = {
      mainProgram = "worktree";
      description = "Prepare worktree build directories and run commands with isolated targets";
    };
    runtimeInputs = [pkgs.gitMinimal pkgs.coreutils];
    text = ''
      exec ${pkgs.python3}/bin/python3 -EB ${runtime}/main.py "$@"
    '';
    passthru.shellHook = ''
      CARGO_TARGET_DIR="$(${lib.getExe tool} prepare)" || exit $?
      if [ -n "$CARGO_TARGET_DIR" ]; then
        export CARGO_TARGET_DIR
      else
        unset CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR CARGO_BUILD_BUILD_DIR
      fi
    '';
  };
in
  tool
