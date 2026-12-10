# Development

## Workflow

Work on the git repository root. The workspace manifest is `Cargo.toml`. Create a branch for each change, keep trading behavior out until its contract is specified, and run the checks below before committing.

Do not add broker credentials, production database passwords, or live-trading switches. `APP_ENV` selects where the process runs. It does not select a trading mode.

Normal Rust development does not need Docker, WSL, or a local PostgreSQL installation.

## Rust toolchain

`rust-toolchain.toml` pins Rust **1.99.1** and installs rustfmt and clippy. The edition is **2024**. rustup installs that toolchain on the first Cargo invocation if it is missing.

The same version is selected in `.github/workflows/ci.yml` by pinning `dtolnay/rust-toolchain` to the commit whose `action.yml` hardcodes toolchain 1.99.1. Change the toolchain file and the workflow together.

## Formatting and linting

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

`rustfmt.toml` uses edition 2024 and Unix newlines. Workspace lints forbid `unsafe` and warn on missing documentation for public items. Clippy treats warnings as errors in CI. Clippy, tests, and builds use the committed `Cargo.lock` through `--locked`.

## Local tests

These commands do not need a database and do not execute ignored tests:

```sh
cargo test --workspace --locked
cargo build --workspace --locked
```

They cover configuration validation, secret redaction, command parsing, startup, graceful shutdown, shutdown timeout, unexpected server-task completion, `GET /health/live`, `GET /health/ready` when PostgreSQL is unreachable, and the absence of an `/orders` route. The unreachable-database cases connect to `127.0.0.1:1` and fail the test if that port accepts a connection.

`cargo test --workspace` reports the PostgreSQL integration test as ignored. That is expected on a machine without the opt-in database. Do not describe that result as a passed database test.

## PostgreSQL integration tests

The integration test is `crates/trading-persistence/tests/connectivity.rs`. It is ignored until all of the following are true:

- the test command passes `--ignored`
- `TRADING_ALLOW_DATABASE_INTEGRATION_TESTS` is exactly `1`
- `TRADING_TEST_DATABASE_URL` is set
- the database name in that URL contains `_test`

`DATABASE_URL` is ignored, including a developer or production URL that happens to be exported in the shell. The test creates uniquely named databases on that server, runs the destructive schema checks there, and drops them. It does not migrate the opted-in database itself.

GitHub Actions runs this command against a `postgres:18.6` service whose database is `trading_test`, with the development role `trading` / `trading`:

```sh
cargo test -p trading-persistence --test connectivity --locked -- --ignored --nocapture
```

The workflow sets:

```text
TRADING_ALLOW_DATABASE_INTEGRATION_TESTS=1
TRADING_TEST_DATABASE_URL=postgres://trading:trading@127.0.0.1:5432/trading_test
```

The service has a `pg_isready` health check. The job has not been observed on GitHub until this commit is pushed and the workflow completes.

A developer with PostgreSQL can run the same command locally. Docker is one way to provide that database. It is not required to compile or to run the unit tests, and Compose startup is not claimed as verified.

The test checks a fresh database, the explicit `Database::migrate` operation, read-only readiness, idempotent migration, tampered schema without repair, and recovery after other backends of the isolated database are terminated. It does not restart the PostgreSQL process. Restart recovery remains deferred.

## Commands

```sh
cargo run -p trading-api -- migrate
cargo run -p trading-api
```

`migrate` applies `0001_infrastructure_metadata.sql` and exits. Starting `trading-api` does not migrate. `GET /health/live` stays available when PostgreSQL is down or the schema is missing. `GET /health/ready` is HTTP 200 only when connectivity and the infrastructure schema check both succeed. After a migration applied while the API is already running, the next readiness request can succeed without restarting the process.

The migration command executes DDL and needs permission to create objects. Readiness only executes `SELECT`. This milestone uses one `DATABASE_URL` for both. The local Compose role is the image superuser. It is a development credential, not a production role, and this repository does not provision a separate migration role.

## Docker Compose

Run these commands from the repository root so Compose loads `.env` from that directory:

```sh
docker compose -f infrastructure/docker/compose.yaml up -d
docker compose -f infrastructure/docker/compose.yaml ps
docker compose -f infrastructure/docker/compose.yaml down
```

`down` keeps the named volume. `down -v` removes it.

The service publishes `127.0.0.1:${POSTGRES_PORT:-5432}` only. It is not reachable from other machines through that binding. The image tag is `postgres:18.6`. `POSTGRES_USER`, `POSTGRES_PASSWORD`, and `POSTGRES_DB` default to `trading`. Those defaults match `.env.example` and are development credentials, not production credentials.

Keep `DATABASE_URL` aligned with those values. The application reads `DATABASE_URL` and does not read `POSTGRES_PASSWORD` itself. Compose was not executed during M0-01A.

## Configuration

Copy the example file once:

```powershell
Copy-Item .env.example .env
```

`trading-api` loads `.env` without overriding variables that are already set. A missing file is ignored. A malformed file stops startup with `failed to read .env` and does not print the file.

| Variable | Required | Default | Notes |
| --- | --- | --- | --- |
| `APP_ENV` | no | `local` | `local`, `test`, `production`. `paper` and `live` fail. |
| `HTTP_BIND_ADDRESS` | no | `127.0.0.1:8080` | Numeric IP and port. |
| `LOG_LEVEL` | no | `info` | `error`, `warn`, `info`, `debug`, `trace`. `RUST_LOG` is not read. |
| `LOG_FORMAT` | no | `text` | `text` or `json`. |
| `DATABASE_URL` | yes | none | `postgres://` or `postgresql://` with a host. |

Keys are case-insensitive. An empty value is invalid. Unknown variables are ignored.

Logs may include the database user, host, port, and database name. They must not include the password or the full URL. `SecretString` displays as `[redacted]`. Routine readiness logs record a classified reason such as `schema_missing` or `database_unreachable` and do not include driver text. sqlx tracing targets are disabled. The migration command may log a redacted diagnostic once; health probes do not.

## Process lifecycle

Ctrl-C requests graceful shutdown on every supported platform. Unix builds also treat SIGTERM as the same request. Windows builds do not install a SIGTERM handler. The server task is given 10 seconds to finish. If it does not, the task is aborted and the process exits nonzero. `Drop` for the server handle signals and aborts without waiting. It is not a graceful shutdown.

If the HTTP task stops before a shutdown signal, the process exits nonzero. That failure is process lifecycle. It is not a trading halt, and a future trading halt must not be implemented by stopping this process.

## Synthetic market workspace

This is a local read-only slice. It does not connect to a broker, submit orders, or read an external market-data service. Fixture prices are synthetic. HTTP readiness is not trading readiness.

Prerequisites in addition to the Rust toolchain: Node.js and npm. This repository was developed with Node.js 24.21.0 and npm 11.19.0. PostgreSQL is optional. The fixture routes respond when the database is down, and `GET /health/ready` then stays HTTP 503.

The web dependencies are pinned in `apps/trading-web/package.json` and `apps/trading-web/package-lock.json`. Install them from the official npm registry with lifecycle scripts disabled. The published packages do not need those scripts to run, and the Playwright browser download is a separate command:

```powershell
npm --prefix apps/trading-web ci --ignore-scripts --registry https://registry.npmjs.org
```

```sh
npm --prefix apps/trading-web ci --ignore-scripts --registry https://registry.npmjs.org
```

When the lockfile and the local npm cache already contain those packages:

```powershell
npm --prefix apps/trading-web ci --ignore-scripts --offline
```

```sh
npm --prefix apps/trading-web ci --ignore-scripts --offline
```

The browser test needs the Playwright Chromium binary that matches the pinned Playwright package. This is a separate download from the official Playwright distribution:

```powershell
npx --prefix apps/trading-web --no-install playwright install chromium
```

```sh
npx --prefix apps/trading-web --no-install playwright install chromium
```

`apps/trading-web/.env.example` sets `TRADING_API_ORIGIN` for a non-default loopback API address. The default is `http://127.0.0.1:8080`. Copy it to `apps/trading-web/.env` only when the API port is not 8080. The value must be `http://127.0.0.1` or `http://[::1]` with an explicit port and no credentials, path, query, or fragment. `localhost` is rejected.

Start the API and the workspace in two terminals from the repository root. The API still requires `DATABASE_URL` even though the fixture routes do not query PostgreSQL. Copy `.env.example` to `.env` first, or export the variables yourself. `paper` and `live` are still rejected.

```powershell
cargo run -p trading-api --locked --offline
```

```powershell
npm --prefix apps/trading-web run dev
```

```sh
cargo run -p trading-api --locked --offline
```

```sh
npm --prefix apps/trading-web run dev
```

Open `http://127.0.0.1:3000`. The API listens on `http://127.0.0.1:8080`. Examples:

```text
GET http://127.0.0.1:8080/health/live
GET http://127.0.0.1:8080/health/ready
GET http://127.0.0.1:8080/api/v1/fixtures/instruments?q=aapl&limit=5
GET http://127.0.0.1:8080/api/v1/fixtures/instruments/fixture-aapl/candles?range=1M
```

`range` is `1D`, `1W`, `1M`, `3M`, or `1Y`. Stop each process with Ctrl+C in its terminal.

`npm run dev` and `npm run build` set `NEXT_TELEMETRY_DISABLED=1`. The production UI, after `npm --prefix apps/trading-web run build`, is:

```powershell
npm --prefix apps/trading-web run start
```

```sh
npm --prefix apps/trading-web run start
```

Checks from `apps/trading-web`, as separate commands:

```text
npm run lint
npm run typecheck
npm test
npm run build
npm run test:e2e
```

`npm run test:e2e` expects the production build and free loopback ports 3000 and 8080. It starts its own API and Next.js processes and stops those processes when it finishes.

Research checks from the repository root:

```powershell
python -m unittest discover -s tools/research -p "test_*.py"
```

```sh
python -m unittest discover -s tools/research -p "test_*.py"
```

If that command fails with `ImportError: Start directory is not importable: 'tools/research'`, run the same discovery from `tools/research` instead. Do not edit the historical test files:

```powershell
python -m unittest discover -p "test_*.py"
```

```sh
python -m unittest discover -p "test_*.py"
```

Troubleshooting:

- Node or npm is missing: install Node.js, then run the registry install above. A missing cache is not an offline install.
- `npm ci --offline` fails: the lockfile or the local npm cache does not contain the packages. Use the registry install. Do not treat that as a successful offline setup.
- Port 8080 or 3000 is in use: stop the other process. The API bind address is `HTTP_BIND_ADDRESS`. If you move the API, set `TRADING_API_ORIGIN` to that same loopback origin and restart the workspace.
- PostgreSQL is not running: leave it stopped. Liveness stays available, readiness stays HTTP 503, and the fixture workspace still loads. Do not read a 503 as trading readiness.
- The chart is empty and the page names an offline fixture service: the API process is not running, or `TRADING_API_ORIGIN` does not match it. No substitute prices are shown.
