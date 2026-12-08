"""Explicit local installer for the pinned optional neuroscience packs (Python 3.11+)."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import tempfile
import urllib.request
import zipfile

CATALOG = Path(__file__).resolve().parents[1] / "content/neuro-sources.json"


def download(item, target):
    limit = item["bytes"]
    digest = hashlib.sha256()
    count = 0
    with (
        urllib.request.urlopen(item["url"], timeout=35) as source,
        target.open("xb") as output,
    ):
        while chunk := source.read(1024**2):
            count += len(chunk)
            if count > limit:
                raise ValueError("Source exceeded its pinned size")
            digest.update(chunk)
            output.write(chunk)
    if count != limit or digest.hexdigest() != item["sha256"]:
        raise ValueError(f"Edition differs for {item['name']}")


def existing_member(staged, target):
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
    try:
        fd = os.open(target, flags)
    except FileNotFoundError:
        return False
    with os.fdopen(fd, "rb") as installed, staged.open("rb") as reference:
        info = os.fstat(fd)
        if stat.S_ISREG(info.st_mode) and info.st_size == staged.stat().st_size:
            while chunk := reference.read(1024**2):
                if installed.read(len(chunk)) != chunk:
                    break
            else:
                if not installed.read(1):
                    return True
    raise ValueError(f"Existing {target.name} differs from this edition")


def install(pack, dest, atlas_catalog=None):
    items = json.loads(CATALOG.read_text())["packs"][pack]["files"]
    regions = None
    catalog_digest = "4c9a7bf736bd1f12389efe1d15f184eb978d6b8dee644cc8ee8dfd889d43c764"
    if pack == "fly-atlas" and atlas_catalog is None:
        import prepare_fly_atlas

        base = json.loads(CATALOG.read_text())["packs"]["flywire630"]["files"]
        editions = json.loads(CATALOG.with_name("neuro-installed-editions.json").read_text())["files"]
        regions, annotations = prepare_fly_atlas.inputs([r for r in editions if r["pack"] == "flywire630"], base)
        items = items + regions
    elif pack == "fly-atlas":
        atlas_path = atlas_catalog
        try:
            fd = os.open(atlas_path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        except FileNotFoundError as exc:
            raise ValueError(
                "Regional anatomy requires the separately prepared v630 catalog (--atlas-catalog PATH)"
            ) from exc
        with os.fdopen(fd, "rb") as stream:
            if not stat.S_ISREG(os.fstat(fd).st_mode):
                raise ValueError("Expected a regular regional catalog file")
            atlas_bytes = stream.read(262145)
        if (
            hashlib.sha256(atlas_bytes).hexdigest()
            != catalog_digest
        ):
            raise ValueError("Unexpected regional catalog edition")
        atlas = json.loads(atlas_bytes)
        items = items + [
            dict(
                name=row["root"] + ".skel",
                url=atlas["source"] + row["root"],
                bytes=row["bytes"],
                sha256=row["sha256"],
            )
            for row in atlas["cells"]
        ]
    dest.mkdir(parents=True, exist_ok=True)
    if (
        shutil.disk_usage(dest).free
        < sum(item["bytes"] for item in items) * 2 + 8_000_000
    ):
        raise ValueError("Insufficient space for verified local pack staging")
    with tempfile.TemporaryDirectory(dir=dest) as directory:
        stage = Path(directory)
        results = stage / "output"
        results.mkdir()
        for item in items:
            name = item["name"]
            path = stage / name
            download(item, path)
            if "member" in item:
                with zipfile.ZipFile(path) as archive:
                    info = archive.getinfo(item["member"])
                    if info.file_size != item["member_bytes"]:
                        raise ValueError("Unexpected reconstruction size")
                    data = archive.read(info)
                if hashlib.sha256(data).hexdigest() != item["member_sha256"]:
                    raise ValueError("Unexpected reconstruction edition")
                (results / name).write_bytes(data)
            elif pack not in ("worm", "synphys", "glif"):
                path.replace(results / name)
        if pack == "worm":
            from witvliet_pack import build, load_original

            data = build(
                load_original("skeletons", stage / "skeletons.json"),
                load_original("synapses", stage / "synapses.json"),
            )
            (results / "witvliet-d8-head24-v1.json").write_text(
                json.dumps(data, separators=(",", ":")) + "\n"
            )
        elif pack == "glif":
            from glif_pack import build

            build(stage, results)
        elif pack == "synphys":
            from synphys_pack import build

            build(stage / "synphys.sqlite", results)
        if pack == "fly-atlas":
            if regions is not None:
                atlas_bytes = prepare_fly_atlas.build(results, regions, annotations)
                if hashlib.sha256(atlas_bytes).hexdigest() != catalog_digest:
                    raise ValueError("Reconstructed catalog differs from the pinned edition")
                for annotation in annotations:
                    (results / (annotation + ".csv.gz")).unlink()
            (results / "atlas.json").write_bytes(atlas_bytes)
        # Check every existing member before adding missing ones. Exclusive links
        # preserve concurrent installs and make interrupted installs retryable.
        paths = sorted(results.iterdir())
        missing = [p for p in paths if not existing_member(p, dest / p.name)]
        for path in missing:
            target = dest / path.name
            path.chmod(0o600)
            try:
                os.link(path, target)
            except FileExistsError:
                if not existing_member(path, target):
                    raise
        for path in paths:
            print(path.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "pack",
        choices=[
            "worm",
            "flywire630",
            "shiu-protocols",
            "morphology",
            "synphys",
            "fly-atlas",
            "worm-adult",
            "glif",
        ],
    )
    parser.add_argument("destination", type=Path)
    parser.add_argument("--atlas-catalog", type=Path)
    args = parser.parse_args()
    install(args.pack, args.destination, args.atlas_catalog)
