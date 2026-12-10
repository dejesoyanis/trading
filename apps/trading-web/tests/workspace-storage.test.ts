import assert from "node:assert/strict";
import test from "node:test";
import {
  STORAGE_KEY,
  addToWatchlist,
  defaultWorkspace,
  loadWorkspace,
  pruneToCatalog,
  removeFromWatchlist,
  saveWorkspace,
  selectInstrument,
  type StorageLike,
} from "../lib/workspace-storage";

function memory(initial?: string): StorageLike & { dump(): string | null } {
  const values = new Map<string, string>();
  if (initial !== undefined) {
    values.set(STORAGE_KEY, initial);
  }
  return {
    getItem(key: string) {
      return values.get(key) ?? null;
    },
    setItem(key: string, value: string) {
      values.set(key, value);
    },
    dump() {
      return values.get(STORAGE_KEY) ?? null;
    },
  };
}

test("defaults and round-trip keep only ids, selection, and range", () => {
  const defaults = defaultWorkspace();
  assert.deepEqual(defaults.watchlistIds, ["fixture-aapl", "fixture-msft", "fixture-nvda", "fixture-spy"]);
  assert.equal(defaults.selectedId, "fixture-aapl");
  assert.equal(defaults.range, "1M");
  const store = memory();
  saveWorkspace(store, { ...defaults, range: "1Y" });
  const raw = store.dump();
  assert.equal(raw?.includes("Apple"), false);
  assert.deepEqual(loadWorkspace(store), { ...defaults, range: "1Y" });
});

test("restored data is validated, deduped, and falls back", () => {
  const store = memory(
    JSON.stringify({
      version: 1,
      watchlistIds: ["fixture-aapl", "fixture-aapl", "../etc/passwd", "fixture-msft"],
      selectedId: "../etc/passwd",
      range: "nope",
      name: "Yanis",
    }),
  );
  assert.deepEqual(loadWorkspace(store), {
    version: 1,
    watchlistIds: ["fixture-aapl", "fixture-msft"],
    selectedId: "fixture-aapl",
    range: "1M",
  });
});

test("malformed and throwing storage fall back without throwing", () => {
  assert.equal(loadWorkspace(memory("not-json")).selectedId, "fixture-aapl");
  assert.equal(loadWorkspace(memory("{\"version\":2}")).selectedId, "fixture-aapl");
  const throwing: StorageLike = {
    getItem() {
      throw new Error("denied");
    },
    setItem() {
      throw new Error("full");
    },
  };
  assert.equal(loadWorkspace(throwing).selectedId, "fixture-aapl");
  assert.doesNotThrow(() => saveWorkspace(throwing, defaultWorkspace()));
  assert.equal(loadWorkspace(null).range, "1M");
});

test("watchlist add, remove, select, and catalog prune", () => {
  const start = defaultWorkspace();
  assert.equal(addToWatchlist(start, "fixture-aapl"), start);
  const added = addToWatchlist(start, "fixture-amzn");
  assert.deepEqual(added.watchlistIds.at(-1), "fixture-amzn");
  assert.equal(addToWatchlist(added, "fixture-amzn"), added);
  assert.equal(addToWatchlist(start, "../etc/passwd"), start);
  const selected = selectInstrument(added, "fixture-amzn");
  assert.equal(selected.selectedId, "fixture-amzn");
  assert.equal(selectInstrument(selected, "fixture-tsla"), selected);
  const removed = removeFromWatchlist(selected, "fixture-amzn");
  assert.equal(removed.watchlistIds.includes("fixture-amzn"), false);
  assert.equal(removed.selectedId, "fixture-aapl");
  const emptied = ["fixture-aapl", "fixture-msft", "fixture-nvda", "fixture-spy"].reduce(
    (state, id) => removeFromWatchlist(state, id),
    start,
  );
  assert.deepEqual(emptied.watchlistIds, []);
  assert.equal(emptied.selectedId, null);
  const pruned = pruneToCatalog(added, new Set(["fixture-msft"]));
  assert.deepEqual(pruned.watchlistIds, ["fixture-msft"]);
  assert.equal(pruned.selectedId, "fixture-msft");
});
