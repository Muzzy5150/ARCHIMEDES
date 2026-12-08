"""Assemble an offline review archive from a locked arm64 build and its source checkout."""
import argparse
import gzip
import hashlib
import io
import json
from pathlib import Path
import subprocess
import tarfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
TARGET = "aarch64-apple-darwin"

def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()

def encoded(value):
    return (json.dumps(value, indent=2, ensure_ascii=False) + "\n").encode()

def digest(value):
    return hashlib.sha256(value).hexdigest()

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--source-commit", required=True)
    args = parser.parse_args()
    version = tomllib.loads((ROOT/"Cargo.toml").read_text())["package"]["version"]
    commit = command("git", "rev-parse", "--verify", args.source_commit+"^{commit}")
    if commit != command("git", "rev-parse", "HEAD"):
        raise ValueError("Package from the checkout of the exact source commit")
    subprocess.run(["git", "diff", "--quiet", commit, "--"], cwd=ROOT, check=True)
    if command(str(args.binary.resolve()), "--version") != "archimedes " + version:
        raise ValueError("Executable and source versions differ")
    if command("lipo","-archs",str(args.binary.resolve())) != "arm64":
        raise ValueError("Expected macOS arm64 executable")
    members={"bin/archimedes":args.binary.read_bytes()}
    for path in ["LICENSE","NOTICE","docs/INSTALLATION.md","docs/WORKSTATION.md","docs/UPGRADE.md","docs/HISTORICAL_COMPATIBILITY.md","docs/FINAL_CERTIFICATION.md","assets/matter/retired-silicon.json","assets/manifest.json","assets/matter/manifest.json","content/rights.json","docs/MATTER_SOURCES.md","docs/ASTRONOMY_DATA.md","docs/ASSET_LICENSES.md","docs/COMMANDS.md","docs/DEPENDENCY_LICENSES.md","content/example-rights.json","Cargo.lock","scripts/release-rustc.txt"]:
        members[path]=(ROOT/path).read_bytes()
    for path in ("docs/NEUROSCIENCE.md", "docs/NEUROSCIENCE_DEV2.md", "docs/NEUROSCIENCE_DEV3.md",
                 "docs/NEUROSCIENCE_RC1_SECURITY.md", "content/neuro-sources.json",
                 "content/neuro-installed-editions.json", "content/neuro-morphology.json",
                 "adapters/neuroscience/requirements-macos-arm64.txt", "scripts/prepare_fly_atlas.py",
                 "scripts/neuro_packs.py", "scripts/neuro_data.py", "scripts/witvliet_pack.py",
                 "scripts/synphys_pack.py", "scripts/glif_pack.py"):
        members[path]=(ROOT/path).read_bytes()
    rights=json.loads(members["content/rights.json"])+json.loads(members["content/example-rights.json"])
    for item in rights:
        if item["rights"] not in {"APPROVED FOR REDISTRIBUTION","APPROVED WITH ATTRIBUTION","SUBJECT TO ADDITIONAL CONDITIONS"}:
            raise ValueError("Uncleared item: "+item.get("id",item["file"]))
        if digest((ROOT/item["file"]).read_bytes()) != item["sha256"]:
            raise ValueError("Changed item: "+item.get("id",item["file"]))
    meta=json.loads(command("cargo","metadata","--locked","--offline","--filter-platform",TARGET,"--format-version","1"))
    components=[]
    for pkg in sorted(meta["packages"],key=lambda p:(p["name"],p["version"])):
        name,ver=pkg["name"],pkg["version"]
        components.append({"type":"library" if name!="archimedes" else "application","name":name,"version":ver,"purl":f"pkg:cargo/{name}@{ver}","licenses":[{"expression":pkg["license"].replace("/"," OR ")}]})
        if name=="archimedes":
            continue
        directory=Path(pkg["manifest_path"]).parent
        notices=[f for f in directory.iterdir() if f.is_file() and f.name.upper().startswith(("LICENSE","LICENCE","COPYING","COPYRIGHT","UNLICENSE","NOTICE"))]
        if not notices:
            notices=[ROOT/"docs/third-party"/f"{name}-{ver}.txt"]
        for notice in notices:
            members[f"third-party/{name}-{ver}/{notice.name}"]=notice.read_bytes()
        if pkg["license"]=="MPL-2.0":
            for f in sorted(directory.rglob("*")):
                if f.is_file() and not f.name.startswith("."):
                    members[f"source/{name}-{ver}/{f.relative_to(directory)}"]=f.read_bytes()
    members["sbom.cdx.json"]=encoded({"bomFormat":"CycloneDX","specVersion":"1.5","version":1,"components":components})
    members["release.json"]=encoded({"version":version,"source_commit":commit,"target":TARGET,"profile":"release, locked, offline","distribution":"Local operator review","compiler":(ROOT/"scripts/release-rustc.txt").read_text().strip(),"binary_sha256":digest(members["bin/archimedes"]),"inputs":{x:digest(members[x]) for x in ["Cargo.lock","assets/manifest.json","assets/matter/manifest.json","content/rights.json","content/example-rights.json","content/neuro-installed-editions.json","sbom.cdx.json"]}})
    members["SHA256SUMS"]="".join(f"{digest(data)}  {name}\n" for name,data in sorted(members.items())).encode()
    prefix=f"archimedes-{version}-{TARGET}"
    # Exclusive creation protects existing releases. Publish only a finished archive.
    import tempfile,os
    args.output.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=args.output.parent) as temp:
        with gzip.GzipFile(fileobj=temp,filename="",mode="wb",mtime=0) as zipstream:
            with tarfile.open(fileobj=zipstream,mode="w|") as tar:
                for name,data in sorted(members.items()):
                    info=tarfile.TarInfo(prefix+"/"+name)
                    info.size=len(data)
                    info.mode=0o755 if name=="bin/archimedes" else 0o644
                    tar.addfile(info,io.BytesIO(data))
        temp.flush()
        os.fsync(temp.fileno())
        os.link(temp.name,args.output)
    print(digest(args.output.read_bytes()),args.output.name)
if __name__=="__main__":
    main()
