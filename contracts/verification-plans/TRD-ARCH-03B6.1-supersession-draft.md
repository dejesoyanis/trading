# TRD-ARCH-03B.6.1 — supersession draft for ARCH-DEC-49 only

**Execution date (UTC):** 2026-11-27T13:55:27Z.  
**Role:** draft text that is not in force. `document_role` = `NON_RUNTIME_NON_WIRE`.  
**Status:** `DRAFT_NOT_RATIFIED`.  
**Effective supersession:** none. `supersession_decided` = false.  
**ARCH-DEC-49 satisfied:** false.  
**File preserved:** `contracts/decisions/ARCH-DEC-49-bis-62-2026-11-15.md`, SHA-256 `5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648`, 51486 bytes. This draft does not edit that file.  
**Prose reservation:** 68, for EAMQ-06C and EAM-REF-03. Not allocated. `ARCH-DEC-63` stays unused.

ARCH-DEC-50, ARCH-DEC-59, ARCH-DEC-60, ARCH-DEC-61, and ARCH-DEC-62 remain effective. Their headings, selected options, and verbatim decision sentences are unchanged. EAM-REF-04 does not supersede ARCH-DEC-60. A tuple change still always requires a new package under the binding sentence of ARCH-DEC-60.

## Exact old clauses

The decided sentence under heading `## ARCH-DEC-49 — IBKREVQ-01, obtained primary text and a second copy` is:

> Nur tatsächlich beschaffte, versionierte offizielle IBKR-Primärtexte mit Abrufdatum als Primärquelle; zusätzlich zweite unabhängig beschaffte Kopie derselben Version vor einer späteren E4-Zitierung. Zweite Kopie ist keine unabhängige empirische Brokerbestätigung. Keine Quelle, URL, Version oder Beschaffung erfinden.

The binding-scope sentences in the same section are:

> A later package may treat as a primary source only an official IBKR primary text that was actually obtained, that is versioned, and that carries a retrieval date. Before a later E4 citation, a second copy of that same version must also have been obtained independently. The second copy checks retrieval. It is not an independent empirical confirmation of broker behavior.

The same section also says that no source, URL, version, or procurement act is created by that record, that E0 stays STOP, and that no claim is marked evidenced.

The 03B.6 conflict review reads the same gate as also blocking a claim that E0 is complete. That reading is recorded. It is not deleted. This draft does not replace it while the supersession is ineffective.

## Obligation map

| Old obligation | Disposition | Proposed text, not effective |
| --- | --- | --- |
| Only an official IBKR primary text that was actually obtained | Retained | A primary source is still an official text that was actually obtained. A host signal alone does not establish the publisher. |
| The text is versioned | Retained | Document version and publication version stay distinct and are proved when asserted. A hash, a date, or a branch name is not the version. |
| The text carries a retrieval date | Retained | Acquisition evidence still includes the retrieval record that was actually stored. No date is invented. |
| A second independently obtained copy of the same version is required before a later E4 citation | Proposed replacement, not effective | The universal obligation for E0 completion and E4 citation is proposed to become requirement-specific. Before assessment, the requirement is `SINGLE_OFFICIAL_ALLOWED` or `SECOND_COPY_REQUIRED`. `UNCLASSIFIED` denies. `SECOND_COPY_REQUIRED` still demands a distinct actual retrieval of a version-equivalent official body along a demonstrable distribution path. `SINGLE_OFFICIAL_ALLOWED` may support a documentary assertion only when provenance, bytes, version, scope, and separate review meet the matrix. It does not support a behavioral assertion. |
| The same second-copy obligation is read as blocking E0 completion | Proposed replacement, not effective | E0 documentary readiness would use the same classification. It would not require an empirical run or an observed runtime tuple. It would still require the frozen inventory, passage mapping, authenticity, bytes, version, scope, a `CLEAR` conflict status, the applicable redundancy rule, and a separate review. E0 completion would add a later acceptance. Neither result starts E1. |
| The second copy is not an independent empirical confirmation of broker behavior | Retained | A second copy is not empirical evidence, not independent authorship, and not a substitute for an empirical package on a behavioral claim. |
| The second copy checks retrieval | Retained where a second copy is required | The qualifying path is retrieval independence under EAM-REF-02. Shared authorship or a shared upstream is `DEPENDENT_PATH` and does not pass. |
| No source, URL, version, or procurement act is invented | Retained | Classes are not chosen to match the copies on disk. Missing bytes are not replaced. A 404 is not a body. |
| E0 stays STOP in that ratification | Retained | This draft does not move the protocol checkpoint. |
| No claim is marked evidenced by ARCH-DEC-49 | Retained | No claim is accepted, executed, or empirically upgraded here. |
| Alternative C of IBKREVQ-01 stays unavailable under ARCH-DEC-48 and ARCH-DEC-04 | Retained | This draft does not adopt IBKREVQ-01 alternative C. EAMQ-06C is a different question and is not that alternative. |

## Proposed replacement sentence

This sentence is not a decision and is not in force:

> For E0 documentary completion and for an E4 citation, a later ratified rule would classify each documentation requirement before assessment as `SINGLE_OFFICIAL_ALLOWED` or `SECOND_COPY_REQUIRED`. An unclassified requirement would deny. A single official copy could support only a documentary assertion, and only with established provenance, verified bytes, a proved relevant version, explicit scope, a clear conflict status, and a separate review. A requirement approved as `SECOND_COPY_REQUIRED` would still need a second independently retrieved official copy of the same version. That copy would not be independent authorship and would not be empirical broker confirmation. Conflicting official statements would still need adjudication. A behavioral assertion would still need an empirical package. No source, URL, version, or procurement act would be invented.

Until a later instruction and a later commit adopt that sentence, the German sentence quoted above remains the binding rule.

## Decisions that depend on the old rule

These remain effective. This draft does not amend them. A later ratification of the replacement would be incomplete unless it also answers the conflicts below.

| Decision | Dependency | Conflict if the replacement became effective without a further approval |
| --- | --- | --- |
| ARCH-DEC-52 | The binding scope says a later decision may name an environment class only after official text exists and is cited from an obtained copy under ARCH-DEC-49. | Citing one classified copy might be read as satisfying "under ARCH-DEC-49" even when the old second-copy sentence would have refused the citation. ARCH-DEC-52 is not superseded. Environment class stays unchosen. |
| ARCH-DEC-53 | Operations may be named only by quoting obtained official text. An E4 citation of that quotation still meets ARCH-DEC-49 first. | A documentary quotation of a read candidate under a future single-copy class could be mistaken for the E2 authorization ARCH-DEC-53 forbids. ARCH-DEC-53 is not superseded. No operation is named. `NO_READS_APPROVED` stays. |
| ARCH-DEC-48 | Official material must have been actually obtained. ARCH-DEC-49 repeats that duty. | None, if the retained row above stays. ARCH-DEC-48 is not superseded. |
| ARCH-DEC-50 | One runtime tuple per package. The old second-copy rule is about documents, not about the tuple. | None. ARCH-DEC-50 stays the tuple rule. A document-version pin is not a runtime tuple. |
| ARCH-DEC-60 | A tuple change requires a new package. EAMQ-08C could have been read as letting a purpose survive that change. | EAM-REF-04 refuses that reading. Additional events do not replace the tuple rule. ARCH-DEC-60 is not superseded. No calendar cadence is added. |
| ARCH-DEC-59 | Raw payloads stay outside Git. Location, access control, and retention stay for a later decision. | None. The custody contract does not create a store. |
| ARCH-DEC-61 | A stop marker is not a role. | None. Conflict escalation still grants no privilege. |
| ARCH-DEC-62 | Capture and ratification stay apart. | A supersession adopted in the same commit as this draft would be the self-approval ARCH-DEC-62 forbids. This draft is the capture. It is not the ratification. |
| Protocol E0 and E4 | Both checkpoints are STOP. E4 is a human decision about evidence E0 through E3 produced. A finished stage would still leave posting, release, dispatch, and live trading unapproved. | The proposed E4 citation predicate is not E4 execution and does not delete the protocol stop rules, the hard-stop list, or the open findings the protocol names. The protocol file hash stays `70eea6d1ab6047c56baed77f5ee42631c7ed4da348a2c4387796334a1335530c`. |

No other decision in `ARCH-DEC-49-bis-62-2026-11-15.md` states the second-copy sentence. ARCH-DEC-51, ARCH-DEC-54, ARCH-DEC-55, ARCH-DEC-56, ARCH-DEC-57, and ARCH-DEC-58 do not depend on that sentence for their own duties. They stay effective, and this draft does not weaken them. In particular, a second copy still does not prove uniqueness, completeness, a bust link, a safe retry, or writer isolation.

## What remains unsatisfied

All 29 primaries are `SECOND_COPY_PENDING`. `verified_pair_count` is 0. No proposed class is approved. Effective redundancy class is `UNCLASSIFIED`. E0 is not complete. An E4 citation is not available. The proposed sentence above changes neither fact.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
