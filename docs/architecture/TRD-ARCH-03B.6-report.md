# TRD-ARCH-03B.6 report

**Date:** 2026-11-27  
**Mode:** draft evidence-assurance model and source-policy review. No trading behavior was added. No broker session was opened. No network retrieval was performed.  
**Live trading:** NOT AUTHORIZED  
**Canonical schemas:** not published  
**Broker connection:** not authorized  
**Read-only broker access:** not authorized  
**External broker tests:** `external_broker_tests_executed=false`  
**External evidence:** `EXTERNAL_EVIDENCE_PENDING`  
**External cases:** `NOT_EXECUTED`  
**Named E0 action this task:** none  
**Stages E1 through E4:** STOP  
**Historical protocol E0 checkpoint:** STOP  
**Reads:** `NO_READS_APPROVED`  
**Environment:** not selected  
**Version tuple:** `UNRECORDED`  
**ARCH-DEC-49:** not satisfied  
**Independence wording:** `INDEPENDENCE_ADJUDICATION_PENDING`  
**IBKRSRCQ-01:** variant C, `USER_SELECTED_FOR_DESIGN_ONLY`  
**EAMQ-01 through EAMQ-12:** `USER_DECISION_PENDING`  
**ARCH-DEC-63:** unused  
**Supersession:** none is decided  
**Economic posting:** not approved  
**Reservation release:** forbidden  
**Economic-finality predicate:** not approved  
**OMS transitions:** none approved  
**Broker dispatch:** not approved  
**Remote CI:** `NOT_RUN`  
**Network requests this task:** 0

`VERDICT: PASS`

`PUSHED: NO`. The commit subject is `TRD-ARCH-03B.6: Design Evidence Assurance Model and Review Source Policy`. The commit SHA is the commit that adds this report. It is named in the Cursor output because this file cannot contain the hash of the commit that introduces it. Branch: `main`. `BASELINE_HEAD`: `3f070deb1616d57f3ae7dec80d20dfffb418b892`. `FINAL_HEAD` is that same Cursor output. The worktree was clean at baseline. The single commit is the only commit of this milestone.

This PASS is the completed design draft. It is not satisfaction of ARCH-DEC-49. No primary has a second independent copy. A green documentation test is not an IBKR verification.

## Baseline

| Item | Value |
| --- | --- |
| Branch | `main` |
| Worktree before edits | clean. `git status --porcelain` printed nothing. |
| BASELINE_HEAD | `3f070deb1616d57f3ae7dec80d20dfffb418b892` |
| HEAD subject | `TRD-ARCH-03B.5.3: Adjudicate Official IBKR Source Independence` |
| Parent | `8bc8b42a8a8b758951c6d6782f4efc3e3290d028` |
| Predecessor report | `docs/architecture/TRD-ARCH-03B.5.3-report.md`, verdict `PARTIAL` |
| Predecessor FINAL_HEAD inside that report | absent. The hash above was read from git. No historical clock time was added. |
| Destructive git | none |
| Relation to `origin/main` at baseline | ahead by the predecessor commit. This task does not push. |

The parent and the subject matched the expected predecessor. No reset and no stash were used.

ARCH-DEC-01 through ARCH-DEC-62 were confirmed by heading and by the protected hashes below. ARCH-DEC-49 through ARCH-DEC-62 were read in full. CR-B01 §1.1, §1.3, and §1.4, and CR-B04 §4.1, §4.2, and §4.5, were read from the local contract. Their traceability status stays `PRESENT / NOT_REVIEWED`. IBKRSRCQ-01 variants A and B are `NOT_ESTABLISHED` in this repository and were not reconstructed.

## What was drafted

The model separates artifact, source pair, claim, and observation. `E = (A, I, V, D, C, B)`. A value on one level is not copied onto another. Policy predicates are `TRUE`, `FALSE`, or `UNKNOWN`. A purpose is `POLICY_SUITABLE_NOT_AUTHORIZATION` only when every required predicate is `TRUE` and no blocking conflict is open. There is no numeric score and no compensation. Suitability is not operational authorization. The fixture keeps operational authorization false, including a hypothetical row whose evidence predicates are all `TRUE`. Stages E1 through E4 stay STOP in that case as well.

Under the binding text of ARCH-DEC-49, unpaired sources remain insufficient for E0 completion and for an E4 citation. Research use is not ratification. Alternatives that would change that gate are written as `REQUIRES_EXPLICIT_SUPERSESSION` and are not selected. No supersession is decided.

## Projection, not an upgrade

All 29 primaries stay `SECOND_COPY_PENDING`. `arch_dec_49_satisfied` stays false. `verified_pair_count` stays 0. Every `document_version` stays `UNRECORDED`, so draft V is `UNKNOWN`. Draft A is `UNKNOWN` because the recorded certificate and HTTP result are a host signal, not authorship established by this draft. The historical acquisition label was not rewritten.

In this worktree the custody zip is present: 736238 bytes, SHA-256 `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e`. The 29 primary body hashes match the acquisition register, so draft I is `HASH_VERIFIED` here only. A matching hash is not truth, origin, or an independent path. A checkout without `research-archive/` remains `ARCHIVED_BYTES_NOT_AVAILABLE` and is not an integrity pass. The package is still local and unencrypted. Custodian, retention, and any copy outside this worktree stay `UNRECORDED`. This task did not encrypt, copy, upload, or delete it.

Draft D is `NONE` for every primary. The same-URL repeat and the same-origin alternate format on `SRC-03B51-008` stay rejected relationships. The three GitHub candidates stay HTTP 404 with no candidate SHA-256. Those 404 responses are not evidence that another host would have supplied the bytes. No further host was requested.

The 13 claims already marked `DOCUMENTED_CLAIM_NOT_EMPIRICALLY_VERIFIED` stay that way. Their draft C is `SINGLE_SOURCE`, which repeats the historical single-copy label. The other 14 stay `HYPOTHESIS` and draft C `UNKNOWN`. All 27 claims and all 43 scenarios stay `NOT_EXECUTED` and `EXTERNAL_EVIDENCE_PENDING`. IBKR-CLM-01, IBKR-CLM-04, and IBKR-CLM-11 stay an unresolved documentation conflict. That conflict is not promoted to a verified contradiction and not cleared.

`XC-01`, `XC-08-IBKR`, `XC-02-PRED`, `XC-03-MATRIX`, and the operational remainder of `XC-04` stay OPEN. ADFR stays 78 entries, every `verification` value `NOT_VERIFIED`. `ADFR-CROSS-005` stays superseded by `ADFR-CR-B10-001`. Registry stays `SKELETON_NOT_CANONICAL`, `part_b=NO-GO`, `live_trading_authorized=false`, `broker_uniqueness_evidence=EVIDENCE_PENDING`.

## Recommendations that were not selected

The approval request recommends, without selecting: EAMQ-01 C, EAMQ-02 C, EAMQ-03 C, EAMQ-04 C, EAMQ-05 C, EAMQ-06 A, EAMQ-07 C, EAMQ-08 A, EAMQ-09 C, EAMQ-10 C, EAMQ-11 C, and EAMQ-12 C. IBKRSRCQ-01 variant C was already chosen by the user as the elaboration direction. This report does not add a further choice. No ARCH-DEC was assigned.

## Commands

Commands were run locally on this worktree after the documentation edits. `cargo fmt --all` was run first so the required format check would see formatted Rust. Remote CI was not run. No broker test was run. The ignored PostgreSQL test was not run. Dependencies were already present. No package was installed and no network fetch was requested. Exit codes below are from that local run.

| Command | Exit code |
| --- | --- |
| `cargo fmt --all -- --check` | 0 |
| `cargo check --workspace --locked --offline` | 0 |
| `cargo test --workspace --locked --offline` | 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 |
| `python -m unittest tools.research.test_archive_custody tools.research.test_e0_doc_scope tools.research.test_independence_rules` | 0 |

`cargo test --workspace --locked --offline` reported 145 passed, 0 failed, and 1 ignored. The two new documentation tests are included in the 145. The ignored test is `trading-persistence` `connectivity::migration_is_explicit_and_readiness_is_read_only`. It did not run. It asks for `TRADING_ALLOW_DATABASE_INTEGRATION_TESTS=1` and `TRADING_TEST_DATABASE_URL`. The Python command reported 21 passed and 0 failed. During that run the interpreter printed a `UserWarning` from `zipfile` about a duplicate member name in a synthetic fixture. The warning did not fail the suite. Those tests do not use a broker.

The documentation test reads local files and evaluates in-memory fixtures. It does not open a socket. That fact does not prove that the machine made no other network connection. This task itself issued no HTTP, DNS, broker, or remote-CI request.

## Gates

| Gate | Result | Reason |
| --- | --- | --- |
| A03B6-G01 | PASS | Clean `main` at `3f070deb1616d57f3ae7dec80d20dfffb418b892`. Parent and subject match the predecessor. Sources listed below were hashed. No reset, stash, or force. |
| A03B6-G02 | PASS | Registry, manifest, ADFR, ARCH-DEC-01 through 62, the protocol, and the predecessor registers match the recorded hashes. |
| A03B6-G03 | PASS | Network requests this task: 0. E1 through E4 stay STOP. No runtime `src` change, no schema, no migration, no stage release. |
| A03B6-G04 | PASS | Levels, scope, and the states of A, I, V, D, C, and B are written in the model. They are not ratified. |
| A03B6-G05 | PASS | Required `UNKNOWN` and blocking conflicts are `NOT_SUITABLE`. Operational authorization stays false when evidence predicates are true. |
| A03B6-G06 | PASS | ARCH-DEC-49 stays binding. Superseding alternatives are named and not decided. |
| A03B6-G07 | PASS | EAMQ-01 through EAMQ-12 are pending, each with alternatives A, B, and C and a recommendation that is not a selection. |
| A03B6-G08 | PASS | 29 primaries, 27 claims, and 43 scenarios are projected from the local registers. Execution status is not upgraded. |
| A03B6-G09 | PASS | This worktree's hash match is separated from a missing archive, from version `UNKNOWN`, from D = `NONE`, and from unexecuted scenarios. |
| A03B6-G10 | PASS | The negative fixtures and the protected-hash checks passed. |
| A03B6-G11 | PASS | Counts, the ignored database test, the Python warning, and the absence of a network proof are recorded here. Remote CI was `NOT_RUN`. |
| A03B6-G12 | PASS | This report and the prompt archive are in the single local commit. No push. |

## Source hashes

These are the local files read for the draft. The same rows are in `consulted_sources` of the draft traceability file. The documentation test recomputed them.

| Path | SHA-256 | Bytes |
| --- | --- | --- |
| `docs/architecture/TRD-ARCH-03B.5-report.md` | `e8765e7fa9ecf715aa92bc15390ea22f54a521e532fe398835017af5efbccca6` | 12472 |
| `docs/architecture/TRD-ARCH-03B.5.1-report.md` | `3d681897d8ade9561562bdaa48c5059b99de6eefd998c6816aeb60c5fccce3b6` | 15647 |
| `docs/architecture/TRD-ARCH-03B.5.2-report.md` | `bf36fbd46005dc010a7cd9481a572476fe5973328db74c7faa48ab662f84ade1` | 17252 |
| `docs/architecture/TRD-ARCH-03B.5.3-report.md` | `9f9919c9b7188e5a44bb4c99b3c47509722ee31d25b56a461f1d60e3f80b6c57` | 15921 |
| `contracts/decisions/ARCH-DEC-01-bis-03-2026-11-15.md` | `9f946806667a3700cb45d5033e509355aeefc60d2216262647f2dbbae034e30a` | 9761 |
| `contracts/decisions/ARCH-DEC-04-bis-08-2026-11-15.md` | `af2cd4b5c35912fe97d3a8ea36c459259aabf0a7b7d54657fdb7b7bce6149ddc` | 13679 |
| `contracts/decisions/ARCH-DEC-09-bis-20-2026-11-15.md` | `ddaffca4b9d1d69c430a3241db14460e49adf1e8d54a33ac9f0f07b5b957a7a2` | 24820 |
| `contracts/decisions/ARCH-DEC-21-bis-34-2026-11-15.md` | `a3afc65a0e1a965ac85a9015acc60da858be0ee57ffe104098f2cf56407e5b07` | 31894 |
| `contracts/decisions/ARCH-DEC-35-bis-48-2026-11-15.md` | `5c16bc15b2a67fac16f476437d998de834ce823972f40f584647bf607e26b4f5` | 48595 |
| `contracts/decisions/ARCH-DEC-49-bis-62-2026-11-15.md` | `5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648` | 51486 |
| `contracts/sources/P0-Resolution-Contracts-CR-B01-bis-CR-B04-v1.0.md` | `5e55ea07ada2df9ff31a132e9cb42d769488bdb4c4cc7c22c143fe7bbea9a2bc` | 25957 |
| `contracts/verification-plans/TRD-ARCH-03B4-ibkr-verification-protocol.md` | `70eea6d1ab6047c56baed77f5ee42631c7ed4da348a2c4387796334a1335530c` | 8773 |
| `contracts/registry/registry.json` | `7abed2af5363726403175c6524bd7a4d05d36b8735ad48442fc26941f8d98197` | 44332 |
| `contracts/source-manifest.json` | `82b205d27172ad234d46cfa2a59f0f4785128dd7a6282dea1aab32b412fc2808` | 17945 |
| `contracts/sources/ADFR-Consolidated-v1.0.json` | `272a6dabdb411701a25dd708577dbb498c7a7cd2754d83c612e85454a178a1d5` | 29880 |
| `contracts/sources/ADFR-Consolidated-v1.0.csv` | `b5577302650e3d497465b93063d149313ec1197a38ddad3a9e7a6f223757ec32` | 13138 |
| `contracts/verification-plans/TRD-ARCH-03B5.1-acquisition-register.json` | `93453bb5db9b7436b2acb4b8786d81e3c56b5ab534cbe891d69a0185e03f1cce` | 56071 |
| `contracts/verification-plans/TRD-ARCH-03B5.1-research-register.json` | `593edb3b91b906c57e07f25f3ec4e8e6d85abb2dde36ee159c3946563aaab391` | 73636 |
| `contracts/verification-plans/TRD-ARCH-03B5.2-claim-scenario-corroboration.json` | `77e895cf01d958eb62b5490a6ce95513622be84fa01e4a7ef09a71587a7ef765` | 47701 |
| `contracts/verification-plans/TRD-ARCH-03B5.3-independence-adjudication.md` | `802d5a38b7ab3d1689d006014221bd0f260550e5e91df8313b43b16a9f210fe7` | 13581 |
| `contracts/verification-plans/TRD-ARCH-03B5.3-pair-evaluation.json` | `187ca4b2efd9adbe79d72006f746f54a464c4a3d37fb64933c0279ff640d7c75` | 40367 |

The remaining consulted paths, including the inventory, the scenario matrix, the source index, the custody note, and the 03B.5.3 retrieval files, are hashed in the draft traceability file. They were not edited.

## Files changed

New model, policy matrix, conflict review, approval requests, and draft traceability under `contracts/verification-plans/TRD-ARCH-03B6-*`. Append-only paragraphs in `contracts/verification-plans/README.md`, `contracts/traceability-index.md`, `contracts/domain/unresolved-decisions.md`, `contracts/domain/glossary.md`, and `docs/architecture/README.md`. Documentation test `crates/trading-domain/tests/ibkr_evidence_assurance_model.rs` and one allowlist line in `crates/trading-domain/tests/registry_skeleton.rs`. The allowlist line is required because that test rejects unexpected JSON under `contracts/`. The prompt archive and this report. No production `src` change. No `Cargo.toml` change. No registry change. No manifest change. No decision-file change. No historical register change. The custody tool was not changed.

## Still unresolved

1. An independent second official copy of the same version. ARCH-DEC-49 is not satisfied. E0 is not complete for the 29 primaries, and an E4 citation of them is not available.
2. Whether a separate retrieval of an upstream file would be acquisition independence. That question stays `INDEPENDENCE_ADJUDICATION_PENDING`.
3. A document or runtime version tuple. Every current document version stays `UNRECORDED`.
4. EAMQ-01 through EAMQ-12. The recommendations are not decisions.
5. Encryption, a named custodian, a retention duration, and any copy outside this worktree.
6. Any named read. E2 stays STOP. E1 and E3 stay STOP. No environment class is selected.
7. Ratification of this draft. ARCH-DEC-62 requires a later instruction and a later commit. `ARCH-DEC-63` stays unused.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
