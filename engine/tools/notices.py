#!/usr/bin/env python3
"""Build a deterministic notice index from the locked, locally cached workspace.

Run cargo fetch --locked first. This generator never contacts upstream. The
small fallback table is keyed to reviewed source revisions because several
published crates omit their workspace's license files.
"""
import argparse
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "THIRD_PARTY.txt"
NOTICE = re.compile(
    r"^(?:licen[cs]e|copying|copyright|notices?|authors|patents|unlicense|"
    r"thirdpartyNotices)(?:$|[-_.])", re.I
)

# Pinned upstream roots, with any copyright line omitted by the archive.
# The MIT terms at the reviewed revisions match the common text in this
# dependency graph. Keep copyright lines separate so they remain attributable.
SHELDON = "Copyright (c) Steven Sheldon"
JNI = "Copyright (c) 2016 Prevoty, Inc. and jni-rs contributors"
UPSTREAM = {
    "97c3bb9b2363": ("dasp_sample/Cargo.toml", ""),
    "b4167b582b2f": ("LICENSE.md", ""),
    "f3026222559c": ("LICENSE-MIT", ""),
    "6d0a5fef47a2": ("LICENSE-MIT", ""),
    "4fc083f1c6d6": ("LICENSE.txt", SHELDON),
    "5237cbf081d0": ("LICENSE.txt", SHELDON),
    "e282618be4c3": ("LICENSE.txt", SHELDON),
    "8852b424193c": ("LICENSE.md", ""),
    "d7d2fa23ceaa": ("LICENSE.md", ""),
    "7b1abfd750a2": ("LICENSE.md", ""),
    "8d214f547736": ("LICENSE.md", ""),
    "f5c82a7986ab": ("LICENSE", ""),
    "5ae9458a4ec4": ("LICENSE-MIT", JNI),
    "33045a124105": ("LICENSE-MIT", JNI),
    "64d77b7a5f11": ("LICENSE-MIT", "Copyright (c) 2015 The rust-jni-sys Developers"),
    "49bbbba16c58": ("LICENSE-MIT", ""),
    "10f2ba388fca": ("LICENSE-MIT", ""),
    # No separate license at these roots. Use the Cargo declarations.
    "82d6c7a5b75d": ("Cargo.toml", ""),
    "7b9f80060ffd": ("Cargo.toml", ""),
}
FONTS = (
    ("Outfit Regular and SemiBold", "assets/Outfit-LICENSE"),
    ("Space Grotesk Variable", "assets/OFL-spacegrotesk.txt"),
)


def from_workspace(pkg, directory, common):
    revision = json.loads((directory / ".cargo_vcs_info.json").read_bytes())["git"]["sha1"]
    key = revision[:12]
    if key not in UPSTREAM:
        raise ValueError(f"Review missing license in {pkg['name']} {pkg['version']}")
    path, attribution = UPSTREAM[key]
    license_id = pkg["license"]
    if key == "97c3bb9b2363":
        license_id = "Apache-2.0"  # dasp_sample declares MIT OR Apache-2.0 in Cargo.toml
    elif license_id == "Apache-2.0":
        path = "LICENSE-APACHE"  # accesskit_winit has a different license from its siblings
    elif "MIT" in license_id.split(" OR "):
        license_id = "MIT"
    elif license_id != "BSL-1.0":
        raise ValueError(f"Review {pkg['name']} license {license_id}")
    repo = pkg["repository"].removesuffix(".git").replace("http://github.com/", "https://github.com/")
    source = f"{repo}/blob/{revision}/{path}"
    return source, attribution, license_id, common[license_id]


def generate():
    data = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--format-version", "1"], cwd=ROOT
    ))
    packages = sorted(
        (p for p in data["packages"] if p["id"] not in data["workspace_members"]),
        key=lambda p: (p["name"], p["version"]),
    )
    roots = {p["name"]: Path(p["manifest_path"]).parent for p in packages}
    common = {
        "MIT": (roots["adler2"] / "LICENSE-MIT").read_text(encoding="utf-8"),
        "Apache-2.0": (roots["winit"] / "LICENSE").read_text(encoding="utf-8"),
        "BSL-1.0": (roots["error-code"] / "LICENSE").read_text(encoding="utf-8"),
    }
    texts = {}

    def reference(text):
        # Deduplicate reflowed texts too, but never discard attribution.
        text = text.strip()
        if not text:
            raise ValueError("Empty notice")
        key = " ".join(text.split())
        if key not in texts:
            texts[key] = (f"[{len(texts)+1:03d}]", text)
        return texts[key][0]

    lines = [
        "Forma Engine and Studio — third-party notices",
        "============================================",
        "",
        f"This index includes {len(packages)} Cargo packages across all targets and build tools.",
        "A particular binary uses only a subset. Entries list the Cargo license",
        "expression and references to the texts below. Some crates include extra",
        "notices for files within their source archive. Where the archive omitted",
        "a license, the index identifies the upstream revision and the terms used.",
        "",
        "Bundled fonts",
        "-------------",
    ]
    for name, path in FONTS:
        ref = reference((ROOT / path).read_text(encoding="utf-8"))
        lines.append(f"{name} (OFL-1.1)  {ref} {path}")
    studio_font_index = len(lines)
    lines.extend(["", "Rust packages", "-------------"])
    for pkg in packages:
        directory = Path(pkg["manifest_path"]).parent
        files = {
            p for p in directory.rglob("*")
            if NOTICE.match(p.name) and not p.name.endswith(".rs") and p.is_file()
        }
        if pkg["license_file"]:
            files.add(directory / pkg["license_file"])
        lines.append(f"{pkg['name']} {pkg['version']}  ({pkg['license'] or 'see file'})")
        for path in sorted(files):
            ref = reference(path.read_text(encoding="utf-8"))
            lines.append(f"  {ref} {path.relative_to(directory).as_posix()}")
        # r-efi includes its MIT terms in AUTHORS.
        if pkg["name"] == "r-efi" and any(p.name == "AUTHORS" for p in files):
            continue
        if not any(p.parent == directory and p.name.lower().startswith(("license", "copying"))
                   for p in files):
            source, attribution, license_id, text = from_workspace(pkg, directory, common)
            lines.append(f"  {reference(text)} {license_id}  {source}")
            if attribution:
                lines.append(f"  {attribution}")
            if pkg["authors"]:
                names = [name.split("<", 1)[0].strip() for name in pkg["authors"]]
                lines.append(f"  Cargo authors: {', '.join(names)}")

    # Append Studio's font text last to preserve the published license numbers.
    path = "studio/assets/Moonrise-OFL.txt"
    ref = reference((ROOT / path).read_text(encoding="utf-8"))
    lines.insert(studio_font_index, f"Moonrise Display Italic (adapted from Bodoni Moda, OFL-1.1)  {ref} {path}")
    lines.extend(["", "License and notice texts", "------------------------"])
    for ref, text in texts.values():
        lines.extend(["", ref, text])
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail if the saved notices differ.")
    args = parser.parse_args()
    output = generate().encode("utf-8")
    if args.check:
        if not OUT.exists() or OUT.read_bytes() != output:
            raise SystemExit("Stale THIRD_PARTY.txt. Run python3 tools/notices.py")
    else:
        OUT.write_bytes(output)
    print(f"{OUT.name} matches the current lockfile and cached license texts")
