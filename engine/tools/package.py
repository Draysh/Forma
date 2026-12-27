"""Create or verify local, versioned Forma release bundles. Python 3.11+."""
import argparse
import hashlib
from pathlib import Path
import platform
import shutil
import sys
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "dist"


def version(directory):
    with (directory / "Cargo.toml").open("rb") as f:
        return tomllib.load(f)["package"]["version"]


TAG = "forma-" + version(ROOT)
DEST = OUT / TAG
SITE = ("index.html","studio.html","lake.js","website.js","website.css","catalog.json",
        "forma-sdk.zip","LIBRARY.md","SpaceGrotesk-VF.ttf","Outfit-Regular.ttf",
        "Outfit-SemiBold.ttf","mark.svg", "host.js", "forma.wasm", "embed.html", "LICENSE",
        "THIRD_PARTY.txt", "OFL-spacegrotesk.txt", "Outfit-LICENSE")


def sdk():
    yield ROOT.parent / "LICENSE", "LICENSE"
    for name in ("Cargo.toml", "Cargo.lock", "README.md", "LIBRARY.md", "RELEASE.md",
                 "PERFORMANCE.md", "THIRD_PARTY.txt", "build-web.sh", "studio/Cargo.toml",
                 "design-qa.md", "proof/readiness.md", "proof/readiness-before.md"):
        yield ROOT / name, "engine/" + name
    for folder in ("assets", "src", "tests", "examples", "studio/src", "studio/assets",
                   "studio/examples", "studio/tests", "qt", "web", "tools"):
        for path in (ROOT / folder).rglob("*"):
            rel = path.relative_to(ROOT)
            if path.is_file() and not path.is_symlink() and not any(
                    part.startswith(".") or part == "__pycache__" for part in rel.parts):
                yield path, "engine/" + rel.as_posix()


def desktop(binary):
    return [(binary, binary.name), (ROOT.parent / "LICENSE", "LICENSE"),
            (ROOT / "THIRD_PARTY.txt", "THIRD_PARTY.txt"),
            (ROOT / "RELEASE.md", "RELEASE.md")]


def bundle(dest, files):
    # Ordering, timestamp and permissions are independent of checkout metadata.
    with zipfile.ZipFile(dest, "w") as archive:
        for path, target in sorted(files, key=lambda pair: pair[1]):
            info = zipfile.ZipInfo(target)
            info.create_system = 3
            executable = target.endswith(".sh") or target == "forma-studio"
            info.external_attr = (0o100755 if executable else 0o100644) << 16
            archive.writestr(info, path.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)
    print(f"{dest.name}  {dest.stat().st_size:,} bytes")


def sums(directory):
    rows = []
    for path in sorted(directory.glob("*.zip")):
        with path.open("rb") as f:
            digest = hashlib.file_digest(f, "sha256").hexdigest()
        rows.append(f"{digest}  {path.name}\n")
    return "".join(rows).encode("ascii")


def verify(directory):
    if (directory / "SHA256SUMS").read_bytes() != sums(directory):
        raise ValueError(f"Incorrect or missing archive in {directory}")
    names = {path.name for path in directory.glob("*.zip")}
    required = {f"{TAG}-site.zip", f"{TAG}-sdk.zip"}
    if not required <= names or not names - required:
        raise ValueError("Expected site, SDK and desktop packages")
    for name in sorted(names):
        with zipfile.ZipFile(directory / name) as archive:
            members = set(archive.namelist())
            if name == f"{TAG}-site.zip":
                expected = set(SITE)
            elif name == f"{TAG}-sdk.zip":
                expected = {"LICENSE", "engine/Cargo.lock", "engine/Cargo.toml",
                            "engine/THIRD_PARTY.txt", "engine/src/lib.rs", "engine/qt/check.sh"}
            else:
                binary = "forma-studio.exe" if "-windows-" in name else "forma-studio"
                expected = {binary, "LICENSE", "RELEASE.md", "THIRD_PARTY.txt"}
            if not expected <= members or archive.testzip() is not None:
                raise ValueError(f"Invalid contents in {name}")
    print(f"Verified {len(names)} packages for {TAG}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk-only",action="store_true",help="build the website source download")
    parser.add_argument("--windows", action="store_true", help="also include the MinGW x64 cross-build")
    parser.add_argument("--verify", action="store_true", help="only check the current version")
    args = parser.parse_args()
    if version(ROOT) != version(ROOT / "studio"):
        parser.error("Engine and Studio versions must match")
    if args.sdk_only:
        bundle(ROOT / "site/forma-sdk.zip",sdk())
        return
    if args.verify:
        verify(DEST)
        return
    binary = "forma-studio.exe" if sys.platform == "win32" else "forma-studio"
    arch = platform.machine().lower().replace("amd64", "x86_64")
    host = f"{platform.system().lower()}-{arch}"
    covers = [(f,"covers/"+f.name) for f in (ROOT / "site/covers").glob("*.png")]
    if not covers:
        parser.error("Build web covers before packaging")
    packages = {"site": [(ROOT / "site" / name, name) for name in SITE]+covers,
                "sdk": sdk(), host: desktop(ROOT / "target/release" / binary)}
    if args.windows and sys.platform != "win32":
        packages["windows-x86_64"] = desktop(
            ROOT / "target/x86_64-pc-windows-gnu/release/forma-studio.exe")
    OUT.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        stage = Path(tmp)
        for key, files in packages.items():
            bundle(stage / f"{TAG}-{key}.zip", files)
        if (stage / f"{TAG}-sdk.zip").read_bytes() != (ROOT / "site/forma-sdk.zip").read_bytes():
            parser.error("Website source download is stale. Run ./build-web.sh first.")
        (stage / "SHA256SUMS").write_bytes(sums(stage))
        verify(stage)
        DEST.mkdir(exist_ok=True)
        for key in ("site", host):
            alias = f"forma-{key}.zip"
            shutil.copyfile(stage / f"{TAG}-{key}.zip", stage / alias)
            (stage / alias).replace(OUT / alias)
        for key in packages:
            name = f"{TAG}-{key}.zip"
            (stage / name).replace(DEST / name)
        # Keep packages from a different host/build outside this manifest.
        current = {f"{TAG}-{key}.zip" for key in packages}
        for old in DEST.glob(f"{TAG}-*.zip"):
            if old.name not in current:
                (OUT / "previous").mkdir(exist_ok=True)
                old.replace(OUT / "previous" / old.name)
        (stage / "SHA256SUMS").replace(DEST / "SHA256SUMS")
    verify(DEST)


if __name__ == "__main__":
    main()
