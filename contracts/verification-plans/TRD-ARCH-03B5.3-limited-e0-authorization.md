# TRD-ARCH-03B.5.3 — narrow public-documentation authorization

**Date:** 2026-11-22  
**Role:** dated authorization record. `document_role` = `NON_RUNTIME_NON_WIRE_AUTHORIZATION_RECORD`.  
**Baseline:** `8bc8b42a8a8b758951c6d6782f4efc3e3290d028` on `main`.  
**User word:** `los`.  
**Live trading:** NOT AUTHORIZED.  
**New ARCH-DEC:** none. `ARCH-DEC-63` stays unused.  
**ARCH-DEC-49 satisfied:** false. This record does not ratify a source pair.

This file is not a design-policy ratification. It does not edit the 2026-11-15 protocol, the 03B.5.1 allowlist, or ARCH-DEC-01 through ARCH-DEC-62. **NO IMPLEMENTATION.** **NO VERIFICATION.**

## What the user authorized

The instruction dated 2026-11-22 authorizes one action-specific E0 step: unauthenticated public documentation research for the already archived IBKR pages and, after the provenance checks in `TRD-ARCH-03B5.3-independence-adjudication.md`, HTTPS GET or HEAD of `github.com/ibkr-campus/API-documentation` only where an archived `editThisPageUrl` names that path. The historical protocol cell for stage E0 stays STOP. This is not a blanket E0 go, not a GitHub API go, and not permission for any other repository.

## What stays STOP

| Stage or action | Position |
| --- | --- |
| E0 actions other than the named public-documentation inspection and the three archived GitHub URLs | STOP |
| E1 offline fixtures and replay | STOP |
| E2 broker reads | STOP |
| E3 broker fault injection and order experiments | STOP |
| E4 adjudication and ratification | STOP |
| Broker login, account, session, TWS, IB Gateway, Client Portal account or API access | STOP |
| Order placement, cancellation, modification, replacement, retry | STOP |
| Paper trading and live trading | STOP |
| Identity resolver, canonical schema, DDL, migration | STOP |
| Economic posting, reservation release, finality, OMS transition, broker dispatch | STOP |

`reads_approved` stays `NO_READS_APPROVED`. `external_broker_tests_executed` stays false. `live_trading_authorized` stays false. No environment is selected. No version tuple is invented. A documentation response is not empirical broker evidence.
