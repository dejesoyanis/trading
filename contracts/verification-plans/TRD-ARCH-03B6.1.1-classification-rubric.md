# TRD-ARCH-03B.6.1.1 — classification rubric

**Execution date (UTC):** 2026-11-27T14:35:44Z, read from the local clock before any row was assigned. This is not a retrieval timestamp.
**Role:** decision procedure for proposed requirements. `document_role` = `NON_RUNTIME_NON_WIRE`.
**Status:** `DRAFT_NOT_RATIFIED`.
**Policy label:** `DRAFT_TRD_ARCH_03B611_NOT_RATIFIED`. Not in force.
**Trace:** EAM-F07 and FQ-07B. This file is the rubric. It assigns no row.
**Live trading:** NOT AUTHORIZED.
**Stages E0 through E4:** STOP.
**Reads:** `NO_READS_APPROVED`.
**ARCH-DEC-49:** binding and unsatisfied. This rubric does not satisfy it.

This rubric is written and hashed before any claim or topic row is classified. A later matrix may cite this file's SHA-256. This file does not cite that matrix and does not contain a row result.

## What may be an input

Classify from the proposition or topic question, the intended purpose, the harm or failure mode, and what each evidence mechanism can actually mitigate. A document topic is not a proposition. The same identifier may need different requirements for different purposes. Say which purpose is being classified, or give an applicability entry for each purpose.

## What is not an input

Current availability is not an input. Pair status is not an input. A count of copies on disk is not an input. A missing file, a 404, an empty source list, or `SECOND_COPY_PENDING` does not raise or lower a requirement. Whether a second copy would be convenient is not an input. Safety criticality alone is not an input to distribution redundancy. A recorded dispute alone is not an input to distribution redundancy.

Copying a historical status into a traceability projection is not a classification. This rubric does not reassess evidence.

## Four requirement dimensions

The names below are proposed documentary vocabulary. They are not a canonical enum, not a Rust type, and not a wire schema.

| Dimension | Question the dimension answers | Allowed proposed values |
| --- | --- | --- |
| R distribution redundancy | Does a specified retrieval or distribution failure need a second actual acquisition to be detected? | `SINGLE_OFFICIAL_ALLOWED`, `SECOND_COPY_REQUIRED`, `UNCLASSIFIED` |
| C content | Does the proposition need independently originated support, as distinct from another copy of one authored assertion? | `SINGLE_SOURCE_ALLOWED`, `INDEPENDENT_CORROBORATION_REQUIRED`, `UNCLASSIFIED` |
| B behavioral | Does this purpose assert actual behavior inside a scope? | `NOT_REQUIRED`, `SCOPED_EMPIRICAL_REQUIRED`, `UNCLASSIFIED` |
| K conflict | Does relevant substantive ambiguity have to be adjudicated before an assertive use? | `NO_BLOCKING_CONFLICT`, `ADJUDICATION_REQUIRED`, `UNCLASSIFIED` |

`UNCLASSIFIED` is a real value. It denies an assertive purpose. It is not a synonym of not applicable.

## Separate facts

Keep these apart on every row:

- required class, per dimension and per purpose
- achieved state of any evidence already on hand
- applicability of that purpose to that row
- approval of the required class

`NOT_APPLICABLE` is allowed only with an explicit rationale and a later approval. Until that approval, do not treat the purpose as satisfied by skipping the dimension. Unknown applicability is not `NOT_APPLICABLE`. Unknown applicability denies where the dimension is mandatory.

Effective class remains `UNCLASSIFIED` until a later user approval. A proposal is `PENDING_USER_APPROVAL` or `PENDING_DISPUTED`. This rubric does not approve either.

## R — distribution redundancy

Ask what retrieval or distribution failure would change the body a purpose relies on, and whether a second actual acquisition on a qualified independent path would address that failure.

`SECOND_COPY_REQUIRED` only when that failure domain is specified and independent acquisition is the mechanism that addresses it. Do not assign it because the claim is safety-critical. Do not assign it because the claim is disputed. Dispute is K. Behavior is B. Authorship is C.

`SINGLE_OFFICIAL_ALLOWED` only when the purpose does not depend on detecting that retrieval failure, the primary would still have to be fully qualified, and the class would need an explicit later approval. No second copy is then required for that purpose only.

`UNCLASSIFIED` when the failure domain or the purpose is not determined. Do not pick the smaller class in order to reduce a count.

A second copy is not independent authorship, not empirical confirmation, and not conflict clearance.

## C — content

Ask whether the purpose needs an independently originated assertion of the proposition.

A purpose that only reports what one cited passage says does not need a second author. `SINGLE_SOURCE_ALLOWED` can fit that purpose. Another copy of the same authored assertion still does not corroborate it. Same author, by itself, does not erase a different independent source that is actually in the evidence set, and it does not create one.

A purpose that treats one vendor sentence as establishing a broker or world fact needs `INDEPENDENT_CORROBORATION_REQUIRED` when content origin is the risk being addressed. If independent origin cannot be found, record a blocker. Do not waive the dimension. Do not substitute a second copy.

`UNCLASSIFIED` when it is not determined whether the purpose asserts the passage or the world fact.

## B — behavior

A documentary statement does not assert behavior. For a documentary purpose, B is `NOT_REQUIRED`. That is not a finding that behavior was observed, and it is not a finding that a later behavioral assertion is excused.

A positive assertion of actual behavior requires `SCOPED_EMPIRICAL_REQUIRED`. A finite test cannot establish universal uniqueness, completeness, finality, safe retry, writer isolation, or availability. Documentary text does not fill B.

`UNCLASSIFIED` when it is not determined whether the purpose asserts behavior. A topic whose question is only a product name or an environment name is not, by that question, a behavioral proposition. Marking behavioral citation `NOT_APPLICABLE` for that topic still needs the rationale and later approval stated above.

## K — conflict

Ask whether the proposition, as used, has a relevant unresolved substantive ambiguity. That question is independent of R.

`ADJUDICATION_REQUIRED` when that ambiguity is relevant to an assertive use. A second copy does not answer it.

`NO_BLOCKING_CONFLICT` only as a proposed requirement for a narrow proposition when no relevant substantive ambiguity is identified for that proposition. It does not set the achieved conflict status to clear. Achieved conflict status stays whatever the evidence record says, including unknown.

`UNCLASSIFIED` when the text that would show a conflict is unseen, or when this review has not determined whether a blocking conflict exists. Do not convert that unknown into `NO_BLOCKING_CONFLICT`.

A current recorded dispute is an achieved-state fact. The requirement K can be `ADJUDICATION_REQUIRED` while the dispute stays open. This rubric does not adjudicate the dispute.

## Approval and alternatives

Where two classes are defensible, write the proposed class, the alternative, the tradeoff, and an approval question. Do not silently pick the alternative that lowers a redundancy count. Do not freeze an inventory. Do not promote a claim, a pair, or an ADFR row.

A classification review is not an evidence reassessment. It does not execute a scenario, quote unseen bytes, or open a broker connection.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
