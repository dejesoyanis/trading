# TRD-ARCH-03B.6.1.1 — revised evidence assurance decision contracts

**Execution date (UTC):** 2026-11-27T14:38:30Z. The classification rubric was written earlier the same day at 2026-11-27T14:35:44Z. Neither clock is a retrieval timestamp.
**Role:** revised draft. `document_role` = `NON_RUNTIME_NON_WIRE`.
**Status:** `DRAFT_NOT_RATIFIED`.
**Policy label:** `DRAFT_TRD_ARCH_03B611_NOT_RATIFIED`. Not in force.
**Predecessor drafts:** the seven TRD-ARCH-03B.6.1 files stay byte-identical. This file proposes to supersede those drafts only, and that proposal is not effective.
**Rubric SHA-256:** `c5801ac7fd7a9775d31c951ee882b63b69415ed7f340e344abf2b98fd71d2e54` (7568 bytes), frozen before row assignment.
**ARCH-DEC-49:** binding and unsatisfied. `arch_dec_49_satisfied` stays false.
**ARCH-DEC-50, ARCH-DEC-59, ARCH-DEC-60, ARCH-DEC-61, ARCH-DEC-62:** unchanged and effective.
**Proposed identifiers 63 through 74:** prose reservations only. `ARCH-DEC-63` stays unused.
**Live trading:** NOT AUTHORIZED. **Reads:** `NO_READS_APPROVED`. **Stages E0 through E4:** STOP.

**User selection carried forward, still not a ratification:** IBKRSRCQ-01 C for design, EAMQ-01 through EAMQ-12 variant C, EAM-REF-01 through EAM-REF-04, and EAM-FQ-01 through EAM-FQ-08 variant B. FQ-01B through FQ-08B correct the 03B.6.1 drafts. They do not ratify them.

Every changed independence sentence in EAMQ-05C traces to EAM-REF-02 and FQ-01B. Every changed scope sentence in EAMQ-04C and EAMQ-08C traces to EAM-REF-01, EAM-REF-04, and FQ-02B.

## Shared corrections F01 through F08

### F01 / FQ-01B — independence

Authorship, content lineage, publication path, and actual acquisition path are separate facts. Same author or a common upstream, by itself, does not make D `DEPENDENT_PATH`. Neither fact makes D `INDEPENDENT_PATH`. Record shared dependencies and the specific failure domain the independent retrieval is intended to address.

D = `INDEPENDENT_PATH` requires demonstrably distinct actual acquisition paths for that defined failure domain, a documented relationship, and a separate review. An unknown dependency or an unknown path yields `UNKNOWN`. A known relevant dependency yields `DEPENDENT_PATH`. `NONE` means no second acquisition. A same-URL repeat, a content-negotiation alias, and a same-origin alternate format do not qualify. A different URL or host, by itself, does not qualify.

Independent content corroboration requires independently originated support of the proposition. Copies of one authored assertion cannot establish it. Same author, by itself, does not erase other independent sources in a claim's evidence set. A rejected candidate edge is an edge outcome. It is not a D state. If no second acquisition remains, D stays `NONE`.

No GitHub HTTP 404, unverified owner, same-URL repeat, or any of the 29 actual pairs is promoted. Synthetic positive, labeled `SYNTHETIC_NOT_EXTERNAL`: same author, proved distinct distribution and retrieval paths, D `INDEPENDENT_PATH` for the specified retrieval risk, C `SINGLE_SOURCE`. Synthetic negative: same upstream with a shared relevant failure domain is `DEPENDENT_PATH`; unknown paths are `UNKNOWN`; a same-URL repeat is not independent; same author with no path proof is neither `DEPENDENT_PATH` nor `INDEPENDENT_PATH`.

### F02 / FQ-02B — scope and version

`scope_current` is withdrawn as a predicate. The revised predicates are `documentary_scope_current`, `runtime_scope_current`, and `proposed_scope_defined`. Document identity, publication identity, and the runtime tuple are separate. `PINNED` is typed by scope. It is not a global flag. A hash identifies bytes. It is not a publication version. A publication mapping requires proof. A branch name or a date is not that proof.

Documentary scope can be current for an explicitly identified edition without an observed runtime tuple. Do not assert that the vendor's current publication is that edition without evidence. Runtime scope requires the full pinned product, API client, platform, operating system, and account-mode tuple, and the applicable package. Any tuple change requires a new package under ARCH-DEC-60. Historical evidence stays scoped to its original tuple. E0 requires documentary scope only. It requires no empirical test and no broker probe. Planning may use a proposed tuple with unknown components marked unknown. That record is not runtime readiness.

Revalidation stays additive and event-based. There is no calendar cadence. A document change, a relevant publication change, a new conflict, a hash mismatch, and a policy change trigger reassessment of the affected use. They do not execute a test. Every predicate, scope, and applicability is `TRUE`, `FALSE`, or `UNKNOWN`. Unknown applicability denies where the predicate is mandatory.

Keep these words distinct. They are not a canonical enum. `UNKNOWN` is an unrecorded fact. `UNASSESSED` is a review that has not been done. `PARTIALLY_BOUND` means some components of that scope are recorded and the scope is still not `PINNED`. `MISMATCH` means recorded facts in that scope disagree. `HASH_MISMATCH` means the bytes differ from the recorded digest. `BYTES_UNAVAILABLE` means the body is not available to check.

### F03 / FQ-03B — empirical support

`empirical_package_present`, `empirical_package_qualified`, and `empirical_result_supports_assertion` are three predicates. A qualified package requires an authorized original capture, actual non-synthetic observations, a pinned tuple, scenario and claim identifiers, provenance, available verified bytes, reproducibility conditions, an oracle and its limits, a counterevidence assessment, and a separate review. This draft does not require anyone to invent counterevidence. Record the search or the assessment, and its limitations.

A positive behavioral assertion requires an actual result that supports the exact proposition and scope, with B = `VERIFIED_WITHIN_SCOPE`. `INCONCLUSIVE`, `CONTRADICTED`, and `NOT_EXECUTED` cannot support that positive assertion. A negative-result citation is a different assertion type. It may report an observed counterexample or an inconclusive result when the same quality and scope checks hold. It does not promote the contradicted claim.

Absence of a counterexample is not universal uniqueness, completeness, finality, safe retry, writer isolation, or availability. A synthetic fixture is never external evidence. This task makes no new observation and no empirical evaluation of an actual claim.

### F04 / FQ-04B — conflict research

`RESEARCH_REFERENCE` may discuss an unresolved or unknown conflict only with explicit uncertainty, conflict references, source limitations, and a non-ratifying, non-empirical label. It makes no positive assertion of the disputed proposition. `research_conflict_disclosed` is not `conflict_status_clear`.

Research of missing evidence may cite metadata only, and it says `BYTES_UNAVAILABLE`. It does not quote unseen text and it does not claim integrity. Byte-based research requires available verified bytes and a traceable source. Every assertive purpose requires a clear relevant conflict status. `UNKNOWN` denies. Quarantine the scoped claim, preserve the originals, append an adjudication, and require a separate review. A second copy does not clear a substantive conflict. An escalation marker grants no privilege. Unexpected behavior halts the applicable future stage under ARCH-DEC-61. Research suitability does not authorize a fetch, a broker operation, or E0 completion.

### F05 / FQ-05B — second copy qualification

For `SECOND_COPY_REQUIRED`, both actual official bodies independently satisfy reviewed authenticity, available original bytes, expected hash verification, a retrieval record and date, relevant document and publication version binding, passage and scope mapping, limitations, and a separate review. Version equivalence must be proved. An equal hash is not enough. A different hash is not enough. The acquisitions are distinct events, and the path is a qualified independent path for the specified failure domain. If the formats differ, record a reviewed equivalence and preserve the originals. Do not normalize current evidence.

Unknown applicability, unknown version equivalence, an unknown path, or missing bytes denies. `SINGLE_OFFICIAL_ALLOWED` requires the primary to be fully qualified and the class to be explicitly approved. No second copy is required only for that purpose. `UNCLASSIFIED` denies. A second copy is neither independent authorship nor empirical confirmation, and it cannot clear a substantive conflict. A test rejects a bad second copy when the first is perfect, and a bad first copy when the second is perfect.

### F06 / FQ-06B — normative dependency

The exact binding clauses are quoted in the revised supersession draft, with path, heading, and hash. The explicit ARCH-DEC-49 second-copy wording is the E4 sentence. The reading that the same gate blocks E0 completion is a historical interpretation in the 03B.6 conflict review. It is not the German decision sentence. The proposed replacement covers only the second-copy obligation, by purpose-specific approved requirements. Obtained official versioned text, the retrieval date, the ban on invention, and the ban on empirical inference stay. ARCH-DEC-52 and ARCH-DEC-53 are not silently reinterpreted. ARCH-DEC-50, ARCH-DEC-59, ARCH-DEC-60, ARCH-DEC-61, ARCH-DEC-62, and the other binding safety obligations stay. No new effective decision is made. Original files are not edited. `arch_dec_49_satisfied` is never true in this draft.

### F07 / FQ-07B — classification

The rubric was hashed before rows were assigned. Requirements do not follow availability. R, C, B, and K are independent. Required class, achieved state, applicability, and approval stay separate. Effective class remains `UNCLASSIFIED`. The seven disputed rows stay disputed.

### F08 / FQ-08B — inventory

T-01 through T-14 stay historical topics. The coverage review does not freeze the inventory. Missing or unknown required coverage denies E0. No new scenario is executed and no claim is promoted.

## EAMQ-01C — typed records

**Prose reservation:** 63. Not allocated. **Fix carried:** none changes the level split. F01 keeps authorship on content and acquisition on the relationship.

**MUST.** Record an artifact, a relationship, a claim, and an observation as separate records with stable identifiers and explicit scoped references. Keep scope fields absent when the source did not supply them (ARCH-DEC-51).

**MUST NOT.** Copy A, I, V, D, C, or B from one level onto another. Treat a hash as behavior. Invent an observation. Overwrite a historical register.

**Failure semantics.** A missing identifier denies use. A propagated value is `INVALID_EVIDENCE`.

**Dependencies.** ARCH-DEC-04, ARCH-DEC-51, ARCH-DEC-62.

## EAMQ-02C — dimensional states

**Prose reservation:** 64. Not allocated. **Fix carried:** F02's three-valued predicates and the distinct words `UNKNOWN`, `UNASSESSED`, `PARTIALLY_BOUND`, `MISMATCH`, `HASH_MISMATCH`, and `BYTES_UNAVAILABLE`.

**MUST.** Evaluate one named policy version, one explicit evaluation time, and one immutable snapshot. Require every applicable required predicate to be `TRUE`. Deny on an empty or undefined requirement set, on unknown applicability where the predicate is mandatory, and on an unclassified required dimension.

**MUST NOT.** Coerce `UNKNOWN` to `TRUE`. Use a score. Treat `PARTIALLY_BOUND` as `PINNED`. Treat `DEPENDENT_PATH` as `INDEPENDENT_PATH`. Publish a canonical enum.

**Failure semantics.** `UNKNOWN` and `FALSE` both deny and stay different facts. Reason codes include `UNKNOWN_EVIDENCE`, `EMPTY_REQUIREMENT_SET`, `UNKNOWN_APPLICABILITY`, and `UNCLASSIFIED_REQUIREMENT`.

**Dependencies.** ARCH-DEC-40, ARCH-DEC-54, ARCH-DEC-04, ARCH-DEC-47. EAMQ-01C.

## EAMQ-03C — authenticity

**Prose reservation:** 65. Not allocated.

**MUST.** Keep A = `UNKNOWN` until a review distinct from the download accepts a chain that names the publishing organization, the actual resource, the publication path, and the acquisition evidence.

**MUST NOT.** Set A = `ESTABLISHED` from a certificate, an HTTP status, a hostname, or a repository username alone. Treat the GitHub certificate or the username `ibkr-campus` as publisher control. Rewrite `OFFICIAL_DOCUMENTATION_OBTAINED`.

**Failure semantics.** TLS-only evidence stays `UNKNOWN`. A contradiction of the claimed publisher is `REJECTED`. Reason `AUTHENTICITY_NOT_ESTABLISHED`.

**Dependencies.** ARCH-DEC-48, ARCH-DEC-49, ARCH-DEC-62.

## EAMQ-04C and EAM-REF-01 — version binding

**Prose reservation:** 66. Not allocated. **Fix carried:** F02 / FQ-02B. This section traces to EAM-REF-01.

**MUST.** Record document identity, publication identity, and the runtime tuple as separate facts. Type `PINNED` by the scope being pinned. Let a hash identify bytes only. Prove a publication mapping. Allow `documentary_scope_current` for an identified edition with the runtime tuple unknown. Require `runtime_scope_current` only for a runtime assertion, and only with the full ARCH-DEC-50 tuple and the applicable package.

**MUST NOT.** Invent a version. Treat a SHA-256, a git commit, a branch name, or a page date as the tuple or as the publication version. Assert that an edition is the vendor's current publication without evidence. Transfer a result across tuples. Amend ARCH-DEC-50.

**Definitions.** `proposed_scope_defined` means a planning record names the intended tuple and marks unknown components unknown. It is not an observation and it is not `runtime_scope_current`.

**Failure semantics.** Missing required version is `UNKNOWN` and denies. Disagreeing facts are `MISMATCH` and deny. Reason `VERSION_UNBOUND`, `HASH_IS_NOT_VERSION`, or `PUBLICATION_MAPPING_UNPROVED`.

**Example.** A synthetic documentary snapshot may pin document scope and leave the runtime tuple `UNKNOWN` and still be a hypothetical candidate for documentary readiness. It is not a runtime claim.

**Counterexample.** Using the primary SHA-256, `main`, or a date as product, client, platform, OS, and account mode.

**Dependencies.** ARCH-DEC-50, ARCH-DEC-60. EAMQ-03C.

## EAMQ-05C and EAM-REF-02 — acquisition independence

**Prose reservation:** 67. Not allocated. **Fix carried:** F01 / FQ-01B. Every rule in this section traces to EAM-REF-02 and FQ-01B.

**MUST.** Apply the F01 rules above. Record the failure domain on any proposed `INDEPENDENT_PATH`. Keep the 29 pair rows at D = `NONE` and `SECOND_COPY_PENDING`. Leave `INDEPENDENCE_ADJUDICATION_PENDING` as the reading of binding ARCH-DEC-49.

**MUST NOT.** Infer `DEPENDENT_PATH` from same author alone or from a common upstream alone. Infer `INDEPENDENT_PATH` from either fact, from a different host, from a same-URL repeat, from a content-negotiation alias, or from a same-origin alternate format. Promote a GitHub HTTP 404, an unverified owner, or any actual pair. Rename a rejected candidate edge into a D state.

**Postconditions.** `verified_pair_count` stays 0. No actual pair changes.

**Failure semantics.** A known relevant dependency is `DEPENDENT_PATH`. An unknown dependency or an unknown path is `UNKNOWN`. No second acquisition is `NONE`. Reason `PATH_NOT_INDEPENDENT`, `SAME_URL_REPEAT`, `CONTENT_NEGOTIATION_ALIAS`, `SAME_ORIGIN_ALTERNATE_FORMAT`, `DIFFERENT_HOST_NOT_SUFFICIENT`, `GITHUB_404_NOT_A_BODY`, `SAME_AUTHOR_NOT_INDEPENDENCE`, `UPSTREAM_ALONE_NOT_DEPENDENCE`, or `REJECTED_EDGE_NOT_D_STATE`.

**Example.** Synthetic positive: same author, proved distinct distribution and retrieval paths, D independent for the specified retrieval risk, C single source.

**Counterexample.** Synthetic negative: shared relevant upstream, unknown paths, same-URL repeat, or same author without path proof.

**Dependencies.** Binding ARCH-DEC-49. `TRD-ARCH-03B5.3-independence-adjudication.md`. EAMQ-03C and EAMQ-04C.

## EAMQ-06C and EAM-REF-03 — proposed future of the second-copy obligation

**Prose reservation:** 68. Not allocated. **Fix carried:** F05 / FQ-05B and F06 / FQ-06B.

**MUST.** Leave the historical decision file unchanged, hash `5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648`. Quote the old clauses in the supersession draft. Replace, as a proposal only, the second-copy obligation with purpose-specific approved R requirements under F05. Keep obtained official versioned text, the retrieval date, no invention, and no empirical inference. Present ARCH-DEC-52 and ARCH-DEC-53 alternatives without choosing them.

**MUST NOT.** Mark `arch_dec_49_satisfied` true. Put the replacement in force. Waive a second copy for every purpose. Change ARCH-DEC-50, ARCH-DEC-59, ARCH-DEC-60, ARCH-DEC-61, or ARCH-DEC-62. Let E0 completion select an environment or start E1. Let an E4 citation execute E4. Let a documentary quotation authorize a read.

**Failure semantics.** Using this draft as the binding rule is `SELF_APPROVAL` and denies.

**Dependencies.** ARCH-DEC-49, ARCH-DEC-52, ARCH-DEC-53, ARCH-DEC-62, ARCH-DEC-48.

## EAMQ-07C — conflicts

**Prose reservation:** 69. Not allocated. **Fix carried:** F04 / FQ-04B.

**MUST.** Keep `research_conflict_disclosed` separate from `conflict_status_clear`. Quarantine the disputed proposition, preserve originals, and append adjudication only as a later separate review. Deny assertive uses when relevant conflict status is `UNKNOWN`. Apply ARCH-DEC-61 to unexpected behavior.

**MUST NOT.** Clear IBKR-CLM-01, IBKR-CLM-04, IBKR-CLM-11, T-04, T-05, T-07, or T-09 because a second copy exists. Quote unseen text. Grant a role, a reset, a post, a release, or a dispatch. Close `XC-01`, `XC-08-IBKR`, `XC-02-PRED`, `XC-03-MATRIX`, or the operational remainder of `XC-04`.

**Failure semantics.** Reason `CONFLICT_NOT_CLEAR` or `UNKNOWN_APPLICABILITY`. Research that follows F04 can still be suitable as research. That suitability is not an assertion and not E0 completion.

**Dependencies.** ARCH-DEC-38, ARCH-DEC-47, ARCH-DEC-16, ARCH-DEC-26, ARCH-DEC-61.

## EAMQ-08C and EAM-REF-04 — revalidation

**Prose reservation:** 70. Not allocated. **Fix carried:** F02 / FQ-02B. This section traces to EAM-REF-04. It does not supersede ARCH-DEC-60.

**MUST.** On a change of product, API client, platform, operating system, or account mode, require a new package and a new decision. Preserve the historical tuple. On a document change, a relevant publication change, a new conflict, a hash mismatch, or a policy change, reassess the affected use. Do not execute it automatically.

**MUST NOT.** Invent a calendar period. Schedule a job. Let `documentary_scope_current` or a purpose label keep an old runtime tuple in force. Backfill a timestamp onto a predecessor commit.

**Failure semantics.** A changed tuple with `runtime_scope_current` forced true is `FALSE`. Reason `TUPLE_CHANGE_REQUIRES_NEW_PACKAGE`.

**Dependencies.** ARCH-DEC-60, ARCH-DEC-50. EAMQ-04C.

## EAMQ-09C — custody

**Prose reservation:** 71. Not allocated.

**MUST.** Fail closed when bytes to be checked are absent. Keep contradictory originals (ARCH-DEC-38, ARCH-DEC-59). Leave custodian, retention, keys, and storage location `UNRECORDED`.

**MUST NOT.** Encrypt, copy, upload, delete, or reconstruct the custody zip. Invent a custodian or a location.

**Scope.** `research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip`, 736238 bytes, SHA-256 `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e`, when present. Absence is `BYTES_UNAVAILABLE`.

**Dependencies.** ARCH-DEC-59.

## EAMQ-10C — empirical packages

**Prose reservation:** 72. Not allocated. **Fix carried:** F03 / FQ-03B.

**MUST.** Use the three empirical predicates in F03. Keep B = `NOT_EXECUTED` on all 43 scenarios. Treat a negative-result citation as its own assertion type.

**MUST NOT.** Let `INCONCLUSIVE`, `CONTRADICTED`, or `NOT_EXECUTED` support a positive assertion. Infer a universal guarantee from a missing counterexample. Treat a synthetic package as external evidence. Execute a scenario. Promote a contradicted claim by citing the negative result.

**Failure semantics.** Reason `EMPIRICAL_PACKAGE_ABSENT`, `EMPIRICAL_PACKAGE_UNQUALIFIED`, `EMPIRICAL_RESULT_DOES_NOT_SUPPORT`, `NEGATIVE_RESULT_DOES_NOT_PROMOTE`, `SYNTHETIC_NOT_EMPIRICAL`, or `UNIVERSAL_GUARANTEE_FORBIDDEN`.

**Dependencies.** ARCH-DEC-54, ARCH-DEC-55, ARCH-DEC-14, ARCH-DEC-17, ARCH-DEC-48, ARCH-DEC-62. EAMQ-04C.

## EAMQ-11C — governance

**Prose reservation:** 73. Not allocated.

**MUST.** Keep policy, capture, review, ratification, and authorization as separate records. Read `separate_acceptance` from a later record. The evaluator does not create that record. Acceptance of named evidence still does not authorize implementation or live trading. ADFR `verification` stays `NOT_VERIFIED` until an approval that names the row under ARCH-DEC-07.

**MUST NOT.** Approve this draft in this commit. Emit `OPERATIONAL_AUTHORIZATION`. Let the capture note ratify itself. Let suitability infer authorization.

**Failure semantics.** A self-generated acceptance is `FALSE`. Reason `ACCEPTANCE_NOT_SELF_GENERATED`, `SELF_APPROVAL`, or `AUTHORIZATION_NOT_INFERRED`.

**Dependencies.** ARCH-DEC-62, ARCH-DEC-61, ARCH-DEC-33, ARCH-DEC-07, ARCH-DEC-46.

## EAMQ-12C — projection

**Prose reservation:** 74. Not allocated.

**MUST.** Cite historical identifiers and hashes. Keep policy label `DRAFT_TRD_ARCH_03B611_NOT_RATIFIED`. Refuse to change a historical status. Allowlist the two new JSON files only in the test guard, with an explicit non-wire role.

**MUST NOT.** Edit the 03B.5 registers, the decision files, the registry, the manifest, ADFR, or the protocol. Allocate ARCH-DEC-63. Publish a schema. Run a migration.

**Postconditions.** Counts stay 29 primaries, 29 pairs, 0 verified pairs, 27 claims, 43 scenarios, 78 ADFR rows, and 12 manifest sources. Statuses stay as copied.

**Failure semantics.** Reason `HISTORICAL_OVERWRITE_FORBIDDEN`.

**Dependencies.** ARCH-DEC-08, ARCH-DEC-62. EAMQ-01C and EAMQ-11C.

## What these contracts do not do

They do not implement an evaluator in `src`. They do not open a socket. They do not authorize a read, a connection, an order, fault injection, economic posting, reservation release, an economic-finality predicate, an OMS transition, or broker dispatch. A passing fixture is not evidence promotion.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
