"""Synthetic public-domain tests for the offline custody tool.

These fixtures are generated in a temporary directory. They are not IBKR
documents and they do not require the git-ignored research archive.
"""

from __future__ import annotations

import io
import json
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import archive_custody as custody


PUBLIC_ALPHA = b"Public domain custody fixture alpha.\n"
PUBLIC_BETA = b"Public domain custody fixture beta.\n"


def register_bytes(entries: list[dict]) -> bytes:
    document = {
        "document_role": "NON_RUNTIME_NON_WIRE_ACQUISITION_REGISTER",
        "not_a_broker_raw_payload_store": True,
        "sources": entries,
    }
    return (json.dumps(document, indent=2, sort_keys=True) + "\n").encode("utf-8")


def source(source_id: str, name: str, data: bytes) -> dict:
    return {
        "id": source_id,
        "archive_path": f"bodies/{name}",
        "sha256": custody.sha256_bytes(data),
        "bytes": len(data),
        "obtained": True,
    }


class CustodyTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.bodies = self.root / "bodies"
        self.bodies.mkdir()
        (self.bodies / "alpha.bin").write_bytes(PUBLIC_ALPHA)
        (self.bodies / "beta.bin").write_bytes(PUBLIC_BETA)
        self.register = self.root / "register.json"
        self.register.write_bytes(
            register_bytes(
                [
                    source("FIX-002", "beta.bin", PUBLIC_BETA),
                    source("FIX-001", "alpha.bin", PUBLIC_ALPHA),
                ]
            )
        )
        self.package = self.root / "fixture.ibkr-custody-pack.zip"

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def export(self) -> None:
        code = custody.command_export(self.register, self.root, self.package, False)
        self.assertEqual(code, 0)
        self.assertTrue(self.package.is_file())
        self.assertTrue(self.package.with_suffix(self.package.suffix + ".sha256").is_file())

    def test_round_trip_is_deterministic_and_offline(self) -> None:
        source_text = Path(custody.__file__).read_text(encoding="utf-8")
        imports = [
            line
            for line in source_text.splitlines()
            if line.startswith("import ") or line.startswith("from ")
        ]
        self.assertFalse(any("urllib" in line or "http" in line or "socket" in line for line in imports))
        self.export()
        first = self.package.read_bytes()
        sidecar = self.package.with_suffix(self.package.suffix + ".sha256")
        first_side = sidecar.read_bytes()
        self.package.unlink()
        sidecar.unlink()
        self.export()
        self.assertEqual(self.package.read_bytes(), first)
        self.assertEqual(sidecar.read_bytes(), first_side)
        self.assertEqual(custody.command_verify(self.package, sidecar, custody.Limits()), 0)
        destination = self.root / "restored"
        self.assertEqual(
            custody.command_restore(self.package, destination, sidecar, custody.Limits(), False),
            0,
        )
        self.assertEqual((destination / "bodies" / "alpha.bin").read_bytes(), PUBLIC_ALPHA)
        self.assertEqual((destination / "bodies" / "beta.bin").read_bytes(), PUBLIC_BETA)
        again = self.root / "restored"
        with self.assertRaises(custody.CustodyError):
            custody.restore_package(self.package, again, custody.Limits(), sidecar, False)

    def test_dry_run_writes_nothing(self) -> None:
        code = custody.command_export(self.register, self.root, self.package, True)
        self.assertEqual(code, 0)
        self.assertFalse(self.package.exists())
        self.export()
        destination = self.root / "dry-dest"
        code = custody.command_restore(
            self.package,
            destination,
            self.package.with_suffix(self.package.suffix + ".sha256"),
            custody.Limits(),
            True,
        )
        self.assertEqual(code, 0)
        self.assertFalse(destination.exists())

    def test_absent_bodies_are_not_a_byte_pass(self) -> None:
        for child in self.bodies.iterdir():
            child.unlink()
        self.bodies.rmdir()
        buffer = io.StringIO()
        previous = sys.stdout
        sys.stdout = buffer
        try:
            code = custody.command_status(self.register, self.root)
        finally:
            sys.stdout = previous
        text = buffer.getvalue()
        self.assertEqual(code, custody.EXIT_BYTES_ABSENT)
        self.assertIn(custody.STATUS_METADATA_OK, text)
        self.assertIn(custody.STATUS_BYTES_ABSENT, text)
        self.assertNotIn(custody.STATUS_BYTES_OK, text)
        export_code = custody.command_export(self.register, self.root, self.package, False)
        self.assertEqual(export_code, custody.EXIT_BYTES_ABSENT)
        self.assertFalse(self.package.exists())

    def test_tamper_missing_checksum_and_version(self) -> None:
        self.export()
        sidecar = self.package.with_suffix(self.package.suffix + ".sha256")
        tampered = self.root / "tampered.ibkr-custody-pack.zip"
        with zipfile.ZipFile(self.package, "r") as source, zipfile.ZipFile(
            tampered, "w", compression=zipfile.ZIP_STORED
        ) as target:
            for info in source.infolist():
                data = source.read(info)
                if info.filename == "bodies/alpha.bin":
                    data = b"tampered public domain bytes\n"
                target.writestr(info, data)
        with self.assertRaises(custody.CustodyError):
            custody.inspect_zip(tampered, custody.Limits(), None)

        missing = self.root / "missing.ibkr-custody-pack.zip"
        with zipfile.ZipFile(self.package, "r") as source, zipfile.ZipFile(
            missing, "w", compression=zipfile.ZIP_STORED
        ) as target:
            for info in source.infolist():
                if info.filename == "bodies/beta.bin":
                    continue
                target.writestr(info, source.read(info))
        with self.assertRaises(custody.CustodyError) as caught:
            custody.inspect_zip(missing, custody.Limits(), None)
        self.assertIn("missing", str(caught.exception).lower())

        bad_side = self.root / "bad.sha256"
        bad_side.write_text("sha256 " + ("0" * 64) + "\n", encoding="ascii")
        with self.assertRaises(custody.CustodyError) as caught:
            custody.inspect_zip(self.package, custody.Limits(), bad_side)
        self.assertIn("checksum", str(caught.exception))

        versioned = self.root / "version.ibkr-custody-pack.zip"
        with zipfile.ZipFile(self.package, "r") as source:
            manifest = json.loads(source.read("manifest.json"))
        manifest["format_version"] = 99
        body = (json.dumps(manifest, indent=2, sort_keys=True) + "\n").encode("utf-8")
        with zipfile.ZipFile(self.package, "r") as source, zipfile.ZipFile(
            versioned, "w", compression=zipfile.ZIP_STORED
        ) as target:
            for info in source.infolist():
                data = body if info.filename == "manifest.json" else source.read(info)
                target.writestr(info, data)
        with self.assertRaises(custody.CustodyError) as caught:
            custody.inspect_zip(versioned, custody.Limits(), None)
        self.assertIn("version", str(caught.exception))
        self.assertTrue(sidecar.is_file())

    def test_path_safety_rejections(self) -> None:
        cases = {
            "traversal": "bodies/../alpha.bin",
            "absolute": "/tmp/alpha.bin",
            "drive": "C:/alpha.bin",
            "unexpected": "notes.txt",
            "nested-dot": "bodies/../../etc/passwd",
        }
        for label, name in cases.items():
            with self.subTest(label=label):
                with self.assertRaises(custody.CustodyError):
                    custody.reject_unsafe_name(name)
        self.export()
        unexpected = self.root / "extra.ibkr-custody-pack.zip"
        with zipfile.ZipFile(self.package, "r") as source, zipfile.ZipFile(
            unexpected, "w", compression=zipfile.ZIP_STORED
        ) as target:
            for info in source.infolist():
                target.writestr(info, source.read(info))
            target.writestr("notes.txt", b"unexpected\n")
        with self.assertRaises(custody.CustodyError) as caught:
            custody.inspect_zip(unexpected, custody.Limits(), None)
        self.assertIn("unexpected", str(caught.exception))

        linked = self.root / "link.ibkr-custody-pack.zip"
        info = zipfile.ZipInfo("bodies/alpha.bin")
        info.create_system = 3
        info.external_attr = (0o120000 | 0o777) << 16
        info.compress_type = zipfile.ZIP_STORED
        with zipfile.ZipFile(linked, "w") as target:
            target.writestr("manifest.json", b"{}\n")
            target.writestr(info, b"ignored")
        with self.assertRaises(custody.CustodyError) as caught:
            custody.inspect_zip(linked, custody.Limits(), None)
        self.assertIn("symlink", str(caught.exception))

        duplicate = self.root / "duplicate.ibkr-custody-pack.zip"
        raw = io.BytesIO()
        with zipfile.ZipFile(raw, "w", compression=zipfile.ZIP_STORED) as target:
            target.writestr("manifest.json", b"{}\n")
            target.writestr("bodies/alpha.bin", PUBLIC_ALPHA)
            target.writestr("bodies/alpha.bin", PUBLIC_ALPHA)
        duplicate.write_bytes(raw.getvalue())
        with self.assertRaises(custody.CustodyError) as caught:
            custody.inspect_zip(duplicate, custody.Limits(), None)
        self.assertIn("duplicate", str(caught.exception))

    def test_limits_existing_destination_and_interrupted_restore(self) -> None:
        self.export()
        sidecar = self.package.with_suffix(self.package.suffix + ".sha256")
        tight = custody.Limits(max_total_bytes=10)
        with self.assertRaises(custody.CustodyError) as caught:
            custody.inspect_zip(self.package, tight, sidecar)
        self.assertIn("ceiling", str(caught.exception))

        occupied = self.root / "occupied"
        occupied.mkdir()
        (occupied / "keep.txt").write_text("keep\n", encoding="ascii")
        before = (occupied / "keep.txt").read_bytes()
        with self.assertRaises(custody.CustodyError):
            custody.restore_package(self.package, occupied, custody.Limits(), sidecar, False)
        self.assertEqual((occupied / "keep.txt").read_bytes(), before)

        staging = self.root / "blocked.custody-staging"
        staging.mkdir()
        (staging / "keep.txt").write_text("keep staging\n", encoding="ascii")
        with self.assertRaises(custody.CustodyError):
            custody.restore_package(
                self.package,
                self.root / "blocked",
                custody.Limits(),
                sidecar,
                False,
            )
        self.assertEqual((staging / "keep.txt").read_text(encoding="ascii"), "keep staging\n")
        self.assertFalse((self.root / "blocked").exists())

        destination = self.root / "partial"
        with self.assertRaises(custody.CustodyError) as caught:
            custody.restore_package(
                self.package,
                destination,
                custody.Limits(),
                sidecar,
                False,
                fail_after=1,
            )
        self.assertIn("interrupted", str(caught.exception))
        self.assertFalse(destination.exists())
        self.assertFalse((self.root / "partial.custody-staging").exists())

    def test_hash_mismatch_is_not_absent(self) -> None:
        (self.bodies / "alpha.bin").write_bytes(b"changed fixture\n")
        buffer = io.StringIO()
        previous = sys.stdout
        sys.stdout = buffer
        try:
            code = custody.command_status(self.register, self.root)
        finally:
            sys.stdout = previous
        self.assertEqual(code, custody.EXIT_VERIFY)
        self.assertIn(custody.STATUS_MISMATCH, buffer.getvalue())
        self.assertNotIn(custody.STATUS_BYTES_ABSENT, buffer.getvalue())

    def test_bad_zip_and_metadata(self) -> None:
        broken = self.root / "broken.ibkr-custody-pack.zip"
        broken.write_bytes(b"not a zip")
        with self.assertRaises(custody.CustodyError):
            custody.inspect_zip(broken, custody.Limits(), None)
        self.register.write_bytes(b"[]\n")
        with self.assertRaises(custody.CustodyError):
            custody.load_register(self.register)


if __name__ == "__main__":
    unittest.main()
