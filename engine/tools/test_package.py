"""Small, in-memory release fixtures. Run from engine with python3 tools/test_package.py."""
import io
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

import package


def archive(files):
    stream = io.BytesIO()
    with zipfile.ZipFile(stream, "w") as out:
        for name, value in files.items():
            out.writestr(name, value)
    return stream.getvalue()


class PackageTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.stage = Path(tmp.name)
        self.sdk = {name: b"example" for _, name in package.sdk()}
        for manifest in ("engine/Cargo.toml", "engine/studio/Cargo.toml"):
            self.sdk[manifest] = (package.ROOT / manifest.removeprefix("engine/")).read_bytes()

        self.reindex()

    def reindex(self):
        manifest = package.portable_manifest(self.sdk.__getitem__)
        self.sdk[package.INDEX] = json.dumps(manifest).encode()

    def check(self, download=None, notice=b"example"):
        source = archive(self.sdk)
        site = dict.fromkeys(package.SITE, b"example")
        site.update(dict.fromkeys(package.COVERS, b"cover"))
        site["forma-sdk.zip"] = source if download is None else download
        desktop = {"forma-studio": b"demo", "LICENSE": b"example",
                   "THIRD_PARTY.txt": notice, "RELEASE.md": b"guide"}
        for suffix, data in [("sdk", source), ("site", archive(site)),
                             ("linux-x86_64", archive(desktop))]:
            (self.stage / f"{package.TAG}-{suffix}.zip").write_bytes(data)
        # Recompute the manifest so the tests exercise contents, not checksum errors.
        (self.stage / "SHA256SUMS").write_bytes(package.sums(self.stage))
        package.verify(self.stage)

    def test_good_release(self):
        self.check()

    def test_stale_download(self):
        with self.assertRaisesRegex(ValueError, "Site download differs"):
            self.check(download=archive({**self.sdk, "engine/src/lib.rs": b"old"}))

    def test_private_integration(self):
        for path in ("engine/qt/client/prepare.py", "engine/qt/test/local.qml",
                     "engine/qt/local.patch", r"Engine\QT\local.h"):
            with self.subTest(path=path):
                self.sdk[path] = b"local"
                with self.assertRaisesRegex(ValueError, "Unexpected Qt file"):
                    self.check()
                del self.sdk[path]

    def test_unlisted_sources(self):
        for name in ("engine/src/scratch.rs", "engine/web/personal.png",
                     "engine/studio/examples/../notes.txt", "engine/.env"):
            with self.subTest(path=name):
                self.sdk[name] = b"local"
                with self.assertRaisesRegex(ValueError, "Unexpected files"):
                    self.check()
                del self.sdk[name]

    def test_linked_source(self):
        source = self.stage / "source"
        source.write_bytes(b"local")
        link = self.stage / "link"
        try:
            link.symlink_to(source)
        except OSError:
            self.skipTest("Symbolic link creation unavailable")
        with self.assertRaisesRegex(ValueError, "linked release input"):
            package.bundle(self.stage / "test.zip", [(link, "engine/src/lib.rs")])

    def test_moonrise_assets_required(self):
        for name in ("engine/assets/Moonrise-OFL.txt", "engine/assets/MoonriseDisplay-Italic.ttf",
                     "engine/src/couture.rs"):
            with self.subTest(path=name):
                data = self.sdk.pop(name)
                with self.assertRaisesRegex(ValueError, "Missing files"):
                    self.check()
                self.sdk[name] = data

    def test_missing_inventory(self):
        del self.sdk["engine/portable/icons.json"]
        with self.assertRaisesRegex(ValueError, "Missing files"):
            self.check()

    def test_stale_quick_helper(self):
        self.sdk["engine/portable/FormaTokens.qml"] = b"old"
        with self.assertRaisesRegex(ValueError, "Portable asset manifest differs"):
            self.check()

    def test_stale_host_assets(self):
        for name in ("icons.json", "icons.mjs", "tokens.json"):
            with self.subTest(asset=name), self.assertRaisesRegex(ValueError, "Site asset differs"):
                key = "engine/portable/" + name
                self.sdk[key] = b"stale"
                self.reindex()
                self.check()
            self.sdk[key] = b"example"

    def test_missing_font_terms(self):
        del self.sdk["engine/assets/Outfit-LICENSE"]
        with self.assertRaisesRegex(ValueError, "Missing files"):
            self.check()

    def test_stale_desktop_notices(self):
        with self.assertRaisesRegex(ValueError, "License mismatch"):
            self.check(notice=b"outdated")


if __name__ == "__main__":
    unittest.main()
