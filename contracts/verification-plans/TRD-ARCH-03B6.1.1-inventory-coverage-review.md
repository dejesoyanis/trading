# TRD-ARCH-03B.6.1.1 — inventory coverage review

**Execution date (UTC):** 2026-11-27T14:38:30Z.
**Role:** coverage comparison against local inventory text. `document_role` = `NON_RUNTIME_NON_WIRE`.
**Status:** `DRAFT_NOT_RATIFIED`.
**Rubric SHA-256:** `c5801ac7fd7a9775d31c951ee882b63b69415ed7f340e344abf2b98fd71d2e54`.
**Inventory frozen:** false. Completeness is not claimed.
**Evidence reassessment:** none. No external fetch. No new scenario executed. No claim promoted. No read approved.

Inventory coverage means a requirement or topic is defined locally. Evidence coverage means a qualified passage has been obtained and reviewed. This file judges inventory coverage only. The historical counts stay 13 documented claims, which are a subset of 23 claims with obtained documentation links, 4 claims with no obtained link, 29 primaries `SECOND_COPY_PENDING`, 0 verified pairs, 43 scenarios `NOT_EXECUTED` / `EXTERNAL_EVIDENCE_PENDING`, and 78 ADFR rows `NOT_VERIFIED`. Those counts are not new evidence findings.

T-01 through T-14 remain the historical topics in `contracts/verification-plans/TRD-ARCH-03B5-source-index.json`. Their identifiers are not changed. Candidate identifiers T-15, T-16, T-17, T-18, and T-19 were checked against that file and are unused. They are not adopted.

## Gap candidates

| Candidate | Inventory coverage | Existing references | Missing proposition | Proposed scope |
| --- | --- | --- | --- | --- |
| Trade busts | `PARTIALLY_COVERED` | IBKR-CLM-08 hypothesis on a correction or bust reference; T-06; IBKR-SCN-A10; IBKR-SCN-A11; ARCH-DEC-56 | A bust as distinct from a correction and from duplicate delivery. Silence of the word bust is not a negative finding. | Candidate T-15, not adopted. Subrequirement SR-T06-BUST may be used instead. |
| Unknown-send recovery | `PARTIALLY_COVERED` | IBKR-CLM-20, IBKR-CLM-21, IBKR-CLM-22; IBKR-SCN-C01 through IBKR-SCN-C07 and IBKR-SCN-C12; ARCH-DEC-57 | One topic that states recovery across the dispatch boundary without authorizing retry, cancel, release, or dispatch. | Candidate T-16, not adopted. |
| Read side effects | `GAP` | T-12, T-13, and ARCH-DEC-53 forbid classifying cancel, modify, and replace as reads. | Whether an operation that official text calls a read can change broker state. | Candidate T-17, not adopted. |
| Errors and rate limits | `GAP` | No IBKR-CLM heading and no T-01 through T-14 question states errors, throttles, or rate limits. | The documented error and rate-limit proposition, with none invoked. | Candidate T-18, not adopted. No page was fetched to invent it. |
| Permissions and account boundaries | `PARTIALLY_COVERED` | T-07; IBKR-CLM-06 account scope; IBKR-CLM-24 visibility; ARCH-DEC-51 supplied fields only | A permission model and a cross-account boundary beyond printed context. | Candidate T-19, not adopted. It inherits the T-07 dispute and does not clear it. |
| Broker versus economic finality | `PARTIALLY_COVERED` | IBKR-CLM-10; T-08; ARCH-DEC-17; IBKR-SCN-A14 oracle `STATUS_TEXT_IS_NOT_ECONOMIC_FINALITY` | The distinction is a limit on existing rows, not its own frozen topic. | Subrequirement SR-T08-01, not adopted. A finite test would not establish economic finality. |

`GAP` and `UNKNOWN` block E0 through `inventory_coverage_complete`. The two `GAP` rows are enough to keep that predicate `FALSE` until a later approval either adopts the missing propositions or records an approved boundary. This review found no `UNKNOWN` candidate among the six. It does not convert that finding into a frozen inventory.

## Requirements already defined

| Area | Inventory coverage | References | Evidence coverage, not reassessed |
| --- | --- | --- | --- |
| Order identity | `COVERED` | T-04, T-05, T-06, IBKR-CLM-01 through IBKR-CLM-07 | Not qualified. Disputes on IBKR-CLM-01 and IBKR-CLM-04 stay open. |
| Lifecycle | `PARTIALLY_COVERED` | T-04 includes restart, reuse, and late appearance. A full order-state lifecycle is not its own topic. | Not qualified. |
| Execution and partial fills | `PARTIALLY_COVERED` | IBKR-CLM-18, T-09, IBKR-SCN-C12 | Not qualified. |
| Correction | `PARTIALLY_COVERED` | IBKR-CLM-08, T-06 | Not qualified. Bust distinction is the gap candidate above. |
| Snapshot and history | `COVERED` | T-09, IBKR-CLM-11 through IBKR-CLM-15 | Not qualified. The window dispute on IBKR-CLM-11 stays open. |
| Session and client id | `PARTIALLY_COVERED` | T-07, T-10, IBKR-CLM-23 | Not qualified. |
| Recovery and reconciliation | `PARTIALLY_COVERED` | IBKR-CLM-16 through IBKR-CLM-22, T-10 | Not qualified. Unknown-send is the candidate above. |
| Writer isolation | `COVERED` | IBKR-CLM-23 through IBKR-CLM-25, T-10, ARCH-DEC-58 | Not qualified. The checklist is not takeover proof. |
| API, product, platform, and version | `COVERED` | T-01, T-02, T-03, T-14, IBKR-CLM-26 | Versions stay `UNRECORDED`. That is an evidence fact, not a missing topic id. |
| Environment | `COVERED` | T-11, ARCH-DEC-52 | No environment is selected. |

`COVERED` here means the requirement is defined. It does not mean a passage is qualified and it does not mean the topic is frozen.

## Proposed additions under the same rubric

The additions are outside the original 41 rows. Their proposed classes are in `proposed_additions` of the revised matrix. Effective class is `UNCLASSIFIED`. Approval is `PENDING_USER_APPROVAL`. For a later behavioral reading of a bust, an unknown send, an account boundary, or economic finality, C is `INDEPENDENT_CORROBORATION_REQUIRED` and missing independent origin is a blocker, not a waiver. R is `SECOND_COPY_REQUIRED` for a cited body, for the retrieval failure domain in the rubric, not because the candidate is safety-critical. Availability was not an input.

## Freeze checklist

The inventory is not frozen. A later freeze would require all of the following, in a later instruction and a later commit:

1. Approval of rubric `c5801ac7fd7a9775d31c951ee882b63b69415ed7f340e344abf2b98fd71d2e54` or a replacement rubric written before the rows.
2. A decision on each of the 41 rows, including the seven disputes.
3. A decision on T-15 through T-19 and SR-T08-01: adopt, reject, or replace. A reject must say what remains `GAP`.
4. No required member left `GAP` or `UNKNOWN`, or an explicit approval that names the boundary and still leaves E0 denied if the user refuses to fill it.
5. Approval of any `NOT_APPLICABLE` behavioral citation for T-01, T-02, T-03, and T-11. Until then those purposes stay denied.
6. A decision on ALT-52-A or ALT-52-B, and on ALT-53-A or ALT-53-B.
7. Separate acceptance under ARCH-DEC-62. This file is not that acceptance.

**Approval request.** Does the user adopt any of T-15, T-16, T-17, T-18, T-19, or SR-T08-01, and does the user freeze any inventory? The answer in this draft is no. Missing coverage blocks E0.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
