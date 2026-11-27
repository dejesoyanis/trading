# TRD-ARCH-03B.6 — purpose policy matrix

**Date:** 2026-11-27  
**Role:** draft comparison of binding policy and a proposed recording rule. `document_role` = `NON_RUNTIME_NON_WIRE_POLICY_MATRIX`.  
**Status:** `DRAFT_NOT_RATIFIED`.  
**Binding policy:** ARCH-DEC-49 through ARCH-DEC-62, each `RATIFIED_DESIGN_POLICY_ONLY`, `NOT_IMPLEMENTED`, `NOT_VERIFIED`.  
**Proposal:** the predicate sets in [TRD-ARCH-03B6-evidence-assurance-model.md](TRD-ARCH-03B6-evidence-assurance-model.md). The proposal is not in force.  
**Live trading:** NOT AUTHORIZED.  
**Reads:** `NO_READS_APPROVED`.

A cell in the proposal column does not replace the binding column. Where the proposal would change a binding rule, the approval request marks that alternative `REQUIRES_EXPLICIT_SUPERSESSION`. No such supersession is decided.

## How to read a row

`POLICY_SUITABLE_NOT_AUTHORIZATION` means every required predicate in the draft is `TRUE` and no blocking conflict is open. It never means a stage may start. `NOT_SUITABLE` means at least one required predicate is `FALSE` or `UNKNOWN`, or a blocking conflict is open. Missing evidence is not filled by a neighboring purpose. A research pass does not complete E0. An E0 label would not start E1.

Stages E1, E2, E3, and E4 stay STOP under both columns, including a fixture in which every evidence predicate is `TRUE`. The historical protocol still says E0 is STOP. The named documentation actions of 2026-11-16 and 2026-11-22 are historical. They are not general E0 completion.

## Purpose matrix

| Purpose | Binding minimum now | Draft proposal, not in force | `UNKNOWN` or conflict | Authorization |
| --- | --- | --- | --- | --- |
| `RESEARCH_REFERENCE` | An obtained text may be read as research. That reading is not ratification and not an E4 citation. | Bytes match a recorded hash, the note says it is not ratification, the use stays in scope, and no blocking conflict is open. Authenticity may remain `UNKNOWN` and must be stated. | A required `UNKNOWN`, or a blocking conflict, is `NOT_SUITABLE`. | No stage, no read, no claim acceptance |
| `DOCUMENTARY_ASSERTION` | A sentence already marked documented is still not empirically verified. A hypothesis is not promoted because a page exists. | The cited bodies hash-match, the claim cites those source ids, the label says not empirical, the scope is unchanged, and no blocking conflict is open. | An unresolved documentation conflict blocks this purpose for that claim. | Does not ratify the claim |
| `E0_COMPLETION` | Unpaired sources are insufficient for E0 completion and for a later E4 citation. ARCH-DEC-49 requires an obtained versioned official primary and a second independently obtained copy of the same version. The second copy is not empirical broker confirmation. All 29 primaries are `SECOND_COPY_PENDING`. Every `document_version` is `UNRECORDED`. | Both bodies would need `HASH_VERIFIED`, V = `PINNED`, D = `INDEPENDENT_PATH`, the same scope, and no blocking conflict. None of the 29 meet that set. | `UNKNOWN` version or `UNKNOWN` independence blocks the purpose. | Not an E0 go. E4 stays STOP |
| `OFFLINE_FIXTURE_DESIGN` | E1 is STOP. A future offline fixture is synthetic and labeled `SYNTHETIC_NOT_EXTERNAL`. | The design names the synthetic label and the oracle limit, and it has no blocking conflict. | A missing oracle limit is `UNKNOWN` and blocks the purpose. | Does not start E1 |
| `EMPIRICAL_TEST_PLANNING` | All 43 scenarios stay `NOT_EXECUTED` and `EXTERNAL_EVIDENCE_PENDING`. A plan is not a run. | The plan names the scenario, the scope, the oracle limit, and `NOT_EXECUTED`. | A missing limit or a scope change blocks the purpose. An observation can show a conflict. It does not close the conflict. | Does not execute the scenario |
| `CLAIM_RATIFICATION` | ARCH-DEC-62: capture and ratification are separate instructions and separate commits. A review note is not a decision. Only a later dated user decision can accept named evidence, and that acceptance still does not authorize implementation or live trading. | The full evidence set is `TRUE`, authorship independence is `TRUE`, and `separate_dated_authorization` is `TRUE`. | Missing ratification is `FALSE` or `UNKNOWN` and blocks the purpose. | Not implementation and not live trading |
| `OPERATIONAL_AUTHORIZATION` | Evidence does not authorize an operation. E1 through E4 stay STOP. No connection, read, order, fault injection, posting, release, predicate, OMS transition, or dispatch is approved. | No evidence tuple makes this purpose suitable in this record. | Fail closed. | Stays `NOT_AUTHORIZED` |

## Current ARCH-DEC-49 consequence

Under the binding text, a primary without a second independently obtained copy of the same version is not enough to complete E0 and is not enough to cite in E4. Research use of the obtained primary does not change that. The GitHub HTTP 404 responses are not second copies. A same-URL repeat is not a second copy. A same-origin alternate format is not a second copy. An upstream file without a version relationship is not a pinned independent path. HTTP 404 on one host is not evidence that a different host would supply the bytes.

E1 through E4 remain STOP even if a later hypothetical pair met every draft predicate. Meeting a predicate is not the dated authorization those stages require.

## Necessary evidence and forbidden conclusions

The following subjects need their own evidence. A pass on one subject does not establish the next. No API operation is named or approved here.

### Identity

Necessary before any uniqueness sentence: paired raw observations inside one pinned tuple, with the alias, the scope fields the payload actually supplies, and both originals kept when they disagree. ARCH-DEC-55 allows a later reuse observation to be reported. It does not allow a uniqueness guarantee, a UNIQUE index, or an automatic economic assignment. ARCH-DEC-35 records supplied fields only. ARCH-DEC-36 says a single candidate is `SINGLE_CANDIDATE_NOT_AUTHORIZATION`. CR-B04 §4.1 and §4.2 are `PRESENT / NOT_REVIEWED` and label the matrix as hypotheses.

Forbidden: treating `orderId`, `permId`, or `execId` as unique because a document uses the word unique; equating a missing `permId`, a null `permId`, and zero; closing `XC-01`.

### Snapshot coverage

Necessary: the requested scope, the stored bytes, and the local gaps, plus the sentence that capture completeness is not broker completeness. Coverage stays `UNKNOWN`. ARCH-DEC-41 forbids a completeness token. An empty response is not a negative proof. ARCH-DEC-54 is the binding statement.

Forbidden: a global snapshot, a coverage percentage, treating a saved-page set as the broker's full state, closing `XC-08-IBKR`.

### Unknown send

Necessary for any future empirical claim: a separate decision that leaves the synthetic boundary. Until that decision, ARCH-DEC-57 keeps crash and disconnect cases synthetic or offline. After `DISPATCH_STARTED`, the attempt may have been sent. CR-B01 §1.3 and §1.4 are `PRESENT / NOT_REVIEWED` and remain ahead of a weaker reading under ARCH-DEC-03. `PendingSubmit` in a documentation page is not the local `DISPATCH_STARTED` window. Claims IBKR-CLM-20, IBKR-CLM-21, and IBKR-CLM-22 stay unexecuted.

Forbidden: retry, resend, takeover, broker fault injection, inferring `DEFINITIVELY_NOT_SENT` from a timeout, an empty list, a restart, or a missing row.

### Corrections and busts

Necessary: the new raw payload itself contains the reference. ARCH-DEC-56 and ARCH-DEC-39 then allow that reference to be copied. Original bytes stay append-only. The absence of the word bust in the retrieved pages is not a negative finding. IBKR-CLM-08 stays `NOT_EXECUTED`. Scenarios IBKR-SCN-A10 and IBKR-SCN-A11 stay `NOT_EXECUTED`.

Forbidden: an invented link, a reversal booking, reservation release, a closure change, treating silence as proof that busts do not exist.

### Writer isolation

Necessary, as a checklist and not as proof: process-stop evidence, connection-closed evidence or a credible exclusive-session confirmation, and reconciliation of unknown attempts. `WriterEpoch` and the lease deadline are separate facts. ARCH-DEC-58 and ARCH-DEC-45 say a local fence is not broker acceptance and lease expiry is not external fencing. CR-B01 §1.1 is `PRESENT / NOT_REVIEWED`. IBKR-CLM-25 was not retrieved. Scenarios IBKR-SCN-C08 through IBKR-SCN-C11 stay `NOT_EXECUTED`.

Forbidden: takeover, successor dispatch, treating a local epoch as fencing, closing the operational remainder of `XC-04`.

### Economic finality

Necessary: a later decision that states an economic-finality predicate. No such predicate exists. ARCH-DEC-14 and ARCH-DEC-26 keep economic effects quarantined. A broker status word is not finality. ARCH-DEC-17 accepts no terminal broker observation as that proof. `XC-02-PRED` stays OPEN.

Forbidden: posting because a document, a hash, a pair, or a single identity match exists.

### Reservation release

Necessary: a later decision that states a release proof. ARCH-DEC-29 says no current proof is sufficient. OMSQ-06 option A, recorded as ARCH-DEC-14's surrounding risk policy, leaves release forbidden. This matrix does not define a release condition.

Forbidden: releasing a reservation because a snapshot parsed, a claim was documented, or a test of this repository passed.

## Empirical conflict

A later observation may show that two records disagree. The disagreement is then a conflict on the claim or observation that was actually compared. It does not automatically select a winner, does not update the other level, and does not authorize a repair. ARCH-DEC-38 and ARCH-DEC-47 keep both originals. ARCH-DEC-61 stops the later stage. The stop marker is not a role.

## Non-authorization

Nothing in this matrix authorizes implementation, a broker connection, a read, an order, paper trading, fault injection, economic posting, reservation release, an economic-finality predicate, an OMS transition, broker dispatch, or live trading. Documentation tests are not broker evidence.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
