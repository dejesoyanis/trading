# Cursor implementation instruction — TRD-ARCH-03B.5.3
## Official Source Independence Adjudication & Narrow E0 GitHub Documentation Retrieval

**Authorization date:** 2026-11-22 (user explicitly authorized this milestone with “los”).  
**Mode:** research, provenance, offline comparison, documentation-only tests. **Not** trading implementation.  
**Expected branch:** `main`; verify, do not assume.  
**Expected baseline HEAD:** `8bc8b42a8a8b758951c6d6782f4efc3e3290d028`; verify against actual repository.  
**Commit subject:** `TRD-ARCH-03B.5.3: Adjudicate Official IBKR Source Independence`  
**Git policy:** exactly one local commit; **NO PUSH**.

## 0. Mission, authorization and hard stop

Assess whether an independently retrieved, authentic, version-equivalent official documentation copy can satisfy existing **ARCH-DEC-49** for any of the 29 IBKR primary documents. Preserve the existing 29 primaries and custody archive. Do not fabricate pairs or redefine the decision to achieve PASS.

**Explicit narrowly scoped authorization:** This instruction authorizes **only E0 public documentation research** including unauthenticated GET/HEAD to the previously verified official documentation allowlist and a **new candidate GitHub repository** `https://github.com/ibkr-campus/API-documentation/`, provided the preflight identity/ownership and path checks below pass. It also permits unauthenticated retrieval of public *documentation source files and repository metadata* at this repository's GitHub web host, restricted to this exact repository namespace, and only if provenance is independently corroborated from the previously archived official IBKR documentation (`editThisPageUrl` links). This is a **dated, action-specific E0 GO**, not a blanket host, API, or stage authorization. Do not extend permission to other repositories, forks, accounts, GitHub API endpoints, raw.githubusercontent.com, GitHub release binaries, Git LFS, git clone, submodules, redirects to other hosts, external CDNs, login/auth, or other paths. If source bytes cannot be fetched within these limits, record the blocker and STOP; do not improvise.

For GitHub, allow only HTTPS GET/HEAD of `github.com/ibkr-campus/API-documentation` and its `/`-delimited descendants, with redirects disabled and TLS verification enabled. **No request before** checking that the URL appears in the archived official page's `editThisPageUrl`, that the final URL is within the exact path scope, and that no credentials/cookies are sent. Document the origin page, local file hash and the precise link. Validate every redirect before following; if a redirect leaves this exact host/path scope, **do not follow**. If GitHub pages require other hosts to serve the content, treat as a blocked fetch, not an authorization to expand the allowlist. A link from an official page establishes a *candidate provenance connection*, not automatically an independent official copy.

**STOP:** E1, E2, E3, E4; any other E0 action; all TWS/IB Gateway/Client Portal connections, account access, sessions, broker API reads, orders, cancels, modifications, paper/live trading, broker fault injection, economic posting, reservation release, OMS transitions, identity uniqueness assertions, canonical schemas, migrations and production runtime changes. `external_broker_tests_executed=false`, `NO_READS_APPROVED`, `live_trading_authorized=false`. Never present documentation as empirical broker evidence.

## 1. Mandatory preflight

1. Run `git status --porcelain`, `git branch --show-current`, `git rev-parse HEAD`, `git log -1 --format=%s`. Confirm clean `main`, expected baseline and predecessor report `docs/architecture/TRD-ARCH-03B.5.2-report.md`. If mismatch, STOP with diagnostic, no reset/stash/force.
2. Read, do not overwrite, the exact current repository versions of:
   - `contracts/decisions/ARCH-DEC-49-bis-62-2026-11-15.md` (especially 49, 50, 52, 53, 59, 62)
   - `contracts/verification-plans/TRD-ARCH-03B5.1-acquisition-register.json`
   - `contracts/verification-plans/TRD-ARCH-03B5.2-proposed-allowlist-amendment.md`
   - `contracts/verification-plans/TRD-ARCH-03B5.2-*` indices, pair matrix and custody notes (discover actual filenames)
   - `contracts/verification-plans/TRD-ARCH-03B4-ibkr-verification-protocol.md`
   - `tools/research/archive_custody.py` and its tests
   - relevant traceability and registry files.
3. Verify all 29 primary files against the acquisition register and existing custody tool. If unavailable, report `ARCHIVED_BYTES_NOT_AVAILABLE`; do not substitute a new fetch as if it were the original primary. Validate archive zip hash against the predecessor's stated SHA256 `c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e` where available; note the archive is local, unencrypted, without remote backup/custodian/retention.
4. Record exact baseline hashes of all protected source manifests, registry, ADFR JSON/CSV, ARCH-DEC-01..62 and historical protocol. No modifications to protected artifacts.
5. Inventory available retrieval tools and their redirect/cookie behavior. If inability to enforce path-scope or TLS validation, STOP network actions, continue offline adjudication only.

## 2. Independent-source adjudication contract (write BEFORE fetch)

Create a written, testable **provisional operational interpretation** of ARCH-DEC-49; do **not** ratify or amend the decision itself. Clearly distinguish:

- **Authenticity:** documented connection to official IBKR-controlled publication (archived official `editThisPageUrl`, repository identity, authorship/ownership signals, exact source path, provenance chain). GitHub username and links alone do not establish IBKR corporate control.
- **Acquisition independence:** second copy must be obtained via a distinct, traceable publication/distribution path, not a repeated GET, content-negotiated alias, cache replay, mirrored endpoint of the same response, or re-export from the primary archive.
- **Version equivalence:** explicit release/version/commit mapping, or a documented defensible equivalence argument based on content and publication provenance. Similar text, timestamps, or page dates alone are insufficient. Exact byte equality may not hold for HTML versus Markdown; compare normalized meaningful content while retaining raw hashes and the exact transformation algorithm.
- **Scope:** the pair validates a *particular document/section/version* only; never global API behavior, `orderId` uniqueness, snapshot completeness, runtime safety, or all 29 primaries.
- **Decision boundary:** `VERIFIED_PAIR` is permitted only if all independently testable conditions are established and ARCH-DEC-49's wording unambiguously permits that source relationship. If interpretation requires a new policy choice, mark `INDEPENDENCE_ADJUDICATION_PENDING`, prepare a **non-authorizing** approval request, and do not assign `VERIFIED_PAIR`.

Create a decision table with explicit `PASS/FAIL/UNKNOWN` evidence for each criterion and falsification tests. A GitHub repository that is the **upstream source** of the IBKR page may offer an independently *retrieved* copy, but not necessarily independent corroboration; do not silently equate distribution independence with independent authorship. Document this distinction.

## 3. Restricted public retrieval

Only after §1–2 are complete, inspect the candidate link in the previously archived official pages. Record exact URLs, source-document SHA256, link context, preflight approval, timestamp UTC, request method, final host/path, HTTP status, content type, byte count, response hash, redirects, provenance evidence, and any errors. No secrets, cookies, authentication, account data or external API calls.

If the verified GitHub repository contains suitable public documentation files accessible under the exact permitted path, obtain **only the minimum needed** to test a small representative sample (prioritize `orderId`, `permId`, execution coverage and API family separation). Avoid crawling whole repositories. The existing 29 primaries remain immutable. Store new retrieved bodies outside Git in a separately named ignored archive; commit only metadata/hashes and short fair-use excerpts/section references. Do not put full third-party documents in Git. If source pages are dynamically loaded or access requires `raw.githubusercontent.com`, API, clone, authentication or additional hostnames, record `FETCH_BLOCKED_SCOPE` and stop; propose a future amendment rather than expanding this authorization.

No unsupported claims of host verification. `HTTP 200` and TLS alone do not prove official source ownership. Do not claim an independent second copy solely because the host is different. No new sources = valid PARTIAL.

## 4. Pair evaluation and archive custody

For **each of the 29** primaries, retain the predecessor ID and one row with: primary URL, primary SHA256, primary version (`UNRECORDED` if so), candidate URL or `NONE`, candidate SHA256 if actually retrieved, official-authenticity evidence, independence assessment, version-equivalence evidence, exact/semantic comparison results, conflicts, `pair_status`, and reason.

Allowed `pair_status` values: `VERIFIED_PAIR`, `SECOND_COPY_PENDING`, `REJECTED`, `INDEPENDENCE_ADJUDICATION_PENDING`. Never label a candidate verified when version identity is unknown or policy interpretation is unresolved. A retrieved but unqualified candidate does not satisfy ARCH-DEC-49.

Run the existing offline custody export/verify/restore and tamper/path-safety tests. Preserve deterministic output for the 29 original files. If the new second-copy archive needs custody, add **additive** support without changing old package bytes or changing meaning of old hashes. Ensure a fresh checkout without local archive fails with `ARCHIVED_BYTES_NOT_AVAILABLE`, not a false PASS. Do not claim durable backup, encryption, retention or custodian if none exists.

## 5. Deliverables and traceability

Use filenames that fit the repository's existing conventions; suggested:

- `contracts/verification-plans/TRD-ARCH-03B5.3-independence-adjudication.md`
- `contracts/verification-plans/TRD-ARCH-03B5.3-pair-evaluation.json` (NON_RUNTIME_NON_WIRE)
- `contracts/verification-plans/TRD-ARCH-03B5.3-retrieval-and-provenance.json` (NON_RUNTIME_NON_WIRE)
- `contracts/verification-plans/TRD-ARCH-03B5.3-unresolved-approval-requests.md` (only if needed)
- `docs/architecture/TRD-ARCH-03B.5.3-report.md`
- `docs/cursor-prompts/trading/TRD-ARCH-03B5.3-Official-Source-Independence-Adjudication.md` (archive this exact prompt)

Append-only updates to verification-plan README, traceability index, unresolved decisions and architecture README where applicable. No new ARCH-DEC unless separately explicitly authorized; `ARCH-DEC-63` remains unused. Preserve all 27 claim and 43 scenario identifiers and statuses; documentary findings can be linked without upgrading `EXTERNAL_EVIDENCE_PENDING` or `NOT_EXECUTED`. Keep 78 ADFR rows `NOT_VERIFIED`, original supersession, and registry flags unchanged. All external behavior conflicts remain OPEN.

## 6. Regression tests and negative assertions

Add documentation-only deterministic tests validating:

1. Exactly 29 primary rows, stable IDs, unique keys, no dropped primaries.
2. Status and count consistency; `VERIFIED_PAIR` requires all required evidence fields, actual second bytes and explicit version-equivalence proof.
3. A same-URL repeat, markdown/html content-negotiation alias, third-party mirror, unverified GitHub owner, missing version mapping and missing second archive **cannot** pass as a pair.
4. Missing or tampered source, corrupted hash, zip traversal, absolute path, symlink or unexpected path fail closed.
5. No `external_broker_tests_executed=true`, broker reads, API calls, economic finality, OMS authorization or stage E1–E4 GO.
6. Protected manifest, registry, ADFR and ARCH-DEC-01..62 hashes unchanged; 27 claims and 43 scenarios remain unexecuted.
7. Source fetch scope cannot expand through redirects, `raw.githubusercontent.com`, GitHub API, fork, archive endpoint or third-party domains.
8. Tests that lack the ignored local archive distinguish metadata validity from actual byte-integrity verification.

Run and record exit codes: `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `python -m unittest tools.research.test_archive_custody`, plus any new Python tests. Do not claim ignored PostgreSQL test passed or remote CI ran.

## 7. Twelve acceptance gates

| Gate | PASS requires |
|---|---|
| A03B53-G01 | Clean verified baseline, predecessor and no destructive Git action |
| A03B53-G02 | Protected files, hashes, decisions, ADFR and registry unchanged |
| A03B53-G03 | Dated narrow E0 authorization; E1–E4 STOP, no broker operations |
| A03B53-G04 | Explicit independence/version criteria written before retrieval |
| A03B53-G05 | Candidate provenance and exact GitHub host/path checked; no out-of-scope requests |
| A03B53-G06 | Actual independent official version-equivalent pair(s) proven and traceable; otherwise **PARTIAL** |
| A03B53-G07 | Exactly 29 accurate pair rows; no fake success or inferred version |
| A03B53-G08 | Custody integrity/reproducibility and failure cases tested |
| A03B53-G09 | 27 claims, 43 scenarios and all conflicts conservatively preserved |
| A03B53-G10 | No runtime/schema/OMS/risk/dispatch changes; no unauthorized API read |
| A03B53-G11 | Local test commands, counts, ignored tests and remote CI accurately reported |
| A03B53-G12 | Prompt/report archived; exactly one local commit; no push; clean worktree |

**Overall verdict:** `PASS` only if all twelve gates PASS, including a genuine G06. Otherwise `PARTIAL` when safe work is complete but source corroboration unavailable, or `FAIL` for boundary violation, false evidence, or failed integrity checks. Do not relabel an unsatisfied gate as PASS because a negative finding is recorded.

## 8. Completion report and Git discipline

Report: baseline HEAD, final HEAD (in Cursor's final output, not self-referential in committed report), commit subject, branch, clean status, `PUSHED: NO`, all changed files, fetch log (including zero fetches), allowed/blocked hosts and redirects, primary/second-copy counts, each gate result, actual tool exits, ignored tests, unresolved interpretation issues, archive location and backup limitations, unchanged hashes, and explicit E0/E1–E4 statuses. Distinguish `OFFICIAL_DOCUMENTATION_OBTAINED` from empirical `EXTERNAL_EVIDENCE_PENDING`.

Review diff and staged files; commit exactly once with the subject above; do not push. If blockers prevent the core objective, report PARTIAL and still commit accurate research/test artifacts only if all safety gates hold. Do not start a next phase or request broker access.
