import { type RangeId, isFixtureId, isRangeId } from "./ids";

export const STORAGE_KEY = "trading-web.fixture-workspace.v1";

export const DEFAULT_WATCHLIST = [
  "fixture-aapl",
  "fixture-msft",
  "fixture-nvda",
  "fixture-spy",
] as const;

export const DEFAULT_RANGE: RangeId = "1M";

export type WorkspaceState = {
  version: 1;
  watchlistIds: string[];
  selectedId: string | null;
  range: RangeId;
};

export type StorageLike = {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
};

const MAX_WATCHLIST = 50;

export function defaultWorkspace(): WorkspaceState {
  return {
    version: 1,
    watchlistIds: [...DEFAULT_WATCHLIST],
    selectedId: "fixture-aapl",
    range: DEFAULT_RANGE,
  };
}

export function loadWorkspace(storage: StorageLike | null): WorkspaceState {
  const defaults = defaultWorkspace();
  if (storage === null) {
    return defaults;
  }
  let raw: string | null;
  try {
    raw = storage.getItem(STORAGE_KEY);
  } catch {
    return defaults;
  }
  if (raw === null || raw.trim() === "") {
    return defaults;
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw) as unknown;
  } catch {
    return defaults;
  }
  if (!isRecord(parsed) || parsed.version !== 1 || !Array.isArray(parsed.watchlistIds)) {
    return defaults;
  }
  const watchlistIds = uniqueFixtureIds(parsed.watchlistIds);
  const range = isRangeId(parsed.range) ? parsed.range : defaults.range;
  return normalizeSelection({ version: 1, watchlistIds, selectedId: parsed.selectedId, range });
}

export function saveWorkspace(storage: StorageLike | null, state: WorkspaceState): void {
  if (storage === null) {
    return;
  }
  const normalized = normalizeSelection({
    version: 1,
    watchlistIds: uniqueFixtureIds(state.watchlistIds),
    selectedId: state.selectedId,
    range: isRangeId(state.range) ? state.range : DEFAULT_RANGE,
  });
  const payload = {
    version: 1 as const,
    watchlistIds: normalized.watchlistIds,
    selectedId: normalized.selectedId,
    range: normalized.range,
  };
  try {
    storage.setItem(STORAGE_KEY, JSON.stringify(payload));
  } catch {
    // Storage can be disabled or full. The workspace still works for this page.
  }
}

export function addToWatchlist(state: WorkspaceState, id: string): WorkspaceState {
  if (!isFixtureId(id) || state.watchlistIds.includes(id) || state.watchlistIds.length >= MAX_WATCHLIST) {
    return state;
  }
  return normalizeSelection({ ...state, watchlistIds: [...state.watchlistIds, id] });
}

export function removeFromWatchlist(state: WorkspaceState, id: string): WorkspaceState {
  if (!state.watchlistIds.includes(id)) {
    return state;
  }
  return normalizeSelection({
    ...state,
    watchlistIds: state.watchlistIds.filter((item) => item !== id),
    selectedId: state.selectedId === id ? null : state.selectedId,
  });
}

export function selectInstrument(state: WorkspaceState, id: string): WorkspaceState {
  if (!state.watchlistIds.includes(id) || state.selectedId === id) {
    return state;
  }
  return { ...state, selectedId: id };
}

export function setRange(state: WorkspaceState, range: RangeId): WorkspaceState {
  if (state.range === range) {
    return state;
  }
  return { ...state, range };
}

/** Drops ids the catalog does not contain and falls back when the selection disappears. */
export function pruneToCatalog(state: WorkspaceState, catalogIds: ReadonlySet<string>): WorkspaceState {
  const next = normalizeSelection({
    version: 1,
    watchlistIds: state.watchlistIds.filter((id) => catalogIds.has(id)),
    selectedId:
      state.selectedId !== null && catalogIds.has(state.selectedId) ? state.selectedId : null,
    range: state.range,
  });
  return sameWorkspace(state, next) ? state : next;
}

function normalizeSelection(state: {
  version: 1;
  watchlistIds: string[];
  selectedId: unknown;
  range: RangeId;
}): WorkspaceState {
  const watchlistIds = uniqueFixtureIds(state.watchlistIds);
  let selectedId: string | null = null;
  if (typeof state.selectedId === "string" && watchlistIds.includes(state.selectedId)) {
    selectedId = state.selectedId;
  } else {
    selectedId = watchlistIds[0] ?? null;
  }
  if (watchlistIds.length === 0) {
    selectedId = null;
  }
  return { version: 1, watchlistIds, selectedId, range: state.range };
}

function uniqueFixtureIds(values: readonly unknown[]): string[] {
  const ids: string[] = [];
  for (const value of values) {
    if (isFixtureId(value) && !ids.includes(value) && ids.length < MAX_WATCHLIST) {
      ids.push(value);
    }
  }
  return ids;
}

function sameWorkspace(left: WorkspaceState, right: WorkspaceState): boolean {
  return (
    left.selectedId === right.selectedId &&
    left.range === right.range &&
    left.watchlistIds.length === right.watchlistIds.length &&
    left.watchlistIds.every((id, index) => id === right.watchlistIds[index])
  );
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
