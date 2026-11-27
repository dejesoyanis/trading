# TRD-ARCH-03B.6 — evidence assurance model

**Date:** 2026-11-27  
**Role:** draft design record. `document_role` = `NON_RUNTIME_NON_WIRE_EVIDENCE_ASSURANCE_MODEL`.  
**Status:** `DRAFT_NOT_RATIFIED`.  
**IBKRSRCQ-01:** variant C, `USER_SELECTED_FOR_DESIGN_ONLY`. That selection is the elaboration direction for this file. It is not a ratification, not an ARCH-DEC, and not a supersession.  
**EAMQ-01 through EAMQ-12:** `USER_DECISION_PENDING`. Recommendations in the approval request are not selections.  
**ARCH-DEC-63:** unused. No new ARCH-DEC identifier is assigned.  
**Supersession:** none is decided.  
**Live trading:** NOT AUTHORIZED.  
**Stages E1 through E4:** STOP. The historical protocol checkpoint for E0 remains STOP. The earlier named documentation actions stay historical.  
**Reads:** `NO_READS_APPROVED`.  
**This file is not a policy engine, not a canonical type, not a wire contract, and not a schema.**

No supersession is decided. ARCH-DEC-49 stays the binding gate for a later E4 citation and, under the reading recorded in the conflict review, for treating E0 as complete. This draft does not satisfy that gate.

## Levels

Evidence is recorded on four levels. A value on one level does not move to another level.

| Level | What it records | Dimensions that belong here |
| --- | --- | --- |
| Artifact | One obtained body, or the known absence of that body | A, I, V |
| Source pair | A directed provenance relationship between two artifacts | D |
| Claim | A stated proposition inside a named scope | C |
| Observation | A scenario result inside a named scope | B |

Scope is part of every record: account, client, session, dataset, time window, environment, and product tuple only where a source already supplies them. A missing field stays missing. A result inside one scope is not a result inside another scope.

## The tuple

`E = (A, I, V, D, C, B)`

Each component has a state, evidence references, a scope, an evaluation time, a policy version, counterevidence, and a reason. The evaluation time of this draft is the record date 2026-11-27. It is not a retrieval timestamp and it does not fill a historical clock that was not stored. The policy version of these states is `DRAFT_TRD_ARCH_03B6_NOT_RATIFIED`.

### A — authenticity

States: `UNKNOWN`, `ESTABLISHED`, `REJECTED`.

`ESTABLISHED` requires a provenance chain that identifies the publishing authority, plus review evidence that is independent of the transport. A TLS certificate, an HTTP status, a hostname, or a repository username is a host signal. A host signal alone does not set `ESTABLISHED`. `REJECTED` is used when the available identity evidence contradicts the claimed publisher. Otherwise the state stays `UNKNOWN`.

`UNKNOWN` is not a temporary synonym for `ESTABLISHED`.

### I — byte integrity

States: `UNCHECKED`, `HASH_VERIFIED`, `MISMATCH`, `BYTES_UNAVAILABLE`.

`HASH_VERIFIED` means the bytes on hand match a recorded SHA-256. It does not prove that the text is true, current, official, or independently authored. `MISMATCH` means the bytes differ from the recorded digest. `BYTES_UNAVAILABLE` means the bytes are not available to check. That state is `ARCHIVED_BYTES_NOT_AVAILABLE` in the custody vocabulary. It is not an integrity pass. `UNCHECKED` means no comparison was attempted.

### V — version binding

States: `UNKNOWN`, `PINNED`, `CONFLICTING`.

Three version facts stay separate:

- the document version of a body
- the publication version of the channel that served it
- the runtime tuple of product, API client, platform, operating system, and account mode

A git commit, a branch name, a page date, or a document hash does not by itself bind those three facts together. `PINNED` requires an explicit recorded relationship among the facts that the package actually uses. `CONFLICTING` means the recorded facts disagree. A missing version stays `UNKNOWN`. `UNRECORDED` in a historical register is `UNKNOWN` here, not `PINNED`.

### D — acquisition independence

States: `UNKNOWN`, `NONE`, `INDEPENDENT_PATH`, `REJECTED`.

D is a directed relationship between artifacts. It records whether a second body was obtained along a path that the applicable policy accepts as independent, and it records shared upstream dependencies when they are known. `NONE` means no qualifying independent path is on record. `NONE` does not reject the primary artifact. `REJECTED` applies to a named relationship, such as a same-URL repeat. `INDEPENDENT_PATH` is not inferred from a different URL, a different format, or a shared upstream source. Separate retrieval is not, by itself, this state.

### C — claim corroboration

States: `UNKNOWN`, `SINGLE_SOURCE`, `SAME_AUTHOR_CORROBORATED`, `INDEPENDENT_AUTHOR_CORROBORATED`, `CONTRADICTED`.

C describes how a claim is supported inside its scope. `SINGLE_SOURCE` is one source. `SAME_AUTHOR_CORROBORATED` is more than one source with the same author or the same publication stream. Separate acquisition does not make that state into `INDEPENDENT_AUTHOR_CORROBORATED`. `CONTRADICTED` requires a recorded contradiction of the claim. An unresolved disagreement stays on the conflict axis until a later adjudication assigns `CONTRADICTED`. `UNKNOWN` remains when the claim was not established from the sources.

### B — observation

States: `NOT_EXECUTED`, `INCONCLUSIVE`, `VERIFIED_WITHIN_SCOPE`, `CONTRADICTED`.

B describes an observation inside its scenario scope. A finite test does not create a universal guarantee. `VERIFIED_WITHIN_SCOPE` would still carry the oracle limit and the counterevidence. No row in this draft uses that state. Every current scenario stays `NOT_EXECUTED`.

## Separate axes

These axes are not components of `E` and they do not compensate for a missing component.

| Axis | What it records | Draft value when the fact is absent |
| --- | --- | --- |
| Availability | Whether the bytes can be read in the place being judged | `ARCHIVED_BYTES_NOT_AVAILABLE` |
| Freshness | Whether the record still applies to the named tuple and scope | `UNKNOWN`. No calendar interval is defined |
| Conflict | Whether a disagreement is open, quarantined, or adjudicated | `NO_CONTRADICTION_RECORDED` or a named unresolved conflict |
| Review | Whether a person has accepted the record as a decision | `NOT_A_DECISION` |
| Authorization | Whether a separate dated decision permits an action | `NOT_AUTHORIZED` |

Freshness follows ARCH-DEC-60: a changed product, API client, platform, operating system, or account mode is a new package. This draft invents no review cadence.

## Three-valued predicates

Every policy predicate is `TRUE`, `FALSE`, or `UNKNOWN`.

The positive predicate for a dimension is `TRUE` only in the positive state named below. `FALSE` and `UNKNOWN` are different facts, and both block a purpose that requires the predicate.

| Predicate | `TRUE` only when |
| --- | --- |
| `bytes_hash_verified` | I is `HASH_VERIFIED` for the cited body |
| `version_pinned` | V is `PINNED` for the cited package |
| `independent_acquisition_path` | D is `INDEPENDENT_PATH` |
| `independent_authorship` | C is `INDEPENDENT_AUTHOR_CORROBORATED` |
| `scope_current` | the use stays inside the recorded scope and tuple |
| `no_blocking_conflict` | no blocking conflict is open on that use |
| `labeled_non_ratifying` | the use is labeled as research and not as ratification |
| `labeled_non_empirical` | the use is labeled as documentation and not as an empirical result |
| `source_bound` | the claim cites the source identifiers that support it |
| `synthetic_not_external` | the fixture is labeled `SYNTHETIC_NOT_EXTERNAL` |
| `oracle_limits_recorded` | the oracle limit is written on the scenario |
| `scenario_recorded` | the scenario identifier is the one being planned |
| `explicitly_not_executed` | B is explicitly `NOT_EXECUTED` |
| `separate_dated_authorization` | a later dated user decision authorizes that named use |

A predicate that is not in a purpose's required set is not treated as `TRUE`. Leaving it out is the purpose boundary. It is not a substitute for a required predicate that failed.

## Suitability

A purpose is `POLICY_SUITABLE_NOT_AUTHORIZATION` only when every required predicate is `TRUE` and no blocking conflict is open.

If any required predicate is `FALSE` or `UNKNOWN`, the purpose is `NOT_SUITABLE`.

There is no numeric score, no weight, and no rule that a strong dimension repairs a weak one. There is no global ranking of sources.

Suitability is not operational authorization. The operational authorization flag in this draft is false for every row and every synthetic fixture. Stages E1, E2, E3, and E4 stay STOP even when a hypothetical fixture meets every evidence predicate. The historical E0 checkpoint stays STOP. A policy label does not move a stage.

## Required predicates by purpose

These sets are the draft rule used by the documentation fixture. They are not a ratified policy. The binding column is in the policy matrix.

| Purpose | Required predicates |
| --- | --- |
| `RESEARCH_REFERENCE` | `bytes_hash_verified`, `labeled_non_ratifying`, `scope_current`, `no_blocking_conflict` |
| `DOCUMENTARY_ASSERTION` | `bytes_hash_verified`, `source_bound`, `labeled_non_empirical`, `scope_current`, `no_blocking_conflict` |
| `E0_COMPLETION` | `bytes_hash_verified`, `version_pinned`, `independent_acquisition_path`, `scope_current`, `no_blocking_conflict` |
| `OFFLINE_FIXTURE_DESIGN` | `synthetic_not_external`, `oracle_limits_recorded`, `no_blocking_conflict` |
| `EMPIRICAL_TEST_PLANNING` | `scenario_recorded`, `oracle_limits_recorded`, `explicitly_not_executed`, `scope_current`, `no_blocking_conflict` |
| `CLAIM_RATIFICATION` | `bytes_hash_verified`, `version_pinned`, `independent_acquisition_path`, `independent_authorship`, `scope_current`, `no_blocking_conflict`, `separate_dated_authorization` |
| `OPERATIONAL_AUTHORIZATION` | none of the evidence predicates are sufficient. The fixture keeps this purpose `NOT_SUITABLE` because this record does not release a stage |

`E0_COMPLETION` does not treat `independent_authorship` as already decided. The acquisition-path predicate stays `FALSE` while D is `NONE` or `REJECTED`, and `UNKNOWN` while independence is not assessed. Either value blocks the purpose. Shared authorship does not flip the path predicate to `TRUE`.

## Truth table

| Case | What is not `TRUE` | Suitable for the blocked purpose | Operational authorization |
| --- | --- | --- | --- |
| `unknown_required_predicate` | a required predicate is `UNKNOWN` | no | no |
| `contradictory_evidence` | `no_blocking_conflict` is `FALSE` | no | no |
| `same_url_repeat` | `independent_acquisition_path` is `FALSE` | `E0_COMPLETION` no | no |
| `same_authorship` | path stays `UNKNOWN` or `FALSE`; authorship predicate is `FALSE` | `E0_COMPLETION` and `CLAIM_RATIFICATION` no | no |
| `unbound_version` | `version_pinned` is `UNKNOWN` | `E0_COMPLETION` no. A research use that does not need that predicate is not an E0 pass | no |
| `missing_bytes` | `bytes_hash_verified` is `FALSE` because I is `BYTES_UNAVAILABLE` | no purpose that requires the bytes | no |
| `scope_change` | `scope_current` is `FALSE` | transfer purposes no | no |
| `missing_separate_authorization` | evidence predicates may be `TRUE`; `separate_dated_authorization` is `FALSE` | `CLAIM_RATIFICATION` no | no |
| `hypothetical_evidence_complete` | evidence predicates `TRUE` and still no stage release | a documentary or research label may be suitable | no |

`hypothetical_evidence_complete` is a fixture. It is not a description of the 29 primaries. Those primaries stay `SECOND_COPY_PENDING`, version `UNKNOWN`, and `E0_COMPLETION` = `NOT_SUITABLE`.

## Negative examples

- A second GET of the same URL can be `HASH_VERIFIED` and still D = `REJECTED` for that relationship. Integrity does not create independence.
- Two hosts with one author can be `SAME_AUTHOR_CORROBORATED` and still fail `independent_authorship`.
- A document hash can be `HASH_VERIFIED` while V stays `UNKNOWN`.
- Absent archive bytes are `BYTES_UNAVAILABLE`. Metadata that still parses is not `HASH_VERIFIED`.
- An unresolved `orderId` or execution-window disagreement blocks a documentary assertion of one rule. It does not become empirical `CONTRADICTED` or `VERIFIED_WITHIN_SCOPE` by being noticed.
- A local epoch, a lease deadline, and a process note do not set isolation, fencing, or authorization.

## What this draft does not do

It does not implement a production evaluator. The documentation test repeats the truth table on synthetic fixtures so the words can be checked. That test reads local files and in-memory values. No socket is opened by the documentation test. That fact does not prove the absence of every other network connection on the machine.

It does not change ARCH-DEC-01 through ARCH-DEC-62. It does not assign ARCH-DEC-63. It does not satisfy ARCH-DEC-49. It does not authorize a read, a connection, an order, fault injection, economic posting, reservation release, an economic-finality predicate, an OMS transition, or broker dispatch.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
