# TRD-DEV-01 report

Status: **PASS** for the local read-only workspace. No push. This is not trading readiness and not a broker verification. The first execution stopped at **PARTIAL** because npm packages and Playwright Chromium were not installed, so lint, typecheck, build, and browser acceptance were not run. This completion installed those dependencies under the later approval and re-ran the gates.

Pre-commit HEAD is `e240de451330aee181aca726b69da9064b58aab9` on `main`. The local `origin/main` ref points at the same commit. The expected "ahead 2" tracking note was not present, and no fetch was performed. The commit SHA is reported after the commit, not in this file.

## Baseline

- Toolchain: rustc 1.99.1, cargo 1.99.1, Node.js 24.21.0, npm 11.19.0, Python 3.14.7.
- Ports 3000, 8080, and 5432 were free before the browser run. Only processes started for the browser test were stopped. Docker was not started.
- At inspection the DEV-01 files and both review ZIPs were already in the index. The ZIPs stay out of the commit and remain untracked. Their bytes were not rewritten.
- ZIP SHA-256: `5940de414d529c488b343326ec0b485e2c75a520103930d6301fa5c1271c2310` (`TRD-ARCH-03B6.1-decision-contracts.zip`), `fb2e8228e0528fd93218bbee0f4d51c1e003c7fddedfb8899fbbfd90cca00d12` (`TRD-ARCH-03B6.1.1-review.zip`).
- Protected path list: 143 git-tracked files under `crates/trading-domain`, `crates/trading-oms`, `crates/trading-risk`, `crates/trading-broker`, `crates/trading-ibkr`, `crates/trading-persistence`, `contracts`, plus workspace `Cargo.toml` and `Cargo.lock`. Combined SHA-256, hashing each file's bytes followed by its repo-relative path and a newline: `e28580645d0a23eccec7830701b81722f479073ceb2a08523890fc8eade13e87`.

## What was implemented

Read-only synthetic routes on the existing `trading-api` process:

- `GET /api/v1/fixtures/instruments?q=&limit=`
- `GET /api/v1/fixtures/instruments/{id}/candles?range=`

Responses are marked `source=SYNTHETIC_FIXTURE`, `synthetic=true`, `data_version=fixture-v1`, with `Cache-Control: no-store`. The catalog has eight stable ids. Prices are integer cents from a fixed per-instrument seed and the absolute bar time. The anchor is `2026-01-01T00:00:00Z` and is not a candle time. Daily ranges are trailing windows of one 365-day series, including weekends. The 1D series is 24 hourly bars and is not an aggregation of the daily bars. These routes do not read PostgreSQL.

`apps/trading-web` is a Next.js App Router workspace bound to `127.0.0.1:3000`. The browser calls four explicit same-origin proxy routes. `TRADING_API_ORIGIN` defaults to `http://127.0.0.1:8080` and must be an explicit loopback HTTP origin. Redirects are not followed. Health liveness and database readiness are shown separately. A 503 from readiness does not block fixtures and is not labeled trading readiness.

## Dependencies and network

Direct dependencies were installed with `npm install --save-exact --ignore-scripts --registry https://registry.npmjs.org` and explicit versions, then reproduced with `npm ci --ignore-scripts --registry https://registry.npmjs.org`. Lifecycle scripts were not executed. Published `prepare` and `prepublish` scripts are maintainer hooks (`husky`, `tshy`, nested `npm install`) and are not required to run the published packages. No `--force`, `--legacy-peer-deps`, or TLS change was used.

| Package | Version | Role |
| --- | --- | --- |
| next | 16.5.1 | Latest stable. `engines.node` is `>=20.9.0`. |
| react | 19.3.1 | Latest stable. Matches the Next peer range. |
| react-dom | 19.3.1 | Latest stable. Peer is `react@^19.3.1`. |
| lightweight-charts | 5.4.0 | Latest stable major 5. Apache-2.0. |
| typescript | 6.0.3 | Newest stable release inside `eslint-config-next` / `typescript-eslint` `<6.1.0`. TypeScript 7.0.2 is outside that peer range. |
| eslint | 9.39.5 | Newest release accepted by `eslint-plugin-import@2.32.0`, `eslint-plugin-jsx-a11y@6.10.2`, and `eslint-plugin-react@7.37.5`. ESLint 10.16.0 is newer, and those plugins do not declare it. ESLint marks 9.39.5 deprecated. |
| eslint-config-next | 16.5.1 | Same version as Next. |
| @playwright/test | 1.65.2 | Latest stable. `engines.node` is `>=20`. |
| @types/node | 24.19.4 | Matches the installed Node 24 line. |
| @types/react | 19.3.3 | Matches React 19. |
| @types/react-dom | 19.3.0 | Matches React DOM 19. |

Lockfile hosts are only `registry.npmjs.org`, and every package entry has a `sha512` integrity. `npm ls --depth=0` completed without peer errors. Two transitive prereleases come from that Next ESLint tree: `resolve@2.0.0-next.7` and `gensync@1.0.0-beta.2`. Direct dependencies are exact stable versions.

`npm audit --json` against the official registry reported 0 info, 0 low, 0 moderate, 0 high, and 0 critical across the audited tree. That result is a registry advisory scan. It does not prove the application is secure.

`npx --no-install playwright install chromium` downloaded Chrome for Testing 159.0.8154.6 (Playwright chromium v1255), the matching headless shell, FFmpeg v1013, and Winldd v1007 from `https://cdn.playwright.dev`. Those extra archives are what that Chromium install command fetches. Firefox, WebKit, OS packages, and `--with-deps` were not used. No runtime browser request left `127.0.0.1`.

The Lightweight Charts license text from the installed package is in `apps/trading-web/THIRD_PARTY_NOTICES.md`. The published tarball has no separate NOTICE file. The page shows the bundle copyright and a link to `https://www.tradingview.com/`. `attributionLogo` is false so the chart does not add its own anchor. `fancy-canvas@2.1.0` is MIT. `NEXT_TELEMETRY_DISABLED=1` was set for build, start, and the browser run.

## Tests recorded

| Command | Exit | Result |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 0 | formatted |
| `cargo check --workspace --locked --offline` | 0 | finished |
| `cargo test --workspace --locked --offline` | 0 | 136 tests passed, 27 doctests passed, 0 failed, 1 ignored |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | no warnings |
| `cargo build --workspace --locked --offline` | 0 | finished |
| `python -m unittest discover -s tools/research -p "test_*.py"` | 0 | 32 tests, OK, on Python 3.14.7 |
| `python -m unittest discover -p "test_*.py"` from `tools/research` | 0 | 32 tests, OK |
| `npm run lint` in `apps/trading-web` | 0 | eslint clean |
| `npm run typecheck` | 0 | `tsc --noEmit` |
| `npm test` | 0 | 20 passed, 0 failed |
| `npm run build` | 0 | Next.js 16.5.1 production build |
| `npm run test:e2e` | 0 | 8 Playwright Chromium tests passed |

The ignored Rust test is `migration_is_explicit_and_readiness_is_read_only`. It was not run. The earlier PARTIAL report recorded `ImportError: Start directory is not importable: 'tools/research'` for the root Python command. That error did not reproduce in this run. The directory-local command remains documented as the fallback and also passed.

The browser run started the real `trading-api` binary and `next start` on loopback. It checked the synthetic banner, trading-disabled indicator, symbol and name search, empty search, watchlist add/remove/select, reload persistence, all five ranges (24, 7, 30, 90, 365 bars), canvas size, and chart series values against the API. A delayed 1W response did not replace a later 1Y response. Backend stop and retry, empty watchlist, liveness 200, and readiness 503 were covered. `/orders` returned 404, fixture POST returned 405, and `APP_ENV=paper` and `APP_ENV=live` exited before serving and did not print the database URL. Browser requests stayed on `127.0.0.1`. There were no page errors. Chromium logged the expected readiness 503 as a failed resource. The induced delay is labeled separately from the real backend path.

Screenshots, not committed:

- `apps/trading-web/test-results/screenshots/desktop.png` SHA-256 `aaa6a265c1cf6818dcc82f275a405b28542b7653699cd4eb8599bd683798cd85`
- `apps/trading-web/test-results/screenshots/mobile.png` SHA-256 `c1ce6b88173bd3360a1992c0eb2f61561087ed702a8817ea9eca9371ff535fa1`
- `apps/trading-web/test-results/screenshots/backend-offline.png` SHA-256 `4ae87387d76ace5ebb5fe5fc3f659be20dd4d8d9035a4748dbda6524179e5e03`

The desktop shot is the populated AMZN 1Y workspace after reload, with the synthetic banner, trading-disabled indicator, and rendered candles. Process status in that frame was still refreshing. The same test had already observed liveness `ok` and database readiness `unavailable`.

## Gates

| Gate | Result |
| --- | --- |
| G01 baseline and user files | Pass. HEAD matches. Local `origin/main` is the same commit, not ahead 2. No fetch. ZIP bytes unchanged. |
| G02 protected artifacts | Pass. Combined SHA-256 unchanged: `e28580645d0a23eccec7830701b81722f479073ceb2a08523890fc8eade13e87` |
| G03 local read-only only | Pass. No order route, no broker client, paper and live rejected, no external runtime destination |
| G04 fixture contract | Pass in Rust tests, including unavailable PostgreSQL |
| G05 frontend lint, typecheck, build | Pass |
| G06 search and watchlist | Pass in the browser, including empty search and reload |
| G07 rendered candles and range switch | Pass for all five ranges against the API series |
| G08 error, persistence, and race UI | Pass, with the delayed response labeled as induced |
| G09 proxy and health | Pass. Real readiness 503. Proxy rejects non-loopback origins and redirects |
| G10 regressions | Pass. Rust 136 + 27 doctests, 1 ignored and not run. Python root discovery 32 passed. Docker not started |
| G11 browser E2E and screenshot | Pass. 8 tests. Screenshot path and SHA-256 above |
| G12 report and one commit | Report updated. One local commit is created only after these gates. No push |

## Launch

From the repository root, after the lockfile install and, for browser tests, the Chromium install:

```powershell
npm --prefix apps/trading-web ci --ignore-scripts --registry https://registry.npmjs.org
npx --prefix apps/trading-web --no-install playwright install chromium
cargo run -p trading-api --locked --offline
npm --prefix apps/trading-web run dev
```

Open `http://127.0.0.1:3000`. The production UI is `npm --prefix apps/trading-web run build` and then `npm --prefix apps/trading-web run start`. Stop each process with Ctrl+C. Details are in `docs/development/README.md`.

## Not implemented

Orders, broker connection or login, external market data, paper or live trading, OMS transitions, risk release, economic posting, canonical schemas, identity resolution, and ratification. ARCH-DEC-49 stays binding and unsatisfied. E0–E4 stay STOP. Decisions 63–74 stay unallocated. The registry stays `SKELETON_NOT_CANONICAL` and part B stays NO-GO. No DEV-02 work was started.
