# TRD-ARCH-03B.5.2 report

**Date:** 2026-11-16  
**Mode:** public-documentation provenance review and offline archive custody. No trading behavior was added. No broker session was opened. No new documentation host was contacted.  
**Live trading:** NOT AUTHORIZED  
**Canonical schemas:** not published  
**Broker connection:** not authorized  
**Read-only broker access:** not authorized  
**External broker tests:** `external_broker_tests_executed=false`  
**External evidence:** `EXTERNAL_EVIDENCE_PENDING`  
**External cases:** `NOT_EXECUTED`  
**Named E0 action:** `GO_LIMITED_PUBLIC_DOCS_ONLY`, continued only for corroboration and offline custody  
**E0 actions other than that named continuation:** STOP  
**Stages E1 through E4:** STOP  
**Reads:** `NO_READS_APPROVED`  
**Environment:** not selected  
**Version tuple:** `UNRECORDED`  
**ARCH-DEC-49:** not satisfied  
**Independence wording:** `INDEPENDENCE_ADJUDICATION_PENDING`  
**Economic posting:** not approved  
**Reservation release:** forbidden  
**Economic-finality predicate:** not approved  
**OMS transitions:** none approved  
**Broker dispatch:** not approved  
**Remote CI:** `NOT_RUN`  
**Network requests this task:** 0

`VERDICT: PARTIAL`

`PUSHED: NO`. The commit subject is `TRD-ARCH-03B.5.2: Corroborate IBKR Docs and Archive Integrity`. The commit SHA is the commit that adds this report. It is named in the Cursor output because this file cannot contain the hash of the commit that introduces it. Branch: `main`. `BASELINE_HEAD`: `f5a11dc17fd842ade76f3376ff1a5a4a39aab060`. `FINAL_HEAD` is that same Cursor output. The worktree was clean at baseline. The single commit is the only commit of this milestone.

The verdict is `PARTIAL` because the custody tool and the source-pair inventory are in place, and no qualifying independent official pair was obtained. A same-URL repeat is not that pair. A green documentation test is not an IBKR verification.

## Baseline

| Item | Value |
| --- | --- |
| Branch | `main` |
| Worktree before edits | clean. `git status --porcelain` printed nothing. |
| BASELINE_HEAD | `f5a11dc17fd842ade76f3376ff1a5a4a39aab060` |
| HEAD subject | `TRD-ARCH-03B.5.1: Acquire Official IBKR E0 Documentation` |
| Predecessor report | `docs/architecture/TRD-ARCH-03B.5.1-report.md`, verdict `PARTIAL`, 29 primary documents, complete pairs 0, `SECOND_COPY_PENDING` |
| Toolchain | rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 (5f94df478 2026-08-27) |
| Clock | 2026-11-16 18:47 +01:00 at preflight |
| Destructive git | none |

The predecessor report, authorization, allowlist, acquisition register, and research register were present. The git-ignored directory `research-archive/ibkr-public-docs/bodies/` contained the 29 primary bodies. Their SHA-256 values and byte counts matched the predecessor acquisition register. Five extra local files are the predecessor's same-URL repeat, the content-negotiated twin, and three 17-byte HTTP 403 bodies. They are not primary sources and they are not in the custody package.

ARCH-DEC-49 through ARCH-DEC-62 stay `RATIFIED_DESIGN_POLICY_ONLY`, `NOT_IMPLEMENTED`, and `NOT_VERIFIED`. No new decision identifier was assigned. `ARCH-DEC-63` stays unused.

## Authorization

The user instruction dated 2026-11-16, archived at `docs/cursor-prompts/trading/TRD-ARCH-03B5.2-Corroborate-IBKR-Docs-and-Archive-Integrity.md`, continues `GO_LIMITED_PUBLIC_DOCS_ONLY` for five activities: verify the existing archive, judge alternate public routes, fetch only inside the existing allowlist, archive a body only if one is actually obtained, and test an offline export, verify, and restore tool.

That continuation is recorded in `contracts/verification-plans/TRD-ARCH-03B5.2-limited-e0-authorization.md`. It does not rewrite the 2026-11-15 protocol and it does not rewrite the 03B.5.1 authorization. Unnamed E0 actions stay STOP. E1, E2, E3, and E4 stay STOP. `reads_approved` stays `NO_READS_APPROVED`. No environment is selected. The version tuple stays `UNRECORDED`.

No broker login, account, session, TWS process, IB Gateway process, Client Portal session, order, cancel, modify, replace, retry, paper trade, live trade, fault injection, schema, migration, or raw broker payload was authorized or performed.

## Routes

The allowlist file was not edited. No hostname was added by writing JSON. No request was sent.

| Route | Class | This task |
| --- | --- | --- |
| `www.interactivebrokers.com` `/docs` | primary archive, H-01 | retained. Not fetched again. |
| Same OrderId URL, second GET | `SAME_URL_REPEAT` | predecessor bytes match. Not independent. Not repeated. |
| OrderId path without `.md` | `SAME_ORIGIN_ALTERNATE_FORMAT` | same markdown bytes. Not independent. Not repeated. |
| `ibkrcampus.com` `/docs` | H-02, candidate separate route only | predecessor HTTP 403 on three URLs, body `error code: 1000`. Not requested again. |
| `github.com/ibkr-campus/API-documentation/` | candidate versioned source | linked by `editThisPageUrl` in three archived HTML bodies. Not fetched. Proposed amendment only. |
| `ibkrguides.com` and `www.ibkrguides.com` | `UNVERIFIED_HOST` | portal-guide links, not copies of the 29 API pages. Not fetched. |
| `interactivebrokers.github.io` | `UNVERIFIED_HOST` | no link in the 29 bodies. Not fetched. |
| `api.ibkr.com`, loopback, login host | `FORBIDDEN_ENDPOINT` | not requested. |

The proposed amendment is `contracts/verification-plans/TRD-ARCH-03B5.2-proposed-allowlist-amendment.md`. It names `https://github.com` and the path prefix `/ibkr-campus/API-documentation/`. It says the file does not authorize a network request. TLS for that host was not checked, because this task did not connect to it.

`ibkrcampus.com` remains on the predecessor allowlist. The obtained markdown points at `https://ibkrcampus.com/docs/llms.txt`, and the rendered pages are a Fern site whose edit links name `ibkr-campus`. A later successful download from that host would still be only a candidate. The pages and `www.interactivebrokers.com` plausibly share one publisher build. ARCH-DEC-49 says the second copy must be independently obtained and does not define whether that means a separate retrieval, a separate hostname, or a separate build. This task does not choose. The package-level mark is `INDEPENDENCE_ADJUDICATION_PENDING`. No ARCH-DEC is assigned.

A prepared GET of the already failed campus index was not sent. Zero response bytes were received from any host in this task.

## Source pairs

The adjudication register covers all 29 primaries, `SRC-03B51-001` through `SRC-03B51-029`. Each row has the predecessor SHA-256, the final URL, `version_identity_basis` `UNRECORDED`, `candidate_second_source_id` null, and `result` `SECOND_COPY_PENDING`. `review_required` is true on every row.

`SRC-03B51-008` records two rejected candidates. The same-URL second GET is `SAME_URL_REPEAT`, SHA-256 `8e3e498387fe0e1ecf61e51f1ff8bebcb1240c35f415971556a71a3764317fdd`, and `acceptable_independent_copy` false. The path without `.md` is `SAME_ORIGIN_ALTERNATE_FORMAT` with the same hash and the same rejection. HTML was not compared with Markdown, and no publication date was used as a version.

Complete independent pairs: 0. New official sources: 0. Pending: 29. `arch_dec_49_satisfied` is false.

## Custody

`tools/research/archive_custody.py` exports, verifies, and restores a local zip. It does not download. The package format is `ibkr-public-doc-custody-v1`. Members are `manifest.json` and the 29 `bodies/` files, uncompressed, with a fixed timestamp. The package SHA-256 is a sidecar. The hash is not inside the zip.

On this worktree:

| Check | Result |
| --- | --- |
| `status` | `MANIFEST_METADATA_VALIDATED`, `ARCHIVED_BYTES_VALIDATED`, 29 entries |
| Export path | `research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip` |
| Package bytes | 736238 |
| Package SHA-256 | `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e` |
| Second export | byte-identical to the first |
| `verify` | `MANIFEST_METADATA_VALIDATED`, `ARCHIVED_BYTES_VALIDATED`, 29 entries |
| `restore` into an empty directory | 29 files, 0 hash mismatches, then the restored tree was removed |
| Dry-run restore | no destination created |

The zip and the sidecar are gitignored. They are on this worktree only. Encryption was not applied. Custodian, retention duration, and any operator path outside the worktree are `UNRECORDED`. This package is not a remote backup and not a durable copy beyond the machine that holds the worktree.

A checkout without `research-archive/` can still validate the committed metadata. The metadata says `byte_integrity_pass_without_bodies` false and `absent_archive_status` `ARCHIVED_BYTES_NOT_AVAILABLE`. The documentation test hashes the 29 bodies only when the directory is present. Synthetic tests under `tools/research/test_archive_custody.py` use public-domain fixture text. They cover round trip, determinism, tampered bytes, a missing member, a bad sidecar, a wrong format version, traversal, an absolute path, a drive path, an unexpected member, a symlink member, a duplicate name, a byte ceiling, an existing destination, a pre-existing staging directory, an interrupted restore, a hash mismatch, a bad zip, and absent bodies. Absent bodies exit 2 and print `ARCHIVED_BYTES_NOT_AVAILABLE`. They do not print `ARCHIVED_BYTES_VALIDATED`.

The custody package omits the same-URL repeat and the HTTP 403 bodies. Broker raw payloads are not in it.

## Claims and scenarios

All 27 claims `IBKR-CLM-01` through `IBKR-CLM-27` appear once in the new corroboration register. 13 stay `DOCUMENTED_CLAIM_NOT_EMPIRICALLY_VERIFIED`. 14 stay `HYPOTHESIS`. The quotations were not copied into the new file. They remain in the predecessor research register. 23 claims stay `SINGLE_OFFICIAL_COPY_ONLY`. 4 stay `NOT_RETRIEVED`. None was upgraded. Every claim stays `EXTERNAL_EVIDENCE_PENDING`, `NOT_EXECUTED`, and `empirical_upgrade` false. A second copy, if one existed, would corroborate documentation only.

All 43 scenarios `IBKR-SCN-A01` through `IBKR-SCN-A14`, `B01` through `B11`, `C01` through `C12`, and `D01` through `D06` appear once. Every scenario stays `NOT_EXECUTED` and `EXTERNAL_EVIDENCE_PENDING`.

Contradictions left unresolved: `orderId` scope, `permId=0` against absent and null `permId`, execution time windows, corrections and busts, reconnect, and unknown-send. `XC-01`, `XC-08-IBKR`, `XC-02-PRED`, `XC-03-MATRIX`, and the operational remainder of `XC-04` stay OPEN. The 12 named read candidates in the predecessor register stay unapproved. `NO_READS_APPROVED`. E1 through E4 stay STOP.

## Unchanged protection

The twelve manifest sources matched `sha256` and `bytes` at preflight. ADFR stays 78 entries, every `verification` value `NOT_VERIFIED`, with `ADFR-CROSS-005` superseded by `ADFR-CR-B10-001`. Registry stays `SKELETON_NOT_CANONICAL`, `part_b=NO-GO`, `live_trading_authorized=false`, `broker_uniqueness_evidence=EVIDENCE_PENDING`. The predecessor acquisition register, research register, allowlist, protocol, and report were not rewritten. The documentation test checks those hashes.

| Path | SHA-256 | Bytes |
| --- | --- | --- |
| `contracts/registry/registry.json` | `7abed2af5363726403175c6524bd7a4d05d36b8735ad48442fc26941f8d98197` | 44332 |
| `contracts/source-manifest.json` | `82b205d27172ad234d46cfa2a59f0f4785128dd7a6282dea1aab32b412fc2808` | 17945 |
| `contracts/sources/ADFR-Consolidated-v1.0.json` | `272a6dabdb411701a25dd708577dbb498c7a7cd2754d83c612e85454a178a1d5` | 29880 |
| `contracts/sources/ADFR-Consolidated-v1.0.csv` | `b5577302650e3d497465b93063d149313ec1197a38ddad3a9e7a6f223757ec32` | 13138 |
| `contracts/decisions/ARCH-DEC-01-bis-03-2026-11-15.md` | `9f946806667a3700cb45d5033e509355aeefc60d2216262647f2dbbae034e30a` | 9761 |
| `contracts/decisions/ARCH-DEC-04-bis-08-2026-11-15.md` | `af2cd4b5c35912fe97d3a8ea36c459259aabf0a7b7d54657fdb7b7bce6149ddc` | 13679 |
| `contracts/decisions/ARCH-DEC-09-bis-20-2026-11-15.md` | `ddaffca4b9d1d69c430a3241db14460e49adf1e8d54a33ac9f0f07b5b957a7a2` | 24820 |
| `contracts/decisions/ARCH-DEC-21-bis-34-2026-11-15.md` | `a3afc65a0e1a965ac85a9015acc60da858be0ee57ffe104098f2cf56407e5b07` | 31894 |
| `contracts/decisions/ARCH-DEC-35-bis-48-2026-11-15.md` | `5c16bc15b2a67fac16f476437d998de834ce823972f40f584647bf607e26b4f5` | 48595 |
| `contracts/decisions/ARCH-DEC-49-bis-62-2026-11-15.md` | `5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648` | 51486 |

## Cargo and the custody tests

Commands were run locally on this worktree after the documentation edits. Remote CI was not run. No broker test was run. The ignored PostgreSQL test was not run.

| Command | Exit code |
| --- | --- |
| `cargo fmt --all -- --check` | 0 |
| `cargo check --workspace --locked` | 0 |
| `cargo test --workspace --locked` | 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 |
| `python -m unittest tools.research.test_archive_custody` | 0 |

`cargo test --workspace --locked` reported 142 passed, 0 failed, and 1 ignored. The ignored test is `trading-persistence` `connectivity::migration_is_explicit_and_readiness_is_read_only`. It did not run. It asks for `TRADING_ALLOW_DATABASE_INTEGRATION_TESTS=1` and `TRADING_TEST_DATABASE_URL`. The Python file reported 8 passed and 0 failed. Those tests do not use the 29 real bodies.

## Gates

| Gate | Result | Reason |
| --- | --- | --- |
| A03B52-G01 | PASS | Clean `main` at `f5a11dc17fd842ade76f3376ff1a5a4a39aab060`. Predecessor `PARTIAL`, 29 primaries, and the limited E0 record were checked. |
| A03B52-G02 | PASS | Twelve manifest sources, registry, 78 ADFR rows, ARCH-DEC-01 through 62, and the predecessor registers match the recorded hashes. |
| A03B52-G03 | PASS | The continuation is dated and limited. E1 through E4 stay STOP. Broker actions stay forbidden. The historical protocol was not rewritten. |
| A03B52-G04 | PASS | Routes were judged from archived pages and the existing allowlist. No unapproved host was fetched. The GitHub amendment does not authorize a request. Network requests this task: 0. |
| A03B52-G05 | PASS | All 29 primaries have a pair row. Every result is `SECOND_COPY_PENDING`. No pair was fabricated. |
| A03B52-G06 | PARTIAL | Complete independent pairs: 0. The same-URL repeat is rejected. Campus stays the predecessor HTTP 403. GitHub was not fetched. |
| A03B52-G07 | PASS | Export, verify, and restore ran offline. Synthetic tests cover the positive round trip and the adversarial cases. |
| A03B52-G08 | PASS | The 29 local bodies matched the predecessor hashes. The package hash was verified. A checkout without those files is `ARCHIVED_BYTES_NOT_AVAILABLE`, and that is not a byte-integrity pass. |
| A03B52-G09 | PASS | 27 claims and 43 scenarios stay `NOT_EXECUTED` and `EXTERNAL_EVIDENCE_PENDING`. Documented sentences were not upgraded. XC findings stay OPEN. |
| A03B52-G10 | PASS | No manifest, registry, ADFR, decision, runtime, schema, broker, economic, or OMS edit. |
| A03B52-G11 | PASS | The four cargo commands exited 0. 142 passed, 0 failed, 1 ignored. Python custody tests exited 0 with 8 passed. The ignored test was not executed. Remote CI was `NOT_RUN`. |
| A03B52-G12 | PASS | This report and the prompt archive are in the single local commit. No push. |

## Files changed

New authorization, proposed allowlist amendment, route provenance, source-pair adjudication, claim and scenario corroboration, archive metadata manifest, and custody note under `contracts/verification-plans/TRD-ARCH-03B5.2-*`. Append-only paragraphs in `contracts/verification-plans/README.md`, `contracts/traceability-index.md`, `contracts/domain/unresolved-decisions.md`, `contracts/domain/glossary.md`, and `docs/architecture/README.md`. Offline tool `tools/research/archive_custody.py` and `tools/research/test_archive_custody.py`. Documentation test `crates/trading-domain/tests/ibkr_e0_archive_custody.rs` and the JSON allowlist in `crates/trading-domain/tests/registry_skeleton.rs`. `.gitignore` ignores `*.ibkr-custody-pack.zip`, the matching sidecar, and Python bytecode, in addition to `/research-archive/`. The prompt archive and this report. No production `src` change. No `Cargo.toml` change. No registry change. No manifest change. No decision-file change.

## Still unresolved

1. An independent second official copy of the same version. Until a later instruction accepts both a retrieved body and a definition of independence, ARCH-DEC-49 is not satisfied.
2. Whether `ibkrcampus.com`, after the recorded HTTP 403, or `github.com/ibkr-campus/API-documentation/`, after a separate authorization, can be an independent copy or only another view of the same Fern build. That question is `INDEPENDENCE_ADJUDICATION_PENDING`.
3. A document or API version tuple. Publication dates were not treated as one. API, client, OS, and account versions stay `UNRECORDED`.
4. Any named read. E2 stays STOP.
5. An environment class. E1 and E3 stay STOP.
6. Encryption, a named custodian, a retention duration, and any copy outside this worktree. None is claimed.
7. Ratification of any of these sentences. ARCH-DEC-62 requires a later instruction and a later commit.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
