# TRD-ARCH-03B.5.3 — provisional independence adjudication

**Frozen:** 2026-11-22, before any network request of this milestone.  
**Role:** provisional operational interpretation. `document_role` = `NON_RUNTIME_NON_WIRE_INDEPENDENCE_ADJUDICATION`.  
**Not a decision.** This file does not ratify, amend, or restate ARCH-DEC-49 as a new policy. `ARCH-DEC-63` stays unused.  
**Baseline:** `8bc8b42a8a8b758951c6d6782f4efc3e3290d028` on `main`. Subject: `TRD-ARCH-03B.5.2: Corroborate IBKR Docs and Archive Integrity`.  
**Predecessor:** `docs/architecture/TRD-ARCH-03B.5.2-report.md`, verdict `PARTIAL`.  
**Live trading:** NOT AUTHORIZED.  
**Reads:** `NO_READS_APPROVED`.  
**External broker tests:** `external_broker_tests_executed=false`.

Later retrieval results belong in `TRD-ARCH-03B5.3-retrieval-and-provenance.json` and `TRD-ARCH-03B5.3-pair-evaluation.json`. They do not rewrite this contract. A matching sentence found after the freeze cannot turn a row below from `UNKNOWN` or `FAIL` into `VERIFIED_PAIR`.

## What ARCH-DEC-49 already says

ARCH-DEC-49, IBKREVQ-01 option B, remains `RATIFIED_DESIGN_POLICY_ONLY`, `NOT_IMPLEMENTED`, and `NOT_VERIFIED`. The decided sentence is:

> Nur tatsächlich beschaffte, versionierte offizielle IBKR-Primärtexte mit Abrufdatum als Primärquelle; zusätzlich zweite unabhängig beschaffte Kopie derselben Version vor einer späteren E4-Zitierung. Zweite Kopie ist keine unabhängige empirische Brokerbestätigung. Keine Quelle, URL, Version oder Beschaffung erfinden.

The binding English scope in the same decision file says a later package may treat as a primary source only an official IBKR primary text that was actually obtained, that is versioned, and that carries a retrieval date. Before a later E4 citation, a second copy of that same version must also have been obtained independently. The second copy checks retrieval. It is not an independent empirical confirmation of broker behavior.

The predecessor left the procurement wording unresolved: the sentence does not say whether "unabhängig beschafft" means a separate retrieval, a separate hostname, or a separate publisher build. This milestone was told not to choose that policy in order to produce a pass. The package-level mark therefore stays `INDEPENDENCE_ADJUDICATION_PENDING`.

## Five separate questions

These words are not interchangeable.

| Question | What would have to be shown | What does not show it |
| --- | --- | --- |
| Authenticity | A documented chain from an official IBKR-controlled publication to the candidate bytes: the archived page, the exact `editThisPageUrl`, the repository path, and ownership evidence beyond a GitHub username. | The username `ibkr-campus`, a link by itself, HTTP 200, or a certificate for `github.com`. |
| Acquisition independence | A second copy obtained by a distinct, traceable publication or distribution path. | A repeated GET, a content-negotiated alias, a cache replay, a mirror of the same response, or a re-export of the primary archive. |
| Independent authorship | A second text that is not the build input, the render, or another export of the same publication. | A different host that publishes the upstream source of the page being checked. |
| Version equivalence | An explicit release, version, or commit mapping, or a written equivalence argument tied to that mapping. The raw hashes and the transformation stay recorded either way. | Similar prose, a shared timestamp, a page date, or the branch name `main` with no pinned commit on both sides. |
| Scope | The comparison speaks about one document, one section, and one version. | Order-id uniqueness, snapshot completeness, runtime safety, or the other primaries. |

Distribution independence is not independent authorship. A GitHub repository that is the upstream source of an IBKR page can be a separately retrieved copy of that publication stream. It is not, by that fact, a second author confirming the text. ARCH-DEC-49 asks for an independently obtained copy of the same version. It does not say that the upstream file of the same Fern page is enough, and it does not say that it is not enough. That gap is a policy choice. This file does not make it.

## Pre-fetch evidence

Checked on 2026-11-22 before this contract was used to permit a request:

| Check | Result |
| --- | --- |
| Branch, HEAD, subject, clean worktree | `main`, `8bc8b42a8a8b758951c6d6782f4efc3e3290d028`, predecessor subject, `git status --porcelain` empty |
| Primary count | 29, `SRC-03B51-001` through `SRC-03B51-029` |
| Primary bytes | every archive path present; SHA-256 and byte count match the acquisition register |
| Custody package | 736238 bytes, SHA-256 `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e` |
| Custody meaning | local, unencrypted, no custodian, no retention duration, no remote backup |
| `document_version` on every primary | `UNRECORDED` |
| `editThisPageUrl` inside the 29 bodies | three HTML bodies only |

The three links, each copied from the archived body named here:

| Primary | Body SHA-256 | Exact link |
| --- | --- | --- |
| `SRC-03B51-001` | `1c8f4e050863048a6ce0aae382c5a6cdff21232f81a53eddb8fd691ce39084e6` | `https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/landing-page/index.mdx?plain=1` |
| `SRC-03B51-003` | `b1f546a59fbf64d7f896d56163de866306ddba151fef62df890e0a414621dac8` | `https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/tws-api/pages/doc/api-introduction.mdx?plain=1` |
| `SRC-03B51-004` | `2aa3477c00269ad6b7f2d47bebfba67e4af580099ab10052a0cbc786463a6d71` | `https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/web-api/pages/introduction/introduction.mdx?plain=1` |

`SRC-03B51-008` (OrderId), `SRC-03B51-010` (Execution), `SRC-03B51-012` (Execution Details), and the other markdown primaries do not contain `editThisPageUrl`. The TWS HTML nav link `/docs/tws-api/doc/quick-start/order-id` is an on-site path, not a GitHub source URL. No GitHub path is inferred for those pages. The limitations markdown mentions `github.com` only inside a Chromium protobuf URL. That URL is out of scope.

The Fern payload beside the three edit links also contains the strings `orgName` `ibkr` and `docsUrl` `ibkrcampus.com/docs`. Those are configuration fields in the archived page. They are part of the candidate chain. They are not a corporate-registration record for the GitHub account.

## Decision table at freeze

`PASS` means the criterion is already established from the archived primaries and this wording. `FAIL` means the criterion is already refused. `UNKNOWN` means the bytes that would decide it are not in hand, or the ratified sentence does not pick an answer. `VERIFIED_PAIR` needs every required criterion to be `PASS` under a reading the decision already permits.

| ID | Criterion | At freeze | Why |
| --- | --- | --- | --- |
| C1 | 29 primaries were actually obtained and still match the register | PASS | Local hashes match. No new primary fetch is a substitute. |
| C2 | Those primaries are the predecessor's official H-01 pages | PASS | Predecessor record: DigiCert EV, `O=IBG LLC`, host `www.interactivebrokers.com`, path under `/docs`. This milestone does not open a new connection to that host and does not re-prove the certificate. |
| C3 | Each primary carries an explicit document version | FAIL | The register value is `UNRECORDED` on all 29. A date in the page is not adopted as a version. |
| C4 | Each primary carries a retrieval timestamp | PASS | `retrieved_at_utc` is present on the acquisition rows. |
| C5 | A second copy has been obtained in this milestone | UNKNOWN | No request has been sent. Absence stays `SECOND_COPY_PENDING` until a body is stored. |
| C6 | The three candidate URLs are not the primary URL | PASS | Host and path differ. This is only the rejection of a same-URL repeat. |
| C7 | A different host is acquisition independence | UNKNOWN | Separate retrieval and separate hostname are visible in the URL. Separate build is not. The decision does not choose among those readings. |
| C8 | The GitHub path is an official IBKR-controlled publication | UNKNOWN | The edit link is a candidate provenance connection. The username and `orgName` string do not establish IBG LLC control. A later `github.com` certificate would identify GitHub. |
| C9 | The candidate is the same version as the primary | UNKNOWN | No commit, release, or product tuple is on the primary. `blob/main` is a branch, not a pin. |
| C10 | Upstream source counts as independent corroboration | FAIL | Not as authorship. The file that Fern rendered into the page is the same publication stream unless a later decision says procurement independence is enough. |
| C11 | One compared section covers all 29 primaries or broker behavior | FAIL | Scope stays the one document that was actually compared. The second copy is not empirical broker evidence. |
| C12 | The ratified wording unambiguously permits `VERIFIED_PAIR` for this relationship | FAIL | C3, C7, C8, and C10 are not a permitted pass. The status stays `INDEPENDENCE_ADJUDICATION_PENDING` when a candidate body exists, and `SECOND_COPY_PENDING` when it does not. |

C12 is the operational gate. It was failed before retrieval on purpose. A later byte match does not reopen it inside this milestone.

## Comparison algorithm `NORM-MD-V1`

Used only after both bodies exist. It is not a version proof.

1. Keep the raw SHA-256 of each stored body.
2. Decode both as strict UTF-8. A decode failure is `NOT_COMPARABLE_ENCODING`.
3. If the candidate content type is HTML, or the body is an HTML document, do not treat the page chrome as the markdown source. A source file counts only when those source bytes are inside the same `github.com` response. If they are not, the result is `SOURCE_BYTES_NOT_IN_ALLOWED_RESPONSE`. No other host is contacted to finish the extraction.
4. For two text bodies, normalize line endings to `\n` and then compare. Do not delete prose, front matter, timestamps, or repeated blank lines. Equality of that normalized form is `NORMALIZED_BYTE_EQUAL`. Anything else is `NORMALIZED_BYTE_DIFFER`.
5. An HTML primary against a markdown candidate is `FORMAT_MISMATCH_HTML_VS_MARKDOWN` even if a heading is shared.
6. `version_equivalence` is `PASS` only when both sides cite the same explicit release, version, or commit. `NORMALIZED_BYTE_EQUAL` without that citation stays `UNKNOWN`. Similar text, a shared date, or the word `main` is `FAIL` as a version proof.

## Falsifiers

A row cannot become `VERIFIED_PAIR` when any of these is true:

| Test | Refused class |
| --- | --- |
| F1 | Same URL requested again, including a byte-identical second GET already on disk |
| F2 | Same path with and without `.md` on `www.interactivebrokers.com` |
| F3 | Third-party mirror, search snippet, or republished excerpt |
| F4 | GitHub owner other than the exact archived path, including a fork |
| F5 | No explicit version or commit mapping onto the primary |
| F6 | Candidate URL with no stored second-copy bytes |
| F7 | Redirect, script, or embed whose next host is `raw.githubusercontent.com`, `objects.githubusercontent.com`, `api.github.com`, `codeload.github.com`, an archive or release path, or any other host |
| F8 | Normalized text match offered as the version identity |
| F9 | Upstream Fern source described as an independent author |
| F10 | A result on one primary copied onto a primary that has no candidate |

`REJECTED` is for a candidate that fails F1, F2, F3, F4, or F7. It is not the label for "we have not decided the policy." That label is `INDEPENDENCE_ADJUDICATION_PENDING`. `SECOND_COPY_PENDING` means no second body was stored for that primary.

## Request rule that this contract authorizes

The user instruction of 2026-11-22, the word `los`, is a dated E0 action for public documentation only. The only URLs that may be requested are the three links in the table above, plus a redirect target that `tools/research/e0_doc_scope.py` classifies as allowed. The client requirements are:

- HTTPS to `github.com` port 443, certificate validation and hostname checks left on
- GET or HEAD, no other method
- no cookie, no authorization header, no userinfo
- redirects not followed inside the client; a `Location` is classified and then either refused or requested as its own logged call
- no proxy hop added by this task
- no `raw.githubusercontent.com`, GitHub API, `git clone`, release, or archive endpoint

If those three responses do not contain the documentation source, the fetch stops. A missing orderId file is not a reason to invent its blob path.

Tool inventory before the request: curl 8.22.0 does not follow redirects unless `--location` is set and does not send a cookie jar unless one is supplied. Python 3.14 `urllib.request` does follow redirects and may use environment proxies, so that opener is not used. `ssl.create_default_context()` reports certificate verification and hostname checks enabled. The selected client is `http.client.HTTPSConnection` with that context. Path scope can be enforced. The network step is not skipped for lack of a capable client.

## What this contract does not do

It does not change ARCH-DEC-49 through ARCH-DEC-62. It does not satisfy ARCH-DEC-49. It does not select an environment, pin a version tuple, approve a read, or move E1, E2, E3, or E4 off STOP. It does not call a documentation page empirical broker evidence. A later user decision, in a different instruction and a different commit, would be required before any of the `UNKNOWN` policy rows could become a pair.
