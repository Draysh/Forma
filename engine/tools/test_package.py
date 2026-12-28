"""Small, in-memory release fixtures. Run from engine with python3 tools/test_package.py."""
import io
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
        self.sdk = dict.fromkeys(package.SDK_REQUIRED, b"example")
        for manifest in ("engine/Cargo.toml", "engine/studio/Cargo.toml"):
            self.sdk[manifest] = (package.ROOT / manifest.removeprefix("engine/")).read_bytes()

    def check(self, download=None, notice=b"example"):
        source = archive(self.sdk)
        site = dict.fromkeys(package.SITE, b"example")
        site["covers/test.png"] = b"cover"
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

    def test_missing_font_terms(self):
        del self.sdk["engine/assets/Outfit-LICENSE"]
        with self.assertRaisesRegex(ValueError, "Missing files"):
            self.check()

    def test_stale_desktop_notices(self):
        with self.assertRaisesRegex(ValueError, "License mismatch"):
            self.check(notice=b"outdated")


if __name__ == "__main__":
    unittest.main()
