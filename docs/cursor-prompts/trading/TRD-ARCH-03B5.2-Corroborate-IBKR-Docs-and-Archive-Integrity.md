# Cursor execution prompt — TRD-ARCH-03B.5.2

## Independent official-documentation corroboration and reproducible evidence custody

**Instruction date:** 2026-11-16  
**Authority:** User approval to execute this narrowly scoped follow-up to TRD-ARCH-03B.5.1.  
**Mode:** Public official-documentation research, provenance and offline archive verification only. No trading runtime.  
**Git:** Exactly one local commit if safe; **NO PUSH**.  
**Commit subject:** `TRD-ARCH-03B.5.2: Corroborate IBKR Docs and Archive Integrity`

This file archives the executed instruction. It is not a second authorization and not a broker approval.

## 0. Authorization and non-negotiable boundaries

The user authorizes **only** these E0 activities: (a) inspect and verify the 29 previously archived official public documents and their acquisition metadata, (b) identify and independently establish provenance for alternative *public official* IBKR documentation distribution routes, (c) perform unauthenticated HTTPS GET/HEAD for **explicitly verified and allowlisted public documentation hosts and paths** under the existing limited E0 public-docs permission, (d) archive independently obtained copies and record their provenance and differences, and (e) design and locally test a reproducible **offline** archive export/restore/verification process. This is a narrowly scoped extension/continuation of `GO_LIMITED_PUBLIC_DOCS_ONLY`; record a dated scope-specific authorization. It is **not** a blanket E0 GO, an E0 completion, or approval to execute any other stage.

If a new hostname or path class is needed, first establish its official provenance through verifiable publisher evidence; create a dated, reviewable **proposed allowlist amendment** with exact HTTPS host, path prefixes, publisher-link chain, TLS checks and rejection conditions. A proposed amendment **does not itself authorize a network request**. For hosts/path classes absent from the previously approved E0 allowlist, **STOP before fetching and request separate explicit user authorization for those exact additions**. You may fetch only within the already authorized allowlist, with its existing controls, unless the user has separately authorized the additions. No speculative DNS probing, scraping login pages or broad crawling. If independence cannot be achieved within the authorized perimeter, record `SECOND_COPY_PENDING` and report PARTIAL. Do not silently weaken ARCH-DEC-49.

**Never authorized:** E1–E4 (all STOP); TWS/IB Gateway/Client Portal startup, login, session or account access; broker API requests (including nominal reads); paper/live orders; order/cancel/modify/replace/retry; external broker tests; fault injection; broker dispatch; writer takeover; OMS transitions; economic posting, finality, reversal or reservation release; identity resolver, canonical schemas, migrations, production source edits, credential handling, or live trading. `NO_READS_APPROVED` remains true. A public documentation GET is not a broker API read. Do not claim actual IBKR behavior has been empirically verified.

No ARCH-DEC is ratified or amended by this task. ARCH-DEC-01..62 remain binding, especially ARCH-DEC-49 (two independently obtained copies), 50 (one pinned version tuple per evidence package), 52/53 (environment and read restrictions), 54 (capture != broker completeness), 57 (offline-only fault labels), 59 (evidence custody), 60 (revalidation), 62 (collection and later adjudication separated). `ARCH-DEC-63` must remain unused unless already used at baseline; allocate no new ID.

## 1. Mandatory preflight and preservation

1. Start at repo root. Capture `git branch --show-current`, `git status --porcelain`, `git rev-parse HEAD`, subject, toolchain, current date. Require clean worktree; on dirty worktree STOP, do not reset/stash/clean/checkout.
2. Confirm predecessor report `docs/architecture/TRD-ARCH-03B.5.1-report.md` and its `PARTIAL` verdict, 29 archived primary documents, zero independent complete pairs, `SECOND_COPY_PENDING`, 27 claims, 43 scenarios, 12 named but unapproved read operations, limited E0 authorization. Confirm current baseline hashes from actual files, not from this prompt.
3. Recheck all 12 entries of `contracts/source-manifest.json` against actual SHA-256 and byte counts. Record registry, source manifest, ADFR JSON/CSV, ARCH-DEC-01..62 hashes; 78 ADFR entries all `NOT_VERIFIED`, one supersession `ADFR-CROSS-005` -> `ADFR-CR-B10-001`; `SKELETON_NOT_CANONICAL`, `part_b=NO-GO`, `live_trading_authorized=false`, `broker_uniqueness_evidence=EVIDENCE_PENDING`.
4. Read the existing E0 protocol, dated authorization, host allowlist, `TRD-ARCH-03B5.1-acquisition-register.json`, research register and existing archive tests. Verify `research-archive/ibkr-public-docs/` is ignored and contains the expected 29 source bodies; if missing, do not claim a successful byte check. Report `ARCHIVE_UNAVAILABLE` and implement safe restoration logic against supplied local archive artifacts only.
5. Preserve all historical records byte-for-byte. No rewritten prior acquisition register, approval request, prior report or decision file; new records reference old source IDs and hashes.

## 2. Independence: define a falsifiable evidence standard

Define a source-pair adjudication table for every original source with explicit fields: `primary_source_id`, `primary_sha256`, `primary_retrieval_route`, `candidate_second_source_id`, `second_route`, `publisher_provenance`, `version_identity_basis`, `content_comparison_method`, `independence_basis`, `independence_limitations`, `result`, `review_required`.

Distinguish at least:

- `SAME_URL_REPEAT`: repeat GET, byte-identical or not; **not independent**.
- `SAME_ORIGIN_ALTERNATE_FORMAT`: e.g. `.md` vs content-negotiated HTML, often same backend; **not automatically independent**.
- `OFFICIAL_SEPARATE_DISTRIBUTION`: separately published official route with verified publisher chain and independently retrievable version-equivalent content; **candidate only**, not automatic PASS.
- `OFFICIAL_VERSIONED_ARTIFACT`: official versioned distribution with verifiable version mapping and integrity; **candidate only**.
- `THIRD_PARTY_MIRROR`, `SEARCH_SNIPPET`, `UNVERIFIED_HOST`, `FORBIDDEN_ENDPOINT`: **not acceptable** as independent official copy.

Two URLs, two certificates, two DNS hosts, two downloads, or matching text do not by themselves prove independence. Record whether copies plausibly share an upstream publisher/build system. An independent *retrieval* and an independent *underlying source* are different claims. If the ratified ARCH-DEC-49 wording is ambiguous about acceptable independence, do not invent a policy relaxation: mark `INDEPENDENCE_ADJUDICATION_PENDING` and raise a decision request for a later milestone, without assigning ARCH-DEC here.

Compare exact bytes where the same representation is expected; otherwise compare versioned section identifiers and narrow semantic excerpts with explicit difference reports. Never claim byte equivalence for HTML versus Markdown. No publication date used as a version tuple. Unrecorded API/client/OS/account versions remain `UNRECORDED`.

## 3. Host verification and controlled acquisition

1. Reuse the predecessor's already verified and authorized exact-host/path allowlist. Do not extend it merely by editing a JSON or Markdown file.
2. Research alternate official routes using **only** previously obtained pages, verified publisher links and safe, authorized public documentation navigation. Record discovered links without fetching an unapproved host. Candidate domains noted previously (`interactivebrokers.github.io`, `ibkrguides.com`) remain `HOST_UNVERIFIED` until evidenced; `ibkrcampus.com` previously returned 403 and is not a successful source. Do not assume these domains are official or accessible.
3. For any eligible authorized fetch, enforce HTTPS/TLS validation, exact host and path matching, no cookies/auth headers, no tokens, no login/account/API routes, no local/private IPs, no downgrade, redirect-by-redirect validation before following, timeouts, byte ceilings, MIME validation and conservative rate limits. Record request method, status, timestamp UTC, URL and final URL, redirect chain, content type, bytes and SHA-256. On 403/429/errors, log the failure without bypasses or retries intended to evade controls.
4. Archive only actual obtained bodies in the existing git-ignored documentation archive. Do not commit full third-party documents to Git. Never fabricate a second copy or a source URI. If zero eligible new official copies are available, report zero, not success.
5. If an official route supplies a different edition, preserve as separate evidence; do not pair it with a previous version. For every original document, record `COMPLETE_INDEPENDENT_PAIR`, `SECOND_COPY_PENDING`, `VERSION_MISMATCH`, `INDEPENDENCE_ADJUDICATION_PENDING` or `NOT_RETRIEVED` based on facts. `COMPLETE_INDEPENDENT_PAIR` requires documented independent official route, demonstrable version equivalence and reviewable content comparison.

## 4. Reproducible offline archive custody — design and implement tooling

Implement minimal **research-only** tooling (prefer a script under `tools/research/` or `scripts/research/`, no trading runtime) to:

- Export a deterministic archive package of the existing ignored public-doc bodies plus a machine-readable manifest with stable source IDs, relative safe paths, SHA-256, byte counts, provenance-register references, format version and package-level checksum. The archive package itself must stay outside Git and be ignored. A manifest may be committed if it contains no copyrighted full texts, secrets or personal data.
- Verify an export **offline** with no network or broker access: every declared file exists, SHA-256/size matches, no unexpected files or duplicate paths, no path traversal, absolute paths, symlinks, hardlinks, special files, archive bombs or unsafe extraction destinations. Use bounded extraction limits. Verify metadata before trusting content; treat any mismatch as failure.
- Restore into a caller-specified empty destination via safe staging and atomic finalization where supported; never overwrite an existing directory or silently delete data. Validate all entries again after extraction. Use explicit `verify`, `export`, `restore` commands and a dry-run mode where practical. No automatic network redownload as a restoration substitute.
- Make tests reproducible in a fresh checkout **without** the 29-file archive by using synthetic public-domain test fixtures, including tampered bytes, missing files, duplicate paths, symlink/traversal attempts, unexpected entries, bad checksums, interrupted extraction, absent archive and mismatched versions. Do not place real copyrighted source bodies in tests or Git.
- Distinguish `MANIFEST_METADATA_VALIDATED` from `ARCHIVED_BYTES_VALIDATED`. A checkout without the real archive may pass metadata/schema tests but must explicitly show `ARCHIVED_BYTES_NOT_AVAILABLE`, not PASS for real byte integrity.
- Document retention location, operator-supplied storage path, encryption/access controls as future custody requirements; do not invent a remote backup location, credential, owner, retention duration, or claim a backup exists. Keep broker raw payloads entirely out of this archive.

If implementing safe tooling would require forbidden production files or dependencies, STOP and report a constrained design rather than crossing the boundary.

## 5. Claim/scenario traceability and unresolved conflicts

Retain the exact cardinality and identities of **27** `IBKR-CLM-01..27` and **43** `IBKR-SCN-A01..A14`, `B01..B11`, `C01..C12`, `D01..D06`. Add source-pair references and per-row documentation corroboration statuses without upgrading any claim to empirical verification. The 13 previously documented claims may remain `DOCUMENTED_CLAIM_NOT_EMPIRICALLY_VERIFIED` only with the actual first-copy source passage. A second official copy can corroborate *documentation*, not uniqueness or real broker behavior.

Preserve contradictions concerning `orderId` scope, `permId=0`, execution time windows, corrections/busts, reconnect and unknown-send. Keep `XC-01`, `XC-08-IBKR`, `XC-02-PRED`, `XC-03-MATRIX`, and XC-04 operational remainder OPEN. `NO_READS_APPROVED`, environment unselected, version tuple `UNRECORDED`, E1–E4 STOP. Do not change ADFR `verification` or registry flags.

## 6. Allowed changes and documentation tests

Allowed: new `contracts/verification-plans/TRD-ARCH-03B5.2-*` source-pair/provenance/archival registers, custody documentation and non-wire JSON; append-only pointers in existing research indexes, unresolved decisions, glossary/README/traceability as necessary; synthetic-fixture tests and standalone offline archival tool; archived executed prompt; `docs/architecture/TRD-ARCH-03B.5.2-report.md`; minimal `.gitignore` entries for archive exports. JSON must be `NON_RUNTIME_NON_WIRE`; only add documentation guard allowlisting, not canonical registry publication.

Forbidden edits: all 12 manifest sources, `contracts/source-manifest.json`, `contracts/registry/registry.json`, ADFR JSON/CSV, ARCH-DEC-01..62, historical reports, prior source registers, `Cargo.toml`, `Cargo.lock`, `crates/*/src`, `apps/*/src`, broker adapters, runtime config, schemas, DDL/migrations, credentials or production dependencies. Tests under `crates/*/tests` are permitted if genuinely documentation-only.

Required deterministic checks, run from the repository root:

```
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Run standalone archive tool tests as appropriate. An ignored PostgreSQL integration test is not a pass; remote CI not run is not a pass. Documentation tests are not broker tests.

## 7. Acceptance gates (12)

- **A03B52-G01:** Clean baseline; predecessor report and current authorization checked.
- **A03B52-G02:** 12/12 manifest sources, registry, 78 ADFR, ARCH-DEC-01..62 and protected prior records byte-identical.
- **A03B52-G03:** Narrow E0 scope recorded; E1–E4 STOP, all broker/runtime actions forbidden.
- **A03B52-G04:** Candidate routes evaluated with publisher provenance; no unapproved host/path fetched.
- **A03B52-G05:** Source-pair inventory covers all 29 primaries, honest independence and version assessment; no fabricated pair.
- **A03B52-G06:** At least one independently corroborated official same-version pair actually obtained, or explicitly `PARTIAL` (never PASS by counting repeat GETs).
- **A03B52-G07:** Deterministic archive export/verify/restore design and executable offline tool pass positive and adversarial synthetic-fixture tests.
- **A03B52-G08:** Existing real archive byte hashes verified if available; absent archive reported, not silently skipped as PASS.
- **A03B52-G09:** 27 claims and 43 scenarios preserved, with documentation versus empirical status distinct; XC findings OPEN.
- **A03B52-G10:** No forbidden file, runtime, schema, broker, economic or authority modification.
- **A03B52-G11:** Four Cargo checks plus standalone archive-tool tests reported; ignored/remote/external tests correctly classified.
- **A03B52-G12:** Complete report, archived prompt, exactly one local Git commit, final clean worktree, **NO PUSH**.

**Verdict:** `PASS` only if G01–G12 PASS including a genuinely acceptable independent pair under G06 and tested custody tool. `PARTIAL` if safe research and archive improvements succeed but no qualifying independent pair exists. `BLOCKED` for authorization/host or safety obstacles. `FAIL` for violated safety invariants. Do not force a PASS. Commit safe PARTIAL work if checks pass and report the incomplete gates; no push. If commit cannot be made safely, report why and do not pretend success.

## 8. Final report and commit

Write `docs/architecture/TRD-ARCH-03B.5.2-report.md` with: date, branch, BASELINE_HEAD, FINAL_HEAD/commit SHA as available, clean-worktree evidence, `PUSHED: NO`, full changed-file inventory; 29 baseline documents and number of new official sources, pairs complete/pending/rejected; per-route provenance and exact allowlist decisions; source hashes and version-comparison limits; archive export location (nonsecret), package hash, verify/restore test results and fresh-checkout behavior; 27/43 traceability and unchanged safety flags; protected source hashes, 78 ADFR, open XC; 12 gate statuses and precise reasons; Cargo exit codes, test totals, ignored test, remote CI and external broker-test status; deviations and pending approvals. Never claim a local archive backup is remote or durable without evidence.

Archive this executed instruction under `docs/cursor-prompts/trading/`. Stage only allowed files. Inspect `git diff --cached --name-status` and verify no secrets, real archived third-party bodies, forbidden production edits or unintended files. Make **exactly one local commit** with subject:

`TRD-ARCH-03B.5.2: Corroborate IBKR Docs and Archive Integrity`

Do not push. After commit, report the actual SHA and `git status --porcelain` result. If the report cannot contain its own commit hash, give it in the Cursor final output, not as an invented in-file value.

**End state:** Evidence custody and official-documentation corroboration only. No broker verification, no stage E1–E4 go, no approved reads, no economic finality, no trading authority. Collection is not ratification; ARCH-DEC-62 remains binding.
