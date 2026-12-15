"""Prepare Git-derived build directories or run a command with them."""

import argparse
import os
import re
import stat
import subprocess
from pathlib import Path

import cargo


def require(ok, message):
    if not ok:
        raise ValueError(message)


def inside(root, relative):
    path = root / relative
    require(
        not Path(relative).is_absolute()
        and ".." not in Path(relative).parts
        and path.resolve() == path,
        f"unsafe path: {path}",
    )
    return path


def checkout(directory):
    require(
        not any(os.getenv(k) for k in ("GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR")),
        "unset Git directory overrides",
    )
    # Unpacked sources and the primary checkout use Cargo's own defaults.
    if not any(os.path.lexists(p / ".git") for p in (directory, *directory.parents)):
        return None
    result = subprocess.check_output(
        [
            "git",
            "-C",
            directory,
            "rev-parse",
            "--path-format=absolute",
            "--git-common-dir",
            "--git-dir",
            "--show-toplevel",
        ],
        text=True,
    )
    common, admin, tree = map(Path, result.splitlines())
    if admin == common:
        return None
    require(
        common.name == ".git"
        and admin.parent == common / "worktrees"
        and admin.resolve() == admin
        and inside(tree, ".git").is_file(),
        "expected a linked worktree",
    )
    backref = inside(admin, "gitdir").read_text().rstrip("\n")
    require((admin / backref).resolve() == tree / ".git", "Git worktree mismatch")
    require(
        all(p.stat().st_uid == os.getuid() for p in (admin, common, tree, common.parent)),
        "foreign checkout owner",
    )
    return tree, common.parent, admin.name


def check_dir(path):
    info = path.lstat()
    require(
        stat.S_ISDIR(info.st_mode) and info.st_uid == os.getuid() and not info.st_mode & 0o022,
        f"unsafe build directory: {path}",
    )


def cache_dir(base, relative):
    path = base
    for part in relative.parts:
        path /= part
        path.mkdir(mode=0o700, exist_ok=True)
        check_dir(path)
    return path


def prepare(args):
    linked = checkout(args.checkout.resolve(strict=True))
    if linked is None:
        return {}
    tree, primary, name = linked
    for file in ("Cargo.toml", "Cargo.lock"):
        require(inside(tree, file).is_file(), f"missing {tree / file}")
    builds = Path(".cache/build")
    for key in ("CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"):
        require(not os.getenv(key), f"conflicting {key}")
    target = os.getenv("CARGO_TARGET_DIR")
    # A nested shell may have inherited a sibling's target.
    require(
        not target or (Path(target).parent == primary / builds),
        "conflicting CARGO_TARGET_DIR",
    )
    for triple in args.target:
        require(
            re.fullmatch(r"[A-Za-z0-9_]+(-[A-Za-z0-9_.]+)+", triple),
            f"invalid target: {triple}",
        )

    cache = cache_dir(primary, builds / name)
    link = tree / "target"
    require(not link.is_symlink(), f"unexpected target link: {link}")
    for directory in (cache, *(cache / triple for triple in args.target)):
        for entry in (directory, directory / "debug", directory / "release"):
            if os.path.lexists(entry):
                check_dir(entry)
    cargo.seed_profiles(primary, tree, cache, args.profile, args.target)
    return {"WORKTREE_BUILD_DIR": str(cache), "CARGO_TARGET_DIR": str(cache)}


def main():
    parser = argparse.ArgumentParser(prog="worktree", description=__doc__)
    parser.set_defaults(checkout=Path.cwd(), profile="debug", target=[], command=None)
    actions = parser.add_subparsers()
    init = actions.add_parser("prepare", help="warm missing profiles and print the Cargo target")
    init.add_argument("checkout", nargs="?", type=Path, default=Path.cwd())
    execute = actions.add_parser("exec", help="prepare here and run COMMAND [ARGS...]")
    execute.add_argument("command", nargs=argparse.REMAINDER)
    for action in (init, execute):
        action.add_argument("--profile", choices=("debug", "release"), default="debug")
        action.add_argument("--target", action="append", default=[], help="additional Rust triple")
    args = parser.parse_args()
    command = args.command
    if command is not None:
        if command[:1] == ["--"]:
            command = command[1:]
        if not command:
            execute.error("expected -- COMMAND [ARGS...]")

    try:
        outputs = prepare(args)
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as exc:
        parser.exit(2, f"worktree: {exc}\n")

    if command is None:
        if "CARGO_TARGET_DIR" in outputs:
            print(outputs["CARGO_TARGET_DIR"])
        return

    for key in (
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
        "CARGO_BUILD_BUILD_DIR",
        "WORKTREE_BUILD_DIR",
    ):
        os.environ.pop(key, None)
    os.environ.update(outputs)
    try:
        os.execvp(command[0], command)
    except OSError as exc:
        parser.exit(127 if isinstance(exc, FileNotFoundError) else 126, f"worktree: {exc}\n")


if __name__ == "__main__":
    main()
