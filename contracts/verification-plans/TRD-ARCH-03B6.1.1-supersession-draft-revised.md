# TRD-ARCH-03B.6.1.1 — revised supersession draft

**Execution date (UTC):** 2026-11-27T14:38:30Z.
**Role:** draft text that is not in force. `document_role` = `NON_RUNTIME_NON_WIRE`.
**Status:** `DRAFT_NOT_RATIFIED`.
**Effective supersession:** none. `supersession_decided` = false. `arch_dec_49_satisfied` = false.
**File preserved:** `contracts/decisions/ARCH-DEC-49-bis-62-2026-11-15.md`, SHA-256 `5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648`, 51486 bytes. This draft does not edit that file.
**Protocol preserved:** `contracts/verification-plans/TRD-ARCH-03B4-ibkr-verification-protocol.md`, SHA-256 `70eea6d1ab6047c56baed77f5ee42631c7ed4da348a2c4387796334a1335530c`, 8773 bytes.
**Prose reservation:** 68. Not allocated. `ARCH-DEC-63` stays unused.
**Rubric SHA-256:** `c5801ac7fd7a9775d31c951ee882b63b69415ed7f340e344abf2b98fd71d2e54`.

ARCH-DEC-50, ARCH-DEC-59, ARCH-DEC-60, ARCH-DEC-61, and ARCH-DEC-62 remain effective. Their headings and decision sentences are unchanged. No other binding safety obligation is weakened.

## What the explicit sentence says, and what a later reading added

Heading `## ARCH-DEC-49 — IBKREVQ-01, obtained primary text and a second copy`. Decided, verbatim:

> Nur tatsächlich beschaffte, versionierte offizielle IBKR-Primärtexte mit Abrufdatum als Primärquelle; zusätzlich zweite unabhängig beschaffte Kopie derselben Version vor einer späteren E4-Zitierung. Zweite Kopie ist keine unabhängige empirische Brokerbestätigung. Keine Quelle, URL, Version oder Beschaffung erfinden.

Binding-scope sentences in the same section:

> A later package may treat as a primary source only an official IBKR primary text that was actually obtained, that is versioned, and that carries a retrieval date. Before a later E4 citation, a second copy of that same version must also have been obtained independently. The second copy checks retrieval. It is not an independent empirical confirmation of broker behavior.

The explicit second-copy obligation is the E4 citation sentence. The same section also says E0 stays STOP and that no claim is marked evidenced. It does not, in the German sentence, say that E0 completion requires the second copy.

The historical E0 interpretation is a different text. `contracts/verification-plans/TRD-ARCH-03B6-source-policy-conflict-review.md`, heading `## Binding gate`, says:

> This milestone reads the same gate as also blocking a claim that E0 is complete. Unpaired sources stay insufficient for E0 completion and for an E4 citation.

That reading is recorded. It is not deleted. It is not the decided German sentence. This draft does not replace it while the supersession is ineffective.

## Obligation map

| Old obligation | Where it is written | Disposition | Proposed text, not effective |
| --- | --- | --- | --- |
| Only an official IBKR primary text that was actually obtained | German sentence and binding scope | Retained | A primary source is still an official text that was actually obtained. |
| The text is versioned | German sentence and binding scope | Retained | Document version and publication version stay distinct and are proved when asserted. A hash, a date, or a branch name is not the version. |
| The text carries a retrieval date | German sentence and binding scope | Retained | No date is invented. |
| A second independently obtained copy of the same version before a later E4 citation | German sentence and binding scope. This is the explicit second-copy wording. | Proposed replacement, not effective | Purpose-specific approved R. See the proposed sentence below. |
| The same gate blocks E0 completion | 03B.6 conflict review, not the German sentence | Historical interpretation, proposed to be aligned if the replacement is later ratified, not effective | E0 documentary readiness would use the same approved R, C, and K classes. It would not require an empirical run or an observed runtime tuple. |
| The second copy is not empirical broker confirmation | German sentence and binding scope | Retained | A second copy is not empirical evidence, not independent authorship, and not conflict clearance. |
| The second copy checks retrieval | Binding scope | Retained where R is `SECOND_COPY_REQUIRED` | The path must be qualified for a specified retrieval failure domain under FQ-01B. |
| No source, URL, version, or procurement act is invented | German sentence | Retained | Classes are not chosen to match the copies on disk. A 404 is not a body. |
| E0 stays STOP in that ratification | Not-approved paragraph | Retained | This draft does not move the protocol checkpoint. |
| No claim is marked evidenced | Not-approved paragraph | Retained | No claim is accepted or empirically upgraded here. |
| IBKREVQ-01 alternative C stays unavailable under ARCH-DEC-48 and ARCH-DEC-04 | Not-approved paragraph | Retained | This draft does not adopt that alternative. |

## Side by side

**Binding rule, in force:**

> Nur tatsächlich beschaffte, versionierte offizielle IBKR-Primärtexte mit Abrufdatum als Primärquelle; zusätzlich zweite unabhängig beschaffte Kopie derselben Version vor einer späteren E4-Zitierung. Zweite Kopie ist keine unabhängige empirische Brokerbestätigung. Keine Quelle, URL, Version oder Beschaffung erfinden.

**Proposed replacement of only the second-copy obligation, not in force:**

> For an E4 documentary citation, an E4 behavioral citation, an E4 negative-result citation, and for E0 documentary completion, a later ratified rule would apply the approved R, C, and K requirements for that purpose, and B where the purpose asserts behavior. `UNCLASSIFIED` would deny. `SECOND_COPY_REQUIRED` would require both actual official bodies to be qualified, version equivalence to be proved, the acquisitions to be distinct, and the path to be independent for the specified failure domain. An equal hash would not prove equivalence. A different hash would not prove it either. `SINGLE_OFFICIAL_ALLOWED` would require a fully qualified primary and an explicit approval, and only for that purpose. A second copy would not be independent authorship, empirical confirmation, or conflict clearance. Obtained official versioned text, the retrieval date, the ban on invention, and the ban on empirical inference would remain. E0 completion would not start E1 and would not select an environment. An E4 citation would not execute E4. A documentary quotation would not authorize a read.

Until a later instruction and a later commit adopt that sentence, the German sentence remains the binding rule. `arch_dec_49_satisfied` stays false.

## ARCH-DEC-52

Heading `## ARCH-DEC-52 — IBKREVQ-04, environment class left open`. Decided, verbatim:

> Testumgebungsklasse (Paper/Sandbox/etc.) bis zur tatsächlichen offiziellen E0-Dokumentation offenlassen; später gesondert entscheiden. Keine Testumgebung oder Kontonutzung freigeben.

Binding scope: the environment class stays open until official E0 documentation uses the broker's own environment words. This record does not choose paper, sandbox, or any other label.

The cross-reference that creates the ambiguity is the allowed-future sentence, not the decided sentence:

> A later decision may name a class only after that official text exists and is cited from an obtained copy under ARCH-DEC-49.

`under ARCH-DEC-49` can mean the whole decision, including the second-copy sentence, or only the retained obtained-text duties. This draft does not choose.

**ALT-52-A, not selected.** Partial supersession of that cross-reference only. Proposed sentence, not in force: "A later decision may name an environment class only in its own dated decision, after official text exists and is cited from an obtained copy that meets the retained obtained-text, version, and retrieval-date duties, and the purpose-specific redundancy rule then in force. That citation is not the environment selection." The decided German sentence would stay.

**ALT-52-B, not selected.** Leave the cross-reference unchanged until a ratification of the ARCH-DEC-49 replacement states the point expressly. No partial supersession now.

**Approval question.** Which alternative, if either, may a later ratification adopt? Neither is adopted here. No environment is selected. E0 completion would not select one.

## ARCH-DEC-53

Heading `## ARCH-DEC-53 — IBKREVQ-05, no read until named operations`. Decided, verbatim:

> Vor gesonderter, datierter Entscheidung über exakt benannte und offiziell dokumentierte zulässige Leseoperationen keinerlei Brokerverbindung/Read. Diese Ratifikation benennt keine Operation und gibt E2 nicht frei. Cancel/Modify/Replace sind niemals als Read zu deklarieren.

Binding scope: no broker connection and no read occur before a separate dated decision names the exact read operations that official documentation allows. This ratification names no operation. It does not authorize E2. Cancel, modify, and replace are never classified as reads.

The allowed-future sentence says a later decision may name operations only by quoting obtained official text. The decided sentence does not say "under ARCH-DEC-49". The open-dependencies line lists IBKREVQ-01. The predecessor draft inferred that an E4 citation of the quotation still meets ARCH-DEC-49 first. That inference is not a silent amendment.

**ALT-53-A, not selected.** Keep the decided sentence byte-for-byte in force. Add, only in a later ratification, this clarifying sentence: "A documentary quotation used to prepare an operation list is not the separate dated approval. It does not authorize E2 or any read. `NO_READS_APPROVED` remains until that approval names the exact operations, quotes the obtained official text, and records the side-effect analysis."

**ALT-53-B, not selected.** In that later ratification, replace the open-dependency pointer to IBKREVQ-01 so it names the retained obtained-text duties plus the purpose-specific redundancy rule, and state that the quotation is still not the read approval.

**Approval question.** Which alternative, if either, may a later ratification adopt? Neither is adopted here. No operation is named. `NO_READS_APPROVED` stays. A documentary quotation does not authorize E2.

## Decisions that stay unchanged

ARCH-DEC-60, heading `## ARCH-DEC-60 — IBKREVQ-12, a new tuple needs a new package`, decided verbatim and still in force:

> Bei Änderung von Produkt, API-Client, Plattform, OS oder Kontomodus gelten frühere externe Claims nicht automatisch für das neue Tupel; neues Paket und erneute Entscheidung erforderlich. Kein erfundener Kalenderzeitraum, keine universelle Aussage.

ARCH-DEC-50, ARCH-DEC-59, ARCH-DEC-61, and ARCH-DEC-62 stay in force, including separate capture and ratification commits. ARCH-DEC-51, ARCH-DEC-54, ARCH-DEC-55, ARCH-DEC-56, ARCH-DEC-57, and ARCH-DEC-58 stay in force. A second copy still does not prove uniqueness, completeness, a bust link, a safe retry, or writer isolation. The protocol checkpoints stay STOP.

## What remains unsatisfied

All 29 primaries are `SECOND_COPY_PENDING`. `verified_pair_count` is 0. No proposed class is approved. Effective class is `UNCLASSIFIED`. E0 is not complete. An E4 citation is not available. The proposed sentence changes neither fact. `arch_dec_49_satisfied` is false.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
