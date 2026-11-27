# TRD-ARCH-03B.6.1 — evidence assurance decision contracts

**Execution date (UTC):** 2026-11-27T13:55:27Z, read from the local clock at preflight. This is not a retrieval timestamp and it does not fill a historical clock that was not stored.  
**Role:** draft normative contracts for a later instruction. `document_role` = `NON_RUNTIME_NON_WIRE`.  
**Status:** `DRAFT_NOT_RATIFIED`.  
**Policy in force:** none of the text below. ARCH-DEC-49 remains binding and unsatisfied. ARCH-DEC-50, ARCH-DEC-59, ARCH-DEC-60, ARCH-DEC-61, and ARCH-DEC-62 remain effective.  
**User selection for contract finalization only:** EAMQ-01 through EAMQ-12 variant C, and EAM-REF-01 through EAM-REF-04. That selection writes these drafts. It does not ratify them, does not allocate an ARCH-DEC, and does not start a stage.  
**Proposed identifiers 63 through 74:** reservations in this prose only. They are not allocated. `ARCH-DEC-63` stays unused. No decision file is added.  
**Supersession:** none is effective. The only supersession text is the draft in [TRD-ARCH-03B6.1-supersession-draft.md](TRD-ARCH-03B6.1-supersession-draft.md), and it does not replace ARCH-DEC-49.  
**Live trading:** NOT AUTHORIZED.  
**Stages E0 through E4:** STOP. The historical protocol checkpoint stays STOP.  
**Reads:** `NO_READS_APPROVED`.  
**This file is not a policy engine, not a canonical type, not a wire contract, and not a schema.**

A selected variant is the alternative letter the user named. A newly proposed detail is wording this instruction adds so the variant can be tested. The two are marked in each contract. Predecessor recommendations that differ from the selected letter stay historical recommendations. They are not withdrawn by editing the 03B.6 files.

## Vocabulary mapping

The 03B.6 model states are left byte-for-byte in [TRD-ARCH-03B6-evidence-assurance-model.md](TRD-ARCH-03B6-evidence-assurance-model.md). This contract proposes a vocabulary beside that file. A row below is an explicit mapping. It is not a silent rename and not an edit of the model.

| Dimension | Predecessor model state | Proposed contract state | Mapping |
| --- | --- | --- | --- |
| A | `UNKNOWN`, `ESTABLISHED`, `REJECTED` | same three words | No rename. |
| I | `UNCHECKED` | `UNCHECKED` | Same. |
| I | `HASH_VERIFIED` | `HASH_VERIFIED` | Same. A hash match is not truth, origin, or an independent path. |
| I | `MISMATCH` | `HASH_MISMATCH` | Explicit rename. Historical prose that says `MISMATCH` for bytes still means this state. |
| I | `BYTES_UNAVAILABLE` | `BYTES_UNAVAILABLE` | Same. The custody label `ARCHIVED_BYTES_NOT_AVAILABLE` maps here and is not an integrity pass. |
| V | `UNKNOWN` | `UNKNOWN` at each unrecorded level | `UNRECORDED` in a historical register is `UNKNOWN`, not `PINNED`. |
| V | `PINNED` | `PINNED` only at a level whose own relationship is fully recorded | A document-version pin without a runtime tuple does not pin the runtime level. |
| V | `CONFLICTING` | `MISMATCH` at the level that disagrees | Explicit rename. `CONFLICTING` remains the predecessor word. |
| V | none | `PARTIALLY_BOUND` | New. Some components of that level are recorded and the level is still not `PINNED`. It is not a synonym of `UNKNOWN`. |
| D | `UNKNOWN` | `UNKNOWN` | Same. |
| D | `NONE` | `NONE` | No qualifying path is on record. `NONE` does not reject the primary artifact. |
| D | `INDEPENDENT_PATH` | `INDEPENDENT_PATH` | Same. Not inferred from a different URL, a different format, or a shared upstream. |
| D | `REJECTED` | not a proposed D state | A rejected relationship stays an edge outcome. It is not renamed to `DEPENDENT_PATH`. If every named relationship is rejected, D stays `NONE`. |
| D | none | `DEPENDENT_PATH` | New. A known shared author, shared upstream, or shared distribution dependency. It is not independence. |
| C | `UNKNOWN` | `UNASSESSED` | Explicit rename. |
| C | `SINGLE_SOURCE` | `SINGLE_SOURCE` | Same. |
| C | `SAME_AUTHOR_CORROBORATED` | not `CORROBORATED` | Shared origin stays `SINGLE_SOURCE` on C and `DEPENDENT_PATH` on D. Content is not independently corroborated. |
| C | `INDEPENDENT_AUTHOR_CORROBORATED` | `CORROBORATED` only when the graph evidence exists | Not a silent rename. No current claim is in this state. |
| C | `CONTRADICTED` | not renamed to `CONFLICTING` | `CONTRADICTED` stays the observation word on B. `CONFLICTING` on C means recorded sources disagree on the claim. |
| B | `NOT_EXECUTED`, `INCONCLUSIVE`, `VERIFIED_WITHIN_SCOPE`, `CONTRADICTED` | same four words | No rename. A scenario plan is not an observation. |

Policy predicates are `TRUE`, `FALSE`, or `UNKNOWN`. There is no score and no compensation. Unknown applicability is `UNKNOWN` and denies. A conflict status of `CLEAR` is an explicit recorded value. Absence of a conflict entry is `UNKNOWN`, not `CLEAR`. An empty or undefined requirement set denies.

## EAMQ-01C — typed records

**Prose reservation:** 63. Not allocated.  
**Selected variant:** C from the 03B.6 approval request: typed artifact, relationship, claim, and observation, each with scope. A, I, and V stay on the artifact. D stays on the relationship. C stays on the claim. B stays on the observation.  
**Newly proposed detail:** stable identifiers and explicit scoped references, with no automatic propagation. A claim-level behavioral summary must reference observations. It must not invent them. A scenario plan remains a plan.

**MUST.** Record an artifact as one obtained body or the known absence of that body. Record a relationship as a directed edge between artifacts. Record a claim as a proposition inside a named scope. Record an observation only for a scenario result inside a named scope. Give each record a stable identifier. Cite another level only by an explicit scoped reference. Keep scope fields absent when the source did not supply them (ARCH-DEC-51).

**MUST NOT.** Copy A, I, V, D, C, or B from one level onto another. Treat a document hash as B. Treat a plan identifier as an observation. Invent an observation to summarize behavior. Overwrite a historical register.

**Scope.** The 29 primaries, 29 pair rows, 27 claims, and 43 scenarios already identified. No new claim and no new scenario.

**Definitions.** Artifact carries A, I, and V. Relationship carries D. Claim carries C. Observation carries B. A plan is an `EMPIRICAL_TEST_PLANNING` record with B explicitly `NOT_EXECUTED`.

**Preconditions.** The historical identifier exists. The projection names the policy version `DRAFT_TRD_ARCH_03B61_NOT_RATIFIED`.

**Postconditions.** The projection can be read beside the historical row. The historical execution and evidence fields are unchanged.

**Failure semantics.** A missing identifier denies use of that record. A propagated value is invalid evidence and denies any purpose that would have relied on it. Reason `INVALID_EVIDENCE`.

**Example.** A synthetic fixture may show I = `HASH_VERIFIED` on an artifact and B = `NOT_EXECUTED` on the scenario that cites it. The claim does not become verified.

**Counterexample.** Setting B = `VERIFIED_WITHIN_SCOPE` because the artifact hash matched. That fixture is rejected.

**Dependencies.** ARCH-DEC-04, ARCH-DEC-51, ARCH-DEC-62. The 03B.6 model levels.

**Source citations.** Approval request heading `## EAMQ-01 — granularity`, alternative C. Model section `## Levels`.

**Migration.** Historical files stay byte-for-byte. This contract appends a projection rule only.

**Tests.** `A03B61-T16`, `A03B61-T21`.

## EAMQ-02C — dimensional states

**Prose reservation:** 64. Not allocated.  
**Selected variant:** C: dimensional states, plus three-valued predicates at the policy boundary, no score, no compensation.  
**Newly proposed detail:** the state lists in the mapping table above, where they differ from the model file. The model file is not edited to match.

**MUST.** Evaluate a purpose only under one named policy version, one explicit evaluation time, and one immutable evidence snapshot. Require every mandatory predicate to be `TRUE` and the conflict status to be `CLEAR`. Deny on missing, unknown, invalid, or contradictory mandatory evidence. Deny on unknown applicability. Deny on an empty or undefined requirement set.

**MUST NOT.** Coerce `UNKNOWN` to `TRUE`. Rename a predecessor state without the mapping table. Use a numeric score. Treat `PARTIALLY_BOUND` as `PINNED`. Treat `DEPENDENT_PATH` as `INDEPENDENT_PATH`. Treat `CORROBORATED` as satisfied by a shared author.

**Scope.** Policy evaluation of the purposes in [TRD-ARCH-03B6.1-purpose-policy-matrix.md](TRD-ARCH-03B6.1-purpose-policy-matrix.md). Not a Rust type in `src`. Not a canonical enum.

**Definitions.** `TRUE`, `FALSE`, and `UNKNOWN` are the only predicate values. `CLEAR` is the only conflict status that satisfies `conflict_status_clear`.

**Preconditions.** The snapshot is immutable for the evaluation. Conditional requirements are resolved to a class before evaluation. An unresolved condition is unknown applicability.

**Postconditions.** The result is suitability or denial, plus reason codes. It is not authorization, not acceptance, and not a stage go.

**Failure semantics.** `UNKNOWN` and `FALSE` both deny a purpose that requires the predicate. They stay different facts. Reason codes include `UNKNOWN_EVIDENCE`, `MISSING_EVIDENCE`, `INVALID_EVIDENCE`, `CONTRADICTORY_EVIDENCE`, `CONFLICT_NOT_CLEAR`, `UNKNOWN_APPLICABILITY`, and `EMPTY_REQUIREMENT_SET`.

**Example.** A synthetic snapshot with I = `HASH_VERIFIED` and A = `UNKNOWN` can satisfy a purpose that does not require authenticity, and it denies a purpose that does.

**Counterexample.** An empty requirement list evaluated as a pass. A conflict field left unset and read as `CLEAR`.

**Dependencies.** ARCH-DEC-40, ARCH-DEC-54, ARCH-DEC-04, ARCH-DEC-47. EAMQ-01C.

**Source citations.** Approval request heading `## EAMQ-02 — state model`, alternative C. Model sections `### A` through `### B` and `## Three-valued predicates`.

**Migration.** Historical words `SECOND_COPY_PENDING`, `NOT_EXECUTED`, `EXTERNAL_EVIDENCE_PENDING`, and `UNRECORDED` stay on the historical rows.

**Tests.** `A03B61-T08`, `A03B61-T10`, `A03B61-T11`, `A03B61-T12`.

## EAMQ-03C — authenticity

**Prose reservation:** 65. Not allocated.  
**Selected variant:** C: a provenance chain plus separate review. Until both exist, A stays `UNKNOWN`.  
**Newly proposed detail:** the chain identifies the publisher, the actual resource, the publication path, the acquisition evidence, and a review that is a separate act. TLS, HTTP, and a name are not enough. The historical label `OFFICIAL_DOCUMENTATION_OBTAINED` is unchanged. No self-acceptance.

**MUST.** Keep A = `UNKNOWN` until a review record, distinct from the download, accepts a chain that names the publishing organization, the actual resource, the publication path, and the acquisition evidence. Record a host signal as a host signal.

**MUST NOT.** Set A = `ESTABLISHED` from a certificate, an HTTP status, a hostname, or a repository username alone. Rewrite `OFFICIAL_DOCUMENTATION_OBTAINED` in the acquisition register or the research register. Let the downloader's own note count as the review. Treat the GitHub certificate or the username `ibkr-campus` as IBG LLC control.

**Scope.** All 29 primaries. Claims do not inherit A.

**Definitions.** Publisher is the organization that issued the text. Actual resource is the body that was stored. Publication path is the path by which that body was published, not only the TLS peer. Acquisition evidence is the retrieval record. Review is a later separate record.

**Preconditions.** The body or its known absence is identified. The historical authenticity string is left in place.

**Postconditions.** Draft A for every current primary stays `UNKNOWN`. The historical label stays `OFFICIAL_DOCUMENTATION_OBTAINED` where that file already says so.

**Failure semantics.** TLS-only evidence is `UNKNOWN`, not `ESTABLISHED` and not `REJECTED`, unless the identity evidence contradicts the claimed publisher. A contradiction of the claimed publisher is `REJECTED`. Reason `AUTHENTICITY_NOT_ESTABLISHED` or `INVALID_EVIDENCE`.

**Example.** The recorded DigiCert subject for `interactivebrokers.com` remains a host signal in this draft. It does not set A = `ESTABLISHED`.

**Counterexample.** A synthetic row whose only identity fact is `CN=github.com` recorded as IBG LLC.

**Dependencies.** ARCH-DEC-48, ARCH-DEC-49, ARCH-DEC-62. The 03B.5.3 adjudication.

**Source citations.** Approval request heading `## EAMQ-03 — authenticity`, alternative C. Conflict review case studies on the GitHub certificate.

**Migration.** No historical authenticity string changes.

**Tests.** `A03B61-T03`, `A03B61-T13`.

## EAMQ-04C and EAM-REF-01 — version binding

**Prose reservation:** 66. Not allocated.  
**Selected variant:** C: document version, publication version, and runtime tuple stay separate and are joined only by a recorded relationship.  
**Newly proposed detail (EAM-REF-01):** document identity/hash is a fourth fact, distinct from document version. A document version may be `PINNED` without a runtime tuple. Where a claim needs the publication relationship, that mapping is proved. A runtime claim requires the full product, API client, platform, operating system, and account-mode tuple and an applicability relationship. A date, a branch name, or a hash is not a substitute. ARCH-DEC-50 is unchanged.

**MUST.** Record document identity, document version, publication release or commit, and the runtime tuple as separate levels, each `UNKNOWN`, `PARTIALLY_BOUND`, `PINNED`, or `MISMATCH`. Pin a level only with an explicit relationship for that level. For a runtime claim, require every tuple component `PINNED` and an applicability relationship to the claim scope.

**MUST NOT.** Invent a version string. Treat a SHA-256, a git commit, a branch name, or a page date as the ARCH-DEC-50 tuple. Transfer a result across tuples. Amend ARCH-DEC-50.

**Scope.** Version facts for the 29 primaries and for any later package. IBKR-CLM-26 and IBKR-SCN-B11 stay unexecuted. Current `document_version` stays `UNRECORDED`, which this contract reads as `UNKNOWN`.

**Definitions.** Document identity is the byte digest. Document version is an edition label of those bytes. Publication version is the release or commit of the channel, plus a demonstrated mapping to the obtained body when the claim needs it. Runtime tuple is the five ARCH-DEC-50 components plus the environment facts that belong to that package.

**Preconditions.** A level that was not observed stays `UNKNOWN`. A partial runtime tuple is `PARTIALLY_BOUND` and is not usable as a runtime claim.

**Postconditions.** Documentary completion may record a planned target scope without inventing runtime values. That record is not an observed tuple. V for every current primary stays `UNKNOWN`.

**Failure semantics.** Missing version on a purpose that requires it is `UNKNOWN` and denies. Disagreeing recorded facts are `MISMATCH` and deny. Reason `VERSION_UNBOUND`.

**Example.** A synthetic documentary snapshot may pin document version and leave the runtime tuple `UNKNOWN`, and still be a candidate for documentary readiness under the matrix. It is not a runtime claim.

**Counterexample.** Using the primary SHA-256 as product, client, platform, OS, and account mode. Using `main` or a date as that tuple.

**Dependencies.** ARCH-DEC-49's retained version requirement, ARCH-DEC-50, ARCH-DEC-60. EAMQ-03C for the publication path.

**Source citations.** Approval request heading `## EAMQ-04 — version binding`, alternative C. Decision file heading `## ARCH-DEC-50`.

**Migration.** Historical `UNRECORDED` stays. No version is backfilled.

**Tests.** `A03B61-T04`, `A03B61-T14`, `A03B61-T15`, `A03B61-T23`, `A03B61-T25`.

## EAMQ-05C and EAM-REF-02 — acquisition independence

**Prose reservation:** 67. Not allocated.  
**Selected variant:** C: an explicit provenance graph. Authorship stays on C. The retrieval path stays on D. Shared upstream is recorded and is not a silent pass. No current pair is marked `INDEPENDENT_PATH`.  
**Newly proposed detail (EAM-REF-02):** the edge types and the qualification rule below. No current pair is upgraded. `INDEPENDENCE_ADJUDICATION_PENDING` stays the reading of binding ARCH-DEC-49.

**MUST.** Record directed edges only with evidence for that edge: `PUBLISHED_BY`, `DERIVED_FROM`, `RETRIEVED_VIA`, `VERSION_OF`, `SUPPORTS`, `CONTRADICTS`. Record unknown dependencies as unknown. Require, before D = `INDEPENDENT_PATH`, a distinct actual retrieval and a demonstrable distribution path. Keep shared origin from corroborating content.

**MUST NOT.** Treat the same URL, an alternate format of the same bytes, a cache replay, an unverified mirror, an HTTP 404, or an unknown path as `INDEPENDENT_PATH`. Infer that another host would have supplied bytes that this host did not. Upgrade any of the 29 pair rows. Decide the pending independence reading of binding ARCH-DEC-49.

**Scope.** All 29 pair rows, especially `SRC-03B51-001`, `SRC-03B51-003`, `SRC-03B51-004`, and `SRC-03B51-008`.

**Definitions.** `PUBLISHED_BY` names the publisher. `DERIVED_FROM` names an upstream body. `RETRIEVED_VIA` names the acquisition path. `VERSION_OF` names the publication or document version relationship. `SUPPORTS` and `CONTRADICTS` cite the claim and the passage or observation. `DEPENDENT_PATH` means the shared dependency is known.

**Preconditions.** Each edge cites stored evidence or is explicitly unknown. A 404 response is evidence of that response, not of a document body.

**Postconditions.** Every current primary stays D = `NONE` and `SECOND_COPY_PENDING`. `verified_pair_count` stays 0.

**Failure semantics.** A shared upstream is `DEPENDENT_PATH` or stays `UNKNOWN` if the dependency was not assessed. Neither is `INDEPENDENT_PATH`. A rejected edge leaves D = `NONE`. Reason `SECOND_COPY_UNSATISFIED` when a classified requirement demanded a qualifying path and the path is absent.

**Example.** Two synthetic artifacts with different retrieval records and a demonstrated path may be proposed as `INDEPENDENT_PATH` inside a fixture labeled synthetic. That fixture is not one of the 29 rows.

**Counterexample.** The same-URL repeat and the same-origin alternate format on `SRC-03B51-008`. The three GitHub HTTP 404 responses. An upstream file without a version relationship.

**Dependencies.** Binding ARCH-DEC-49. The frozen adjudication `TRD-ARCH-03B5.3-independence-adjudication.md`. EAMQ-03C and EAMQ-04C.

**Source citations.** Approval request heading `## EAMQ-05 — acquisition independence`, alternative C. Pair evaluation `pair_status` = `SECOND_COPY_PENDING`.

**Migration.** Pair status stays in the historical JSON. This draft repeats D = `NONE`.

**Tests.** `A03B61-T05`, `A03B61-T06`, `A03B61-T07`.

## EAMQ-06C and EAM-REF-03 — proposed future of ARCH-DEC-49

**Prose reservation:** 68. Not allocated.  
**Selected variant:** C: purpose-dependent policy, which the approval request marks `REQUIRES_EXPLICIT_SUPERSESSION`.  
**Newly proposed detail (EAM-REF-03):** the exact replacement in the supersession draft and the thresholds in the purpose matrix. The predecessor recommendation was A, not C. This selection does not adopt A, and it does not put C in force.

**MUST.** Leave the historical ARCH-DEC-49 text and its file hash unchanged. Quote the old clauses and map each obligation to retained or proposed-replaced, as the supersession draft does. Preserve official provenance, relevant version, archive, and audit requirements. Propose replacing only the universal second-copy obligation for E0 completion and E4 citation with a requirement-specific obligation. Classify a requirement before assessment. Keep `UNCLASSIFIED` as a denial. Deny a blanket waiver.

**MUST NOT.** Treat this file as an effective supersession. Satisfy `arch_dec_49_satisfied`. Waive the second copy for every requirement. Change ARCH-DEC-50, ARCH-DEC-59, ARCH-DEC-60, ARCH-DEC-61, or ARCH-DEC-62. Silently amend ARCH-DEC-52 or ARCH-DEC-53, which cite obtained text under ARCH-DEC-49. Select a class because a second copy is or is not on disk.

**Scope.** E0 documentary completion and E4 citation only, and only after a later ratification that this record does not perform. Research use under the binding rule stays research.

**Definitions.** `SINGLE_OFFICIAL_ALLOWED` and `SECOND_COPY_REQUIRED` are proposed classes. Until user approval, the effective class is `UNCLASSIFIED`.

**Preconditions.** A later ratification would have to be a later instruction and a later commit (ARCH-DEC-62), and it would have to approve the conflict list in the supersession draft. Those acts are absent.

**Postconditions.** ARCH-DEC-49 remains binding. All 29 primaries remain insufficient for E0 completion and for an E4 citation under that binding text. `arch_dec_49_satisfied` stays false.

**Failure semantics.** Using the proposed thresholds as if they were in force is a self-approval and denies. Reason `SELF_APPROVAL`.

**Example.** The supersession draft quotes the German decision sentence and marks the second-copy clause `PROPOSED_REPLACEMENT_NOT_EFFECTIVE`.

**Counterexample.** Setting `arch_dec_49_satisfied` true because a requirement was classified `SINGLE_OFFICIAL_ALLOWED`.

**Dependencies.** ARCH-DEC-49, ARCH-DEC-52, ARCH-DEC-62, ARCH-DEC-48. The purpose matrix section on thresholds.

**Source citations.** Approval request heading `## EAMQ-06 — future of ARCH-DEC-49`, alternative C, including the paragraph that begins `Under C, after a future supersession only`.

**Migration.** None. The decision file hash stays `5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648`.

**Tests.** `A03B61-T08`, `A03B61-T19`, `A03B61-T22`.

## EAMQ-07C — conflicts

**Prose reservation:** 69. Not allocated.  
**Selected variant:** C: scoped quarantine, append-only adjudication, conservative escalation.  
**Newly proposed detail:** unknown conflict applicability denies. The preserved disputes are the `orderId` wording, the execution-coverage windows, the `permId` zero versus missing or null dispute, and the open XC findings. Originals stay. The stop marker grants no role and no operational privilege.

**MUST.** Quarantine the disputed proposition inside its scope. Retain both originals. Append an adjudication that names its scope and its evidence. Stop the affected later stage on unexpected behavior. Deny when conflict applicability is unknown. Keep the named disputes open until an appended adjudication clears them.

**MUST NOT.** Delete or rewrite an original. Clear a conflict because no row mentioned it. Promote IBKR-CLM-01, IBKR-CLM-04, or IBKR-CLM-11 to `CONTRADICTED` or to a resolved claim. Grant a role, a reset, a post, a release, or a dispatch. Close `XC-01`, `XC-08-IBKR`, `XC-02-PRED`, `XC-03-MATRIX`, or the operational remainder of `XC-04`.

**Scope.** The three claims named above, and any later use whose applicability to those disputes is unknown. Unaffected levels keep their own states.

**Definitions.** Conflict status is `CLEAR`, `NOT_CLEAR`, or `UNKNOWN`. `NOT_CLEAR` is an open or quarantined dispute. `UNKNOWN` is missing or unassessed applicability. Only `CLEAR` passes.

**Preconditions.** The historical limitation text stays in the research register.

**Postconditions.** Those three claims stay an unresolved documentation conflict. Their execution stays `NOT_EXECUTED`.

**Failure semantics.** Unknown applicability denies even when other predicates are `TRUE`. Reason `UNKNOWN_APPLICABILITY` or `CONFLICT_NOT_CLEAR`.

**Example.** A byte-integrity check of a page may stay on I while the claim that quotes the disputed sentence stays `NOT_CLEAR`.

**Counterexample.** Equating a missing `permId`, a null `permId`, and zero. Choosing one execution window as the broker rule.

**Dependencies.** ARCH-DEC-38, ARCH-DEC-47, ARCH-DEC-16, ARCH-DEC-26, ARCH-DEC-61. EAMQ-01C.

**Source citations.** Approval request heading `## EAMQ-07 — conflicts`, alternative C. Research-register limitations for IBKR-CLM-01, IBKR-CLM-04, and IBKR-CLM-11.

**Migration.** No historical limitation text is edited.

**Tests.** `A03B61-T11`, `A03B61-T12`.

## EAMQ-08C and EAM-REF-04 — revalidation

**Prose reservation:** 70. Not allocated.  
**Selected variant:** C from the approval request would allow purpose-dependent events, and it says a purpose that survived a tuple change would require supersession.  
**Newly proposed detail (EAM-REF-04):** additive event-based revalidation that does not supersede ARCH-DEC-60. A change of product, API client, platform, operating system, or account mode always requires a new runtime package. Additional proposed events are a source or version change, an integrity failure, a conflict discovery, and a policy change. Historical scope is preserved. Only current applicability is invalidated. There is no calendar cadence and no scheduled job.

**MUST.** Invalidate current applicability of an external claim when any mandatory ARCH-DEC-60 tuple component changes, and require a new package and a new decision. Preserve the historical record of the old scope. On the additional events, invalidate current applicability of the affected use and keep the old bytes.

**MUST NOT.** Invent a number of days, weeks, or releases. Schedule a job. Let a purpose label keep an old tuple in force. Supersede ARCH-DEC-60. Backfill a timestamp onto a predecessor commit.

**Scope.** Later packages. IBKR-CLM-26 and IBKR-SCN-B11 stay `NOT_EXECUTED`. The current 29 stay unpinned.

**Definitions.** Current applicability is whether the named use still fits the pinned tuple and the policy version. Historical scope is the scope written on the old package, which stays readable.

**Preconditions.** The old package's tuple is either pinned or explicitly `UNRECORDED`. An unrecorded tuple cannot be reused as if it were current.

**Postconditions.** Freshness for the current primaries stays `UNKNOWN` because the tuple is `UNRECORDED`. No revalidation run occurs.

**Failure semantics.** A tuple change with `scope_current` forced to `TRUE` by a purpose name is `FALSE` and denies. Reason `TUPLE_CHANGE_REQUIRES_NEW_PACKAGE`.

**Example.** A synthetic old package pinned to tuple T1 becomes inapplicable when the fixture changes the OS component. The old row remains as history.

**Counterexample.** A research label, a documentary label, or an E0 label that keeps T1's external claim on T2.

**Dependencies.** ARCH-DEC-60, ARCH-DEC-50. EAMQ-04C.

**Source citations.** Approval request heading `## EAMQ-08 — freshness`, alternative C and the sentence that marks survival of a tuple change `REQUIRES_EXPLICIT_SUPERSESSION`. Decision file heading `## ARCH-DEC-60`.

**Migration.** None. No cadence is added to the model file.

**Tests.** `A03B61-T15`, `A03B61-T25`.

## EAMQ-09C — custody

**Prose reservation:** 71. Not allocated.  
**Selected variant:** C: a written custody policy, with no bytes moved.  
**Newly proposed detail:** the requirement list below. Concrete storage, keys, retention duration, and a named custodian remain later decisions. No storage action is taken. The existing local public-doc zip is unencrypted and has no remote backup. Missing bytes fail closed.

**MUST.** Require, for a later store that does not yet exist: immutable originals, hashes and manifests, least privilege, encryption at rest and in transit for confidential evidence, a separated redundant backup, a verified restore, a named custodian, a retention rule, and controlled deletion. Fail closed when the bytes to be checked are absent. Keep contradictory originals (ARCH-DEC-38, ARCH-DEC-59).

**MUST NOT.** Encrypt, copy, upload, or delete the current zip in this task. Commit the zip or a broker payload. Invent a custodian, a key, a duration, or a location. Treat the local unencrypted zip as a completed custody control. Replace missing bytes.

**Scope.** The documentation zip at `research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip`, 736238 bytes, SHA-256 `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e`, when the worktree has it. A checkout without those bytes is `BYTES_UNAVAILABLE`. Broker raw payloads remain outside Git and are not created here (ARCH-DEC-59).

**Definitions.** Confidential evidence includes later raw payloads and secrets. The public-doc zip is not a broker payload. It is still unencrypted and local. Custodian, retention, and remote backup stay `UNRECORDED`.

**Preconditions.** A hash check uses the bytes on hand. Absence is a result, not a prompt to fetch.

**Postconditions.** The zip bytes and the sidecar are unchanged. No backup is claimed.

**Failure semantics.** Missing bytes deny every purpose that requires `bytes_hash_verified`. A tampered body is `HASH_MISMATCH` and denies. Reason `INTEGRITY_FAILED` or `MISSING_EVIDENCE`.

**Example.** This worktree can record I = `HASH_VERIFIED` for the 29 primary bodies because the bytes matched. That record is not origin and not custody completion.

**Counterexample.** A missing `research-archive/` directory reported as `HASH_VERIFIED`. A plan to upload the zip during this task.

**Dependencies.** ARCH-DEC-59. `TRD-ARCH-03B5.2-archive-custody.md`.

**Source citations.** Approval request heading `## EAMQ-09 — custody`, alternative C. 03B.6 report paragraph on the 736238-byte zip.

**Migration.** The custody tool is unchanged. The package hash is unchanged.

**Tests.** `A03B61-T01`, `A03B61-T02`.

## EAMQ-10C — empirical packages

**Prose reservation:** 72. Not allocated.  
**Selected variant:** C: reproducible packages with oracle limits and counterevidence. `VERIFIED_WITHIN_SCOPE` still would not be a universal guarantee, a stage go, or ratification.  
**Newly proposed detail:** the package contents below. No fixed repetition count is invented. Finite observations do not establish universal uniqueness, completeness, finality, or availability. A synthetic fixture is never empirical.

**MUST.** Before B = `VERIFIED_WITHIN_SCOPE`, require a package that records an authorization reference for the original capture, the exact runtime tuple, the scenario, the prerequisites, the raw observation, timestamps, the oracle, the limits, the counterevidence search, the repetition rationale, and a separate review. Keep the oracle limit on the result. State that capture completeness is not broker completeness when a snapshot is involved (ARCH-DEC-54).

**MUST NOT.** Invent a repetition count. Treat one observation as uniqueness, completeness, finality, or availability. Treat a synthetic fixture as an empirical observation. Execute a scenario in this task. Let an empirical note rewrite a document status or book a correction.

**Scope.** All 27 claims and all 43 scenarios. All stay `NOT_EXECUTED` and `EXTERNAL_EVIDENCE_PENDING`.

**Definitions.** A raw observation is stored bytes from a real capture. A synthetic observation is labeled `SYNTHETIC_NOT_EXTERNAL` and cannot satisfy an empirical package. Repetition rationale is the reason a later package would repeat or not repeat. It is not a number chosen here.

**Preconditions.** The scenario identifier is the planned scenario. B is `NOT_EXECUTED` until a package exists.

**Postconditions.** No row moves to `VERIFIED_WITHIN_SCOPE`. No universal guarantee is stated.

**Failure semantics.** An absent package denies a runtime assertion. A synthetic observation denies it. A result that claims uniqueness, completeness, finality, or global availability from a finite run is invalid. Reason `EMPIRICAL_PACKAGE_ABSENT`, `SYNTHETIC_NOT_EMPIRICAL`, or `UNIVERSAL_GUARANTEE_FORBIDDEN`.

**Example.** A synthetic planning record names IBKR-SCN-B11, an oracle limit, and `NOT_EXECUTED`. That record is planning, not a run.

**Counterexample.** A fixture labeled synthetic used as broker behavior. A single payload used as a UNIQUE index.

**Dependencies.** ARCH-DEC-54, ARCH-DEC-55, ARCH-DEC-14, ARCH-DEC-17, ARCH-DEC-48, ARCH-DEC-62. EAMQ-04C for the tuple.

**Source citations.** Approval request heading `## EAMQ-10 — empirical evidence`, alternative C. Protocol section `## Capture completeness and broker completeness`.

**Migration.** The corroboration file stays the historical execution record.

**Tests.** `A03B61-T16`, `A03B61-T17`, `A03B61-T18`, `A03B61-T24`.

## EAMQ-11C — governance

**Prose reservation:** 73. Not allocated.  
**Selected variant:** C: versioned policy, review, and authorization records. The accepter is not the capture commit. No role gains reset, post, release, or dispatch.  
**Newly proposed detail:** policy, capture, review, ratification, and authorization records are five distinct records. Acceptance needs a later explicit instruction and a later commit. Evidence identifiers and the capture commit are referenced. ADFR approval stays separately named and dated. Approval is not circular.

**MUST.** Keep policy text, capture, review, ratification, and authorization as separate records. Require a later dated user instruction and a later commit before acceptance of named evidence. Cite the evidence identifiers and the capture commit from that later commit. Keep ADFR `verification` at `NOT_VERIFIED` until an approval that names the row under ARCH-DEC-07. Deny when the reviewer is the capture act.

**MUST NOT.** Approve this draft in this commit. Grant a role that can post, reset, release, or dispatch. Infer authorization from suitability. Let a review note in the capture package count as ratification. Let acceptance of evidence authorize implementation or live trading. Let an evidence evaluator emit `OPERATIONAL_AUTHORIZATION`.

**Scope.** EAMQ-01 through EAMQ-12 and any later use of the 29, 27, and 43 identifiers. `XC-09-RESET` stays OPEN.

**Definitions.** Policy is the versioned rule. Capture stores artifacts and does not accept them. Review is a separate reading. Ratification is the later user decision that accepts named evidence. Authorization is a further decision that names an action. ADFR approval is none of those five unless a later record says it is the ARCH-DEC-07 act for a named row.

**Preconditions.** The capture commit exists before the acceptance commit. The acceptance commit names the policy version.

**Postconditions.** This commit captures a draft. It is not the review, not the ratification, and not the authorization. ADFR stays 78 entries, every `verification` value `NOT_VERIFIED`. `ADFR-CROSS-005` stays superseded by `ADFR-CR-B10-001`.

**Failure semantics.** Self-approval denies ratification and denies operational authorization. All evidence predicates `TRUE` with no authorization record still yields authorization false. Reason `SELF_APPROVAL` or `AUTHORIZATION_NOT_INFERRED`.

**Example.** A synthetic fixture with every evidence predicate `TRUE` remains `NOT_AUTHORIZED` for every stage.

**Counterexample.** This file declaring the drafts accepted. A stop marker used as an operator role.

**Dependencies.** ARCH-DEC-62, ARCH-DEC-61, ARCH-DEC-33, ARCH-DEC-07, ARCH-DEC-46.

**Source citations.** Approval request heading `## EAMQ-11 — governance`, alternative C. Decision file headings `## ARCH-DEC-61` and `## ARCH-DEC-62`.

**Migration.** A later acceptance would be a new instruction and a new commit. It would not amend this commit in place.

**Tests.** `A03B61-T13`, `A03B61-T19`, `A03B61-T20`.

## EAMQ-12C — projection

**Prose reservation:** 74. Not allocated.  
**Selected variant:** C: a versioned append-only projection, ratified only by a later explicit decision.  
**Newly proposed detail:** the projection references original identifiers and hashes, the policy version, the evaluation time, the reviewer, and the predecessor projection. It does not rewrite history, publish canonical types, or migrate a database. Historical statuses stay.

**MUST.** Write new draft files that cite the historical path, the historical hash, and the original identifier. Name policy version `DRAFT_TRD_ARCH_03B61_NOT_RATIFIED`, the evaluation time, and the predecessor projection `TRD-ARCH-03B6-draft-traceability.json`. Refuse to change a historical status field.

**MUST NOT.** Rewrite the 03B.5 registers, the decision files, the registry, the manifest, ADFR, or the protocol. Allocate ARCH-DEC-63. Publish a schema. Run a database migration. Set a historical row to verified, executed, or accepted.

**Scope.** The projection files named in the 03B.6.1 report. The historical statuses listed in the conflict-traceability file.

**Definitions.** Append-only here means a new file beside the old file. It does not mean an update in place. Reviewer on this draft is the capture record itself, which is not an acceptance.

**Preconditions.** Protected hashes match the predecessor before the new files are added.

**Postconditions.** Protected hashes still match after the new files exist. Counts stay 29 primaries, 29 pair rows, 27 claims, 43 scenarios, 78 ADFR rows, and 12 manifest sources. Statuses stay as recorded in the predecessor.

**Failure semantics.** A changed protected hash is a failed custody check and stops the draft from claiming those inputs. Reason `HISTORICAL_OVERWRITE_FORBIDDEN`.

**Example.** The new JSON repeats `pair_status` = `SECOND_COPY_PENDING` and does not write `VERIFIED_PAIR`.

**Counterexample.** Editing `hypothesis_status` inside the research register so that a hypothesis becomes documented.

**Dependencies.** ARCH-DEC-08, ARCH-DEC-62. EAMQ-01C and EAMQ-11C.

**Source citations.** Approval request heading `## EAMQ-12 — migration`, alternative C.

**Migration.** The allowlist in `crates/trading-domain/tests/registry_skeleton.rs` gains two draft JSON paths because that test rejects unexpected JSON under `contracts/`. The allowlist line is not a registry publication.

**Tests.** `A03B61-T21`, `A03B61-T22`.

## What these contracts do not do

They do not implement an evaluator in `src`. They do not open a socket. They do not authorize a read, a connection, an order, fault injection, economic posting, reservation release, an economic-finality predicate, an OMS transition, or broker dispatch. They do not verify IBKR behavior. A passing documentation fixture is not evidence promotion.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
