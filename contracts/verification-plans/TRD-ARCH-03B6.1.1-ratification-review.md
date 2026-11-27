# TRD-ARCH-03B.6.1.1 — ratification review

**Execution date (UTC):** 2026-11-27T14:38:30Z.
**Role:** choices that remain for the user. `document_role` = `NON_RUNTIME_NON_WIRE`.
**Status:** `DRAFT_NOT_RATIFIED`.
**This file does not accept the drafts.** It is not the later instruction and not the later commit required by ARCH-DEC-62.
**Rubric SHA-256:** `c5801ac7fd7a9775d31c951ee882b63b69415ed7f340e344abf2b98fd71d2e54`, written at 2026-11-27T14:35:44Z before row assignment.
**ARCH-DEC-49:** binding and unsatisfied. `arch_dec_49_satisfied` is false.
**ARCH-DEC-63:** unused. Identifiers 63 through 74 are not allocated.
**Effective class:** `UNCLASSIFIED` on every row. **Stages E0 through E4:** STOP. **Reads:** `NO_READS_APPROVED`.

No ratification is recommended. The blockers below are part of the review, not a footnote.

## Exact proposed thresholds

The predicates and the purpose rules are in [TRD-ARCH-03B6.1.1-purpose-policy-matrix-revised.md](TRD-ARCH-03B6.1.1-purpose-policy-matrix-revised.md). They are not in force. `SUITABLE` requires every applicable required predicate `TRUE` and no blocking conflict, except strictly labeled conflict research. The evaluator does not create acceptance. Binding policy blocks every current evaluation. A synthetic `TRUE` is `POLICY_SUITABLE_NOT_AUTHORIZATION` only, and only inside a fixture marked `SYNTHETIC_NOT_EXTERNAL`.

E0 documentary readiness does not require a runtime tuple or an empirical run. Unknown required coverage denies it. E0 completion adds a later acceptance and does not start E1 or select an environment. E4 documentary citation does not assert behavior. E4 behavioral citation requires a qualified package and `empirical_result_supports_assertion`. A negative-result citation does not promote the contradicted claim. A purely empirical IBKR citation is denied under `BINDING_OFFICIAL_TEXT_NOT_WAIVED` until a later approval resolves the protocol conflict. That exemption is not created here.

## Classification counts

Original rows: 41. Claims: 27. Historical topics: 14. Additions are outside the 41.

E0 and the other documentary purposes: R `SECOND_COPY_REQUIRED` 41, C `SINGLE_SOURCE_ALLOWED` 41, B `NOT_REQUIRED` 41, K `ADJUDICATION_REQUIRED` 19, K `UNCLASSIFIED` 16, K `NO_BLOCKING_CONFLICT` 6.

Old R to new E0 R: `SECOND_COPY_REQUIRED` to `SECOND_COPY_REQUIRED` 35, and `SINGLE_OFFICIAL_ALLOWED` to `SECOND_COPY_REQUIRED` 6. The second-copy count is not reduced. The six moves separate retrieval risk from the safety property a second copy cannot prove. The alternative `SINGLE_OFFICIAL_ALLOWED` is recorded on those six rows and is not adopted.

E4 behavioral citation leaves T-01, T-02, T-03, and T-11 at `NOT_APPLICABLE` pending approval, so R, C, B, and K are `UNCLASSIFIED` on those four and the purpose denies if applied. The other 37 behavioral rows have B `SCOPED_EMPIRICAL_REQUIRED`.

```
{
  "by_purpose": {
    "E0_DOCUMENTARY_READINESS": {
      "R": {
        "SECOND_COPY_REQUIRED": 41
      },
      "C": {
        "SINGLE_SOURCE_ALLOWED": 41
      },
      "B": {
        "NOT_REQUIRED": 41
      },
      "K": {
        "ADJUDICATION_REQUIRED": 19,
        "UNCLASSIFIED": 16,
        "NO_BLOCKING_CONFLICT": 6
      }
    },
    "E4_CITATION_DOCUMENTARY": {
      "R": {
        "SECOND_COPY_REQUIRED": 41
      },
      "C": {
        "SINGLE_SOURCE_ALLOWED": 41
      },
      "B": {
        "NOT_REQUIRED": 41
      },
      "K": {
        "ADJUDICATION_REQUIRED": 19,
        "UNCLASSIFIED": 16,
        "NO_BLOCKING_CONFLICT": 6
      }
    },
    "E4_CITATION_BEHAVIORAL": {
      "R": {
        "SECOND_COPY_REQUIRED": 37,
        "UNCLASSIFIED": 4
      },
      "C": {
        "SINGLE_SOURCE_ALLOWED": 37,
        "UNCLASSIFIED": 4
      },
      "B": {
        "SCOPED_EMPIRICAL_REQUIRED": 37,
        "UNCLASSIFIED": 4
      },
      "K": {
        "ADJUDICATION_REQUIRED": 16,
        "UNCLASSIFIED": 20,
        "NO_BLOCKING_CONFLICT": 5
      }
    },
    "DOCUMENTARY_ASSERTION": {
      "R": {
        "SECOND_COPY_REQUIRED": 41
      },
      "C": {
        "SINGLE_SOURCE_ALLOWED": 41
      },
      "B": {
        "NOT_REQUIRED": 41
      },
      "K": {
        "ADJUDICATION_REQUIRED": 19,
        "UNCLASSIFIED": 16,
        "NO_BLOCKING_CONFLICT": 6
      }
    }
  },
  "old_to_new_r_on_e0": {
    "SECOND_COPY_REQUIRED->SECOND_COPY_REQUIRED": 35,
    "SINGLE_OFFICIAL_ALLOWED->SECOND_COPY_REQUIRED": 6
  }
}
```

## Forty-one rows

| Id | Old class | E0 R | E0 C | E0 B | E0 K | Approval |
| --- | --- | --- | --- | --- | --- | --- |
| `IBKR-CLM-01` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_DISPUTED` |
| `IBKR-CLM-02` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-03` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-04` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_DISPUTED` |
| `IBKR-CLM-05` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-06` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-07` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-08` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-09` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-10` | `SINGLE_OFFICIAL_ALLOWED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `NO_BLOCKING_CONFLICT` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-11` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_DISPUTED` |
| `IBKR-CLM-12` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-13` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-14` | `SINGLE_OFFICIAL_ALLOWED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `NO_BLOCKING_CONFLICT` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-15` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-16` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-17` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-18` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-19` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-20` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-21` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-22` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-23` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-24` | `SINGLE_OFFICIAL_ALLOWED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `NO_BLOCKING_CONFLICT` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-25` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-26` | `SINGLE_OFFICIAL_ALLOWED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `NO_BLOCKING_CONFLICT` | `PENDING_USER_APPROVAL` |
| `IBKR-CLM-27` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `T-01` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `T-02` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `T-03` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `T-04` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_DISPUTED` |
| `T-05` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_DISPUTED` |
| `T-06` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_USER_APPROVAL` |
| `T-07` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_DISPUTED` |
| `T-08` | `SINGLE_OFFICIAL_ALLOWED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `NO_BLOCKING_CONFLICT` | `PENDING_USER_APPROVAL` |
| `T-09` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `ADJUDICATION_REQUIRED` | `PENDING_DISPUTED` |
| `T-10` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `T-11` | `SINGLE_OFFICIAL_ALLOWED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `NO_BLOCKING_CONFLICT` | `PENDING_USER_APPROVAL` |
| `T-12` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `T-13` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |
| `T-14` | `SECOND_COPY_REQUIRED` | `SECOND_COPY_REQUIRED` | `SINGLE_SOURCE_ALLOWED` | `NOT_REQUIRED` | `UNCLASSIFIED` | `PENDING_USER_APPROVAL` |

Full rationales, proposition text, scenarios, alternatives, and per-purpose blocks are in [TRD-ARCH-03B6.1.1-claim-requirement-matrix-revised.json](TRD-ARCH-03B6.1.1-claim-requirement-matrix-revised.json). Availability was not a classification input. Achieved pair status stays `SECOND_COPY_PENDING` and was not used to set R.

## Seven disputed rows

### `IBKR-CLM-01`

Proposition: `orderId` is a broker-side alias. Internal `order_id` stays the platform identity. The namespace of `orderId` is whatever client, session, account, and placement context a future raw payload and official text actually show. A bare `orderId` value is not an order identity. This repository does not know that namespace.

Predecessor rationale, retained: Research-register limitation: Execution.orderId, openOrder, and orderStatus disagree. Inventory known ambiguity: placing context is unresolved. A second copy of the same passages cannot clear that conflict. Safety-critical identity. Class is not chosen because three source ids already exist.

Current conflict stays open. K is `ADJUDICATION_REQUIRED` because of that substantive ambiguity. R is `SECOND_COPY_REQUIRED` for single-path substitution of a cited body. The second copy would not clear the conflict. This review does not adjudicate it.

### `IBKR-CLM-04`

Proposition: A missing `permId`, a null `permId`, and a zero `permId` are three observations. They are not silently the same value. Missing does not equal another missing value. The broker's null and zero meaning is externally unchecked.

Predecessor rationale, retained: Limitation: zero is documented; absent and null are not distinguished. Inventory forbids equating missing, null, and zero. A second copy of pages that do not distinguish null cannot clear the dispute. XC-01 stays OPEN.

Current conflict stays open. K is `ADJUDICATION_REQUIRED` because of that substantive ambiguity. R is `SECOND_COPY_REQUIRED` for single-path substitution of a cited body. The second copy would not clear the conflict. This review does not adjudicate it.

### `IBKR-CLM-11`

Proposition: A response covers at most the account, client, session, dataset, time window, and environment actually named on the request. Coverage stays `UNKNOWN`. One response is not a global snapshot. No `COMPLETE` claim is made.

Predecessor rationale, retained: Limitation: since midnight, the last 24 hours, a 7-day Trade Log setting, and a Web API window of the current day plus six previous days disagree. A second copy cannot pick a window. XC-08-IBKR stays OPEN. ARCH-DEC-54 stays in force.

Current conflict stays open. K is `ADJUDICATION_REQUIRED` because of that substantive ambiguity. R is `SECOND_COPY_REQUIRED` for single-path substitution of a cited body. The second copy would not clear the conflict. This review does not adjudicate it.

### `T-04`

Proposition: Identity and lifecycle of orderId, including context, restart, reuse, and late appearance

Predecessor rationale, retained: Source-index question covers orderId context, restart, reuse, and late appearance. It inherits the unresolved IBKR-CLM-01 passages. A second copy cannot reconcile them.

Current conflict stays open. K is `ADJUDICATION_REQUIRED` because of that substantive ambiguity. R is `SECOND_COPY_REQUIRED` for single-path substitution of a cited body. The second copy would not clear the conflict. This review does not adjudicate it.

### `T-05`

Proposition: Identity and lifecycle of permId

Predecessor rationale, retained: Source-index question: permId identity and lifecycle. It inherits the zero-versus-absent-and-null dispute on IBKR-CLM-04.

Current conflict stays open. K is `ADJUDICATION_REQUIRED` because of that substantive ambiguity. R is `SECOND_COPY_REQUIRED` for single-path substitution of a cited body. The second copy would not clear the conflict. This review does not adjudicate it.

### `T-07`

Proposition: Account, client, and session context actually printed by official text

Predecessor rationale, retained: Source-index question: account, client, and session context. That context is the unresolved orderId placement ambiguity. ARCH-DEC-51 still records only supplied fields.

Current conflict stays open. K is `ADJUDICATION_REQUIRED` because of that substantive ambiguity. R is `SECOND_COPY_REQUIRED` for single-path substitution of a cited body. The second copy would not clear the conflict. This review does not adjudicate it.

### `T-09`

Proposition: Snapshot and query scope, time window, filter, paging, reconnect, and incompleteness

Predecessor rationale, retained: Source-index question: snapshot scope, time window, filter, paging, reconnect, and incompleteness. It includes the disagreeing execution windows on IBKR-CLM-11.

Current conflict stays open. K is `ADJUDICATION_REQUIRED` because of that substantive ambiguity. R is `SECOND_COPY_REQUIRED` for single-path substitution of a cited body. The second copy would not clear the conflict. This review does not adjudicate it.


## Inventory freeze

The inventory is not frozen. T-15 through T-19 and SR-T08-01 are not adopted. Read side effects and errors or rate limits are `GAP`. Those gaps block E0. The checklist and the approval request are in [TRD-ARCH-03B6.1.1-inventory-coverage-review.md](TRD-ARCH-03B6.1.1-inventory-coverage-review.md).

## ARCH-DEC-52 and ARCH-DEC-53

ALT-52-A and ALT-52-B are both unselected. ALT-53-A and ALT-53-B are both unselected. The questions are in the supersession draft. No environment is selected. No operation is named. `NO_READS_APPROVED` stays. E0 completion would not select an environment. An E4 citation would not execute E4. A documentary quotation would not authorize a read.

## Custody

Custodian, retention, keys, and storage location stay `UNRECORDED`. The local zip was checked read-only and was not encrypted, copied, uploaded, or deleted. No remote backup is claimed.

## Still blocking any ratification

1. The twelve revised contracts, four refinements, and eight fixes are not approved.
2. The rubric and all 41 rows are not approved. Seven disputes are retained.
3. The inventory is not frozen, and two gap candidates are open.
4. ALT-52 and ALT-53 are unanswered.
5. The purely empirical IBKR-citation blocker is unanswered.
6. Custodian, retention, keys, and location are `UNRECORDED`.
7. Binding ARCH-DEC-49 is unsatisfied. A ratification of this draft would still need a later instruction and a later commit, and it would not by itself satisfy ARCH-DEC-49.
8. `separate_acceptance` does not exist. This file is not that record.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
