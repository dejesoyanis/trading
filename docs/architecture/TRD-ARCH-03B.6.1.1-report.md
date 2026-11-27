# TRD-ARCH-03B.6.1.1 report

**Execution date (UTC):** preflight clock 2026-11-27T14:25:31Z. The classification rubric was written at 2026-11-27T14:35:44Z. The revised drafts use evaluation time 2026-11-27T14:38:30Z. None of these clocks is a retrieval timestamp.
**Mode:** draft correction and classification review. No trading behavior was added. No broker session was opened. No network retrieval was performed.
**Live trading:** NOT AUTHORIZED
**Canonical schemas:** not published
**Broker connection:** not authorized
**Read-only broker access:** not authorized
**External broker tests:** `external_broker_tests_executed=false`
**External evidence:** `EXTERNAL_EVIDENCE_PENDING`
**External cases:** `NOT_EXECUTED`
**Stages E0 through E4:** STOP
**Reads:** `NO_READS_APPROVED`
**ARCH-DEC-49:** binding and not satisfied. `arch_dec_49_satisfied` stays false.
**ARCH-DEC-50, ARCH-DEC-59, ARCH-DEC-60, ARCH-DEC-61, ARCH-DEC-62:** effective. ARCH-DEC-60 is not superseded.
**Proposed identifiers 63 through 74:** prose reservations only. Not allocated.
**ARCH-DEC-63:** unused
**Supersession:** none is effective. The revised text proposes to supersede the 03B.6.1 drafts only. Those drafts stay byte-identical.
**Status of the new text:** `DRAFT_NOT_RATIFIED` / `NON_RUNTIME_NON_WIRE`
**Effective class:** `UNCLASSIFIED`
**Inventory:** not frozen
**Remote CI:** `NOT_RUN`
**Network requests this task:** 0. That count is the requests this task issued. It is not a proof that the machine made no other connection.

`VERDICT: PASS`

This PASS is the completed design review. It is not ratification, not satisfaction of ARCH-DEC-49, not evidence promotion, and not an E0 or E4 pass.

`PUSHED: NO`. The commit subject is `TRD-ARCH-03B.6.1.1: Review Evidence Policy Consistency and Classification`. The commit SHA is the commit that adds this report. It is named in the terminal output because this file cannot contain the hash of the commit that introduces it. Branch: `main`. `BASELINE_HEAD`: `0aa8eb504409f8f28014f4bfb1400f438aab8819`.

## Baseline

| Item | Value |
| --- | --- |
| Branch | `main` |
| Tracked worktree before edits | clean at the expected HEAD |
| Untracked file present before edits | `TRD-ARCH-03B6.1-decision-contracts.zip`, 42601 bytes, SHA-256 `5940de414d529c488b343326ec0b485e2c75a520103930d6301fa5c1271c2310`. Not repaired, not read as a source of truth, not committed. |
| BASELINE_HEAD | `0aa8eb504409f8f28014f4bfb1400f438aab8819` |
| HEAD subject | `TRD-ARCH-03B.6.1: Finalize Evidence Assurance Decision Contracts` |
| Parent | `5dee00d21717fe7e6d1269d8f370c50b3b95c0a4` |
| Parent subject | `TRD-ARCH-03B.6: Design Evidence Assurance Model and Review Source Policy` |
| Parent's parent | `3f070deb1616d57f3ae7dec80d20dfffb418b892` |
| Upstream | `origin/main`, local `main` was ahead by 1 at preflight. No fetch and no push. |
| Destructive git | none |

The seven required draft hashes matched the repository bytes. All 21 predecessor consulted sources matched the hashes and byte lengths in `TRD-ARCH-03B6.1-conflict-traceability.json`, including registry `7abed2af5363726403175c6524bd7a4d05d36b8735ad48442fc26941f8d98197`, manifest `82b205d27172ad234d46cfa2a59f0f4785128dd7a6282dea1aab32b412fc2808`, ADFR JSON `272a6dabdb411701a25dd708577dbb498c7a7cd2754d83c612e85454a178a1d5`, ADFR CSV `b5577302650e3d497465b93063d149313ec1197a38ddad3a9e7a6f223757ec32`, decisions 49–62 `5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648`, and protocol `70eea6d1ab6047c56baed77f5ee42631c7ed4da348a2c4387796334a1335530c`. The custody zip was present: `research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip`, 736238 bytes, SHA-256 `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e`. It was not encrypted, copied, uploaded, deleted, or reconstructed. Custodian, retention, keys, and storage location stay `UNRECORDED`.

| Path | Bytes | SHA-256 | Commit | Section |
| --- | --- | --- | --- | --- |
| `contracts/verification-plans/TRD-ARCH-03B6.1-ratification-review.md` | 10365 | `4a47e414cc1a202649bd84997aab3ed50809be3e2786f97991930eeab83a64e9` | `0aa8eb504409f8f28014f4bfb1400f438aab8819` | full file |
| `contracts/verification-plans/TRD-ARCH-03B6.1-decision-contracts.md` | 38293 | `5594a0d698461bec801140d0e4ab69ab1141ae21dda92b2f68d7ef1adc9af6a7` | `0aa8eb504409f8f28014f4bfb1400f438aab8819` | full file |
| `contracts/verification-plans/TRD-ARCH-03B6.1-purpose-policy-matrix.md` | 14230 | `36eeb02ec69d75b086d43198f071bb3f787cd0c881652e787aa0a056a4324049` | `0aa8eb504409f8f28014f4bfb1400f438aab8819` | full file |
| `contracts/verification-plans/TRD-ARCH-03B6.1-claim-requirement-matrix.json` | 50075 | `a57acf1590c7fdde770240c0943f1c6266cd9ffa440515773427853b9b644d04` | `0aa8eb504409f8f28014f4bfb1400f438aab8819` | full file |
| `contracts/verification-plans/TRD-ARCH-03B6.1-supersession-draft.md` | 9603 | `505a2ffcb9e801c1916a1969136ec0492f7a9299bf6e0d6bbfdcb5f12c683ecc` | `0aa8eb504409f8f28014f4bfb1400f438aab8819` | full file |
| `contracts/verification-plans/TRD-ARCH-03B6.1-conflict-traceability.json` | 73398 | `531c10e49fbb3bd3635fb34a037a7512037b6290ff339a894d38380c03b160ef` | `0aa8eb504409f8f28014f4bfb1400f438aab8819` | full file |
| `docs/architecture/TRD-ARCH-03B.6.1-report.md` | 11541 | `d670e3b43a94d46f9554e3062017ad06dae0bb9035e07ab9023299e7640cf435` | `0aa8eb504409f8f28014f4bfb1400f438aab8819` | full file |

Historical state was copied, not reassessed: 29 primaries, 29 `SECOND_COPY_PENDING`, 0 verified pairs, 27 claims, 43 scenarios `NOT_EXECUTED` / `EXTERNAL_EVIDENCE_PENDING`, 13 documented claims as a subset of 23 with obtained links, 78 ADFR `NOT_VERIFIED`, 12 manifest sources, `SKELETON_NOT_CANONICAL`, `part_b=NO-GO`, `live_trading_authorized=false`, `broker_uniqueness_evidence=EVIDENCE_PENDING`. Open XC findings stay OPEN.

## What was drafted

FQ-01B separates authorship, content lineage, publication path, and actual acquisition path. Same author or a common upstream does not by itself make D `DEPENDENT_PATH` or `INDEPENDENT_PATH`. A known relevant dependency does. Unknown dependency or an unknown path is `UNKNOWN`. `NONE` means no second acquisition. A rejected edge is not a D state. No actual pair is promoted.

FQ-02B replaces `scope_current` with `documentary_scope_current`, `runtime_scope_current`, and `proposed_scope_defined`. `PINNED` is per scope. A hash is not a publication version. E0 does not need a runtime tuple. A tuple change still requires a new package under ARCH-DEC-60. Revalidation stays event-based. There is no calendar cadence.

FQ-03B splits empirical support into package presence, package qualification, and whether the result supports the exact positive assertion. A negative-result citation does not promote the contradicted claim. A synthetic package is not external evidence.

FQ-04B lets labeled conflict research discuss an unresolved conflict without asserting it. Assertive purposes still require `conflict_status_clear`. `UNKNOWN` denies. A second copy does not clear a dispute.

FQ-05B requires both bodies to be qualified, proved version equivalence, a distinct acquisition, and a qualified path. Either bad body denies. An equal hash is not equivalence. A different hash is not equivalence.

FQ-06B quotes ARCH-DEC-49, ARCH-DEC-52, ARCH-DEC-53, and ARCH-DEC-60. The explicit second-copy sentence is the E4 sentence. The E0-completion reading is the historical 03B.6 interpretation, kept distinct. ALT-52-A, ALT-52-B, ALT-53-A, and ALT-53-B are unselected. No environment is selected. No operation is named.

FQ-07B hashed the rubric `c5801ac7fd7a9775d31c951ee882b63b69415ed7f340e344abf2b98fd71d2e54` (7568 bytes) before assigning rows. Availability was not an input. All 41 rows stay `UNCLASSIFIED` until approval. The seven disputes are retained. On E0, R is `SECOND_COPY_REQUIRED` for all 41. That is 35 unchanged and 6 moved from the old `SINGLE_OFFICIAL_ALLOWED` proposal, with the alternative recorded and not adopted. The second-copy count is not reduced. E0 C is `SINGLE_SOURCE_ALLOWED` for all 41. E0 B is `NOT_REQUIRED` for all 41. E0 K is `ADJUDICATION_REQUIRED` 19, `UNCLASSIFIED` 16, and `NO_BLOCKING_CONFLICT` 6.

FQ-08B keeps T-01 through T-14. Trade busts, unknown-send recovery, permissions, and broker-versus-economic-finality are `PARTIALLY_COVERED`. Read side effects and errors or rate limits are `GAP`. Candidates T-15 through T-19 and SR-T08-01 are not adopted. The inventory is not frozen. The gaps block E0.

The 13 documented claims remain a subset of the 23 obtained-link claims. IBKR-CLM-09, IBKR-CLM-21, IBKR-CLM-22, and IBKR-CLM-25 still have no obtained link. That statement is the predecessor count, not a new evidence assessment.

## Commands

Commands were run locally after the documentation edits. `cargo fmt --all` was run so the format check would pass. Remote CI was not run. The ignored PostgreSQL test was not run. Dependencies were already present. No package was installed and no network fetch was requested.

| Command | Exit code |
| --- | --- |
| `cargo fmt --all -- --check` | 0 |
| `cargo check --workspace --all-targets --offline` | 0 |
| `cargo test --workspace --offline` | 0 |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | 0 |
| `python -m unittest tools.research.test_archive_custody tools.research.test_e0_doc_scope tools.research.test_independence_rules tools.research.test_decision_contract_draft tools.research.test_evidence_policy_consistency` | 0 |

`cargo test --workspace --offline` reported 149 passed, 0 failed, and 1 ignored. The two new documentation tests are included in the 149. The ignored test is `trading-persistence` `connectivity::migration_is_explicit_and_readiness_is_read_only`. It did not run. The Python command reported 32 passed and 0 failed: 23 from the four predecessor modules and 9 from the new consistency module. During that run the interpreter printed a `UserWarning` from `zipfile` about a duplicate member name in a synthetic fixture. The warning did not fail the suite. Those tests do not use a broker.

The documentation tests read local files and evaluate in-memory fixtures labeled synthetic. They do not open a socket. That fact does not prove that the machine made no other network connection. This task itself issued no HTTP, DNS, broker, or remote-CI request.

## Gates

| Gate | Result | Reason |
| --- | --- | --- |
| A03B611-G01 | PASS | Expected HEAD, parent, and parent's parent. Seven required hashes and the protected hashes matched. One untracked user zip was present and was not repaired or committed. |
| A03B611-G02 | PASS | Registry, manifest, ADFR, decisions 49–62, the protocol, the predecessor drafts, and the custody zip match the recorded hashes. Status fields were copied, not promoted. |
| A03B611-G03 | PASS | Network requests this task: 0. No production `src`, manifest, or lockfile change. E0 through E4 stay STOP. |
| A03B611-G04 | PASS | F01 and F02 are written through the revised contracts, matrix, and fixtures. |
| A03B611-G05 | PASS | F03 and F04 predicates are stated and covered by synthetic positive and negative cases. |
| A03B611-G06 | PASS | Both-copy qualification is stated and tested. ARCH-DEC-49, 52, 53, and 60 are quoted. The replacement is not effective. `arch_dec_49_satisfied` stays false. |
| A03B611-G07 | PASS | Rubric hash `c5801ac7fd7a9775d31c951ee882b63b69415ed7f340e344abf2b98fd71d2e54` predates the 41 row assignments. Seven disputes are explicit. Effective class is `UNCLASSIFIED`. |
| A03B611-G08 | PASS | Six gap candidates are classified. Two are `GAP`. Proposed topics are not adopted. The inventory is not frozen. |
| A03B611-G09 | PASS | Revised thresholds, twelve contracts, four refinements, eight fixes, traceability, and approval questions are written. Blockers are listed and not waived. |
| A03B611-G10 | PASS | Rust and Python checks read the revised tables. Synthetic positives do not authorize E0, E4, or an operation. |
| A03B611-G11 | PASS | 149 passed, 1 ignored, 32 Python passed, the zipfile warning, and the absence of a network-isolation proof are recorded. Remote CI was `NOT_RUN`. |
| A03B611-G12 | PENDING_COMMIT | This report is the precommit record. The single local commit and the clean tracked status are verified in the terminal after the commit. No push. |

## Files changed

New drafts under `contracts/verification-plans/TRD-ARCH-03B6.1.1-*`. The prompt archive `docs/cursor-prompts/trading/TRD-ARCH-03B6.1.1-Evidence-Policy-Consistency-Classification-Review.md`. This report. Documentation test `crates/trading-domain/tests/ibkr_evidence_policy_consistency.rs`, Python check `tools/research/test_evidence_policy_consistency.py`, and two allowlist lines in `crates/trading-domain/tests/registry_skeleton.rs`. Append-only paragraphs in `contracts/verification-plans/README.md`, `contracts/traceability-index.md`, `contracts/domain/unresolved-decisions.md`, `contracts/domain/glossary.md`, and `docs/architecture/README.md`. No production `src` change. No registry change. No manifest change. No decision-file change. No historical register change.

## Still unresolved

1. Approval of the twelve revised contracts, the four refinements, the eight fixes, the rubric, and every proposed dimension. Until that approval the effective class is `UNCLASSIFIED`.
2. The seven disputed rows: IBKR-CLM-01, IBKR-CLM-04, IBKR-CLM-11, T-04, T-05, T-07, and T-09. A second copy does not clear them.
3. Whether the six former `SINGLE_OFFICIAL_ALLOWED` rows stay at the new R proposal `SECOND_COPY_REQUIRED` or take the recorded alternative.
4. Whether IBKR-CLM-13 joins the disputed set. K is `ADJUDICATION_REQUIRED` and the approval state was left `PENDING_USER_APPROVAL`.
5. Whether T-01, T-02, T-03, and T-11 may be `NOT_APPLICABLE` for a behavioral citation. That mark is not approved.
6. Inventory freeze. T-15 through T-19 and SR-T08-01 are not adopted. Read side effects and errors or rate limits are `GAP` and block E0.
7. ALT-52-A versus ALT-52-B, and ALT-53-A versus ALT-53-B. No environment is selected. No read is approved.
8. A purely empirical IBKR citation remains denied. `BINDING_OFFICIAL_TEXT_NOT_WAIVED` is an approval blocker, not an exemption.
9. Custodian, retention duration, keys, and storage location. The custody zip stays local and unencrypted.
10. Ratification of this draft. ARCH-DEC-62 requires a later instruction and a later commit. `ARCH-DEC-63` stays unused. This review does not start 03B.6.2.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
