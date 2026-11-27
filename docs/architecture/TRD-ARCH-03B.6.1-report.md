# TRD-ARCH-03B.6.1 report

**Execution date (UTC):** 2026-11-27T13:55:27Z, read from the local clock at preflight. Tests below finished on the same UTC date, before 2026-11-27T14:16:36Z. Neither clock is a retrieval timestamp.  
**Mode:** draft decision contracts and offline documentation tests. No trading behavior was added. No broker session was opened. No network retrieval was performed.  
**Live trading:** NOT AUTHORIZED  
**Canonical schemas:** not published  
**Broker connection:** not authorized  
**Read-only broker access:** not authorized  
**External broker tests:** `external_broker_tests_executed=false`  
**External evidence:** `EXTERNAL_EVIDENCE_PENDING`  
**External cases:** `NOT_EXECUTED`  
**Stages E0 through E4:** STOP  
**Reads:** `NO_READS_APPROVED`  
**ARCH-DEC-49:** binding and not satisfied  
**ARCH-DEC-50, ARCH-DEC-59, ARCH-DEC-60, ARCH-DEC-61, ARCH-DEC-62:** effective. ARCH-DEC-60 is not superseded.  
**Proposed identifiers 63 through 74:** prose reservations only. Not allocated.  
**ARCH-DEC-63:** unused  
**Supersession:** none is effective  
**Status of the new text:** `DRAFT_NOT_RATIFIED` / `NON_RUNTIME_NON_WIRE`  
**Remote CI:** `NOT_RUN`  
**Network requests this task:** 0

`VERDICT: PASS`

This PASS is the completed design draft. It is not ratification, not satisfaction of ARCH-DEC-49, and not an E0 or E4 pass. Effective redundancy class until a later user approval is `UNCLASSIFIED`.

`PUSHED: NO`. The commit subject is `TRD-ARCH-03B.6.1: Finalize Evidence Assurance Decision Contracts`. The commit SHA is the commit that adds this report. It is named in the Cursor output because this file cannot contain the hash of the commit that introduces it. Branch: `main`. `BASELINE_HEAD`: `5dee00d21717fe7e6d1269d8f370c50b3b95c0a4`.

## Baseline

| Item | Value |
| --- | --- |
| Branch | `main` |
| Worktree before edits | clean. `git status --porcelain` printed nothing. |
| BASELINE_HEAD | `5dee00d21717fe7e6d1269d8f370c50b3b95c0a4` |
| HEAD subject | `TRD-ARCH-03B.6: Design Evidence Assurance Model and Review Source Policy` |
| Parent | `3f070deb1616d57f3ae7dec80d20dfffb418b892` |
| Parent subject | `TRD-ARCH-03B.5.3: Adjudicate Official IBKR Source Independence` |
| Predecessor report | `docs/architecture/TRD-ARCH-03B.6-report.md` |
| Destructive git | none |

The parent is the single 03B.5.3 commit. No reset, stash, or force was used. The 03B.6 report SHA-256 is `3925ea3a8c823dc1380d1a84ce7e37a03164b518512b0e1e18314e77a065f3f7`, 14959 bytes. That hash was computed locally. It was not supplied in the instruction.

Protected hashes matched the 03B.6 report, including registry `7abed2af5363726403175c6524bd7a4d05d36b8735ad48442fc26941f8d98197`, manifest `82b205d27172ad234d46cfa2a59f0f4785128dd7a6282dea1aab32b412fc2808`, ADFR JSON `272a6dabdb411701a25dd708577dbb498c7a7cd2754d83c612e85454a178a1d5`, ADFR CSV `b5577302650e3d497465b93063d149313ec1197a38ddad3a9e7a6f223757ec32`, and decisions 49–62 `5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648`. The other predecessor hashes in that report's source table matched as well. Input path, commit `5dee00d21717fe7e6d1269d8f370c50b3b95c0a4`, section, and SHA-256 are in `consulted_sources` of the new traceability file.

The custody zip was present: `research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip`, 736238 bytes, SHA-256 `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e`. It was not encrypted, copied, uploaded, or deleted. It remains local and without a remote backup. Custodian and retention stay `UNRECORDED`.

## What was drafted

EAMQ-01 through EAMQ-12 variant C, and EAM-REF-01 through EAM-REF-04, are written as contracts. The selection finalizes the draft text. It does not ratify it. Where the 03B.6 recommendation was A (EAMQ-06 and EAMQ-08), the selected letter is C, and the refinements narrow C so that ARCH-DEC-49 is not replaced now and ARCH-DEC-60 is not superseded.

The contract vocabulary is mapped onto the 03B.6 model without editing that file. `MISMATCH` on bytes is `HASH_MISMATCH`. Predecessor V `CONFLICTING` is V `MISMATCH`. C `UNKNOWN` is `UNASSESSED`. `PARTIALLY_BOUND` and `DEPENDENT_PATH` are new. Predecessor D `REJECTED` stays an edge outcome and is not renamed. Same-author multiplicity does not become `CORROBORATED`.

E0 documentary readiness does not require an empirical run or a runtime tuple. E0 completion adds a separate later acceptance, so the evidence evaluator does not approve itself. E4 documentary citation may state what a source says and may not state broker behavior. A runtime citation still needs the full ARCH-DEC-50 tuple and an empirical package. Neither citation authorizes E4 execution. Conflict status must be explicit `CLEAR`. `UNCLASSIFIED` denies. No current row passes.

The predecessor confirms both counts: 13 claims are `DOCUMENTED_CLAIM_NOT_EMPIRICALLY_VERIFIED`, and 23 claims have `OFFICIAL_DOCUMENTATION_OBTAINED` links. The 13 are a subset of the 23. IBKR-CLM-09, IBKR-CLM-21, IBKR-CLM-22, and IBKR-CLM-25 have no obtained link. Proposed classes cover all 27 claims and the 14 historical research topics T-01 through T-14. Those topics are not an approved frozen inventory. Seven rows are `PENDING_DISPUTED` because a second copy cannot clear the recorded conflict. Effective class for every row is `UNCLASSIFIED`.

Counts stayed 29 primaries, 29 pair rows, 0 verified pairs, 27 claims, 43 scenarios, 78 ADFR rows, and 12 manifest sources. Pair status stays `SECOND_COPY_PENDING`. Claims and scenarios stay `NOT_EXECUTED` and `EXTERNAL_EVIDENCE_PENDING`. ADFR verification stays `NOT_VERIFIED`. `ADFR-CROSS-005` stays superseded by `ADFR-CR-B10-001`. Registry stays `SKELETON_NOT_CANONICAL`, `part_b=NO-GO`, `live_trading_authorized=false`, `broker_uniqueness_evidence=EVIDENCE_PENDING`. `XC-01`, `XC-08-IBKR`, `XC-02-PRED`, `XC-03-MATRIX`, and the operational remainder of `XC-04` stay OPEN.

## Commands

Commands were run locally after the documentation edits. `cargo fmt --all` was run first so the format check would see formatted Rust. Remote CI was not run. The ignored PostgreSQL test was not run. Dependencies were already present. No package was installed and no network fetch was requested.

| Command | Exit code |
| --- | --- |
| `cargo fmt --all -- --check` | 0 |
| `cargo check --workspace --locked --offline` | 0 |
| `cargo test --workspace --locked --offline` | 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 |
| `python -m unittest tools.research.test_archive_custody tools.research.test_e0_doc_scope tools.research.test_independence_rules tools.research.test_decision_contract_draft` | 0 |

`cargo test --workspace --locked --offline` reported 147 passed, 0 failed, and 1 ignored. The two new documentation tests are included in the 147. The ignored test is `trading-persistence` `connectivity::migration_is_explicit_and_readiness_is_read_only`. It did not run. It asks for `TRADING_ALLOW_DATABASE_INTEGRATION_TESTS=1` and `TRADING_TEST_DATABASE_URL`. The Python command reported 23 passed and 0 failed: 21 from the three predecessor modules and 2 from the new draft check. During that run the interpreter printed a `UserWarning` from `zipfile` about a duplicate member name in a synthetic fixture. The warning did not fail the suite. Those tests do not use a broker.

The documentation tests read local files and evaluate in-memory fixtures labeled synthetic. They do not open a socket. That fact does not prove that the machine made no other network connection. This task itself issued no HTTP, DNS, broker, or remote-CI request.

## Gates

| Gate | Result | Reason |
| --- | --- | --- |
| A03B61-G01 | PASS | Clean `main` at `5dee00d21717fe7e6d1269d8f370c50b3b95c0a4`. Parent and subject are the 03B.6 commit descended from 03B.5.3. Hashes were recomputed. |
| A03B61-G02 | PASS | Registry, manifest, ADFR, decisions 49–62, the protocol, the registers, and the custody zip match the recorded hashes. Historical files were not edited. |
| A03B61-G03 | PASS | Network requests this task: 0. E0 through E4 stay STOP. No runtime `src` change, no schema, no migration, no stage release. |
| A03B61-G04 | PASS | Twelve draft contracts and four refinements are written. Selected variant and newly proposed detail are distinguished. They are not ratified. |
| A03B61-G05 | PASS | E0 readiness, E0 completion, and E4 citation predicates are stated. Acceptance is separate from readiness. Authorization is not an evaluator output. |
| A03B61-G06 | PASS | The ARCH-DEC-49 clauses are quoted and mapped. The replacement is not effective. ARCH-DEC-52 and ARCH-DEC-53 are listed as later conflicts. ARCH-DEC-60 stays in force. |
| A03B61-G07 | PASS | All 27 claims and all 14 inventory topics have a proposed class and a rationale. Approval is pending. Seven rows are `PENDING_DISPUTED`. Effective class is `UNCLASSIFIED`. |
| A03B61-G08 | PASS | 29, 29, 27, 43, 78, and 12 are projected with unchanged statuses. 13 documented claims and 23 obtained-link claims are both confirmed. |
| A03B61-G09 | PASS | Custody, governance, version levels, and revalidation boundaries are written. No storage action and no scheduled job. |
| A03B61-G10 | PASS | Synthetic positive and negative fixtures cover the required cases, including documentary readiness without a run, a documentary citation that cannot assert behavior, and a tuple change that a purpose label cannot waive. |
| A03B61-G11 | PASS | Counts, the ignored database test, the Python warning, and the absence of a network proof are recorded here. Remote CI was `NOT_RUN`. |
| A03B61-G12 | PASS | This report and the prompt archive are in the single local commit. No push. |

## Files changed

New drafts under `contracts/verification-plans/TRD-ARCH-03B6.1-*`. The prompt archive `docs/cursor-prompts/trading/TRD-ARCH-03B6.1-Decision-Contract-Finalization.md`. This report. Documentation test `crates/trading-domain/tests/ibkr_decision_contract_fixtures.rs`, Python check `tools/research/test_decision_contract_draft.py`, and two allowlist lines in `crates/trading-domain/tests/registry_skeleton.rs`. Append-only paragraphs in `contracts/verification-plans/README.md`, `contracts/traceability-index.md`, `contracts/domain/unresolved-decisions.md`, `contracts/domain/glossary.md`, and `docs/architecture/README.md`. No production `src` change. No registry change. No manifest change. No decision-file change. No historical register change.

## Still unresolved

1. User approval of the twelve contracts, the four refinements, the vocabulary mapping, and every proposed class. Until that approval the effective class is `UNCLASSIFIED` and E0 and E4 stay unsuitable.
2. The seven `PENDING_DISPUTED` rows: IBKR-CLM-01, IBKR-CLM-04, IBKR-CLM-11, T-04, T-05, T-07, and T-09. A second copy cannot clear those conflicts.
3. Whether T-01 through T-14 are the whole documentation inventory. The protocol capture prerequisites were not reclassified.
4. ARCH-DEC-52 and ARCH-DEC-53 still cite obtained text under ARCH-DEC-49. A later supersession would have to answer them. It does not exist.
5. Custodian, retention duration, keys, and storage location. The zip stays local and unencrypted.
6. An independent second copy and a pinned version tuple. ARCH-DEC-49 remains unsatisfied. Every current document version stays `UNRECORDED`.
7. Ratification of this draft. ARCH-DEC-62 requires a later instruction and a later commit. `ARCH-DEC-63` stays unused.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
