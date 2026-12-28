"""Create or verify local, versioned Forma release bundles. Python 3.11+."""
import argparse
import hashlib
from pathlib import Path
import platform
import shutil
import subprocess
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
SITE = ("reference.js","reference.css","discovery.js","first_control.rs","index.html","studio.html","lake.js","shore.png","homecoming.png","website.js","website.css","catalog.json","icons.js",
        "forma-sdk.zip","LIBRARY.md","SpaceGrotesk-VF.ttf","Outfit-Regular.ttf",
        "Outfit-SemiBold.ttf","mark.svg", "host.js", "forma.wasm", "embed.html", "LICENSE",
        "THIRD_PARTY.txt", "OFL-spacegrotesk.txt", "Outfit-LICENSE")


QT_PUBLIC = {
    "engine/qt/README.md", "engine/qt/check.sh", "engine/qt/forma_accessible.cpp",
    "engine/qt/forma_item.cpp", "engine/qt/forma_item.h",
    "engine/qt/test/check.cpp", "engine/qt/test/panel.rs",
}

SDK_REQUIRED = QT_PUBLIC | {
    "GETTING_STARTED.md", "LICENSE", "engine/Cargo.lock", "engine/Cargo.toml",
    "engine/THIRD_PARTY.txt", "engine/src/lib.rs",
    "engine/studio/examples/first_control.rs", "engine/web/reference.js", "engine/web/discovery.js",
    "engine/examples/export_panel.rs", "engine/studio/Cargo.toml", "engine/LIBRARY.md",
    "engine/assets/OFL-spacegrotesk.txt", "engine/assets/Outfit-LICENSE",
    "engine/assets/SpaceGrotesk-VF.ttf", "engine/assets/Outfit-Regular.ttf",
    "engine/assets/Outfit-SemiBold.ttf",
}


def sdk():
    # The published guide sits next to LICENSE after extraction.
    guide = ROOT / "GETTING_STARTED.md"
    yield guide if guide.is_file() else ROOT.parent / guide.name, guide.name
    yield ROOT.parent / "LICENSE", "LICENSE"
    for name in ("tools/package.py", "tools/notices.py", "tools/test_package.py",
                 "Cargo.toml", "Cargo.lock", "README.md", "LIBRARY.md", "RELEASE.md",
                 "PERFORMANCE.md", "THIRD_PARTY.txt", "build-web.sh", "studio/Cargo.toml",
                 "design-qa.md", "proof/readiness.md", "proof/readiness-before.md"):
        yield ROOT / name, "engine/" + name
    for member in sorted(QT_PUBLIC):
        yield ROOT.parent / member, member
    for folder in ("assets", "src", "tests", "examples", "studio/src", "studio/assets",
                   "studio/examples", "studio/tests", "web"):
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


def check_members(archive, expected):
    names = archive.namelist()
    if len(set(names)) != len(names):
        raise ValueError(f"Duplicate member in {archive.filename}")
    missing = expected.difference(names)
    if missing:
        raise ValueError(f"Missing files in {archive.filename}: {sorted(missing)}")
    if bad := archive.testzip():
        raise ValueError(f"Corrupt file in {archive.filename}: {bad}")


def verify_sdk(path):
    with zipfile.ZipFile(path) as archive:
        check_members(archive, SDK_REQUIRED)
        for name in archive.namelist():
            if name.replace("\\", "/").casefold().startswith("engine/qt/") and name not in QT_PUBLIC:
                raise ValueError("Unexpected Qt file in SDK")
        for manifest in ("engine/Cargo.toml", "engine/studio/Cargo.toml"):
            package = tomllib.loads(archive.read(manifest).decode())["package"]
            if "forma-" + package["version"] != TAG:
                raise ValueError(f"Wrong SDK version in {manifest}")


def smoke_sdk(path):
    """Run the public API from a sibling Cargo package with no Studio dependency."""
    verify_sdk(path)
    with tempfile.TemporaryDirectory(prefix="Forma SDK ") as tmp:
        base = Path(tmp)
        with zipfile.ZipFile(path) as archive:
            # Only compile bytes from the local source tree. No external ZIP input.
            members = {name: src for src, name in sdk()}
            if set(members) != set(archive.namelist()):
                raise ValueError("SDK file list differs from this checkout")
            for name, src in members.items():
                if archive.read(name) != src.read_bytes():
                    raise ValueError(f"SDK file differs from this checkout: {name}")
            archive.extractall(base / "forma")
        engine = base / "forma/engine"
        client = base / "client"
        (client / "proof").mkdir(parents=True)
        (client / "src").mkdir()
        shutil.copyfile(engine / "examples/export_panel.rs", client / "src/main.rs")
        # Cargo adapts the copied lock to the standalone root package offline.
        shutil.copyfile(engine / "Cargo.lock", client / "Cargo.lock")
        (client / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname = "forma-consumer"\nversion = "0.0.0"\n'
            'edition = "2021"\npublish = false\n[dependencies]\n'
            'forma-engine = { path = "../forma/engine" }\n', encoding="utf-8")
        subprocess.run(["cargo", "run", "--release", "--offline"], cwd=client, check=True)
        image = (client / "proof/export-panel.png").read_bytes()
        if not image.startswith(b"\x89PNG\r\n\x1a\n"):
            raise ValueError("Consumer failed to produce its preview")
    print("Standalone SDK consumer rendered the export panel and exercised input")


def verify(directory):
    if (directory / "SHA256SUMS").read_bytes() != sums(directory):
        raise ValueError(f"Incorrect or missing archive in {directory}")
    names = {path.name for path in directory.glob("*.zip")}
    required = {f"{TAG}-site.zip", f"{TAG}-sdk.zip"}
    if not required <= names or not names - required:
        raise ValueError("Expected site, SDK and desktop packages")
    sdk_path = directory / f"{TAG}-sdk.zip"
    verify_sdk(sdk_path)
    with zipfile.ZipFile(sdk_path) as source:
        notices = {"LICENSE": source.read("LICENSE"),
                   "THIRD_PARTY.txt": source.read("engine/THIRD_PARTY.txt")}
    for name in sorted(names - {sdk_path.name}):
        with zipfile.ZipFile(directory / name) as archive:
            if name == f"{TAG}-site.zip":
                check_members(archive, set(SITE))
                if archive.read("forma-sdk.zip") != sdk_path.read_bytes():
                    raise ValueError("Site download differs from the versioned SDK")
                if not any(n.startswith("covers/") and n.endswith(".png") for n in archive.namelist()):
                    raise ValueError("Missing website covers")
            else:
                binary = "forma-studio.exe" if "-windows-" in name else "forma-studio"
                check_members(archive, {binary, "LICENSE", "RELEASE.md", "THIRD_PARTY.txt"})
            for file, data in notices.items():
                if archive.read(file) != data:
                    raise ValueError(f"License mismatch in {name}: {file}")
    print(f"Verified {len(names)} packages for {TAG}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk-only",action="store_true",help="build the website source download")
    parser.add_argument("--windows", action="store_true", help="also include the MinGW x64 cross-build")
    parser.add_argument("--verify", action="store_true", help="only check the current version")
    parser.add_argument("--smoke-sdk", action="store_true",
                        help="run a local, offline consumer against the versioned SDK or --sdk-only output")
    args = parser.parse_args()
    if args.sdk_only and args.verify:
        parser.error("--sdk-only builds the download and cannot be combined with --verify")
    if version(ROOT) != version(ROOT / "studio"):
        parser.error("Engine and Studio versions must match")
    if args.sdk_only:
        download = ROOT / "site/forma-sdk.zip"
        download.parent.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=download.parent) as tmp:
            candidate = Path(tmp) / download.name
            bundle(candidate, sdk())
            verify_sdk(candidate)
            if args.smoke_sdk:
                smoke_sdk(candidate)
            candidate.replace(download)
        return
    if args.verify or args.smoke_sdk:
        verify(DEST)
        if args.smoke_sdk:
            smoke_sdk(DEST / f"{TAG}-sdk.zip")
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
