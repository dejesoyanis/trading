# TRD-ARCH-03B.5.2 — offline archive custody

**Date:** 2026-11-16  
**Role:** operator note for a local documentation package. `document_role` = `NON_RUNTIME_NON_WIRE_CUSTODY_NOTE`.  
**Tool:** `tools/research/archive_custody.py`  
**Tests:** `tools/research/test_archive_custody.py`  
**Live trading:** NOT AUTHORIZED.  
**Broker raw payloads:** excluded.

The tool reads files that are already on disk. It has no download command. A missing archive is `ARCHIVED_BYTES_NOT_AVAILABLE` after `MANIFEST_METADATA_VALIDATED`. That pair of results is not a byte-integrity pass.

## Commands

From the repository root:

```
python tools/research/archive_custody.py status --register contracts/verification-plans/TRD-ARCH-03B5.1-acquisition-register.json --repo-root .
python tools/research/archive_custody.py export --register contracts/verification-plans/TRD-ARCH-03B5.1-acquisition-register.json --repo-root . --output research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip
python tools/research/archive_custody.py verify --package research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip
python tools/research/archive_custody.py restore --package research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip --destination SOME_EMPTY_DIRECTORY
```

`export` and `restore` accept `--dry-run`. `verify` and `restore` accept `--max-files`, `--max-file-bytes`, and `--max-total-bytes`. The defaults are 128 files, 8000000 bytes per file, and 64000000 bytes in total. Extraction is refused for traversal, absolute paths, drive paths, duplicate names, symlink or special members, unexpected names, bad checksums, and a destination or staging directory that already exists. A failed restore removes only a staging directory this process created and marked. It does not delete a pre-existing directory.

The package format is `ibkr-public-doc-custody-v1`. Members are `manifest.json` and `bodies/<file>` stored uncompressed with a fixed timestamp. The package SHA-256 is the sidecar next to the zip. The hash is not inside the zip.

## This worktree

On 2026-11-16 the 29 primary bodies were present. `status` printed `MANIFEST_METADATA_VALIDATED` and `ARCHIVED_BYTES_VALIDATED`. The export path is `research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip`. Its SHA-256 is `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e`. `verify` printed the same two status words and `entries 29`. The zip and the sidecar are gitignored. They are not a remote backup.

The package contains the 29 primary sources from `TRD-ARCH-03B5.1-acquisition-register.json`. It does not contain the same-URL repeat, the content-negotiated twin, or the HTTP 403 bodies.

A fresh checkout without `research-archive/` can validate the committed metadata and must report `ARCHIVED_BYTES_NOT_AVAILABLE`. It cannot report `ARCHIVED_BYTES_VALIDATED` for those 29 files. The synthetic tests use public-domain fixture bytes and do not embed the archived pages.

## Custody requirements left open

| Item | Record |
| --- | --- |
| Default local path | `research-archive/custody-exports/` in this worktree |
| Operator-supplied storage path | `UNRECORDED` |
| Custodian | `UNRECORDED` |
| Retention duration | `UNRECORDED` |
| Encryption | not applied |
| Access control | the account that can read this worktree; no separate control is claimed |
| Remote or durable backup | not claimed |

A later operator can point `export --output` at a path outside the repository. That path is not created by this record. No credential is stored here.
