# TRD-ARCH-03B.6.1 — ratification review

**Execution date (UTC):** 2026-11-27T13:55:27Z.  
**Role:** list of choices that remain for the user. `document_role` = `NON_RUNTIME_NON_WIRE`.  
**Status:** `DRAFT_NOT_RATIFIED`.  
**This file does not accept the drafts.** Publishing it is the capture of a review list. It is not the later instruction and not the later commit required by ARCH-DEC-62.

ARCH-DEC-49 remains binding and unsatisfied. Proposed identifiers 63 through 74 are not allocated. `ARCH-DEC-63` stays unused. No current E0 or E4 pass is claimed. Effective redundancy class until approval is `UNCLASSIFIED`.

## Exact proposed thresholds

These thresholds are proposals. They are specified in [TRD-ARCH-03B6.1-purpose-policy-matrix.md](TRD-ARCH-03B6.1-purpose-policy-matrix.md). They are not in force.

Evaluation uses policy label `DRAFT_TRD_ARCH_03B61_NOT_RATIFIED`, an explicit evaluation time, and an immutable snapshot. Predicates are `TRUE`, `FALSE`, or `UNKNOWN`. Conflict status must be explicit `CLEAR`. Unknown applicability denies. An empty requirement set denies. Suitability, acceptance, stage readiness, and authorization stay separate. The evaluator never emits authorization.

**E0 documentary readiness** requires every one of these `TRUE`: `inventory_approved_frozen`, `inventory_coverage_complete`, `passage_mapped` for every required item, `authenticity_established`, `bytes_available`, `bytes_hash_verified`, `document_version_pinned`, `publication_version_pinned`, `scope_current`, `limitations_explicit`, `conflict_status_clear`, `redundancy_class_resolved`, `second_copy_satisfied`, and `separate_review`. It does not require an empirical run. It does not require `runtime_tuple_pinned`. A planned target scope may leave runtime components `UNKNOWN` without inventing them.

**E0 completion** is readiness plus `separate_acceptance` on a later record. Readiness is not completion. Completion is not an E1 go. The historical E0 checkpoint stays STOP. Today `inventory_approved_frozen` is `FALSE` because T-01 through T-14 are a historical research inventory, not an approved frozen requirement inventory.

**E4 documentary citation**, per claim, requires `authenticity_established`, `bytes_available`, `bytes_hash_verified`, `document_version_pinned`, `publication_version_pinned` when a version is asserted, `passage_mapped`, `scope_current`, `limitations_explicit`, `conflict_status_clear`, `redundancy_class_resolved`, `second_copy_satisfied`, `separate_review`, and `labeled_non_empirical`. It may state what the source says. It may not state broker behavior. It does not require an empirical package.

**E4 runtime citation** adds `runtime_tuple_pinned`, `empirical_package_present` with oracle limits and counterevidence, `capture_authorized` for the original capture, and `separate_acceptance`. A finite package is not a universal guarantee. A second copy does not replace the package. Citation suitability does not authorize E4 execution. The historical protocol's other E4 duties stay in force.

**Second-copy proposal:** classify before assessment as `SINGLE_OFFICIAL_ALLOWED` or `SECOND_COPY_REQUIRED`. Default `UNCLASSIFIED` denies. A second copy is distribution redundancy, not independent authorship, not conflict clearance, and not empirical evidence.

## Proposed classifications

Full rationales are in [TRD-ARCH-03B6.1-claim-requirement-matrix.json](TRD-ARCH-03B6.1-claim-requirement-matrix.json). The predecessor confirms 13 claims at `DOCUMENTED_CLAIM_NOT_EMPIRICALLY_VERIFIED` and 23 claims with `OFFICIAL_DOCUMENTATION_OBTAINED` links. The 13 are a subset of the 23. IBKR-CLM-09, IBKR-CLM-21, IBKR-CLM-22, and IBKR-CLM-25 have no obtained link. None of these rows is newly accepted.

`PENDING_DISPUTED` means the proposed class is filled in and the user still has to decide it, because a second copy of the recorded passages cannot clear the conflict. Until a choice, the effective class is `UNCLASSIFIED`.

| Id | Kind | Proposed class | Approval | Ambiguity blocks | Safety category |
| --- | --- | --- | --- | --- | --- |
| `IBKR-CLM-01` | claim | `SECOND_COPY_REQUIRED` | `PENDING_DISPUTED` | yes | identity |
| `IBKR-CLM-02` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | identity |
| `IBKR-CLM-03` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | identity |
| `IBKR-CLM-04` | claim | `SECOND_COPY_REQUIRED` | `PENDING_DISPUTED` | yes | identity |
| `IBKR-CLM-05` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | identity |
| `IBKR-CLM-06` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | identity |
| `IBKR-CLM-07` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | identity |
| `IBKR-CLM-08` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | corrections |
| `IBKR-CLM-09` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | execution_completeness |
| `IBKR-CLM-10` | claim | `SINGLE_OFFICIAL_ALLOWED` | `PENDING_USER_APPROVAL` | no | finality |
| `IBKR-CLM-11` | claim | `SECOND_COPY_REQUIRED` | `PENDING_DISPUTED` | yes | execution_completeness |
| `IBKR-CLM-12` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | execution_completeness |
| `IBKR-CLM-13` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | execution_completeness |
| `IBKR-CLM-14` | claim | `SINGLE_OFFICIAL_ALLOWED` | `PENDING_USER_APPROVAL` | no | execution_completeness |
| `IBKR-CLM-15` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | execution_completeness |
| `IBKR-CLM-16` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | recovery |
| `IBKR-CLM-17` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | recovery |
| `IBKR-CLM-18` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | recovery |
| `IBKR-CLM-19` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | recovery |
| `IBKR-CLM-20` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | recovery |
| `IBKR-CLM-21` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | recovery |
| `IBKR-CLM-22` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | recovery |
| `IBKR-CLM-23` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | writer_isolation |
| `IBKR-CLM-24` | claim | `SINGLE_OFFICIAL_ALLOWED` | `PENDING_USER_APPROVAL` | no | writer_isolation |
| `IBKR-CLM-25` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | writer_isolation |
| `IBKR-CLM-26` | claim | `SINGLE_OFFICIAL_ALLOWED` | `PENDING_USER_APPROVAL` | no | version_binding |
| `IBKR-CLM-27` | claim | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | identity |
| `T-01` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | product_boundary |
| `T-02` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | product_boundary |
| `T-03` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | product_boundary |
| `T-04` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_DISPUTED` | yes | identity |
| `T-05` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_DISPUTED` | yes | identity |
| `T-06` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | identity |
| `T-07` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_DISPUTED` | yes | identity |
| `T-08` | e0_research_topic | `SINGLE_OFFICIAL_ALLOWED` | `PENDING_USER_APPROVAL` | no | finality |
| `T-09` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_DISPUTED` | yes | execution_completeness |
| `T-10` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | writer_isolation |
| `T-11` | e0_research_topic | `SINGLE_OFFICIAL_ALLOWED` | `PENDING_USER_APPROVAL` | no | version_binding |
| `T-12` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | read_boundary |
| `T-13` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | read_boundary |
| `T-14` | e0_research_topic | `SECOND_COPY_REQUIRED` | `PENDING_USER_APPROVAL` | yes | version_binding |

Safety categories are taken from the inventory headings and the decision duties they cite: identity aliases, execution completeness, corrections, finality, recovery, and writer isolation, plus the product-boundary and read-boundary topics in the source index. They are not guessed identifiers.

## Unresolved choices

1. Whether to approve the twelve contract texts and the four refinements as a later policy. This capture does not approve them.
2. Whether to approve the explicit renames `HASH_MISMATCH`, V `MISMATCH`, and C `UNASSESSED`, and the new states `PARTIALLY_BOUND` and `DEPENDENT_PATH`.
3. Whether a rejected edge stays out of the D state list, with D remaining `NONE` when no qualifying path exists.
4. Whether same-author multiplicity stays `SINGLE_SOURCE` rather than `CORROBORATED`.
5. Whether each row in the table above keeps its proposed class. The seven `PENDING_DISPUTED` rows stay unresolved even as proposals the user might reject. IBKR-CLM-10, IBKR-CLM-14, IBKR-CLM-24, IBKR-CLM-26, T-08, and T-11 are `SINGLE_OFFICIAL_ALLOWED` proposals and are equally unapproved.
6. Whether T-01 through T-14 are the whole documentation inventory. The protocol's `UNRECORDED` capture prerequisites were not reclassified as documentation requirements.
7. Custodian, retention duration, encryption keys, and storage location. They stay `UNRECORDED`. No storage action was taken. The local zip remains unencrypted and without a remote backup.
8. Any repetition count for an empirical package. None is invented.
9. How a later ratification would answer the ARCH-DEC-52 and ARCH-DEC-53 dependencies before the ARCH-DEC-49 replacement could take effect. Those decisions stay effective.
10. The real policy version and evaluation time of a future snapshot. The label in this draft is not that version.
11. A separate named and dated ADFR approval, which this list is not.

## Not decided

No stage moves. No evidence is promoted. No pair is verified. Registry stays `SKELETON_NOT_CANONICAL`. `part_b` stays `NO-GO`. `live_trading_authorized` stays false. `broker_uniqueness_evidence` stays `EVIDENCE_PENDING`. Reads stay `NO_READS_APPROVED`.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
