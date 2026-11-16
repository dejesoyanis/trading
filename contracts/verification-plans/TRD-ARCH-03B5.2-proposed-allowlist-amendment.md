# TRD-ARCH-03B.5.2 — proposed allowlist amendment

**Date:** 2026-11-16  
**Role:** reviewable proposal. `document_role` = `NON_RUNTIME_NON_WIRE_PROPOSED_ALLOWLIST_AMENDMENT`.  
**Status:** `NOT_AUTHORIZED`. This file does not authorize a network request.  
**Baseline:** `f5a11dc17fd842ade76f3376ff1a5a4a39aab060`.  
**Fetch performed:** no.  
**Live trading:** NOT AUTHORIZED.  
**New ARCH-DEC:** none. `ARCH-DEC-63` stays unused.

## Proposed addition

| Field | Value |
| --- | --- |
| Scheme | `https` only |
| Host | `github.com` exactly |
| Port | 443 |
| Path prefix | `/ibkr-campus/API-documentation/` |
| Query | only an empty query, or the exact query `plain=1` when it is part of an `editThisPageUrl` already present in an archived H-01 body |
| Methods, if a later instruction authorizes them | GET and HEAD |
| Userinfo | forbidden |
| Cookies and authentication headers | forbidden |
| TLS bypass | forbidden |
| Automatic redirect following | forbidden |

## Publisher-link chain

1. `https://www.interactivebrokers.com/docs/` is H-01. The predecessor recorded a DigiCert EV certificate with `O=IBG LLC` and HTTP 200 for that URL. SHA-256 `1c8f4e050863048a6ce0aae382c5a6cdff21232f81a53eddb8fd691ce39084e6`.
2. The archived body `research-archive/ibkr-public-docs/bodies/00-www_interactivebrokers_com-docs-root.html.bin` contains `editThisPageUrl` `https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/landing-page/index.mdx?plain=1`.
3. The archived TWS API introduction body contains `editThisPageUrl` `https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/tws-api/pages/doc/api-introduction.mdx?plain=1`.
4. The archived Web API introduction body contains `editThisPageUrl` `https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/web-api/pages/introduction/introduction.mdx?plain=1`.

The link is an edit-this-page URL inside the rendered documentation. It is publisher evidence that the path exists in the page. It is not a completed retrieval, not a version map, and not an independent-pair result. The rendered site and a Git source repository may still share one upstream build. That question is `INDEPENDENCE_ADJUDICATION_PENDING`.

## TLS checks required before any later fetch

This task did not connect to `github.com`. A later authorized fetch would still have to record, before accepting a body:

- hostname verification left on
- certificate chain validation left on
- no downgrade from HTTPS
- the certificate subject or SAN matches `github.com` exactly
- a platform certificate for `github.com` does not by itself prove that the `ibkr-campus` path is an IBG LLC publication; the body would still need the publisher-link chain above
- every redirect checked against this exact host and path prefix before it is followed
- rejection of any other host, including `raw.githubusercontent.com`, `api.github.com`, `gist.github.com`, and `codeload.github.com`

## Rejection conditions

- any path outside `/ibkr-campus/API-documentation/`
- login, session, settings, upload, or credential routes
- any query other than empty or exact `plain=1`
- HTTP 403 or 429, with no retry intended to evade the response
- a body that does not correspond to one named primary source and one named blob path
- treating a matching sentence, a second certificate, or a second download as independence by itself

## Hosts not proposed here

`ibkrcampus.com` is already H-02. It is not amended. `ibkrguides.com` and `www.ibkrguides.com` are linked for portal guides, not for these API pages, and stay `HOST_UNVERIFIED`. `interactivebrokers.github.io` has no link in the 29 archived bodies and stays `HOST_UNVERIFIED`. `api.ibkr.com`, loopback, and the login host stay rejected.
