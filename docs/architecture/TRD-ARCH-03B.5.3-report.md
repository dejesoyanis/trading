# TRD-ARCH-03B.5.3 report

**Date:** 2026-11-22  
**Mode:** provisional independence adjudication and a narrow public-documentation retrieval. No trading behavior was added. No broker session was opened.  
**Live trading:** NOT AUTHORIZED  
**Canonical schemas:** not published  
**Broker connection:** not authorized  
**Read-only broker access:** not authorized  
**External broker tests:** `external_broker_tests_executed=false`  
**External evidence:** `EXTERNAL_EVIDENCE_PENDING`  
**External cases:** `NOT_EXECUTED`  
**Named E0 action:** three archived `editThisPageUrl` values on `github.com/ibkr-campus/API-documentation`, after the written adjudication  
**E0 actions other than that named action:** STOP  
**Stages E1 through E4:** STOP  
**Reads:** `NO_READS_APPROVED`  
**Environment:** not selected  
**Version tuple:** `UNRECORDED`  
**ARCH-DEC-49:** not satisfied  
**Independence wording:** `INDEPENDENCE_ADJUDICATION_PENDING`  
**New documentation source:** not obtained. This is not `OFFICIAL_DOCUMENTATION_OBTAINED` for the GitHub attempt.  
**Economic posting:** not approved  
**Reservation release:** forbidden  
**Economic-finality predicate:** not approved  
**OMS transitions:** none approved  
**Broker dispatch:** not approved  
**Remote CI:** `NOT_RUN`  
**Network requests this task:** 7, all to the three archived GitHub URLs. Redirects followed: 0.

`VERDICT: PARTIAL`

`PUSHED: NO`. The commit subject is `TRD-ARCH-03B.5.3: Adjudicate Official IBKR Source Independence`. The commit SHA is the commit that adds this report. It is named in the Cursor output because this file cannot contain the hash of the commit that introduces it. Branch: `main`. `BASELINE_HEAD`: `8bc8b42a8a8b758951c6d6782f4efc3e3290d028`. `FINAL_HEAD` is that same Cursor output. The worktree was clean at baseline. The single commit is the only commit of this milestone.

The verdict is `PARTIAL` because the adjudication, the pair rows, and the custody checks are in place, and no qualifying independent official pair was obtained. HTTP 404 is not a second copy. A green documentation test is not an IBKR verification.

## Baseline

| Item | Value |
| --- | --- |
| Branch | `main` |
| Worktree before edits | clean. `git status --porcelain` printed nothing. |
| BASELINE_HEAD | `8bc8b42a8a8b758951c6d6782f4efc3e3290d028` |
| HEAD subject | `TRD-ARCH-03B.5.2: Corroborate IBKR Docs and Archive Integrity` |
| Predecessor report | `docs/architecture/TRD-ARCH-03B.5.2-report.md`, verdict `PARTIAL`, 29 primary documents, complete pairs 0 |
| Destructive git | none |

The 29 primary bodies matched the acquisition register. The custody zip is 736238 bytes, SHA-256 `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e`. It is local, unencrypted, and has no custodian, retention duration, or remote backup. Five extra local files from the predecessor remain outside the package: the same-URL repeat, the content-negotiated twin, and three 17-byte HTTP 403 bodies.

ARCH-DEC-49 through ARCH-DEC-62 stay `RATIFIED_DESIGN_POLICY_ONLY`, `NOT_IMPLEMENTED`, and `NOT_VERIFIED`. No new decision identifier was assigned. `ARCH-DEC-63` stays unused.

## Adjudication before retrieval

`contracts/verification-plans/TRD-ARCH-03B5.3-independence-adjudication.md` was written before the first request. Its SHA-256 is `802d5a38b7ab3d1689d006014221bd0f260550e5e91df8313b43b16a9f210fe7`. It was not edited after that hash was taken.

The file separates authenticity, acquisition independence, independent authorship, version equivalence, and scope. It does not treat a GitHub username, HTTP 200, or a certificate for `github.com` as IBG LLC control. It does not treat the upstream file of a Fern page as an independent author. ARCH-DEC-49 does not say whether a separate retrieval of that upstream file is enough. That gap stays `INDEPENDENCE_ADJUDICATION_PENDING`. `VERIFIED_PAIR` is refused in this milestone even if a later byte match appears. Every primary `document_version` is `UNRECORDED`. The comparison algorithm, if both bodies had existed, would have been `NORM-MD-V1`. It was not run.

A first classifier pass treated the leading slash of an absolute path as traversal. It sent no request. The check was corrected before the first GET. The adjudication file was not changed to fit that correction.

## Retrieval

Only these URLs were requested. Each is the `editThisPageUrl` copied from the named archived body.

| Primary | Origin SHA-256 | URL |
| --- | --- | --- |
| `SRC-03B51-001` | `1c8f4e050863048a6ce0aae382c5a6cdff21232f81a53eddb8fd691ce39084e6` | `https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/landing-page/index.mdx?plain=1` |
| `SRC-03B51-003` | `b1f546a59fbf64d7f896d56163de866306ddba151fef62df890e0a414621dac8` | `https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/tws-api/pages/doc/api-introduction.mdx?plain=1` |
| `SRC-03B51-004` | `2aa3477c00269ad6b7f2d47bebfba67e4af580099ab10052a0cbc786463a6d71` | `https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/web-api/pages/introduction/introduction.mdx?plain=1` |

No orderId, permId, or execution primary contains `editThisPageUrl`. Their GitHub paths were not inferred and were not requested. The TWS HTML nav link `/docs/tws-api/doc/quick-start/order-id` is an on-site path.

The client was `http.client.HTTPSConnection` with `ssl.create_default_context()`. Certificate verification and hostname checks stayed on. No cookie and no authorization header were sent. Redirects were not followed. No proxy was configured by this task. `raw.githubusercontent.com`, `api.github.com`, `codeload.github.com`, `objects.githubusercontent.com`, forks, and archive endpoints were not requested.

| When (UTC) | Method | Accept | Status | Bytes | Response SHA-256 | Saved |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-11-22T20:08:51.070438Z | GET | text/plain preferred | 404 | 224149 | `581518f7e1a06dfbb4dd25000c8d3c5c7a0d7b4088c82789c18f1edd9da2aaf3` | no |
| 2026-11-22T20:08:51.516313Z | GET | text/plain preferred | 404 | 224362 | `0810970d7d1b333762eb5ebf5eb5d4f78a65a5e13c77c480644451aa539ff265` | no |
| 2026-11-22T20:08:51.919740Z | GET | text/plain preferred | 404 | 224421 | `8ba11f2b6006dc1653b5d4bdd3e3531c8aeedf5416dfe18ba4673032bbee479f` | no |
| 2026-11-22T20:10:20.577002Z | GET | text/html | 404 | 224146 | `9fe9da7a3d08609da3b91e1ce804f00aef3a13f42c3e413ee954d4c83607999e` | gitignored error page |
| 2026-11-22T20:10:20.968715Z | GET | text/html | 404 | 224362 | `d3825ece824b87a63eca615f25a01bde5fed05a5787c35defd679e5db52ae376` | gitignored error page |
| 2026-11-22T20:10:21.315385Z | GET | text/html | 404 | 224422 | `0acebcecd08d4b3d17a2e9e20297cf24e67d47c60649208fd972d4f10e97a4bf` | gitignored error page |
| UNRECORDED | HEAD | text/html | 404 | not stored | not stored | no |

The text/html bodies are titled `Page not found · GitHub · GitHub`. They do not contain the documentation phrase `IBKR API`. They repeat the requested path. They are not candidate document bytes, and their hashes are not candidate SHA-256 values. A HEAD of the landing-page URL observed a verified TLSv1.3 certificate, cipher `TLS_AES_128_GCM_SHA256`, subject `CN=github.com`, SAN DNS `github.com` and `www.github.com`, not after `Jan 27 23:59:59 2027 GMT`. That certificate identifies GitHub. It does not identify IBG LLC as the repository owner. The HEAD clock time was not stored.

The blocker is `FETCH_BLOCKED_SCOPE`. The allowed response does not contain the source file. The page is a GitHub HTML shell. Meta tags name `api.github.com` for browser stats. Those URLs were not opened. No further host was added.

Set-Cookie was present on the GET responses. The cookie values were not stored and were not sent back.

## Pairs

All 29 primaries, `SRC-03B51-001` through `SRC-03B51-029`, have one row in `TRD-ARCH-03B5.3-pair-evaluation.json`. Each `primary_version` is `UNRECORDED`. Each `candidate_sha256` is null. Each `pair_status` is `SECOND_COPY_PENDING`. `verified_pair_count` is 0. `arch_dec_49_satisfied` is false.

The three primaries above record the edit URL and the HTTP 404. The other 26 record candidate URL `NONE`. `SRC-03B51-008` still rejects the predecessor same-URL repeat and the same-origin markdown twin, both SHA-256 `8e3e498387fe0e1ecf61e51f1ff8bebcb1240c35f415971556a71a3764317fdd`. Neither was fetched again.

`NORM-MD-V1` was not applied. There was no second documentation body. Similar text was not promoted to a version.

## Custody

The existing tool was not changed. A second-copy package was not created because no documentation body was obtained. The 404 pages stay in the gitignored directory `research-archive/ibkr-public-docs-github-candidates/`. They are not in the primary custody zip.

The primary package hash remains `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e`. Export, verify, and restore were run offline against that package. A checkout without `research-archive/` still means `ARCHIVED_BYTES_NOT_AVAILABLE`, not a byte-integrity pass. Encryption, custodian, retention, and any copy outside this worktree stay `UNRECORDED`.

## Claims and scenarios

The predecessor corroboration file is unchanged. All 27 claims `IBKR-CLM-01` through `IBKR-CLM-27` stay `EXTERNAL_EVIDENCE_PENDING` and `NOT_EXECUTED`. All 43 scenarios stay `EXTERNAL_EVIDENCE_PENDING` and `NOT_EXECUTED`. None was upgraded. `XC-01`, `XC-08-IBKR`, `XC-02-PRED`, `XC-03-MATRIX`, and the operational remainder of `XC-04` stay OPEN. The 12 named read candidates stay unapproved. `NO_READS_APPROVED`.

## Unchanged protection

Registry stays `SKELETON_NOT_CANONICAL`, `part_b=NO-GO`, `live_trading_authorized=false`, `broker_uniqueness_evidence=EVIDENCE_PENDING`. ADFR stays 78 entries, every `verification` value `NOT_VERIFIED`. The historical protocol still says E0 is STOP. The documentation test checks those hashes. The predecessor registers were not rewritten.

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
| `contracts/verification-plans/TRD-ARCH-03B4-ibkr-verification-protocol.md` | `70eea6d1ab6047c56baed77f5ee42631c7ed4da348a2c4387796334a1335530c` | 8773 |

## Commands

Commands were run locally on this worktree after the documentation edits. Remote CI was not run. No broker test was run. The ignored PostgreSQL test was not run. Exit codes below are filled from that local run.

| Command | Exit code |
| --- | --- |
| `cargo fmt --all -- --check` | 0 |
| `cargo check --workspace --locked` | 0 |
| `cargo test --workspace --locked` | 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 |
| `python -m unittest tools.research.test_archive_custody tools.research.test_e0_doc_scope tools.research.test_independence_rules` | 0 |

`cargo test --workspace --locked` reported 143 passed, 0 failed, and 1 ignored. The ignored test is `trading-persistence` `connectivity::migration_is_explicit_and_readiness_is_read_only`. It did not run. It asks for `TRADING_ALLOW_DATABASE_INTEGRATION_TESTS=1` and `TRADING_TEST_DATABASE_URL`. The Python command reported 21 passed and 0 failed: 8 custody tests, 7 scope tests, and 6 pair-label tests. Those tests do not use a broker. The custody tests use public-domain fixture text. The pair-label tests read the committed JSON and do not open a socket.

## Gates

| Gate | Result | Reason |
| --- | --- | --- |
| A03B53-G01 | PASS | Clean `main` at `8bc8b42a8a8b758951c6d6782f4efc3e3290d028`. Predecessor report present. No reset, stash, or force. |
| A03B53-G02 | PASS | Registry, manifest, ADFR, ARCH-DEC-01 through 62, the protocol, and the predecessor corroboration file match the recorded hashes. |
| A03B53-G03 | PASS | The 2026-11-22 authorization is limited to the named documentation action. E1 through E4 stay STOP. No broker operation. |
| A03B53-G04 | PASS | The independence criteria and `NORM-MD-V1` were written before the first GET. The file hash is unchanged. |
| A03B53-G05 | PASS | The three edit links were checked in the archived pages. Requests stayed on those URLs. No out-of-scope host was contacted. |
| A03B53-G06 | PARTIAL | No version-equivalent independent official pair was proven. The GitHub responses are HTTP 404. `VERIFIED_PAIR` count is 0. |
| A03B53-G07 | PASS | Exactly 29 rows keep the predecessor IDs. No candidate SHA-256 was invented. Version stays `UNRECORDED`. |
| A03B53-G08 | PASS | The primary package hash matches. Absent bodies stay `ARCHIVED_BYTES_NOT_AVAILABLE`. Synthetic custody tests cover the failure cases. |
| A03B53-G09 | PASS | 27 claims and 43 scenarios stay `NOT_EXECUTED` and `EXTERNAL_EVIDENCE_PENDING`. XC findings stay OPEN. |
| A03B53-G10 | PASS | No runtime, schema, OMS, risk, or dispatch change. No broker read. |
| A03B53-G11 | PASS | Local commands are listed above. The ignored database test was not executed. Remote CI was `NOT_RUN`. |
| A03B53-G12 | PASS | This report and the prompt archive are in the single local commit. No push. |

## Files changed

New adjudication, authorization, pair evaluation, retrieval record, and unresolved questions under `contracts/verification-plans/TRD-ARCH-03B5.3-*`. Append-only paragraphs in `contracts/verification-plans/README.md`, `contracts/traceability-index.md`, `contracts/domain/unresolved-decisions.md`, `contracts/domain/glossary.md`, and `docs/architecture/README.md`. Scope and pair-label checks in `tools/research/e0_doc_scope.py`, `tools/research/independence_rules.py`, and their unit tests. Documentation test `crates/trading-domain/tests/ibkr_e0_independence_adjudication.rs` and the JSON allowlist in `crates/trading-domain/tests/registry_skeleton.rs`. The prompt archive and this report. No production `src` change. No `Cargo.toml` change. No registry change. No manifest change. No decision-file change. The custody tool was not changed.

## Still unresolved

1. An independent second official copy of the same version. The three allowed GitHub URLs returned HTTP 404. ARCH-DEC-49 is not satisfied.
2. Whether an upstream Git source, had the bytes been present, would be acquisition independence or only the same publication stream. That question is `INDEPENDENCE_ADJUDICATION_PENDING`.
3. A document or API version tuple. `main` was not treated as one. API, client, OS, and account versions stay `UNRECORDED`.
4. Any named read. E2 stays STOP.
5. An environment class. E1 and E3 stay STOP.
6. Encryption, a named custodian, a retention duration, and any copy outside this worktree. None is claimed.
7. Ratification of any of these sentences. ARCH-DEC-62 requires a later instruction and a later commit.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
