# TRD-ARCH-03B.5.3 — unresolved approval requests

**Date:** 2026-11-22  
**Role:** non-authorizing questions. `document_role` = `NON_RUNTIME_NON_WIRE_APPROVAL_REQUEST`.  
**Status:** `NOT_A_DECISION`. Nothing in this file is approved by being written down.  
**Baseline:** `8bc8b42a8a8b758951c6d6782f4efc3e3290d028`.  
**New ARCH-DEC:** none. `ARCH-DEC-63` stays unused.  
**Live trading:** NOT AUTHORIZED.  
**Reads:** `NO_READS_APPROVED`.

These questions are for a later instruction and a later commit. Answering them here would be the policy choice this milestone was told not to make. ARCH-DEC-62 still separates that later acceptance from this capture.

## What was established without a new decision

The 29 primary files still match the acquisition register. Three archived HTML pages contain an `editThisPageUrl` on `github.com/ibkr-campus/API-documentation`. Those three URLs were requested. Each returned HTTP 404 HTML titled Page not found. The documentation source was not in the response. No redirect was followed. `raw.githubusercontent.com`, `api.github.com`, and archive endpoints were not requested. No `VERIFIED_PAIR` was assigned. The frozen reading stays `INDEPENDENCE_ADJUDICATION_PENDING`.

## Questions a later instruction would have to decide

1. Does "unabhängig beschaffte Kopie" in ARCH-DEC-49 mean a separate retrieval of the same publication, including the upstream file that a Fern page renders, or a second publication that is not the build input of the primary? This milestone does not choose.
2. What explicit version token would make a GitHub blob on branch `main` the same version as a primary whose `document_version` is `UNRECORDED`? A shared sentence, a page date, or the branch name is not that token.
3. What ownership evidence, beyond the username `ibkr-campus` and the archived `orgName` string `ibkr`, would show that the GitHub path is an IBG LLC publication? A certificate for `github.com` does not answer this.
4. If a later instruction wants the file bytes after this HTTP 404, it has to name the next URL. This request does not add `raw.githubusercontent.com`, the GitHub API, `git clone`, or any path that was not already in an archived `editThisPageUrl`.

Until those questions are decided against actual source bytes, ARCH-DEC-49 stays unsatisfied. E1, E2, E3, and E4 stay STOP. No read is approved. No broker connection is approved.
