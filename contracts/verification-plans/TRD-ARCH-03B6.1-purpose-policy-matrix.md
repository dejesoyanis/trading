# TRD-ARCH-03B.6.1 — purpose policy matrix

**Execution date (UTC):** 2026-11-27T13:55:27Z.  
**Role:** draft thresholds. `document_role` = `NON_RUNTIME_NON_WIRE`.  
**Status:** `DRAFT_NOT_RATIFIED`.  
**Policy version label:** `DRAFT_TRD_ARCH_03B61_NOT_RATIFIED`. This label is not a ratified policy version.  
**Binding policy today:** ARCH-DEC-49 through ARCH-DEC-62. The proposed columns are not in force.  
**Live trading:** NOT AUTHORIZED.  
**Reads:** `NO_READS_APPROVED`.  
**Stages E0 through E4:** STOP, including when a synthetic fixture meets every proposed evidence predicate.

An evaluation uses one fixed policy version, one explicit evaluation time, and one immutable evidence snapshot. It does not open a new retrieval and it does not update the snapshot. Conditional requirements are resolved before evaluation. Unknown applicability denies. An empty or undefined requirement set denies. Missing, unknown, invalid, or contradictory mandatory evidence denies. There is no score.

Four results stay separate. Documentary suitability is an output of the evidence predicates. Acceptance is a later dated record. Stage readiness is not implied by suitability. Operational authorization is a distinct decision and is never an output of the evidence evaluator. Suitability does not infer authorization.

Conflict status must be the explicit value `CLEAR`. A missing conflict entry is `UNKNOWN`. `NOT_CLEAR` is an open dispute. Only `CLEAR` passes a purpose that requires `conflict_status_clear`.

Until the user approves a redundancy class, the effective class is `UNCLASSIFIED`, and `UNCLASSIFIED` denies E0 and E4 suitability. No current primary, claim, or inventory row passes E0 or E4 under either the binding rule or this draft.

## Predicate inputs

Each predicate below names its evidence inputs, its scope, and the three values.

| Predicate | Inputs | Scope | `TRUE` | `FALSE` | `UNKNOWN` |
| --- | --- | --- | --- | --- | --- |
| `inventory_approved_frozen` | a named inventory, its approval record, and a freeze marker | the E0 documentation requirement set | the inventory is approved and frozen before this evaluation | a set exists and is not approved, or the approval is this same capture | no inventory is identified |
| `inventory_coverage_complete` | the frozen set and the mapped items | that set | every member is present and no required member was dropped | a required member is absent | the set is undefined |
| `passage_mapped` | source id, exact passage anchor, and the claim or requirement id | one item | the item cites an obtained passage | the citation is to a source that does not contain the passage | no passage is cited |
| `authenticity_established` | publisher, actual resource, publication path, acquisition evidence, and a separate review | one artifact | A = `ESTABLISHED` by EAMQ-03C | A = `REJECTED` | A = `UNKNOWN`, including TLS, HTTP, or a name alone |
| `bytes_hash_verified` | original bytes and the recorded SHA-256 | one artifact | I = `HASH_VERIFIED` | I = `HASH_MISMATCH` or the bytes were checked and differ | I = `UNCHECKED` |
| `bytes_available` | the bytes in the place being judged | one artifact | the bytes are the body that was hashed | the bytes are absent | the check was not attempted; absence that is known is `FALSE` via `BYTES_UNAVAILABLE` |
| `document_version_pinned` | document version level | the cited body | that level is `PINNED` | that level is `MISMATCH` | `UNKNOWN` or `PARTIALLY_BOUND` |
| `publication_version_pinned` | publication release or commit and the mapping to the body | the cited publication | `VERSION_OF` is evidenced and the level is `PINNED` | the mapping contradicts the body | the mapping is missing or `PARTIALLY_BOUND` |
| `runtime_tuple_pinned` | product, API client, platform, OS, account mode, and the applicability relationship | one package | all five components are `PINNED` and the relationship is recorded | any component is `MISMATCH`, or the tuple changed | any component is `UNKNOWN` or `PARTIALLY_BOUND` |
| `scope_current` | recorded scope and the use | that use | the use stays inside the recorded scope and the current tuple | the tuple or scope changed | scope was not assessed |
| `limitations_explicit` | the limitation text | that use | limits, including what the use does not prove, are written | the use states a universal guarantee | limits are unstated |
| `conflict_status_clear` | the conflict record | the proposition being used | status is `CLEAR` | status is `NOT_CLEAR` | the record is absent or applicability is unknown |
| `redundancy_class_resolved` | the class assigned before assessment | one requirement or claim | class is `SINGLE_OFFICIAL_ALLOWED` or `SECOND_COPY_REQUIRED`, and applicability is `TRUE` | applicability is `FALSE` | class is `UNCLASSIFIED`, unset, or applicability is `UNKNOWN` |
| `second_copy_satisfied` | class plus D | that item | class is `SINGLE_OFFICIAL_ALLOWED`, or class is `SECOND_COPY_REQUIRED` and D = `INDEPENDENT_PATH` for a version-equivalent official retrieval | class is `SECOND_COPY_REQUIRED` and D is `NONE`, `DEPENDENT_PATH`, or a rejected edge | class or path is `UNKNOWN` |
| `separate_review` | review record distinct from capture | that item | a later review cites the capture | the only note is the capture itself | no review is identified |
| `separate_acceptance` | ratification record later than review | named evidence | a later dated user decision cites the evidence ids and the capture commit | the capture or the review accepts itself | no acceptance record exists |
| `empirical_package_present` | the EAMQ-10C package fields | one runtime assertion | the package is present, not synthetic, and includes oracle limits and counterevidence | the package is synthetic or claims a universal guarantee | the package is absent |
| `capture_authorized` | the authorization reference on the original capture | that capture | a prior decision names the capture | no such decision exists | the reference is missing |
| `labeled_non_ratifying` | the label on the use | that use | the label says research and not ratification | the label says ratified | the label is missing |
| `labeled_non_empirical` | the label on the use | that use | the label says documentary and not observed behavior | the documentary use asserts behavior | the label is missing |
| `synthetic_labeled` | the fixture label | an offline design | the label is `SYNTHETIC_NOT_EXTERNAL` | the fixture is offered as external evidence | the label is missing |
| `explicitly_not_executed` | B | a plan | B is `NOT_EXECUTED` | B is `VERIFIED_WITHIN_SCOPE` or `CONTRADICTED` on a plan | B is unset |
| `operational_authorization_record` | a decision that names the action | that action | never `TRUE` inside this draft's evaluator | the evaluator is asked to authorize | no record exists |

`bytes_available` is `FALSE` when I is `BYTES_UNAVAILABLE`. That is not an integrity pass.

## Second-copy rule proposal

This rule is not effective. Binding ARCH-DEC-49 still requires an independently obtained second copy of the same version before a later E4 citation, and unpaired sources remain insufficient for E0 completion under the recorded reading.

Before assessment, each requirement or claim is classified `SINGLE_OFFICIAL_ALLOWED` or `SECOND_COPY_REQUIRED`, with a rationale and a separate approval. The default, and the effective class until that approval, is `UNCLASSIFIED`. `UNCLASSIFIED` denies E0 and E4 suitability.

A single official copy is eligible for a documentary assertion only when provenance, bytes, version, scope, and review meet the documentary threshold. It does not establish behavior.

A second independently retrieved official version-equivalent copy is required only where a separately approved requirement demands distribution redundancy. That copy is not independent authorship. Shared origin does not corroborate content.

For conflicting official statements, a second copy does not clear the conflict. Adjudication is required. Unresolved ambiguity blocks regardless of how many copies exist. For a behavioral claim, a second copy never substitutes an empirical package.

Classes are not chosen to fit the sources that happen to be on disk. The proposed classes and rationales are in [TRD-ARCH-03B6.1-claim-requirement-matrix.json](TRD-ARCH-03B6.1-claim-requirement-matrix.json). They are `PENDING_USER_APPROVAL` or `PENDING_DISPUTED`. None of them is an acceptance of current evidence.

## E0 documentary readiness and E0 completion

E0 documentary readiness is the evidence result. E0 completion adds a separate acceptance. The evaluator does not emit the acceptance, so the predicates are not circular.

**E0 documentary readiness** is `POLICY_SUITABLE_NOT_AUTHORIZATION` only when every one of these is `TRUE`: `inventory_approved_frozen`, `inventory_coverage_complete`, `passage_mapped` for every required item, `authenticity_established`, `bytes_available`, `bytes_hash_verified`, `document_version_pinned`, `publication_version_pinned`, `scope_current`, `limitations_explicit`, `conflict_status_clear`, `redundancy_class_resolved`, `second_copy_satisfied`, and `separate_review`.

An empirical run is not an input. `runtime_tuple_pinned` is not an input. `explicitly_not_executed` may be `TRUE`. A planned target scope may be recorded with the runtime components left `UNKNOWN`. Those unknown runtime components do not deny documentary readiness and do not become observed values.

**E0 completion** additionally requires `separate_acceptance` = `TRUE` on a later record. Readiness without acceptance is not completion. Completion is still not E1 GO, not stage readiness, and not authorization. The historical protocol checkpoint for E0 stays STOP. The named documentation actions of 2026-11-16 and 2026-11-22 stay historical.

No current snapshot meets readiness. The T-01 through T-14 research topics are a historical inventory and are not an approved frozen inventory, so `inventory_approved_frozen` is `FALSE`.

## E4 citation

E4 citation is evaluated per claim and per intended assertion type. It does not authorize E4 execution. The historical protocol section `### E4 — adjudication` stays in force, including the stop rules, the separation from economic posting, reservation release, an economic-finality predicate, an OMS transition, broker dispatch, and live trading, and the rule that ADFR `verification` leaves `NOT_VERIFIED` only under ARCH-DEC-07. This matrix does not weaken those sentences. Where a proposed citation predicate is narrower than "a second copy of every text", the narrowing is not effective, and the conflict is listed in the supersession draft.

**Documentary assertion.** Required `TRUE`: `authenticity_established`, `bytes_available`, `bytes_hash_verified`, `document_version_pinned`, `publication_version_pinned` when a version is asserted, `passage_mapped`, `scope_current`, `limitations_explicit`, `conflict_status_clear`, `redundancy_class_resolved`, `second_copy_satisfied`, `separate_review`, and `labeled_non_empirical`. The assertion may state what the cited source says inside that scope. It may not state that the broker behaved that way. `empirical_package_present` is not required. B is not set to `VERIFIED_WITHIN_SCOPE` by the citation.

**Runtime assertion.** Every documentary input that the runtime claim relies on, plus `runtime_tuple_pinned`, `empirical_package_present`, `capture_authorized` for the original capture, and `separate_acceptance`. The package includes the oracle, its limits, and the counterevidence assessment. A finite package does not yield a universal guarantee of uniqueness, completeness, finality, or availability. A second copy does not replace the package.

E4 citation suitability is not E4 execution and is not stage readiness.

## Other purposes

| Purpose | Required `TRUE` | Negative example | What it does not do |
| --- | --- | --- | --- |
| `RESEARCH_REFERENCE` | `bytes_hash_verified`, `labeled_non_ratifying`, `scope_current`, `conflict_status_clear` | A note that omits the uncertainty, or that calls the reading a ratification | No stage, no read, no claim acceptance. Authenticity may stay `UNKNOWN` and must be stated. |
| `DOCUMENTARY_ASSERTION` | `authenticity_established`, `bytes_hash_verified`, `passage_mapped`, `labeled_non_empirical`, `scope_current`, `limitations_explicit`, `conflict_status_clear`, and `document_version_pinned` when a version is asserted | A sentence that reports broker behavior, or a hash cited without the passage | Does not ratify the claim and does not satisfy E0 |
| `OFFLINE_FIXTURE_DESIGN` | `synthetic_labeled`, `limitations_explicit`, `conflict_status_clear` | A fixture with no synthetic label, or a fixture offered as an external observation | Does not start E1 |
| `EMPIRICAL_TEST_PLANNING` | a named scenario, a proposed scope and tuple, oracle limits, dependencies, `explicitly_not_executed`, `scope_current`, `conflict_status_clear` | A plan that is stored as B = `VERIFIED_WITHIN_SCOPE` | Does not execute the scenario |
| `CLAIM_RATIFICATION` | the claim's purpose-specific suitability, plus `separate_acceptance` | Suitability without the later dated acceptance, or acceptance in the capture commit | Not implementation and not live trading |
| `OPERATIONAL_AUTHORIZATION` | no evidence predicate is sufficient | Every evidence predicate `TRUE` and the evaluator emitting a stage go | Stays `NOT_AUTHORIZED` |

`E0_COMPLETION` and `E4_CITATION` are specified above. They are not implied by a neighboring purpose.

## Binding column

Under ARCH-DEC-49 as now in force, a primary without a second independently obtained copy of the same version is not enough to complete E0 and is not enough to cite in E4. The proposed readiness rule would not apply even if its predicates were `TRUE` on a fixture. E1 through E4 stay STOP. Research use of an obtained primary does not change the binding gate.

## Non-authorization

Nothing in this matrix authorizes implementation, a broker connection, a read, an order, paper trading, fault injection, economic posting, reservation release, an economic-finality predicate, an OMS transition, broker dispatch, or live trading.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
