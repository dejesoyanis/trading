# TRD-ARCH-03B.6.1.1 — revised purpose policy matrix

**Execution date (UTC):** 2026-11-27T14:38:30Z.
**Role:** revised draft thresholds. `document_role` = `NON_RUNTIME_NON_WIRE`.
**Status:** `DRAFT_NOT_RATIFIED`.
**Policy label:** `DRAFT_TRD_ARCH_03B611_NOT_RATIFIED`. Not in force.
**Rubric SHA-256:** `c5801ac7fd7a9775d31c951ee882b63b69415ed7f340e344abf2b98fd71d2e54`.
**Binding policy today:** ARCH-DEC-49 through ARCH-DEC-62. These predicates are not in force.
**Live trading:** NOT AUTHORIZED. **Reads:** `NO_READS_APPROVED`. **Stages E0 through E4:** STOP, including when a synthetic fixture meets every draft predicate.

An evaluation uses one fixed policy version, one explicit time, and one immutable snapshot. It does not retrieve and it does not update the snapshot. Predicates are `TRUE`, `FALSE`, or `UNKNOWN`. There is no score. An empty or undefined requirement set denies. Unknown applicability denies where the predicate is mandatory. An unclassified required dimension denies. A missing review denies. Ambiguous scope denies. Suitability, acceptance, stage readiness, and operational authorization stay separate. The evaluator never creates the approval, the review, or the acceptance record.

`scope_current` is not a predicate in this revision. It is replaced by `documentary_scope_current`, `runtime_scope_current`, and `proposed_scope_defined`.

## Predicate definitions

| Predicate | Input type | Scope | `TRUE` | `FALSE` | `UNKNOWN` | Depends on | Reason when it denies |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `requirement_set_nonempty` | the applicable requirement set | one purpose | the set names at least one predicate | the set is empty | the set is undefined | the purpose definition | `EMPTY_REQUIREMENT_SET` |
| `applicability_known` | applicability flag | one predicate | `APPLICABLE` or an approved `NOT_APPLICABLE` | a mandatory predicate is inapplicable without approval | applicability was not set | the row | `UNKNOWN_APPLICABILITY` |
| `inventory_approved_frozen` | inventory id, approval, freeze marker | E0 set | a later approval froze the inventory before this evaluation | a set exists and is not frozen, or this capture approves itself | no inventory is identified | F08 | `INVENTORY_NOT_FROZEN` |
| `inventory_coverage_complete` | frozen set and mapped items | that set | every required member is covered and no required member is `GAP` or `UNKNOWN` | a required member is missing, `GAP`, or `UNKNOWN` | the set is undefined | F08 | `COVERAGE_UNKNOWN` |
| `passage_mapped` | source id, passage anchor, claim or topic id | one item | the item cites an obtained passage | the cited source does not contain the passage | no passage is cited | bytes available | `MISSING_EVIDENCE` |
| `authenticity_reviewed` | publisher, resource, publication path, acquisition, separate review | one artifact | A = `ESTABLISHED` by EAMQ-03C | A = `REJECTED` | A = `UNKNOWN` | EAMQ-03C | `AUTHENTICITY_NOT_ESTABLISHED` |
| `bytes_available` | body location | one artifact | the original body is the body that was hashed | the body is absent | the check was not attempted | EAMQ-09C | `BYTES_UNAVAILABLE` |
| `bytes_hash_verified` | bytes and recorded SHA-256 | one artifact | I = `HASH_VERIFIED` | I = `HASH_MISMATCH` | I = `UNCHECKED` | bytes available | `INTEGRITY_FAILED` |
| `retrieval_recorded` | retrieval record | one artifact | a stored retrieval date exists | the record says no retrieval happened | no record is identified | EAMQ-03C | `MISSING_EVIDENCE` |
| `document_version_bound` | document-scope pin | the cited edition | document scope is `PINNED` to an identified edition | document scope is `MISMATCH` | `UNKNOWN` or `PARTIALLY_BOUND` | F02 | `VERSION_UNBOUND` |
| `publication_version_bound` | proved publication mapping | the cited publication | the mapping is proved and that scope is `PINNED` | the mapping contradicts the body | the mapping is missing, or only a branch or date was offered | F02 | `PUBLICATION_MAPPING_UNPROVED` |
| `documentary_scope_current` | identified edition and the documentary use | that use | the use stays inside the identified edition | the edition changed or was not the one identified | currency was not assessed, or vendor currency was asserted without evidence | F02 | `DOCUMENTARY_SCOPE_NOT_CURRENT` |
| `runtime_scope_current` | full tuple and package | one runtime assertion | all five tuple components are `PINNED` for that package and the package is the current one | a component is `MISMATCH` or the tuple changed | any component is `UNKNOWN` or `PARTIALLY_BOUND` | ARCH-DEC-50, ARCH-DEC-60 | `RUNTIME_SCOPE_NOT_CURRENT` |
| `proposed_scope_defined` | planning record | a plan | the plan names the tuple and marks unknown components unknown | the plan presents unknowns as observed | the plan names no tuple | F02 | `PROPOSED_SCOPE_NOT_OBSERVED` |
| `limitations_explicit` | limitation text | that use | limits, including what is not proved, are written | the use states a universal guarantee | limits are unstated | F03 | `UNIVERSAL_GUARANTEE_FORBIDDEN` |
| `conflict_status_clear` | conflict record | the proposition | relevant status is `CLEAR` | status is `NOT_CLEAR` | the record is absent or applicability is unknown | F04 | `CONFLICT_NOT_CLEAR` |
| `research_conflict_disclosed` | research label, uncertainty, conflict refs, source limits | a research note | the note states the uncertainty and does not assert the disputed proposition | the note asserts the disputed proposition or calls itself ratification | the label is missing | F04 | `RESEARCH_NOT_ASSERTION` |
| `r_class_approved` | R and its approval | one purpose | R is `SINGLE_OFFICIAL_ALLOWED` or `SECOND_COPY_REQUIRED` and a later approval names it | the class is unapproved | R is `UNCLASSIFIED` or unset | F07 | `UNAPPROVED_CLASS` |
| `c_class_approved` | C and its approval | one purpose | C is approved and is not `UNCLASSIFIED` | the class is unapproved | C is `UNCLASSIFIED` | F07 | `UNAPPROVED_CLASS` |
| `b_class_approved` | B and its approval | one purpose where B applies | B is approved and is not `UNCLASSIFIED` | the class is unapproved | B is `UNCLASSIFIED` where the purpose applies | F07 | `UNAPPROVED_CLASS` |
| `k_class_approved` | K and its approval | one assertive purpose | K is approved and is not `UNCLASSIFIED` | the class is unapproved | K is `UNCLASSIFIED` | F07 | `UNAPPROVED_CLASS` |
| `primary_body_qualified` | the F05 primary checks | the primary | every primary check is `TRUE` | any primary check is `FALSE` | any primary check is `UNKNOWN` | F05 | `SECOND_COPY_PRIMARY_FAILED` |
| `second_body_qualified` | the same checks on the second body | the second body | every second-body check is `TRUE` | any second-body check is `FALSE` | any second-body check is `UNKNOWN` | F05 | `SECOND_COPY_OTHER_FAILED` |
| `version_equivalence_proved` | reviewed equivalence | the pair | equivalence is proved for the cited scope | equivalence is contradicted | only equal hashes, only different hashes, or no review | F05 | `VERSION_EQUIVALENCE_UNPROVED` |
| `distinct_acquisition_event` | two retrieval records | the pair | the events are distinct | the events are the same retrieval | the events are not recorded | F01 | `PATH_NOT_INDEPENDENT` |
| `independent_path_for_failure_domain` | D, failure domain, review | that domain | D = `INDEPENDENT_PATH` under F01 | D is `NONE` or `DEPENDENT_PATH` | D is `UNKNOWN` | F01 | `PATH_NOT_INDEPENDENT` |
| `second_copy_qualified` | the F05 conjunction | a `SECOND_COPY_REQUIRED` purpose | both bodies, proved equivalence, distinct events, and the qualified path are `TRUE` | either body fails | any input is `UNKNOWN` | F05 | `SECOND_COPY_UNSATISFIED` |
| `separate_review` | review record | that item | a later review cites the capture and is not the capture | the only note is the capture | no review is identified | EAMQ-11C | `SELF_APPROVAL` |
| `separate_acceptance` | a pre-existing ratification record | named evidence | a later dated user decision cites the evidence ids and the capture commit | the evaluator, the capture, or the review writes the acceptance it then reads | no acceptance record exists | EAMQ-11C | `ACCEPTANCE_NOT_SELF_GENERATED` |
| `empirical_package_present` | package fields | one behavioral assertion | a package record exists | the record is absent | the check was not made | F03 | `EMPIRICAL_PACKAGE_ABSENT` |
| `empirical_package_qualified` | F03 quality list | that package | every quality condition holds and the package is not synthetic | the package is synthetic or a quality condition is `FALSE` | a quality condition is `UNKNOWN` | F03 | `EMPIRICAL_PACKAGE_UNQUALIFIED` |
| `empirical_result_supports_assertion` | B and the exact proposition | a positive assertion | B = `VERIFIED_WITHIN_SCOPE` for that proposition and scope | B is `CONTRADICTED`, `INCONCLUSIVE`, or `NOT_EXECUTED` | B is unset | F03 | `EMPIRICAL_RESULT_DOES_NOT_SUPPORT` |
| `negative_result_faithful` | the negative or inconclusive observation | a negative citation | the citation reports that observation and does not mark the positive claim verified | the citation promotes the contradicted claim | the observation is missing | F03 | `NEGATIVE_RESULT_DOES_NOT_PROMOTE` |
| `capture_authorized` | authorization on the original capture | that capture | a prior decision names the capture | no such decision exists | the reference is missing | ARCH-DEC-62 | `MISSING_EVIDENCE` |
| `labeled_non_empirical` | label | a documentary use | the label says documentary and not observed behavior | the use asserts behavior | the label is missing | F03 | `INVALID_EVIDENCE` |
| `labeled_non_ratifying` | label | a research use | the label says not a ratification | the label says ratified | the label is missing | F04 | `RESEARCH_NOT_ASSERTION` |
| `synthetic_labeled` | fixture label | an offline design | the label is `SYNTHETIC_NOT_EXTERNAL` | the fixture is offered as external evidence | the label is missing | EAMQ-10C | `SYNTHETIC_NOT_EXTERNAL` |
| `explicitly_not_executed` | B | a plan | B is `NOT_EXECUTED` | a plan is stored as verified | B is unset | F03 | `EMPIRICAL_RESULT_DOES_NOT_SUPPORT` |
| `bytes_research_traceable` | source ref and bytes | byte-based research | verified bytes and a traceable source exist | the note quotes text that was not available | the source is not identified | F04 | `UNSEEN_TEXT_NOT_QUOTED` |
| `operational_authorization_emitted` | evaluator output | any purpose | never `TRUE`; the evaluator has no such output | the evaluator is asked to authorize | not used | EAMQ-11C | `AUTHORIZATION_NOT_INFERRED` |

`bytes_available` is `FALSE` when the state is `BYTES_UNAVAILABLE`. That is not an integrity pass. `proposed_scope_defined` = `TRUE` does not make `runtime_scope_current` true.

## How a purpose becomes suitable

`SUITABLE` only when every applicable required predicate is `TRUE` and no blocking conflict remains, except a strictly labeled conflict-research use that satisfies `research_conflict_disclosed` and does not assert the disputed proposition. The result label is `POLICY_SUITABLE_NOT_AUTHORIZATION`. It is not acceptance and not a stage go.

Under binding policy, current repository evidence stays blocked. `binding_current_evaluation` is `FALSE` for every real primary, claim, topic, and scenario. Reason `BINDING_POLICY_BLOCKS`. A synthetic fixture may show a hypothetical draft result only when it is marked `NON_RUNTIME_NON_WIRE` and `SYNTHETIC_NOT_EXTERNAL`. That result does not complete E0, does not execute E4, and does not emit operational authorization.

## E0 documentary readiness and completion

**E0_DOCUMENTARY_READINESS** requires `TRUE`: `requirement_set_nonempty`, `inventory_approved_frozen`, `inventory_coverage_complete`, `passage_mapped` for every required item, `authenticity_reviewed`, `bytes_available`, `bytes_hash_verified`, `retrieval_recorded`, `document_version_bound`, `publication_version_bound`, `documentary_scope_current`, `limitations_explicit`, `conflict_status_clear`, approved applicable R, C, and K, the F05 qualification those classes require, and `separate_review`.

`runtime_scope_current` is not required. An empirical package is not required. B is `NOT_REQUIRED` because this purpose does not assert behavior. A documentary inventory may describe empirical requirements without claiming they are met. Unknown runtime components do not deny this purpose and do not become observed values. Unknown required coverage denies.

**E0_COMPLETION** adds `separate_acceptance` = `TRUE` on a record that already exists. The evaluator does not write it. Readiness is not completion. Completion does not start E1 and does not select an environment. The historical E0 checkpoint stays STOP.

No current snapshot meets readiness. T-01 through T-14 are not an approved frozen inventory, so `inventory_approved_frozen` is `FALSE`.

## E4 citation

E4 citation does not authorize E4 execution. The protocol section `### E4 — adjudication` stays in force, including the stop rules and the rule that ADFR `verification` leaves `NOT_VERIFIED` only under ARCH-DEC-07. Hash of that protocol file: `70eea6d1ab6047c56baed77f5ee42631c7ed4da348a2c4387796334a1335530c`.

**E4_CITATION_DOCUMENTARY** requires the exact claim and the intended assertion, qualified official sources as in the E0 source checks, `passage_mapped`, relevant version binding, `documentary_scope_current`, `limitations_explicit`, `conflict_status_clear`, approved applicable R, C, and K, `separate_review`, and `labeled_non_empirical`. It states what the source says. It does not state behavior.

**E4_CITATION_BEHAVIORAL** requires the exact scoped proposition, `runtime_scope_current` and the full pinned tuple, every documentary input it relies on qualified, approved applicable R, C, B, and K, `empirical_package_present`, `empirical_package_qualified`, `capture_authorized`, `empirical_result_supports_assertion`, `conflict_status_clear`, `separate_review`, and later `separate_acceptance`. B = `SCOPED_EMPIRICAL_REQUIRED` for this purpose when the row's behavioral applicability is `APPLICABLE`.

**E4_CITATION_NEGATIVE_RESULT** uses the same package quality, authorization, review, and acceptance. `negative_result_faithful` must be `TRUE`. The citation does not validate the contradicted positive claim and does not state a universal guarantee.

**Purely empirical assertion with no documentary dependency.** If `documentary_dependency_declared_absent` is `TRUE`, this draft does not treat that declaration as an exemption. Binding ARCH-DEC-49 still requires obtained official text before an E4 citation of an IBKR claim, and the protocol's E4 adjudicates evidence that includes E0 material. A purely empirical IBKR citation without that text is denied. Reason `BINDING_OFFICIAL_TEXT_NOT_WAIVED`. This is an approval blocker, not an invented exemption. The protocol conflict is flagged and not resolved here.

## Other purposes

| Purpose | Required `TRUE` | What it does not do |
| --- | --- | --- |
| `RESEARCH_REFERENCE` | `research_conflict_disclosed`, `labeled_non_ratifying`, `labeled_non_empirical`, source limitations. Byte-based research also needs `bytes_hash_verified` and `bytes_research_traceable`. Metadata-only research of missing bytes states `BYTES_UNAVAILABLE` and does not quote unseen text. | No positive assertion of a disputed proposition. No fetch. No E0 completion. |
| `DOCUMENTARY_ASSERTION` | qualified source, `passage_mapped`, `documentary_scope_current`, `limitations_explicit`, `labeled_non_empirical`, `conflict_status_clear`, and approved applicable requirements | No behavior and no E0 completion |
| `OFFLINE_FIXTURE_DESIGN` | `synthetic_labeled`, `limitations_explicit` | No external inference and no E1 start |
| `EMPIRICAL_TEST_PLANNING` | a named scenario, `proposed_scope_defined`, oracle limits, dependencies, `explicitly_not_executed` | No execution. Proposed scope is not observed runtime scope. |
| `CLAIM_RATIFICATION` | the claim's purpose suitability and `separate_acceptance` | The evaluator does not create the acceptance. Not implementation and not live trading. |
| `OPERATIONAL_AUTHORIZATION` | no evidence predicate is sufficient. `operational_authorization_emitted` stays false | Stays `NOT_AUTHORIZED` |

## Normative deltas against the 03B.6.1 matrix

The predecessor file `TRD-ARCH-03B6.1-purpose-policy-matrix.md`, SHA-256 `36eeb02ec69d75b086d43198f071bb3f787cd0c881652e787aa0a056a4324049`, remains in place. The deltas are:

1. `scope_current` is replaced by `documentary_scope_current`, `runtime_scope_current`, and `proposed_scope_defined`.
2. `PINNED` is per scope. A hash is not a publication version.
3. D no longer treats same author or a common upstream as sufficient for `DEPENDENT_PATH` or for `INDEPENDENT_PATH`.
4. One redundancy class is replaced by R, C, B, and K. `second_copy_satisfied` is replaced by `second_copy_qualified`, which fails if either body fails.
5. Empirical support is three predicates. A present package with a contradicted or inconclusive result does not support a positive assertion. A negative citation does not promote the claim.
6. Research may disclose an unresolved conflict. Assertive purposes still require `conflict_status_clear`.
7. E0 does not take a runtime tuple or an empirical run. E0 completion does not start E1 or select an environment.
8. A purely empirical IBKR citation is not an exemption from official text.
9. `separate_acceptance` cannot be the record the evaluator has just created.
10. Former `SINGLE_OFFICIAL_ALLOWED` proposals are not silently kept. The revised R proposal and its alternative are in the matrix JSON.

## Binding column

Under ARCH-DEC-49 as now in force, the explicit rule is a second independently obtained copy of the same version before a later E4 citation. The 03B.6 conflict review also reads unpaired sources as insufficient for E0 completion. That reading stays on the record while this draft is not in force. Research use does not change the binding gate.

## Non-authorization

Nothing here authorizes implementation, a broker connection, a read, an order, paper trading, fault injection, economic posting, reservation release, an economic-finality predicate, an OMS transition, broker dispatch, or live trading.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
