# TRD-ARCH-03B.6 — source policy conflict review

**Date:** 2026-11-27  
**Role:** draft review of ARCH-DEC-49 against the local evidence. `document_role` = `NON_RUNTIME_NON_WIRE_SOURCE_POLICY_CONFLICT_REVIEW`.  
**Status:** `DRAFT_NOT_RATIFIED`. The conflict is shown. It is not decided.  
**IBKRSRCQ-01:** variant C is `USER_SELECTED_FOR_DESIGN_ONLY`. Variants A and B of that question are `NOT_ESTABLISHED` in this repository. This file does not reconstruct them.  
**Independence wording:** `INDEPENDENCE_ADJUDICATION_PENDING`.  
**ARCH-DEC-49 satisfied:** false.  
**ARCH-DEC-63:** unused.  
**Supersession:** none is decided. No supersession is decided.

## Binding gate

ARCH-DEC-49, option B, says, verbatim:

> Nur tatsächlich beschaffte, versionierte offizielle IBKR-Primärtexte mit Abrufdatum als Primärquelle; zusätzlich zweite unabhängig beschaffte Kopie derselben Version vor einer späteren E4-Zitierung. Zweite Kopie ist keine unabhängige empirische Brokerbestätigung. Keine Quelle, URL, Version oder Beschaffung erfinden.

The binding scope adds that the second copy checks retrieval and is not empirical broker confirmation. E0 in the 2026-11-15 protocol file remains STOP. The later named documentation actions did not amend that sentence.

This milestone reads the same gate as also blocking a claim that E0 is complete. Unpaired sources stay insufficient for E0 completion and for an E4 citation. Research use is allowed only as research. It is not ratification and it is not that citation.

## What is in conflict

The ratified sentence requires an independently obtained second copy of the same version. It does not define whether a second hostname, a content-negotiated view, or the upstream file of a Fern page is that copy. TRD-ARCH-03B.5.2 and TRD-ARCH-03B.5.3 left that reading `INDEPENDENCE_ADJUDICATION_PENDING`. This review does not close it.

A later choice that counted a shared-upstream path, a same-author path, or a purpose-specific waiver as satisfying ARCH-DEC-49 would change the binding gate. Those alternatives are `REQUIRES_EXPLICIT_SUPERSESSION` in EAMQ-05 and EAMQ-06. They are not selected.

Effects if the gate stays as written:

- E0 completion stays unavailable for `SRC-03B51-001` through `SRC-03B51-029`.
- An E4 citation of those texts stays unavailable.
- E1, E2, E3, and E4 stay STOP.
- The historical labels `GO_LIMITED_PUBLIC_DOCS_ONLY` and the 2026-11-22 GitHub action stay limited to the actions already finished. They are not reused.

Effects that a supersession would have to name, and that this file does not adopt:

- Which exact relationship counts as the second copy.
- Which purposes, if any, could cite an unpaired text.
- The separate approval threshold for that change.
- A statement that E1 through E4 remain STOP unless a different decision starts them.

There is no silent relaxation.

## Local facts used

Hashes and byte lengths of the files read for this review are in [TRD-ARCH-03B6-draft-traceability.json](TRD-ARCH-03B6-draft-traceability.json) under `consulted_sources`. The historical registers were not rewritten.

| Topic | Local record | Section relied on |
| --- | --- | --- |
| Binding second-copy rule | `contracts/decisions/ARCH-DEC-49-bis-62-2026-11-15.md` | `## ARCH-DEC-49` through `## ARCH-DEC-62` |
| Earlier decisions | `contracts/decisions/ARCH-DEC-01-bis-03-2026-11-15.md` through `ARCH-DEC-35-bis-48-2026-11-15.md` | headings `## ARCH-DEC-01` through `## ARCH-DEC-48`. Identifiers confirmed. Full text of 49–62 read for this draft |
| Protocol checkpoints | `contracts/verification-plans/TRD-ARCH-03B4-ibkr-verification-protocol.md` | stage table E0–E4, each STOP |
| Writer fencing | `contracts/sources/P0-Resolution-Contracts-CR-B01-bis-CR-B04-v1.0.md` | `# 1. CR-B01`, `## 1.1`, `## 1.3`, `## 1.4`. Status remains `PRESENT / NOT_REVIEWED` |
| Identity hypotheses | same CR-B01–CR-B04 file | `# 4. CR-B04`, `## 4.1`, `## 4.2`, `## 4.5`. Status remains `PRESENT / NOT_REVIEWED` |
| 29 primaries | `TRD-ARCH-03B5.1-acquisition-register.json` | `sources` |
| Claims and scenarios | `TRD-ARCH-03B5.1-research-register.json` and `TRD-ARCH-03B5.2-claim-scenario-corroboration.json` | claim and scenario arrays |
| Pairs | `TRD-ARCH-03B5.3-pair-evaluation.json` | `pairs` and `negative_cases` |
| GitHub 404 | `TRD-ARCH-03B5.3-retrieval-and-provenance.json` and the 03B.5.3 report | request table |
| Custody | `TRD-ARCH-03B5.2-archive-custody.md` | package hash and open custody items |

CR-B01 and CR-B04 were read for this draft. Their traceability status is not promoted.

## Case studies

Each study says which dimension moves and which conclusion stays forbidden. No study changes a historical status.

### Same-URL repeat

`SRC-03B51-008` records a rejected relationship `SAME_URL_REPEAT`, SHA-256 `8e3e498387fe0e1ecf61e51f1ff8bebcb1240c35f415971556a71a3764317fdd`, `acceptable_independent_copy` false. The primary pair status stays `SECOND_COPY_PENDING`.

Dimension: D for that relationship is `REJECTED`. I may be `HASH_VERIFIED` for those identical bytes. A stays `UNKNOWN`. V stays `UNKNOWN`.

Forbidden: D = `INDEPENDENT_PATH`, an E0 completion, an E4 citation, empirical corroboration.

### Content negotiation

The same primary records `SAME_ORIGIN_ALTERNATE_FORMAT` with the same SHA-256. The predecessor report calls that body the content-negotiated twin. It was not fetched again.

Dimension: D for that relationship is `REJECTED`. A matching hash is I, not a new author and not a new version.

Forbidden: treating another representation of the same bytes as the ARCH-DEC-49 second copy.

### Official upstream without a version

`SRC-03B51-001`, `SRC-03B51-003`, and `SRC-03B51-004` carry archived `editThisPageUrl` values on `github.com/ibkr-campus/API-documentation`. The branch name `main` is not a document version. Every primary `document_version` is `UNRECORDED`, so V is `UNKNOWN`. The comparison algorithm `NORM-MD-V1` was not run. The adjudication says an upstream file of a Fern page is not an independent author. Whether a separate retrieval of that file would be acquisition independence remains `INDEPENDENCE_ADJUDICATION_PENDING`.

Dimension: V stays `UNKNOWN`. D stays `NONE`. C is not set on the artifact.

Forbidden: V = `PINNED`, D = `INDEPENDENT_PATH`, automatic acceptance of the GitHub candidate, inventing a version token.

### HTTP 404

Those three URLs returned HTTP 404. No documentation body was stored. The response hashes in the predecessor report are hashes of error pages, not candidate document digests. `candidate_sha256` is null.

Dimension: I for the candidate body is `BYTES_UNAVAILABLE`. D stays `NONE`. The primary body's own hash is a different fact.

Forbidden: calling the 404 a second copy, and inferring that another host, `raw.githubusercontent.com`, or the GitHub API would have produced the document. A 404 is not that evidence. This task requested no further host.

### Missing archive

The custody rule is unchanged. A checkout without `research-archive/` is `ARCHIVED_BYTES_NOT_AVAILABLE` after metadata validation. That pair of results is not an integrity pass. In this worktree the primary package is present and its SHA-256 matches `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e`. The 29 primary body hashes match the acquisition register. Those matches are I = `HASH_VERIFIED` for this worktree only. They are not A = `ESTABLISHED` and not D = `INDEPENDENT_PATH`.

Dimension: I. Availability is separate. This worktree's availability does not travel with the git commit, because the zip is gitignored.

Forbidden: reporting `ARCHIVED_BYTES_VALIDATED` when the bodies are absent; treating the hash as truth or origin.

The package remains local and unencrypted. Custodian, retention, and any copy outside this worktree stay `UNRECORDED`. No backup is written by this task.

### Contradictory `orderId` and `permId` sentences

IBKR-CLM-01 is `DOCUMENTED_CLAIM_NOT_EMPIRICALLY_VERIFIED`. Its limitation records three unreconciled descriptions: an execution `orderId` that may not be unique to an account, an open-order description of `orderId` as the order's unique id, and an order-status parameter described as the order's client id. IBKR-CLM-04 stays `HYPOTHESIS`. Zero is documented. Absent and null are not distinguished.

Dimension: the conflict axis for these claims is `UNRESOLVED_DOCUMENTATION_CONFLICT`. C for CLM-01 stays `SINGLE_SOURCE`, which is the historical single-copy label and not independent corroboration. C for CLM-04 stays `UNKNOWN` because the claim is still a hypothesis. B stays `NOT_EXECUTED`. The conflict is not promoted to C = `CONTRADICTED` and not cleared.

Forbidden: a uniqueness guarantee, equating absent, null, and zero, closing `XC-01`, an economic assignment.

### Execution time window

IBKR-CLM-11 is documented and not empirically verified. The limitation says the TWS execution wording includes since midnight, the last 24 hours, and a 7-day Trade Log setting, and that those scopes disagree. The Web API trades wording says the current day and six previous days.

Dimension: conflict axis `UNRESOLVED_DOCUMENTATION_CONFLICT` on that claim's scope. V is not pinned to one window. B stays `NOT_EXECUTED`.

Forbidden: choosing one window as the broker rule, claiming a global snapshot, marking coverage known, closing `XC-08-IBKR`.

### Read-side effects

No read was executed. The twelve named read candidates in the predecessor register stay unapproved. `NO_READS_APPROVED`. ARCH-DEC-53 says cancel, modify, and replace are never reads. IBKR-CLM-14 records that a blank array and a documented 503 are not broker absence.

Dimension: authorization stays `NOT_AUTHORIZED`. B stays `NOT_EXECUTED`. Any side effect of a read is `NOT_ESTABLISHED`.

Forbidden: approving a read, classifying cancel, modify, or replace as a read, treating an empty or cached response as proof that the broker has no further state.

### Unknown send

IBKR-CLM-20 is a hypothesis. `PendingSubmit` is an official status word in the retrieved page and is not the local `DISPATCH_STARTED` window. IBKR-CLM-21 and IBKR-CLM-22 are `NOT_RETRIEVED`. No send was performed.

Dimension: B = `NOT_EXECUTED`. C = `UNKNOWN` for these claims. D and I of the documentation pages do not decide whether a send happened.

Forbidden: retry, resend, takeover, fault injection against a broker, inferring that an attempt was not sent.

### Local epoch without external fencing

ARCH-DEC-45 and ARCH-DEC-58, together with CR-B01 §1.1, separate a local epoch and a lease deadline from broker acceptance and from external fencing. IBKR-CLM-25 is `NOT_RETRIEVED`. The four local labels do not appear as IBKR fields in the retrieved pages.

Dimension: B = `NOT_EXECUTED`. C = `UNKNOWN`. A local note does not set D or A for a broker session, because no broker session was opened.

Forbidden: takeover, successor dispatch, treating lease expiry as fencing, closing the operational remainder of `XC-04`.

## Open findings

`XC-01` stays OPEN and `EVIDENCE_PENDING`. `XC-08-IBKR` stays OPEN and `EXTERNAL_EVIDENCE_PENDING`. `XC-02-PRED` stays OPEN. `XC-03-MATRIX` stays OPEN. The operational remainder of `XC-04` stays OPEN. Design precedence of XC-04 stays `RESOLVED_BY_ARCH_DEC_03`.

ADFR stays 78 entries, every `verification` value `NOT_VERIFIED`. `ADFR-CROSS-005` stays `SUPERSEDED` by `ADFR-CR-B10-001`. That successor stays `NOT_SUPERSEDED`. Neither verification cell changes.

The registry stays `SKELETON_NOT_CANONICAL`, `part_b=NO-GO`, `live_trading_authorized=false`, `broker_uniqueness_evidence=EVIDENCE_PENDING`.

## Non-authorization

This review does not authorize a network request, a read, a broker connection, an order, fault injection, a store, a transfer, a backup, economic posting, reservation release, an OMS transition, or live trading.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
