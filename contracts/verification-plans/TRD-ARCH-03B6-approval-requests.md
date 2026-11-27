# TRD-ARCH-03B.6 — approval requests

**Date:** 2026-11-27  
**Role:** questions for a later instruction and a later commit. `document_role` = `NON_RUNTIME_NON_WIRE_APPROVAL_REQUEST`.  
**Status:** `NOT_A_DECISION`.  
**IBKRSRCQ-01:** variant C, `USER_SELECTED_FOR_DESIGN_ONLY`.  
**EAMQ-01 through EAMQ-12:** `USER_DECISION_PENDING`.  
**ARCH-DEC-63:** unused.  
**Supersession:** none is decided. No supersession is decided.  
**Live trading:** NOT AUTHORIZED.  
**Reads:** `NO_READS_APPROVED`.  
**Stages E1 through E4:** STOP.

A recommendation is not a selection. This file does not choose for the user. An alternative that would change a binding rule is marked `REQUIRES_EXPLICIT_SUPERSESSION`. An alternative that cannot be adopted without breaking a binding safety rule is marked `CONFLICTS_WITH_BINDING_POLICY`.

## IBKRSRCQ-01 — elaboration direction

**Status:** `USER_SELECTED_FOR_DESIGN_ONLY`.  
**Selected by the user for this design only:** variant C.  
**What this instruction means by variant C:** write the separated evidence tuple `E = (A, I, V, D, C, B)`, the purpose matrix, and these open questions, without ratifying them and without changing ARCH-DEC-49.  
**Variants A and B:** `NOT_ESTABLISHED`. No local file defines them. They are not invented here.  
**Not a ratification.** Not an ARCH-DEC. Not a supersession. Not operational authorization.

## EAMQ-01 — granularity

**Status:** `USER_DECISION_PENDING`.

**Problem.** The historical registers record a document, a pair row, a claim, and a scenario in separate files. A reader can still treat a hashed page as a verified claim or a documented claim as an executed scenario.

**Binding sources.** ARCH-DEC-51 (supplied fields only). ARCH-DEC-04 (presence is not verification). ARCH-DEC-62 (a review note is not a decision). The acquisition register, the corroboration file, and the pair evaluation, which already use separate arrays.

**Alternative A — document alone.** One status on the primary body covers the claim and the scenario.  
Advantage: one row is easy to audit.  
Disadvantage: a hash, a sentence, and a test result become the same fact. That collapses levels the current registers keep apart.

**Alternative B — claim alone.** Status lives only on the 27 claims.  
Advantage: the decision of interest is the proposition.  
Disadvantage: byte integrity, version, and pair independence have nowhere to sit, so they are implied by the claim.

**Alternative C — typed artifact, pair, claim, and observation, each with scope.** A, I, and V stay on the artifact. D stays on the pair. C stays on the claim. B stays on the observation. Nothing is copied across levels.  
Advantage: matches the failure this review is trying to prevent. The existing 29, 27, and 43 identifiers can be projected without rewriting them.  
Disadvantage: more fields, and a later reviewer must refuse a shortcut that fills one level from another.

**Recommendation (not a selection):** C. The projection in the draft traceability file is an illustration of C. It is not an adoption.

**Conflicts.** Adopting A or B as a replacement that overwrites the separate historical arrays would lose facts ARCH-DEC-51 and ARCH-DEC-04 require to stay distinct. That overwrite is `CONFLICTS_WITH_BINDING_POLICY`. Keeping C as an additional projection does not supersede those decisions.

**Migration.** Historical files stay byte-for-byte. A later ratification of C would append a projection. It would not edit the 2026-11-16 registers.

**Affected records.** All 29 primaries, all 27 claims, all 43 scenarios. No claim or scenario is executed by choosing a shape.

**Negative test.** The documentation fixture rejects a row that copies C or B onto an artifact, and it rejects a row that treats a document hash as B = `VERIFIED_WITHIN_SCOPE`.

**Not authorized.** No schema, no canonical type, no runtime evaluator, no broker action.

## EAMQ-02 — state model

**Status:** `USER_DECISION_PENDING`.

**Problem.** Binary labels hide the difference between "checked and false", "not checked", and "checked and conflicting". The draft needs a way to fail closed on `UNKNOWN` without a numeric score.

**Binding sources.** ARCH-DEC-40 and ARCH-DEC-54 (coverage stays `UNKNOWN`). ARCH-DEC-51 (missing stays missing). ARCH-DEC-04 (no status word is promoted by presence). ARCH-DEC-47 (keep both observations).

**Alternative A — binary.** Each fact is yes or no.  
Advantage: small.  
Disadvantage: `UNKNOWN` has no place. Coercing `UNKNOWN` to yes would mark missing coverage as known.  
Mark: coercing `UNKNOWN` to a positive state is `CONFLICTS_WITH_BINDING_POLICY`.

**Alternative B — one three-valued flag per fact.** `TRUE`, `FALSE`, `UNKNOWN` only.  
Advantage: fail-closed `UNKNOWN` is expressible.  
Disadvantage: authenticity, integrity, version, independence, corroboration, and observation are different facts. One flag cannot say "hash matched" and "origin unknown" at the same time without overloading the flag.

**Alternative C — dimensional states, plus three-valued predicates at the policy boundary.** The states are the ones in the model file. A purpose is suitable only when every required predicate is `TRUE` and no blocking conflict is open. There is no score and no compensation.  
Advantage: the hash can be `HASH_VERIFIED` while authenticity stays `UNKNOWN`. Policy still fails closed.  
Disadvantage: the state lists must stay unratified until a later decision, or readers will treat draft words as a canonical enum.

**Recommendation (not a selection):** C. The words are documentary labels in this commit, not a canonical enum and not a Rust type in `src`.

**Conflicts.** C does not change ARCH-DEC-40. A positive collapse of `UNKNOWN` would.

**Migration.** Existing words such as `SECOND_COPY_PENDING`, `NOT_EXECUTED`, and `EXTERNAL_EVIDENCE_PENDING` stay on the historical rows. The draft adds a projection beside them.

**Affected records.** All current rows. None become verified.

**Negative test.** Fixture `unknown_required_predicate` is `NOT_SUITABLE`. Fixture `contradictory_evidence` is `NOT_SUITABLE`. No fixture sets an operational flag.

**Not authorized.** No implementation of a policy engine. The test-local table is a fixture, not a service.

## EAMQ-03 — authenticity

**Status:** `USER_DECISION_PENDING`.

**Problem.** The acquisition register records, for all 29 primaries, a DigiCert EV certificate with organization IBG LLC and common name `interactivebrokers.com`, plus the documentation home title. The GitHub attempt recorded a certificate for `github.com`. The draft must say what is enough to set A = `ESTABLISHED`.

**Binding sources.** ARCH-DEC-48 and ARCH-DEC-49 (official material that was actually obtained). The 03B.5.3 adjudication: a certificate for `github.com` and the username `ibkr-campus` are not IBG LLC control. CR-B04 §4.5 remains `PRESENT / NOT_REVIEWED`.

**Alternative A — host signal.** TLS and HTTP, or a certificate subject, are enough.  
Advantage: the 29 primaries already have a recorded certificate.  
Disadvantage: the model would call a transport fact an authorship fact. The GitHub certificate shows why that shortcut fails.  
Mark: using a host signal alone as A = `ESTABLISHED` for an official IBKR primary is `CONFLICTS_WITH_BINDING_POLICY`.

**Alternative B — a verified provenance chain.** The publisher is identified by evidence that names the publishing organization and the publication path, not only the TLS peer.  
Advantage: excludes the GitHub certificate result.  
Disadvantage: a chain can still be one party's own site. It does not add a second reviewer.

**Alternative C — the chain plus separate review evidence.** `ESTABLISHED` requires the provenance chain and a review record that is not the same act as the download. Until both exist, A stays `UNKNOWN`.  
Advantage: matches "TLS/HTTP alone is not authorship" and ARCH-DEC-62's separation of capture and acceptance.  
Disadvantage: the 29 primaries remain A = `UNKNOWN` in the draft even though the register already calls them obtained official documentation. The historical label is not deleted. The draft simply refuses to promote it.

**Recommendation (not a selection):** C. This commit leaves all 29 at A = `UNKNOWN` and does not rewrite `OFFICIAL_DOCUMENTATION_OBTAINED` in the historical register.

**Conflicts.** C is stricter than the historical label. It does not relax ARCH-DEC-49. A conflicts with the binding demand for an official primary when the host signal is the only proof.

**Migration.** No historical authenticity string changes. A later decision could accept the existing certificate as one input to a chain. It would still need the separate review before A = `ESTABLISHED`.

**Affected records.** All 29 primaries. Claims do not inherit A.

**Negative test.** A synthetic row with only a certificate subject does not become `ESTABLISHED`. The GitHub host is not recorded as IBG LLC.

**Not authorized.** No new retrieval to strengthen authenticity. No read.

## EAMQ-04 — version binding

**Status:** `USER_DECISION_PENDING`.

**Problem.** Every primary `document_version` is `UNRECORDED`. The runtime tuple required by ARCH-DEC-50 is `UNRECORDED`. A git blob on `main` was not treated as a version.

**Binding sources.** ARCH-DEC-49 (same version). ARCH-DEC-50 (one pinned tuple per package). ARCH-DEC-60 (a new tuple is a new package). IBKR-CLM-26 stays a documented claim and is not empirically verified. Scenario IBKR-SCN-B11 stays `NOT_EXECUTED`.

**Alternative A — document hash alone.** The SHA-256 is the version.  
Advantage: the hash is already recorded.  
Disadvantage: a hash does not identify the product, client, platform, OS, or account mode, and two editions can share or hide a version label.  
Mark: treating the hash as the ARCH-DEC-50 tuple is `CONFLICTS_WITH_BINDING_POLICY`.

**Alternative B — an explicit release or commit mapping.** A named release or commit is stored as the publication version.  
Advantage: a later diff has an anchor.  
Disadvantage: a commit does not by itself prove that the commit was the page that was published, and it still is not the runtime tuple.

**Alternative C — separate document version, publication version, and runtime tuple, joined only by a recorded relationship.** `PINNED` requires that relationship. A missing part stays `UNKNOWN`.  
Advantage: matches the instruction that a git commit alone does not bind the published page, and matches ARCH-DEC-50.  
Disadvantage: V stays `UNKNOWN` for every current primary until a later package records the relationship. No version string is invented to escape that.

**Recommendation (not a selection):** C. All 29 stay V = `UNKNOWN`.

**Conflicts.** C does not invent a version and does not supersede ARCH-DEC-50. A conflicts when it stands in for the tuple.

**Migration.** Historical `UNRECORDED` stays. A later package may add a tuple it actually observed. It may not copy one into these rows now.

**Affected records.** All 29 primaries. IBKR-CLM-26. IBKR-SCN-B11. No revalidation is run.

**Negative test.** Fixture `unbound_version` blocks `E0_COMPLETION`. A research label on the same fixture does not clear that block.

**Not authorized.** No environment selection. Paper and live stay unselected. No broker connection to discover a version.

## EAMQ-05 — acquisition independence

**Status:** `USER_DECISION_PENDING`.

**Problem.** ARCH-DEC-49 requires an independently obtained second copy and does not define independence. The pending reading is `INDEPENDENCE_ADJUDICATION_PENDING`. The GitHub candidate is not automatically accepted.

**Binding sources.** ARCH-DEC-49. The frozen adjudication `TRD-ARCH-03B5.3-independence-adjudication.md`. Pair rows and the negative classes `SAME_URL_REPEAT`, `SAME_ORIGIN_ALTERNATE_FORMAT`, `CONTENT_NEGOTIATION_ALIAS`, `UNVERIFIED_GITHUB_OWNER`, `UPSTREAM_SOURCE_WITHOUT_POLICY`.

**Alternative A — separate authors.** Independence means a different author.  
Advantage: catches a second copy written by the same team.  
Disadvantage: the ratified word is about procurement (`beschafft`), not only authorship. Using A as the whole test that satisfies ARCH-DEC-49 is `REQUIRES_EXPLICIT_SUPERSESSION`.

**Alternative B — separate official distribution paths, including a shared upstream.** Two official URLs would be enough even when one is built from the other.  
Advantage: gives a concrete place to look.  
Disadvantage: a shared upstream can be one publication stream seen twice. Adopting B as satisfaction of ARCH-DEC-49 is `REQUIRES_EXPLICIT_SUPERSESSION`.

**Alternative C — an explicit provenance graph with separate dimensions.** Authorship stays on C. The retrieval path stays on D. Shared upstream is a recorded dependency, not a silent pass. No current GitHub URL is marked `INDEPENDENT_PATH`.  
Advantage: the unresolved question stays visible instead of being closed by a definition.  
Disadvantage: D remains `NONE` for all 29, so ARCH-DEC-49 remains unsatisfied. That is the point of the alternative.

**Recommendation (not a selection):** C. Do not treat `github.com/ibkr-campus/API-documentation` as an independent official copy.

**Conflicts.** C does not decide the pending reading and does not supersede ARCH-DEC-49. A and B supersede it if they are used as the satisfaction test.

**Migration.** Pair status `SECOND_COPY_PENDING` stays in the historical JSON. The draft repeats D = `NONE`.

**Affected records.** All 29 pairs. Especially `SRC-03B51-001`, `SRC-03B51-003`, `SRC-03B51-004`, and `SRC-03B51-008`.

**Negative test.** Fixtures `same_url_repeat` and `same_authorship` are not `E0_COMPLETION`. The three 404 rows do not gain a candidate SHA-256.

**Not authorized.** No further host, no `raw.githubusercontent.com`, no GitHub API, no retry of the 404s.

## EAMQ-06 — future of ARCH-DEC-49

**Status:** `USER_DECISION_PENDING`.

**Problem.** The gate blocks E0 completion and E4 citation for unpaired, unversioned texts. A later user might want a narrower rule or a purpose-specific rule. This task must not apply either.

**Binding sources.** ARCH-DEC-49. ARCH-DEC-62. Protocol stages E0 and E4, both STOP in the 2026-11-15 file. The pair evaluation `arch_dec_49_satisfied = false`.

**Alternative A — unchanged mandatory gate.** Unpaired sources remain insufficient for E0 completion and for E4 citation. Research remains research.  
Advantage: no change to a ratified sentence. E1 through E4 stay STOP either way.  
Disadvantage: the independence definition stays pending, so no current primary can pass.

**Alternative B — a narrowly defined second-copy rule, with an explicit supersession.** A later decision would name the exact relationship that counts, then replace the ambiguous reading.  
Advantage: the pending question would have an answer.  
Disadvantage: it changes today's gate.  
Mark: `REQUIRES_EXPLICIT_SUPERSESSION`.

**Alternative C — purpose-dependent policy, with an explicit supersession and a strict approval threshold.** Some purposes could cite one copy. E0 completion and E4 citation would still need a named higher bar.  
Advantage: research and citation would no longer share one unspoken rule.  
Disadvantage: any lowering of E0 completion or E4 citation is a change to ARCH-DEC-49.  
Mark: `REQUIRES_EXPLICIT_SUPERSESSION`.

**Exact effect on E0 and E4, which this file does not adopt for B or C.**

- Under A, which is the binding rule today: E0 is not complete for the 29 primaries. E4 may not cite them. The historical named GETs are not reclassified as completion.
- Under B, after a future supersession only: E0 completion and E4 citation would follow the newly written relationship and still would not start E1, E2, E3, or E4.
- Under C, after a future supersession only: a named purpose might accept one copy. E0 completion and E4 citation would change only to the extent that same supersession says so. Until that sentence exists, both stay blocked. E1 through E4 stay STOP even if the new criteria were already true on paper.

**Recommendation (not a selection):** A. The dimensional model can be written beside the gate. It is not a waiver.

**Conflicts.** B and C are not selected. No silent relaxation is in this commit.

**Migration.** None. ARCH-DEC-49's file hash is unchanged.

**Affected records.** All 29 primaries. All claims that would be cited at E4, which is all 27, stay uncited for that purpose.

**Negative test.** Every primary in the draft traceability file has `e0_completion = NOT_SUITABLE` and `arch_dec_49_satisfied = false`.

**Not authorized.** No E4 citation, no general E0 go, no stage start.

## EAMQ-07 — conflicts

**Status:** `USER_DECISION_PENDING`.

**Problem.** Local pages disagree on `orderId` wording and on execution time windows. `permId` zero is documented while absent and null are not distinguished. The repository already keeps contradictory originals. It has no rule for which purposes a conflict blocks.

**Binding sources.** ARCH-DEC-38 and ARCH-DEC-47 (keep both). ARCH-DEC-26 (quarantine economic effects). ARCH-DEC-61 (unexpected behavior stops the later stage; the marker is not a role; a missing second approval is deny). ARCH-DEC-16 (quarantine conflicts).

**Alternative A — block every purpose that touches the affected record.**  
Advantage: the smallest chance of using a disputed sentence.  
Disadvantage: a byte-integrity check of the page is not the disputed sentence. Blocking the hash because the sentence conflicts mixes levels.

**Alternative B — quarantine by scope.** The conflicting claim is unusable inside its scope. Other claims stay on their own evidence.  
Advantage: matches ARCH-DEC-51.  
Disadvantage: without an append-only adjudication record, a later edit can hide the dispute. That would conflict with ARCH-DEC-38 if the originals or the conflict note were dropped.  
Mark: dropping either original, or clearing the conflict without a new record, is `CONFLICTS_WITH_BINDING_POLICY`.

**Alternative C — scope quarantine, append-only adjudication, conservative escalation.** The conflict blocks purposes that assert the disputed proposition. Unaffected levels keep their own states. A later adjudication is appended. It does not rewrite the originals. Escalation stops the later stage and grants no role. A missing second approval denies the use.  
Advantage: fits ARCH-DEC-38, ARCH-DEC-61, and the level split.  
Disadvantage: someone must keep the quarantine list. This draft only names the conflicts already written in the research register.

**Recommendation (not a selection):** C. IBKR-CLM-01, IBKR-CLM-04, and IBKR-CLM-11 stay `UNRESOLVED_DOCUMENTATION_CONFLICT`. They are not marked `CONTRADICTED` and not resolved.

**Conflicts.** C does not close `XC-01` or `XC-08-IBKR` and does not authorize a role.

**Migration.** No historical limitation text is edited. The draft points at it.

**Affected records.** IBKR-CLM-01, IBKR-CLM-04, IBKR-CLM-11. Scenarios that cite those claims stay `NOT_EXECUTED`, including the identity scenarios IBKR-SCN-A01 onward and the snapshot scenarios that cite CLM-11. The draft does not add scenario executions.

**Negative test.** Fixture `contradictory_evidence` is `NOT_SUITABLE` for every purpose that requires `no_blocking_conflict`. Operational authorization stays false.

**Not authorized.** No reconciliation write, no posting, no release, no reset.

## EAMQ-08 — freshness

**Status:** `USER_DECISION_PENDING`.

**Problem.** ARCH-DEC-60 says a changed tuple needs a new package and forbids an invented calendar interval. A review clock is still tempting.

**Binding sources.** ARCH-DEC-60, verbatim in the decision file: no invented calendar period and no universal statement. ARCH-DEC-50. IBKR-CLM-26. IBKR-SCN-B11, `NOT_EXECUTED`.

**Alternative A — event-based revalidation.** Freshness changes when the product, API client, platform, OS, or account mode changes. The old external claim does not apply to the new tuple.  
Advantage: this is the binding rule.  
Disadvantage: a tuple can stay named while the vendor's behavior changes, and this alternative does not invent a timer to catch that.

**Alternative B — add a time-based review.**  
Advantage: it would force a periodic look.  
Disadvantage: any concrete interval is an invented cadence. An unnamed interval is not a rule.  
Mark: `CONFLICTS_WITH_BINDING_POLICY`.

**Alternative C — purpose-dependent revalidation.** Different purposes could expire on different events, including events other than a tuple change.  
Advantage: a citation and a research note could age differently.  
Disadvantage: if any purpose kept an external claim after the tuple changed, that would contradict ARCH-DEC-60.  
Mark: `REQUIRES_EXPLICIT_SUPERSESSION` if a purpose survives a tuple change. A purpose-specific rule that still drops the claim on every tuple change is not a new calendar, but it is still a new rule and is not adopted here.

**Recommendation (not a selection):** A. The draft freshness axis is `UNKNOWN` where the tuple is `UNRECORDED`. No cadence is added.

**Conflicts.** B conflicts with ARCH-DEC-60. This file contains no number of days, weeks, or releases as a review period.

**Migration.** None. No timestamp is backfilled onto the predecessor HEAD.

**Affected records.** IBKR-CLM-26 and IBKR-SCN-B11, and any later package. The current 29 stay unpinned.

**Negative test.** Fixture `scope_change` blocks purposes that require `scope_current`. The model text states that no calendar predicate exists.

**Not authorized.** No scheduled job, no re-fetch, no broker version probe.

## EAMQ-09 — custody

**Status:** `USER_DECISION_PENDING`.

**Problem.** The primary zip is local, unencrypted, and gitignored. It has no named custodian, no retention duration, and no copy outside this worktree. ARCH-DEC-59 leaves location, access control, and retention to a later decision, and it forbids creating a store in the decision that stated the requirement.

**Binding sources.** ARCH-DEC-59. `TRD-ARCH-03B5.2-archive-custody.md`. The package SHA-256 recorded there and rechecked in this worktree.

**Alternative A — local archive only.** Keep the worktree package as the only copy.  
Advantage: it is the observed state, and it avoids a transfer.  
Disadvantage: one disk is the whole custody story. Loss of the gitignored directory is `BYTES_UNAVAILABLE`.

**Alternative B — redundant external backup.**  
Advantage: survives loss of this worktree.  
Disadvantage: a copy outside the machine is a transfer. Encryption, who may restore it, and how long it lives are still unnamed. Doing the copy now would violate this task.  
Mark: performing the transfer in this commit is forbidden. Adopting B without those controls would also be an incomplete reading of ARCH-DEC-59.

**Alternative C — a written custody policy covering encryption, restore, responsibility, and retention, with no bytes moved until a later decision.**  
Advantage: names the gaps ARCH-DEC-59 already left open.  
Disadvantage: the policy is not yet the store. The current zip stays unencrypted and local.

**Recommendation (not a selection):** C as the shape of a later decision. This commit does not encrypt, upload, copy, or delete the archive.

**Conflicts.** Putting broker raw payloads or secrets into git is `CONFLICTS_WITH_BINDING_POLICY` under ARCH-DEC-59. The documentation zip is not a broker payload. It still is not committed.

**Migration.** The custody tool is unchanged. The package hash is unchanged.

**Affected records.** The 29 primary bodies. The five extra local files identified by the predecessor stay outside the package.

**Negative test.** The fixture `missing_bytes` is `NOT_SUITABLE` for purposes that require `bytes_hash_verified`. The test does not treat a missing directory as `HASH_VERIFIED`.

**Not authorized.** No storage action, no transfer, no new archive, no credential.

## EAMQ-10 — empirical evidence

**Status:** `USER_DECISION_PENDING`.

**Problem.** A future broker observation could be one response, a repeated scenario, or a package with limits and counterevidence. The current rows are all `NOT_EXECUTED`.

**Binding sources.** ARCH-DEC-54. ARCH-DEC-55. ARCH-DEC-48. ARCH-DEC-14. ARCH-DEC-62. The scenario matrix oracle limits. All 43 scenarios in the corroboration file.

**Alternative A — one observation.** A single payload verifies the claim.  
Advantage: small.  
Disadvantage: one payload cannot show reuse, coverage, or a counterexample, and ARCH-DEC-55 forbids turning one observation into uniqueness.  
Mark: using one observation to verify a claim, uniqueness, completeness, or finality is `CONFLICTS_WITH_BINDING_POLICY`.

**Alternative B — repeatable scoped scenarios.** The 43 scenario identifiers are the unit. A repeat inside one scope can be reported.  
Advantage: matches the existing matrix.  
Disadvantage: a repeated capture can still be mistaken for broker completeness. ARCH-DEC-54 forbids that conclusion.

**Alternative C — reproducible evidence packages with explicit oracle limits and counterevidence.** `VERIFIED_WITHIN_SCOPE` would require the package, the scope, the limit, and the counterevidence. It would still not be a universal guarantee, a stage go, or ratification.  
Advantage: the limit is part of the pass. Absence of a run stays `NOT_EXECUTED`.  
Disadvantage: no current scenario can enter that state. The draft does not put any scenario there.

**Recommendation (not a selection):** C as the bar a later package would have to meet. This commit leaves B = `NOT_EXECUTED` on all 27 claims and all 43 scenarios.

**Conflicts.** An empirical note that a document is wrong does not by itself edit the document's status or authorize a correction booking.

**Migration.** The corroboration file stays the historical execution record. The draft projection repeats `NOT_EXECUTED`.

**Affected records.** All 27 claims and all 43 scenarios. IBKR-SCN-A10 and IBKR-SCN-A11 stay `NOT_EXECUTED`. IBKR-SCN-C08 through IBKR-SCN-C11 stay `NOT_EXECUTED`.

**Negative test.** No draft row has B = `VERIFIED_WITHIN_SCOPE`. A synthetic observation does not clear a documentation conflict.

**Not authorized.** No scenario execution, no fault injection, no read, no order.

## EAMQ-11 — governance

**Status:** `USER_DECISION_PENDING`.

**Problem.** Someone must eventually accept or reject these drafts. ARCH-DEC-62 forbids self-approval in the capture commit. ARCH-DEC-61 forbids turning a stop marker into a role. ARCH-DEC-33 gives review no posting path.

**Binding sources.** ARCH-DEC-62. ARCH-DEC-61. ARCH-DEC-33. ARCH-DEC-07 (an ADFR cell leaves `NOT_VERIFIED` only with a dated approval of a named row and an evidence record). This file is not that record.

**Alternative A — a separate manual review.** A person writes a later note.  
Advantage: it is not this commit approving itself.  
Disadvantage: a note in the same package can be mistaken for the decision. ARCH-DEC-62 says it is not.

**Alternative B — role-based review.** Named roles accept evidence.  
Advantage: the approver is identifiable.  
Disadvantage: a role that can reset, post, release, dispatch, or approve its own capture contradicts ARCH-DEC-61, ARCH-DEC-33, and ARCH-DEC-62.  
Mark: such a role is `CONFLICTS_WITH_BINDING_POLICY`.

**Alternative C — versioned policy, review, and authorization records.** Each acceptance names the policy version, the evidence identifiers, the commit that captured them, and a later commit that accepts them. The accepter is not the capture commit. No role gains reset, post, release, or dispatch.  
Advantage: satisfies the separation and the "no self-approval" rule without inventing an operator.  
Disadvantage: nothing in this commit is accepted. The questions stay pending.

**Recommendation (not a selection):** C. This commit is the capture of a draft. It is not the review and not the authorization.

**Conflicts.** Self-approval in this commit is forbidden. ADFR `verification` stays `NOT_VERIFIED`.

**Migration.** A later acceptance would be a new instruction and a new commit. It would not amend this commit in place.

**Affected records.** EAMQ-01 through EAMQ-12, and any later use of the 29, 27, and 43 identifiers. `XC-09-RESET` stays OPEN.

**Negative test.** Fixture `missing_separate_authorization` keeps `CLAIM_RATIFICATION` unsuitable and keeps operational authorization false when the evidence predicates are all `TRUE`.

**Not authorized.** No role, no second-approval simulation, no ADFR promotion, no live trading.

## EAMQ-12 — migration

**Status:** `USER_DECISION_PENDING`.

**Problem.** The new words can replace the historical registers, sit beside them, or be appended as a versioned projection that a later decision may ratify.

**Binding sources.** ARCH-DEC-08 (do not relabel source provenance). ARCH-DEC-62. The protected hashes of the registers, the decision files, the protocol, the registry, and ADFR.

**Alternative A — keep the historical model only.** Do not add a projection.  
Advantage: nothing new can be misread as a status change.  
Disadvantage: the level split and the pending questions stay scattered in reports.

**Alternative B — a parallel draft projection.** A second file repeats the identifiers with draft labels.  
Advantage: the historical files stay put.  
Disadvantage: without a version and an append-only rule, a later edit can be mistaken for the original register.

**Alternative C — a versioned append-only projection, ratified only by a later explicit decision.** The projection names its policy version, refuses to overwrite historical statuses, and stays `DRAFT_NOT_RATIFIED` until a later commit says otherwise.  
Advantage: the 29, 27, and 43 identifiers are traceable without a rewrite.  
Disadvantage: two layers exist until a later decision. That is preferable to a silent rewrite.

**Recommendation (not a selection):** C. This commit writes that projection. It does not ratify it. Overwriting a historical status is `CONFLICTS_WITH_BINDING_POLICY`.

**Conflicts.** The projection sets no `VERIFIED_PAIR`, no empirical upgrade, and no `arch_dec_49_satisfied = true`.

**Migration.** The files listed in the predecessor protection table stay at the same SHA-256. The new JSON is allowlisted as a non-wire draft because the registry test rejects unexpected JSON under `contracts/`. That allowlist entry is not a registry publication.

**Affected records.** All 29, 27, and 43. Historical hypothesis statuses stay, including the 13 documented claims and the scenario rows that already say `DOCUMENTED_CLAIM_NOT_EMPIRICALLY_VERIFIED`.

**Negative test.** Protected hashes match. The draft JSON's historical execution and evidence fields match the corroboration file. No production `src` file changes.

**Not authorized.** No migration of a database, no canonical schema, no wire contract, no deletion of a historical register.

## What a later instruction would still have to do

Answer EAMQ-01 through EAMQ-12 in a new commit. Leave this commit's recommendations as recommendations. If the answer changes ARCH-DEC-49, ARCH-DEC-50, ARCH-DEC-60, or ARCH-DEC-62, name the supersession. Do not start E1, E2, E3, or E4 in that same act unless the instruction is explicitly about those stages. This request is not that instruction.

**NO IMPLEMENTATION.** **NO VERIFICATION.**
