"use client";

import { useEffect, useMemo, useRef, useState } from "react";
import { CandleChart } from "./candle-chart";
import {
  isAbortError,
  loadCandleSeries,
  loadHealth,
  loadInstrumentList,
  type CandleLoad,
  type HealthView,
} from "../lib/client-api";
import { candleSummary, formatSelectedIntervalChange } from "../lib/format";
import { RANGES } from "../lib/ids";
import { createRequestGate } from "../lib/request-gate";
import type { CatalogEntry } from "../lib/validate";
import {
  addToWatchlist,
  defaultWorkspace,
  loadWorkspace,
  pruneToCatalog,
  removeFromWatchlist,
  saveWorkspace,
  selectInstrument,
  setRange,
  type WorkspaceState,
} from "../lib/workspace-storage";

type CandleView = CandleLoad | { kind: "loading" };

export function Workspace() {
  const [workspace, setWorkspace] = useState<WorkspaceState>(defaultWorkspace);
  const [hydrated, setHydrated] = useState(false);
  const [catalog, setCatalog] = useState<CatalogEntry[] | null>(null);
  const [catalogError, setCatalogError] = useState<string | null>(null);
  const [searchText, setSearchText] = useState("");
  const [searchResults, setSearchResults] = useState<CatalogEntry[]>([]);
  const [searchError, setSearchError] = useState<string | null>(null);
  const [candleState, setCandleState] = useState<CandleView>({ kind: "loading" });
  const [candleKey, setCandleKey] = useState("");
  const [health, setHealth] = useState<HealthView>({ liveness: "offline", database: "offline" });
  const [healthLoaded, setHealthLoaded] = useState(false);
  const [candleRetry, setCandleRetry] = useState(0);
  const [catalogRetry, setCatalogRetry] = useState(0);
  const [healthRetry, setHealthRetry] = useState(0);
  const candleGate = useRef(createRequestGate());
  const searchGate = useRef(createRequestGate());

  useEffect(() => {
    const stored = loadWorkspace(window.localStorage);
    const timer = window.setTimeout(() => {
      setWorkspace(stored);
      setHydrated(true);
    }, 0);
    return () => window.clearTimeout(timer);
  }, []);

  useEffect(() => {
    if (!hydrated) {
      return;
    }
    saveWorkspace(window.localStorage, workspace);
  }, [hydrated, workspace]);

  useEffect(() => {
    const controller = new AbortController();
    void loadInstrumentList({ query: "", limit: 50, signal: controller.signal })
      .then((result) => {
        if (controller.signal.aborted) {
          return;
        }
        if (result.kind === "ready") {
          setCatalog(result.items);
          setCatalogError(null);
          const ids = new Set(result.items.map((item) => item.id));
          setWorkspace((current) => pruneToCatalog(current, ids));
          return;
        }
        setCatalogError(result.kind === "invalid" ? "The catalog response was invalid." : "The catalog is offline.");
      })
      .catch((error: unknown) => {
        if (isAbortError(error)) {
          return;
        }
        setCatalogError("The catalog is offline.");
      });
    return () => controller.abort();
  }, [catalogRetry]);

  useEffect(() => {
    const trimmed = searchText.trim();
    if (trimmed === "") {
      searchGate.current.next();
      return undefined;
    }
    const controller = new AbortController();
    const requestId = searchGate.current.next();
    const timer = window.setTimeout(() => {
      void loadInstrumentList({ query: trimmed, limit: 20, signal: controller.signal })
        .then((result) => {
          if (!searchGate.current.isCurrent(requestId)) {
            return;
          }
          if (result.kind === "ready") {
            setSearchResults(result.items);
            setSearchError(null);
            return;
          }
          setSearchResults([]);
          setSearchError(result.kind === "invalid" ? "The search response was invalid." : "Search is offline.");
        })
        .catch((error: unknown) => {
          if (!searchGate.current.isCurrent(requestId) || isAbortError(error)) {
            return;
          }
          setSearchError("Search is offline.");
        });
    }, 200);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [searchText]);

  useEffect(() => {
    if (!hydrated || workspace.selectedId === null) {
      return undefined;
    }
    const selectedId = workspace.selectedId;
    const range = workspace.range;
    const key = `${selectedId}|${range}|${String(candleRetry)}`;
    const controller = new AbortController();
    const requestId = candleGate.current.next();
    void loadCandleSeries({ instrumentId: selectedId, range, signal: controller.signal })
      .then((result) => {
        if (!candleGate.current.isCurrent(requestId)) {
          return;
        }
        setCandleState(result);
        setCandleKey(key);
      })
      .catch((error: unknown) => {
        if (!candleGate.current.isCurrent(requestId) || isAbortError(error)) {
          return;
        }
        setCandleState({ kind: "offline" });
        setCandleKey(key);
      });
    return () => controller.abort();
  }, [hydrated, workspace.selectedId, workspace.range, candleRetry]);

  useEffect(() => {
    const controller = new AbortController();
    void loadHealth({ signal: controller.signal })
      .then((result) => {
        if (!controller.signal.aborted) {
          setHealth(result);
          setHealthLoaded(true);
        }
      })
      .catch((error: unknown) => {
        if (isAbortError(error)) {
          return;
        }
        setHealth({ liveness: "offline", database: "offline" });
        setHealthLoaded(true);
      });
    return () => controller.abort();
  }, [healthRetry]);

  const byId = useMemo(() => new Map((catalog ?? []).map((item) => [item.id, item])), [catalog]);
  const selected = workspace.selectedId === null ? undefined : byId.get(workspace.selectedId);
  const trimmedSearch = searchText.trim();
  const results = trimmedSearch === "" ? (catalog ?? []) : searchResults;
  const candleRequestKey =
    hydrated && workspace.selectedId !== null
      ? `${workspace.selectedId}|${workspace.range}|${String(candleRetry)}`
      : "";
  const shownCandle: CandleView = !hydrated
    ? { kind: "loading" }
    : workspace.selectedId === null
      ? { kind: "empty" }
      : candleKey === candleRequestKey
        ? candleState
        : { kind: "loading" };
  const ready = shownCandle.kind === "ready" ? shownCandle : null;
  const summary = ready
    ? candleSummary({
        symbol: selected?.symbol ?? workspace.selectedId ?? "Instrument",
        range: ready.series.range,
        interval: ready.series.interval,
        candles: ready.series.candles,
      })
    : null;
  const last = ready?.series.candles[ready.series.candles.length - 1];
  const change = ready ? formatSelectedIntervalChange(ready.series.candles.map((candle) => candle.close)) : "—";

  return (
    <main id="workspace" className="workspace">
      <section className="panel" aria-label="Synthetic catalog">
        <h2>Catalog</h2>
        <label htmlFor="catalog-search">Search synthetic catalog</label>
        <input
          id="catalog-search"
          type="search"
          value={searchText}
          maxLength={100}
          autoComplete="off"
          spellCheck={false}
          onChange={(event) => {
            const value = event.target.value;
            setSearchText(value);
            if (value.trim() === "") {
              searchGate.current.next();
              setSearchResults([]);
              setSearchError(null);
            }
          }}
        />
        {catalogError !== null ? <p className="alert">{catalogError}</p> : null}
        {searchError !== null ? <p className="alert">{searchError}</p> : null}
        {trimmedSearch !== "" && searchError === null && results.length === 0 ? (
          <p>No synthetic instruments match this search.</p>
        ) : null}
        <ul className="stack">
          {results.map((item) => {
            const present = workspace.watchlistIds.includes(item.id);
            return (
              <li key={item.id} className="row">
                <span>
                  {item.symbol} <span className="muted">{item.name}</span>
                </span>
                <button
                  type="button"
                  disabled={present}
                  onClick={() => setWorkspace((current) => addToWatchlist(current, item.id))}
                >
                  {present ? "In watchlist" : `Add ${item.symbol}`}
                </button>
              </li>
            );
          })}
        </ul>
        <h2>Watchlist</h2>
        {workspace.watchlistIds.length === 0 ? <p>The watchlist is empty.</p> : null}
        <ul className="stack" aria-label="Watchlist">
          {workspace.watchlistIds.map((id) => {
            const item = byId.get(id);
            const symbol = item?.symbol ?? id;
            const selectedRow = workspace.selectedId === id;
            return (
              <li key={id} className="row">
                <button
                  type="button"
                  aria-current={selectedRow ? "true" : undefined}
                  onClick={() => setWorkspace((current) => selectInstrument(current, id))}
                >
                  Select {symbol}
                </button>
                <button type="button" onClick={() => setWorkspace((current) => removeFromWatchlist(current, id))}>
                  Remove {symbol}
                </button>
              </li>
            );
          })}
        </ul>
      </section>
      <section className="panel instrument" aria-label="Selected instrument">
        {workspace.selectedId === null ? (
          <p>No instrument selected. Add a synthetic instrument from the catalog.</p>
        ) : (
          <>
            <h2>{selected?.name ?? "Name unavailable"}</h2>
            <p>
              {selected?.symbol ?? workspace.selectedId} · {ready?.series.currency ?? selected?.currency ?? "—"} ·{" "}
              {selected?.kind ?? "synthetic fixture"}
            </p>
            <div className="ranges" role="group" aria-label="Chart range">
              {RANGES.map((range) => (
                <button
                  key={range}
                  type="button"
                  aria-pressed={workspace.range === range}
                  onClick={() => setWorkspace((current) => setRange(current, range))}
                >
                  {range}
                </button>
              ))}
            </div>
            <CandleBody
              candleState={shownCandle}
              summary={summary}
              lastClose={last?.close ?? "—"}
              change={change}
              volume={last === undefined ? null : last.volume}
              bars={ready?.bars ?? []}
              onRetry={() => setCandleRetry((value) => value + 1)}
            />
          </>
        )}
        <p className="attribution">
          Charting by <a href="https://www.tradingview.com/">TradingView</a> Lightweight Charts. Copyright (c) 2026
          TradingView, Inc. Apache-2.0.
        </p>
      </section>
      <section className="panel status-span" aria-label="Process status">
        <h2>Process status</h2>
        <div className="status-grid">
          <p data-testid="liveness">Liveness: {healthLoaded ? health.liveness : "loading"}</p>
          <p data-testid="database-readiness">
            Database readiness: {healthLoaded ? health.database : "loading"}
          </p>
          <p className="muted">Database readiness does not authorize trading.</p>
        </div>
        <button type="button" onClick={() => setHealthRetry((value) => value + 1)}>
          Refresh status
        </button>
        {catalogError !== null ? (
          <button type="button" onClick={() => setCatalogRetry((value) => value + 1)}>
            Retry catalog
          </button>
        ) : null}
      </section>
    </main>
  );
}

function CandleBody({
  candleState,
  summary,
  lastClose,
  change,
  volume,
  bars,
  onRetry,
}: {
  candleState: CandleView;
  summary: string | null;
  lastClose: string;
  change: string;
  volume: number | null;
  bars: readonly { time: number; open: number; high: number; low: number; close: number; volume: number }[];
  onRetry: () => void;
}) {
  if (candleState.kind === "loading") {
    return <p role="status">Loading synthetic bars.</p>;
  }
  if (candleState.kind === "empty") {
    return <p>No synthetic bars for this selection.</p>;
  }
  if (candleState.kind !== "ready") {
    return (
      <div>
        <p className="alert" role="alert">
          {candleMessage(candleState)}
        </p>
        <button type="button" onClick={onRetry}>
          Retry
        </button>
      </div>
    );
  }
  if (summary === null) {
    return <p className="alert">The fixture response was invalid. No prices were substituted.</p>;
  }
  return (
    <div>
      <p className="summary" data-testid="candle-summary">
        {summary}
      </p>
      <p>Last close: {lastClose}</p>
      <p>Selected-interval change: {change}. Not a real daily return.</p>
      <p>Last bar volume: {volume === null ? "—" : String(volume)}</p>
      <p className="muted">Synthetic calendar includes weekends. This is not an exchange session and not a live price.</p>
      <CandleChart bars={bars} label={summary} />
    </div>
  );
}

function candleMessage(state: Exclude<CandleLoad, { kind: "ready" }>): string {
  switch (state.kind) {
    case "timeout":
      return "The fixture request timed out. No prices were substituted.";
    case "offline":
      return "The fixture service is offline. No prices were substituted.";
    case "invalid":
      return "The fixture response was invalid. No prices were substituted.";
    case "empty":
      return "No synthetic bars for this selection.";
    case "http":
      return state.status === 404
        ? "That synthetic instrument was not found. No prices were substituted."
        : `The fixture request failed (${String(state.status)}). No prices were substituted.`;
    default: {
      const unreachable: never = state;
      return unreachable;
    }
  }
}
