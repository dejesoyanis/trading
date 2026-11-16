#!/usr/bin/env python3
"""Offline custody for the public-documentation archive.

This tool exports, verifies, and restores a local package of files that are
already on disk. It does not download a replacement and it does not read
broker payloads.

A metadata check of a register can succeed when the bodies are absent. That
result is ARCHIVED_BYTES_NOT_AVAILABLE. It is not a byte-integrity pass.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
import zipfile
from dataclasses import dataclass
from pathlib import Path

FORMAT_NAME = "ibkr-public-doc-custody-v1"
FORMAT_VERSION = 1
DOCUMENT_ROLE = "NON_RUNTIME_NON_WIRE_ARCHIVE_MANIFEST"
FIXED_DATE = (2026, 11, 16, 0, 0, 0)
MAX_FILES = 128
MAX_FILE_BYTES = 8_000_000
MAX_TOTAL_BYTES = 64_000_000
MAX_PATH_LENGTH = 180
BODY_NAME = re.compile(r"bodies/[A-Za-z0-9][A-Za-z0-9._-]{0,120}\Z")
SHA256_HEX = re.compile(r"[0-9a-f]{64}\Z")
S_IFMT = 0o170000
S_IFREG = 0o100000
S_IFLNK = 0o120000
EXIT_OK = 0
EXIT_USAGE = 1
EXIT_BYTES_ABSENT = 2
EXIT_METADATA = 3
EXIT_VERIFY = 4

STATUS_METADATA_OK = "MANIFEST_METADATA_VALIDATED"
STATUS_BYTES_OK = "ARCHIVED_BYTES_VALIDATED"
STATUS_BYTES_ABSENT = "ARCHIVED_BYTES_NOT_AVAILABLE"
STATUS_INCOMPLETE = "ARCHIVE_INCOMPLETE"
STATUS_MISMATCH = "ARCHIVE_HASH_MISMATCH"


class CustodyError(Exception):
    def __init__(self, code: int, message: str) -> None:
        super().__init__(message)
        self.code = code
        self.message = message


@dataclass(frozen=True)
class Entry:
    source_id: str
    archive_path: str
    pack_name: str
    sha256: str
    size: int
    provenance_register: str


@dataclass(frozen=True)
class Limits:
    max_files: int = MAX_FILES
    max_file_bytes: int = MAX_FILE_BYTES
    max_total_bytes: int = MAX_TOTAL_BYTES


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        while True:
            block = handle.read(1024 * 1024)
            if not block:
                break
            digest.update(block)
    return digest.hexdigest()


def reject_unsafe_name(name: str) -> None:
    if not isinstance(name, str) or name == "":
        raise CustodyError(EXIT_VERIFY, "empty archive path")
    if len(name) > MAX_PATH_LENGTH:
        raise CustodyError(EXIT_VERIFY, f"archive path too long: {name!r}")
    if "\x00" in name or "\\" in name or "\n" in name or "\r" in name:
        raise CustodyError(EXIT_VERIFY, f"unsafe archive path: {name!r}")
    if name.startswith("/") or name.startswith("~"):
        raise CustodyError(EXIT_VERIFY, f"absolute archive path: {name!r}")
    if re.match(r"^[A-Za-z]:", name):
        raise CustodyError(EXIT_VERIFY, f"drive archive path: {name!r}")
    parts = name.split("/")
    if any(part in ("", ".", "..") for part in parts):
        raise CustodyError(EXIT_VERIFY, f"traversal archive path: {name!r}")
    if name != "manifest.json" and BODY_NAME.fullmatch(name) is None:
        raise CustodyError(EXIT_VERIFY, f"unexpected archive path: {name!r}")


def member_file_type(info: zipfile.ZipInfo) -> int:
    return (info.external_attr >> 16) & S_IFMT


def reject_special_member(info: zipfile.ZipInfo) -> None:
    reject_unsafe_name(info.filename)
    if info.filename.endswith("/"):
        raise CustodyError(EXIT_VERIFY, f"directory member: {info.filename}")
    file_type = member_file_type(info)
    if file_type == S_IFLNK:
        raise CustodyError(EXIT_VERIFY, f"symlink member: {info.filename}")
    if file_type not in (0, S_IFREG):
        raise CustodyError(EXIT_VERIFY, f"special member: {info.filename}")


def provenance_label(register_path: Path, repo_root: Path) -> str:
    try:
        relative = register_path.resolve().relative_to(repo_root.resolve())
    except ValueError:
        return register_path.name
    text = relative.as_posix()
    if any(part in ("", ".", "..") for part in text.split("/")):
        raise CustodyError(EXIT_METADATA, "register path is not inside the repo root")
    return text


def load_register(
    register_path: Path, repo_root: Path | None = None
) -> tuple[dict, list[Entry]]:
    try:
        raw = register_path.read_bytes()
    except OSError as error:
        raise CustodyError(EXIT_METADATA, f"register unreadable: {error}") from error
    if raw.startswith(b"\xef\xbb\xbf") or b"\r" in raw:
        raise CustodyError(EXIT_METADATA, "register must be UTF-8 without BOM or CR")
    try:
        document = json.loads(raw.decode("utf-8"))
    except (UnicodeError, json.JSONDecodeError) as error:
        raise CustodyError(EXIT_METADATA, f"register is not JSON: {error}") from error
    if not isinstance(document, dict):
        raise CustodyError(EXIT_METADATA, "register root must be an object")
    role = document.get("document_role")
    if role != "NON_RUNTIME_NON_WIRE_ACQUISITION_REGISTER":
        raise CustodyError(EXIT_METADATA, f"unexpected register role: {role!r}")
    sources = document.get("sources")
    if not isinstance(sources, list) or not sources:
        raise CustodyError(EXIT_METADATA, "register sources must be a non-empty array")
    entries: list[Entry] = []
    seen_ids: set[str] = set()
    seen_paths: set[str] = set()
    provenance = provenance_label(register_path, repo_root or register_path.parent)
    for source in sources:
        if not isinstance(source, dict):
            raise CustodyError(EXIT_METADATA, "source entry must be an object")
        source_id = source.get("id")
        archive_path = source.get("archive_path")
        digest = source.get("sha256")
        size = source.get("bytes")
        if not isinstance(source_id, str) or source_id == "" or source_id in seen_ids:
            raise CustodyError(EXIT_METADATA, f"bad source id: {source_id!r}")
        if source.get("obtained") is not True:
            raise CustodyError(EXIT_METADATA, f"{source_id} is not obtained")
        if not isinstance(archive_path, str) or archive_path in seen_paths:
            raise CustodyError(EXIT_METADATA, f"bad archive path for {source_id}")
        if ".." in Path(archive_path).parts or archive_path.startswith(("/", "\\")):
            raise CustodyError(EXIT_METADATA, f"unsafe register path for {source_id}")
        if "\\" in archive_path:
            raise CustodyError(EXIT_METADATA, f"backslash in register path for {source_id}")
        basename = archive_path.rsplit("/", 1)[-1]
        pack_name = f"bodies/{basename}"
        reject_unsafe_name(pack_name)
        if not isinstance(digest, str) or SHA256_HEX.fullmatch(digest) is None:
            raise CustodyError(EXIT_METADATA, f"bad sha256 for {source_id}")
        if not isinstance(size, int) or isinstance(size, bool) or size < 1:
            raise CustodyError(EXIT_METADATA, f"bad byte count for {source_id}")
        if size > MAX_FILE_BYTES:
            raise CustodyError(EXIT_METADATA, f"byte count over ceiling for {source_id}")
        seen_ids.add(source_id)
        seen_paths.add(archive_path)
        entries.append(
            Entry(
                source_id=source_id,
                archive_path=archive_path,
                pack_name=pack_name,
                sha256=digest,
                size=size,
                provenance_register=provenance,
            )
        )
    entries.sort(key=lambda item: item.source_id)
    return document, entries


def classify_bodies(repo_root: Path, entries: list[Entry]) -> str:
    existing = 0
    for entry in entries:
        path = repo_root / entry.archive_path
        if path.exists():
            existing += 1
    if existing == 0:
        return STATUS_BYTES_ABSENT
    if existing != len(entries):
        return STATUS_INCOMPLETE
    for entry in entries:
        path = repo_root / entry.archive_path
        if path.is_symlink():
            raise CustodyError(EXIT_VERIFY, f"symlink body: {entry.archive_path}")
        data = path.read_bytes()
        if len(data) != entry.size or sha256_bytes(data) != entry.sha256:
            return STATUS_MISMATCH
    return STATUS_BYTES_OK


def manifest_document(entries: list[Entry], register_path: Path) -> dict:
    register_bytes = register_path.read_bytes()
    return {
        "format": FORMAT_NAME,
        "format_version": FORMAT_VERSION,
        "document_role": DOCUMENT_ROLE,
        "not_a_schema": True,
        "not_a_wire_schema": True,
        "not_a_broker_raw_payload_store": True,
        "network_redownload": False,
        "source_register": register_path.name,
        "source_register_sha256": sha256_bytes(register_bytes),
        "entry_count": len(entries),
        "package_checksum_algorithm": "SHA-256",
        "package_checksum_scope": "sidecar over the zip bytes; the hash is not inside the zip",
        "entries": [
            {
                "source_id": entry.source_id,
                "relative_path": entry.pack_name,
                "sha256": entry.sha256,
                "bytes": entry.size,
                "provenance_register": entry.provenance_register,
                "provenance_source_id": entry.source_id,
            }
            for entry in entries
        ],
    }


def canonical_manifest(document: dict) -> bytes:
    return (
        json.dumps(document, indent=2, sort_keys=True, ensure_ascii=True).encode("utf-8")
        + b"\n"
    )


def zip_info(name: str, size: int) -> zipfile.ZipInfo:
    info = zipfile.ZipInfo(filename=name, date_time=FIXED_DATE)
    info.compress_type = zipfile.ZIP_STORED
    info.create_system = 3
    # A non-zero regular-file mode stops ZipFile from substituting its own mode.
    info.external_attr = (S_IFREG | 0o644) << 16
    info.flag_bits |= 0x800
    info.extra = b""
    info.file_size = size
    return info


def write_zip(package_path: Path, manifest: bytes, files: list[tuple[str, bytes]]) -> None:
    names = ["manifest.json", *[name for name, _ in files]]
    if len(names) != len(set(names)):
        raise CustodyError(EXIT_VERIFY, "duplicate pack path")
    if package_path.exists():
        raise CustodyError(EXIT_VERIFY, f"refusing to overwrite {package_path}")
    package_path.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(package_path, "w", compression=zipfile.ZIP_STORED) as archive:
        info = zip_info("manifest.json", len(manifest))
        archive.writestr(info, manifest)
        for name, data in files:
            reject_unsafe_name(name)
            archive.writestr(zip_info(name, len(data)), data)


def write_sidecar(package_path: Path) -> str:
    digest = sha256_file(package_path)
    sidecar = package_path.with_suffix(package_path.suffix + ".sha256")
    if sidecar.exists():
        raise CustodyError(EXIT_VERIFY, f"refusing to overwrite {sidecar}")
    sidecar.write_bytes(f"sha256 {digest}\n".encode("ascii"))
    return digest


def read_sidecar(path: Path) -> str:
    text = path.read_text(encoding="ascii")
    match = re.fullmatch(r"sha256 ([0-9a-f]{64})\n", text)
    if match is None:
        raise CustodyError(EXIT_VERIFY, "sidecar checksum is not sha256 hex")
    return match.group(1)


def inspect_zip(package_path: Path, limits: Limits, sidecar: Path | None) -> dict:
    if not package_path.is_file() or package_path.is_symlink():
        raise CustodyError(EXIT_VERIFY, "package is missing or not a regular file")
    if sidecar is not None:
        expected = read_sidecar(sidecar)
        actual = sha256_file(package_path)
        if actual != expected:
            raise CustodyError(EXIT_VERIFY, "package checksum does not match sidecar")
    try:
        archive = zipfile.ZipFile(package_path, "r")
    except zipfile.BadZipFile as error:
        raise CustodyError(EXIT_VERIFY, f"package is not a zip: {error}") from error
    with archive:
        infos = archive.infolist()
        if len(infos) > limits.max_files:
            raise CustodyError(EXIT_VERIFY, "archive member count exceeds the ceiling")
        names = [info.filename for info in infos]
        if len(names) != len(set(names)):
            raise CustodyError(EXIT_VERIFY, "duplicate archive path")
        total = 0
        for info in infos:
            reject_special_member(info)
            if info.file_size > limits.max_file_bytes:
                raise CustodyError(EXIT_VERIFY, f"member exceeds byte ceiling: {info.filename}")
            if info.compress_size > limits.max_file_bytes:
                raise CustodyError(EXIT_VERIFY, f"compressed member exceeds ceiling: {info.filename}")
            if info.file_size > info.compress_size * 4 and info.compress_size > 0:
                raise CustodyError(EXIT_VERIFY, f"compression ratio rejected: {info.filename}")
            total += info.file_size
            if total > limits.max_total_bytes:
                raise CustodyError(EXIT_VERIFY, "archive total bytes exceed the ceiling")
        if "manifest.json" not in names:
            raise CustodyError(EXIT_VERIFY, "manifest.json is missing")
        manifest_info = archive.getinfo("manifest.json")
        manifest_bytes = archive.read(manifest_info)
        if len(manifest_bytes) != manifest_info.file_size:
            raise CustodyError(EXIT_VERIFY, "manifest size does not match the central directory")
        try:
            manifest = json.loads(manifest_bytes.decode("utf-8"))
        except (UnicodeError, json.JSONDecodeError) as error:
            raise CustodyError(EXIT_VERIFY, f"manifest is not JSON: {error}") from error
        validate_manifest(manifest, names, limits)
        payloads: dict[str, bytes] = {}
        for item in manifest["entries"]:
            info = archive.getinfo(item["relative_path"])
            if info.file_size != item["bytes"]:
                raise CustodyError(EXIT_VERIFY, f"size mismatch before read: {info.filename}")
            data = archive.read(info)
            if len(data) != item["bytes"] or sha256_bytes(data) != item["sha256"]:
                raise CustodyError(EXIT_VERIFY, f"content mismatch: {info.filename}")
            payloads[item["relative_path"]] = data
        return {"manifest": manifest, "payloads": payloads}


def validate_manifest(manifest: dict, names: list[str], limits: Limits) -> None:
    if not isinstance(manifest, dict):
        raise CustodyError(EXIT_VERIFY, "manifest root must be an object")
    if manifest.get("format") != FORMAT_NAME or manifest.get("format_version") != FORMAT_VERSION:
        raise CustodyError(EXIT_VERIFY, "manifest format version is not accepted")
    if manifest.get("document_role") != DOCUMENT_ROLE:
        raise CustodyError(EXIT_VERIFY, "manifest role is not the custody manifest")
    if manifest.get("not_a_broker_raw_payload_store") is not True:
        raise CustodyError(EXIT_VERIFY, "manifest must exclude broker raw payloads")
    if manifest.get("network_redownload") is not False:
        raise CustodyError(EXIT_VERIFY, "manifest must refuse network redownload")
    entries = manifest.get("entries")
    if not isinstance(entries, list) or not entries:
        raise CustodyError(EXIT_VERIFY, "manifest entries are missing")
    if len(entries) > limits.max_files - 1:
        raise CustodyError(EXIT_VERIFY, "manifest entry count exceeds the ceiling")
    if manifest.get("entry_count") != len(entries):
        raise CustodyError(EXIT_VERIFY, "manifest entry_count does not match entries")
    declared = []
    seen_ids: set[str] = set()
    seen_paths: set[str] = set()
    for item in entries:
        if not isinstance(item, dict):
            raise CustodyError(EXIT_VERIFY, "manifest entry must be an object")
        source_id = item.get("source_id")
        relative = item.get("relative_path")
        digest = item.get("sha256")
        size = item.get("bytes")
        if not isinstance(source_id, str) or source_id in seen_ids:
            raise CustodyError(EXIT_VERIFY, "duplicate or empty source id in manifest")
        if not isinstance(relative, str) or relative in seen_paths:
            raise CustodyError(EXIT_VERIFY, "duplicate or empty relative path in manifest")
        reject_unsafe_name(relative)
        if relative == "manifest.json":
            raise CustodyError(EXIT_VERIFY, "a body entry cannot be the manifest")
        if not isinstance(digest, str) or SHA256_HEX.fullmatch(digest) is None:
            raise CustodyError(EXIT_VERIFY, f"bad manifest sha256 for {relative}")
        if not isinstance(size, int) or isinstance(size, bool) or size < 1 or size > limits.max_file_bytes:
            raise CustodyError(EXIT_VERIFY, f"bad manifest size for {relative}")
        seen_ids.add(source_id)
        seen_paths.add(relative)
        declared.append(relative)
    expected_names = set(declared) | {"manifest.json"}
    if set(names) != expected_names:
        extra = sorted(set(names) - expected_names)
        missing = sorted(expected_names - set(names))
        raise CustodyError(
            EXIT_VERIFY,
            f"archive members do not match the manifest extra={extra} missing={missing}",
        )


def assert_empty_destination(destination: Path) -> None:
    if destination.exists() or destination.is_symlink():
        raise CustodyError(EXIT_VERIFY, "destination exists; refusing to overwrite")
    if destination.parent.exists() and not destination.parent.is_dir():
        raise CustodyError(EXIT_VERIFY, "destination parent is not a directory")


def restore_package(
    package_path: Path,
    destination: Path,
    limits: Limits,
    sidecar: Path | None,
    dry_run: bool,
    fail_after: int | None = None,
) -> dict:
    inspected = inspect_zip(package_path, limits, sidecar)
    assert_empty_destination(destination)
    count = len(inspected["payloads"])
    if dry_run:
        return {"dry_run": True, "files": count}
    staging = destination.with_name(destination.name + ".custody-staging")
    if staging.exists() or staging.is_symlink():
        raise CustodyError(EXIT_VERIFY, "staging path exists; refusing to delete it")
    marker = staging / ".custody-restore-marker"
    written = 0
    try:
        staging.mkdir(parents=False)
        marker.write_text("in-progress\n", encoding="ascii")
        for name, data in sorted(inspected["payloads"].items()):
            target = safe_destination(staging, name)
            if target.exists() or target.is_symlink():
                raise CustodyError(EXIT_VERIFY, f"staging collision: {name}")
            target.parent.mkdir(parents=True, exist_ok=True)
            with target.open("xb") as handle:
                handle.write(data)
            if target.is_symlink() or sha256_file(target) != sha256_bytes(data):
                raise CustodyError(EXIT_VERIFY, f"restored bytes mismatch: {name}")
            written += 1
            if fail_after is not None and written >= fail_after:
                raise CustodyError(EXIT_VERIFY, "interrupted extraction")
        if marker.exists():
            marker.unlink()
        os.replace(staging, destination)
    except Exception:
        cleanup_our_staging(staging)
        raise
    recheck_tree(destination, inspected["manifest"])
    return {"dry_run": False, "files": count, "destination": str(destination)}


def safe_destination(staging: Path, name: str) -> Path:
    reject_unsafe_name(name)
    staging_resolved = staging.resolve()
    target = staging.joinpath(*name.split("/"))
    parent = target.parent.resolve()
    if parent != staging_resolved and staging_resolved not in parent.parents:
        raise CustodyError(EXIT_VERIFY, f"extraction escaped staging: {name}")
    if target.exists() and target.is_symlink():
        raise CustodyError(EXIT_VERIFY, f"refusing symlink destination: {name}")
    return target


def cleanup_our_staging(staging: Path) -> None:
    marker = staging / ".custody-restore-marker"
    if not staging.is_dir() or staging.is_symlink() or not marker.is_file():
        return
    for child in sorted(staging.rglob("*"), reverse=True):
        if child.is_symlink():
            child.unlink()
        elif child.is_file():
            child.unlink()
        elif child.is_dir():
            child.rmdir()
    if staging.exists():
        staging.rmdir()


def recheck_tree(destination: Path, manifest: dict) -> None:
    for item in manifest["entries"]:
        path = destination.joinpath(*item["relative_path"].split("/"))
        if path.is_symlink() or not path.is_file():
            raise CustodyError(EXIT_VERIFY, f"restored file missing: {item['relative_path']}")
        data = path.read_bytes()
        if len(data) != item["bytes"] or sha256_bytes(data) != item["sha256"]:
            raise CustodyError(EXIT_VERIFY, f"restored file mismatch: {item['relative_path']}")
    expected = {item["relative_path"] for item in manifest["entries"]}
    expected_dirs: set[str] = set()
    for relative in expected:
        parent = Path(relative).parent.as_posix()
        while parent not in ("", "."):
            expected_dirs.add(parent)
            parent = Path(parent).parent.as_posix()
    found = set()
    for path in destination.rglob("*"):
        relative = path.relative_to(destination).as_posix()
        if path.is_symlink():
            raise CustodyError(EXIT_VERIFY, f"unexpected restored symlink: {relative}")
        if path.is_dir():
            if relative not in expected_dirs:
                raise CustodyError(EXIT_VERIFY, f"unexpected restored directory: {relative}")
            continue
        if not path.is_file():
            raise CustodyError(EXIT_VERIFY, f"unexpected restored node: {relative}")
        found.add(relative)
    if found != expected:
        raise CustodyError(EXIT_VERIFY, "restored tree does not match the manifest")


def command_status(register: Path, repo_root: Path) -> int:
    _document, entries = load_register(register, repo_root)
    print(STATUS_METADATA_OK)
    kind = classify_bodies(repo_root, entries)
    print(kind)
    print(f"entries {len(entries)}")
    if kind == STATUS_BYTES_ABSENT:
        return EXIT_BYTES_ABSENT
    if kind != STATUS_BYTES_OK:
        return EXIT_VERIFY
    return EXIT_OK


def command_export(
    register: Path,
    repo_root: Path,
    output: Path,
    dry_run: bool,
) -> int:
    _document, entries = load_register(register, repo_root)
    kind = classify_bodies(repo_root, entries)
    if kind == STATUS_BYTES_ABSENT:
        print(STATUS_BYTES_ABSENT)
        return EXIT_BYTES_ABSENT
    if kind != STATUS_BYTES_OK:
        print(kind)
        return EXIT_VERIFY
    manifest = canonical_manifest(manifest_document(entries, register))
    if dry_run:
        sys.stdout.buffer.write(manifest)
        print("DRY_RUN")
        return EXIT_OK
    files: list[tuple[str, bytes]] = []
    for entry in entries:
        data = (repo_root / entry.archive_path).read_bytes()
        files.append((entry.pack_name, data))
    write_zip(output, manifest, files)
    digest = write_sidecar(output)
    print(STATUS_BYTES_OK)
    print(f"package_sha256 {digest}")
    print(f"package {output.as_posix()}")
    return EXIT_OK


def command_verify(package: Path, sidecar: Path | None, limits: Limits) -> int:
    inspected = inspect_zip(package, limits, sidecar)
    print(STATUS_METADATA_OK)
    print(STATUS_BYTES_OK)
    print(f"entries {inspected['manifest']['entry_count']}")
    return EXIT_OK


def command_restore(
    package: Path,
    destination: Path,
    sidecar: Path | None,
    limits: Limits,
    dry_run: bool,
) -> int:
    result = restore_package(package, destination, limits, sidecar, dry_run)
    print(STATUS_METADATA_OK)
    print(STATUS_BYTES_OK)
    print(f"files {result['files']}")
    if dry_run:
        print("DRY_RUN")
    return EXIT_OK


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Offline public-documentation custody")
    sub = parser.add_subparsers(dest="command", required=True)

    status = sub.add_parser("status")
    status.add_argument("--register", type=Path, required=True)
    status.add_argument("--repo-root", type=Path, required=True)

    export = sub.add_parser("export")
    export.add_argument("--register", type=Path, required=True)
    export.add_argument("--repo-root", type=Path, required=True)
    export.add_argument("--output", type=Path, required=True)
    export.add_argument("--dry-run", action="store_true")

    verify = sub.add_parser("verify")
    verify.add_argument("--package", type=Path, required=True)
    verify.add_argument("--sidecar", type=Path)
    verify.add_argument("--max-files", type=int, default=MAX_FILES)
    verify.add_argument("--max-file-bytes", type=int, default=MAX_FILE_BYTES)
    verify.add_argument("--max-total-bytes", type=int, default=MAX_TOTAL_BYTES)

    restore = sub.add_parser("restore")
    restore.add_argument("--package", type=Path, required=True)
    restore.add_argument("--destination", type=Path, required=True)
    restore.add_argument("--sidecar", type=Path)
    restore.add_argument("--dry-run", action="store_true")
    restore.add_argument("--max-files", type=int, default=MAX_FILES)
    restore.add_argument("--max-file-bytes", type=int, default=MAX_FILE_BYTES)
    restore.add_argument("--max-total-bytes", type=int, default=MAX_TOTAL_BYTES)
    return parser


def limits_from(args: argparse.Namespace) -> Limits:
    return Limits(
        max_files=args.max_files,
        max_file_bytes=args.max_file_bytes,
        max_total_bytes=args.max_total_bytes,
    )


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    try:
        if args.command == "status":
            return command_status(args.register, args.repo_root)
        if args.command == "export":
            return command_export(args.register, args.repo_root, args.output, args.dry_run)
        if args.command == "verify":
            sidecar = args.sidecar
            if sidecar is None:
                candidate = args.package.with_suffix(args.package.suffix + ".sha256")
                if candidate.is_file():
                    sidecar = candidate
            return command_verify(args.package, sidecar, limits_from(args))
        if args.command == "restore":
            sidecar = args.sidecar
            if sidecar is None:
                candidate = args.package.with_suffix(args.package.suffix + ".sha256")
                if candidate.is_file():
                    sidecar = candidate
            return command_restore(
                args.package,
                args.destination,
                sidecar,
                limits_from(args),
                args.dry_run,
            )
    except CustodyError as error:
        print(error.message, file=sys.stderr)
        return error.code
    return EXIT_USAGE


if __name__ == "__main__":
    sys.exit(main())
