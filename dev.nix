# Pinned tooling only: reuse the flake's lazy shell definitions without fetching self.
let
  lock = builtins.fromJSON (builtins.readFile ./flake.lock);
  inputs = builtins.mapAttrs (name: key: let
    pin = lock.nodes.${key}.locked;
  in
    assert pin.type == "github" && pin ? rev && pin ? narHash && !(pin ? dir);
      if name == "rust-overlay"
      then builtins.fetchTree pin
      else builtins.getFlake (builtins.flakeRefToString pin))
  lock.nodes.${lock.root}.inputs;
  system = builtins.currentSystem;
  pkgs = inputs.nixpkgs.legacyPackages.${system};
  shells = ((import ./flake.nix).outputs (inputs // {self = {};})).devShells.${system};
in
  shells // {worktree = import ./nix/worktree {inherit pkgs;};}
