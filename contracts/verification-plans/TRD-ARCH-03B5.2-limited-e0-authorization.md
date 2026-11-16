# TRD-ARCH-03B.5.2 — scope-specific public-documentation authorization

**Date:** 2026-11-16  
**Role:** dated authorization record for one named continuation. `document_role` = `NON_RUNTIME_NON_WIRE_AUTHORIZATION_RECORD`.  
**Baseline:** `f5a11dc17fd842ade76f3376ff1a5a4a39aab060` on `main`. Subject: `TRD-ARCH-03B.5.1: Acquire Official IBKR E0 Documentation`.  
**Predecessor:** `docs/architecture/TRD-ARCH-03B.5.1-report.md`, verdict `PARTIAL`, 29 archived primary documents, complete independent pairs 0, `SECOND_COPY_PENDING`.  
**Live trading:** NOT AUTHORIZED.  
**New ARCH-DEC:** none. `ARCH-DEC-63` stays unused.  
**ARCH-DEC-49 satisfied:** false. This record does not ratify a source pair and does not relax the independence wording.

This file is not a design-policy ratification. It does not edit `contracts/verification-plans/TRD-ARCH-03B4-ibkr-verification-protocol.md`, `contracts/verification-plans/TRD-ARCH-03B5.1-limited-e0-authorization.md`, `contracts/verification-plans/TRD-ARCH-03B5.1-host-allowlist.json`, or ARCH-DEC-01 through ARCH-DEC-62. **NO IMPLEMENTATION.** **NO VERIFICATION.**

## What the user authorized on 2026-11-16

The user instruction for TRD-ARCH-03B.5.2 authorizes a narrow continuation of `GO_LIMITED_PUBLIC_DOCS_ONLY`. The continuation is only:

- inspect and verify the 29 previously archived official public documents and their acquisition metadata
- identify public official documentation routes from those documents and from the existing allowlist
- unauthenticated HTTPS GET and HEAD only for hosts and path prefixes already written in `TRD-ARCH-03B5.1-host-allowlist.json`
- archive a body only when a request in that perimeter actually returns one
- design and locally test an offline export, verify, and restore process for the documentation archive

The checkpoint label remains `GO_LIMITED_PUBLIC_DOCS_ONLY`. It is not a general E0 go, not an E0 completion, and not permission to execute any other stage. A proposed allowlist amendment is not itself permission to send a request.

## What this continuation does not add

No new hostname and no new path class is authorized by this file. `github.com`, `interactivebrokers.github.io`, and `ibkrguides.com` stay outside the fetch perimeter. `ibkrcampus.com` stays the predecessor H-02 entry. The three documentation URLs already recorded as HTTP 403 were not requested again. A repeat of a failed retrieval is not a bypass.

## What stays STOP

| Stage or action | Position |
| --- | --- |
| E0 actions other than the named public-documentation inspection and allowlisted GET or HEAD | STOP |
| E1 offline fixtures and replay | STOP |
| E2 broker reads | STOP |
| E3 broker fault injection and order experiments | STOP |
| E4 adjudication and ratification | STOP |
| Broker login, account, session, TWS, IB Gateway, Client Portal account or API access | STOP |
| Order placement, cancellation, modification, replacement, retry | STOP |
| Paper trading and live trading | STOP |
| Identity resolver, canonical schema, DDL, migration | STOP |
| Economic posting, reservation release, finality, OMS transition, broker dispatch | STOP |

`reads_approved` stays `NO_READS_APPROVED`. A documentation sentence that names an operation does not approve calling it. No environment class is selected. No version tuple is invented. A public documentation GET is not a broker API read. ARCH-DEC-62 keeps a later ratification in a different instruction and a different commit.
