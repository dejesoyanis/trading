# Verification plans

This directory holds documentation-only plans for future evidence. A file here is not a canonical schema, not a wire format, not a registry entry, and not an execution record.

## TRD-ARCH-03B.4

IBKR evidence and verification planning. Ratification: `NOT_RATIFIED`. Every `IBKREVQ` question is `USER_DECISION_PENDING`. Every external case is `NOT_EXECUTED`. External evidence is `EXTERNAL_EVIDENCE_PENDING`. This package does not authorize a broker connection, a read, an order, or a test run. Live trading is not authorized.

| File | Role |
| --- | --- |
| [TRD-ARCH-03B4-ibkr-evidence-inventory.md](TRD-ARCH-03B4-ibkr-evidence-inventory.md) | Claim register. Hypotheses only. |
| [TRD-ARCH-03B4-ibkr-verification-protocol.md](TRD-ARCH-03B4-ibkr-verification-protocol.md) | Future stages E0–E4. Each checkpoint is STOP. |
| [TRD-ARCH-03B4-ibkr-test-matrix.md](TRD-ARCH-03B4-ibkr-test-matrix.md) | Scenario rows. No execution results. |
| [TRD-ARCH-03B4-ibkr-evidence-capture-and-provenance.md](TRD-ARCH-03B4-ibkr-evidence-capture-and-provenance.md) | Proposed future capture labels. Not a wire schema. |
| [TRD-ARCH-03B4-dependency-and-conflict-matrix.md](TRD-ARCH-03B4-dependency-and-conflict-matrix.md) | Evidence gates. No finding is closed. |
| [TRD-ARCH-03B4-approval-requests.md](TRD-ARCH-03B4-approval-requests.md) | IBKREVQ-01 through IBKREVQ-14. Pending. |
| [TRD-ARCH-03B4-plan-index.json](TRD-ARCH-03B4-plan-index.json) | Non-runtime index. Not `registry.json`. |

The reading record is [TRD-ARCH-03B.4-report.md](../../docs/architecture/TRD-ARCH-03B.4-report.md). ARCH-DEC-01 through ARCH-DEC-48 stay in force. A recommendation in the approval requests is not an approval. **NO IMPLEMENTATION.** **NO VERIFICATION.**

## Later policy record (TRD-ARCH-03B.4.2)

On 2026-11-15 the user ratified design-policy choices for IBKREVQ-01 through IBKREVQ-14 as ARCH-DEC-49 through ARCH-DEC-62. The record is [ARCH-DEC-49-bis-62-2026-11-15.md](../decisions/ARCH-DEC-49-bis-62-2026-11-15.md). The machine-readable map is [TRD-ARCH-03B42-resolution-index.json](TRD-ARCH-03B42-resolution-index.json), role `NON_RUNTIME_NON_WIRE_RESOLUTION_INDEX`. It is not a registry, not the historical plan index, and not a wire schema.

The `NOT_RATIFIED` line above is the creation-time plan status. The historical questions, recommendations, and option tables stay as written. The later record approves design policy only. Options are B, A, A, B, B, B, A, A, B, A, A, A, A, B. Count: 8 times A and 6 times B. Option C stays `CONFLICTS_WITH_BINDING_POLICY`. Stages E0 through E4 stay STOP. The record does not authorize a broker connection, a read, an order, paper trading, a uniqueness guarantee, a completeness token, economic posting, risk release, an economic-finality predicate, an OMS transition, broker dispatch, or live trading. External cases stay `NOT_EXECUTED`. External evidence stays `EXTERNAL_EVIDENCE_PENDING`. `XC-01`, `XC-08-IBKR`, `XC-02-PRED`, and the XC-04 operational remainder stay OPEN. Documentation tests are not broker evidence. **NO IMPLEMENTATION.** **NO VERIFICATION.**

## Public research boundary (TRD-ARCH-03B.5)

On 2026-11-16 the user authorized unauthenticated public documentation research and kept stages E0 through E4 at STOP. The existing protocol requires a separate dated authorization that names stage E0 before official text is obtained. No external retrieval was performed. Obtained sources: 0. The machine-readable map is [TRD-ARCH-03B5-source-index.json](TRD-ARCH-03B5-source-index.json), role `NON_RUNTIME_NON_WIRE_RESEARCH_INDEX`. It is not a registry, not the historical plan index, and not a wire schema. `public_documentation_research_authorized=true` is not a stage go. Claims stay `HYPOTHESIS`. Scenarios stay `NOT_EXECUTED`. No read is approved. The reading record is [TRD-ARCH-03B.5-report.md](../../docs/architecture/TRD-ARCH-03B.5-report.md). Its verdict is `PARTIAL`. **NO IMPLEMENTATION.** **NO VERIFICATION.**

## Limited public-documentation acquisition (TRD-ARCH-03B.5.1)

On 2026-11-16 a later instruction named a limited E0 action for unauthenticated public documentation only. The record is [TRD-ARCH-03B5.1-limited-e0-authorization.md](TRD-ARCH-03B5.1-limited-e0-authorization.md). The checkpoint label for that named action is `GO_LIMITED_PUBLIC_DOCS_ONLY`. It is not a general E0 go. E1 through E4 stay STOP. Unnamed E0 actions stay STOP. The 2026-11-15 protocol file is unchanged and still says STOP.

The host allowlist is [TRD-ARCH-03B5.1-host-allowlist.json](TRD-ARCH-03B5.1-host-allowlist.json). The acquisition register is [TRD-ARCH-03B5.1-acquisition-register.json](TRD-ARCH-03B5.1-acquisition-register.json). The claim and scenario register is [TRD-ARCH-03B5.1-research-register.json](TRD-ARCH-03B5.1-research-register.json). All three are `NON_RUNTIME_NON_WIRE`. They are not registry entries. `ARCH-DEC-49` is not satisfied: the second copy is `SECOND_COPY_PENDING`. No read is approved. No environment is selected. The reading record is [TRD-ARCH-03B.5.1-report.md](../../docs/architecture/TRD-ARCH-03B.5.1-report.md). **NO IMPLEMENTATION.** **NO VERIFICATION.**

## Corroboration and offline custody (TRD-ARCH-03B.5.2)

On 2026-11-16 a later instruction continued `GO_LIMITED_PUBLIC_DOCS_ONLY` for source-pair review and an offline archive tool. The record is [TRD-ARCH-03B5.2-limited-e0-authorization.md](TRD-ARCH-03B5.2-limited-e0-authorization.md). It is not a general E0 go. E1 through E4 stay STOP. No new host was fetched. The proposed GitHub path amendment is [TRD-ARCH-03B5.2-proposed-allowlist-amendment.md](TRD-ARCH-03B5.2-proposed-allowlist-amendment.md) and does not authorize a request. Pair results are in [TRD-ARCH-03B5.2-source-pair-adjudication.json](TRD-ARCH-03B5.2-source-pair-adjudication.json). All 29 remain `SECOND_COPY_PENDING`. `ARCH-DEC-49` is not satisfied. Claim and scenario rows stay `NOT_EXECUTED` in [TRD-ARCH-03B5.2-claim-scenario-corroboration.json](TRD-ARCH-03B5.2-claim-scenario-corroboration.json). Custody notes are [TRD-ARCH-03B5.2-archive-custody.md](TRD-ARCH-03B5.2-archive-custody.md). The reading record is [TRD-ARCH-03B.5.2-report.md](../../docs/architecture/TRD-ARCH-03B.5.2-report.md). **NO IMPLEMENTATION.** **NO VERIFICATION.**

## Source independence (TRD-ARCH-03B.5.3)

On 2026-11-22 a later instruction authorized a dated, narrow documentation retrieval for three `editThisPageUrl` values on `github.com/ibkr-campus/API-documentation`. The record is [TRD-ARCH-03B5.3-limited-e0-authorization.md](TRD-ARCH-03B5.3-limited-e0-authorization.md). It is not a general E0 go. E1 through E4 stay STOP. The provisional reading of ARCH-DEC-49 is [TRD-ARCH-03B5.3-independence-adjudication.md](TRD-ARCH-03B5.3-independence-adjudication.md). It does not ratify a pair. Those three URLs returned HTTP 404 and no documentation source. All 29 rows stay `SECOND_COPY_PENDING` in [TRD-ARCH-03B5.3-pair-evaluation.json](TRD-ARCH-03B5.3-pair-evaluation.json). `ARCH-DEC-49` is not satisfied. The unresolved questions are [TRD-ARCH-03B5.3-unresolved-approval-requests.md](TRD-ARCH-03B5.3-unresolved-approval-requests.md). They approve nothing. The reading record is [TRD-ARCH-03B.5.3-report.md](../../docs/architecture/TRD-ARCH-03B.5.3-report.md). **NO IMPLEMENTATION.** **NO VERIFICATION.**

## Evidence assurance draft (TRD-ARCH-03B.6)

On 2026-11-27 the user selected IBKRSRCQ-01 variant C as `USER_SELECTED_FOR_DESIGN_ONLY`. That selection is an elaboration direction. It is not a ratification and it does not change ARCH-DEC-49. EAMQ-01 through EAMQ-12 are `USER_DECISION_PENDING` in [TRD-ARCH-03B6-approval-requests.md](TRD-ARCH-03B6-approval-requests.md). The draft model is [TRD-ARCH-03B6-evidence-assurance-model.md](TRD-ARCH-03B6-evidence-assurance-model.md). The purpose comparison is [TRD-ARCH-03B6-policy-matrix.md](TRD-ARCH-03B6-policy-matrix.md). The conflict review is [TRD-ARCH-03B6-source-policy-conflict-review.md](TRD-ARCH-03B6-source-policy-conflict-review.md). The projection is [TRD-ARCH-03B6-draft-traceability.json](TRD-ARCH-03B6-draft-traceability.json), role `NON_RUNTIME_NON_WIRE_DRAFT_TRACEABILITY`. It is not a registry, not a canonical type, and not a wire schema. All 29 primaries stay `SECOND_COPY_PENDING`. `ARCH-DEC-49` is not satisfied. `ARCH-DEC-63` stays unused. No supersession is decided. The reading record is [TRD-ARCH-03B.6-report.md](../../docs/architecture/TRD-ARCH-03B.6-report.md). **NO IMPLEMENTATION.** **NO VERIFICATION.**

## Decision contract finalization (TRD-ARCH-03B.6.1)

On 2026-11-27 the user selected EAMQ-01 through EAMQ-12 variant C, and EAM-REF-01 through EAM-REF-04, for contract finalization only. That selection is not a ratification. The drafts are [TRD-ARCH-03B6.1-decision-contracts.md](TRD-ARCH-03B6.1-decision-contracts.md), [TRD-ARCH-03B6.1-purpose-policy-matrix.md](TRD-ARCH-03B6.1-purpose-policy-matrix.md), [TRD-ARCH-03B6.1-claim-requirement-matrix.json](TRD-ARCH-03B6.1-claim-requirement-matrix.json), [TRD-ARCH-03B6.1-supersession-draft.md](TRD-ARCH-03B6.1-supersession-draft.md), [TRD-ARCH-03B6.1-conflict-traceability.json](TRD-ARCH-03B6.1-conflict-traceability.json), and [TRD-ARCH-03B6.1-ratification-review.md](TRD-ARCH-03B6.1-ratification-review.md). Their role is `NON_RUNTIME_NON_WIRE` and their status is `DRAFT_NOT_RATIFIED`. Proposed identifiers 63 through 74 are not allocated. `ARCH-DEC-63` stays unused. ARCH-DEC-49 stays binding and unsatisfied. ARCH-DEC-60 is not superseded. No current E0 or E4 pass is claimed. The reading record is [TRD-ARCH-03B.6.1-report.md](../../docs/architecture/TRD-ARCH-03B.6.1-report.md). **NO IMPLEMENTATION.** **NO VERIFICATION.**
