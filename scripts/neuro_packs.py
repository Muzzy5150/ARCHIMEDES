"""Inspect and manage pinned, operator-acquired neuroscience editions offline."""

import argparse
from contextlib import nullcontext
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import tempfile

CATALOG = Path(__file__).resolve().parents[1] / "content/neuro-installed-editions.json"


def verify(directory, rows, destination=None):
    # Read every member through a single non-following fd. The digest covers
    # the same byte stream that is written to the staged installation.
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
    fd = os.open(directory, flags | os.O_DIRECTORY)
    try:
        if set(os.listdir(fd)) != {row["file"] for row in rows}:
            raise ValueError("Directory membership differs from the pinned edition")
        for row in rows:
            name, size = row["file"], row["bytes"]
            with os.fdopen(os.open(name, flags, dir_fd=fd), "rb") as src:
                info = os.fstat(src.fileno())
                if not stat.S_ISREG(info.st_mode) or info.st_size != size:
                    raise ValueError(f"Expected regular file of {size} bytes: {name}")
                digest = hashlib.sha256()
                remaining = size
                staged = (
                    tempfile.NamedTemporaryFile(dir=destination, prefix=".member-")
                    if destination is not None
                    else nullcontext(None)
                )
                with staged as out:
                    while remaining:
                        chunk = src.read(min(remaining, 1024**2))
                        if not chunk:
                            break
                        digest.update(chunk)
                        if out is not None:
                            out.write(chunk)
                        remaining -= len(chunk)
                    if remaining or src.read(1) or digest.hexdigest() != row["sha256"]:
                        raise ValueError(f"Edition digest differs: {name}")
                    if out is not None:
                        out.flush()
                        # Publish only a verified member, without replacing an existing file.
                        os.link(out.name, destination / name)
    finally:
        os.close(fd)


def main():
    rows = json.loads(CATALOG.read_text())["files"]
    packs = sorted({r["pack"] for r in rows})
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "action", choices=["list", "inspect", "verify", "install", "remove"]
    )
    parser.add_argument("--edition", choices=packs)
    parser.add_argument(
        "--directory", type=Path, help="Exact installed or prepared edition directory"
    )
    parser.add_argument("--from-directory", type=Path)
    args = parser.parse_args()
    if args.action == "list":
        for name in packs:
            selected = [r for r in rows if r["pack"] == name]
            print(
                f"{name}: {len(selected)} files, {sum(r['bytes'] for r in selected)} bytes"
            )
        return
    selected = [r for r in rows if r["pack"] == args.edition]
    if not selected:
        parser.error("Select a pinned edition with --edition")
    if args.action == "inspect":
        print(json.dumps(selected, indent=2))
        return
    target = args.directory
    if target is None or not target.name or target.name in (".", ".."):
        parser.error("Specify a local pack directory")
    if args.action == "verify":
        verify(target, selected)
    elif args.action == "install":
        if args.from_directory is None or target.exists() or target.is_symlink():
            parser.error(
                "Installation requires a prepared source and unused destination"
            )
        target.parent.mkdir(parents=True, exist_ok=True)
        if shutil.disk_usage(target.parent).free < sum(r["bytes"] for r in selected):
            raise ValueError("Insufficient space for this edition")
        with tempfile.TemporaryDirectory(dir=target.parent) as stage:
            prepared = Path(stage) / "prepared"
            prepared.mkdir(mode=0o700)
            verify(args.from_directory, selected, prepared)
            # Reserve the destination before publishing the completed directory.
            target.mkdir(mode=0o700)
            try:
                os.replace(prepared, target)
            except OSError:
                target.rmdir()
                raise
    else:
        verify(target, selected)
        # Retire the exact pack as a unit, preserving research and recoverability.
        retired = (
            Path(tempfile.mkdtemp(prefix=".retired-pack-", dir=target.parent))
            / target.name
        )
        target.rename(retired)
        print(f"Retired pack at {retired}")
        return
    print(f"Verified {len(selected)} files for {args.edition}")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError) as exc:
        raise SystemExit(str(exc)) from None
