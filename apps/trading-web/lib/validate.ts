import {
  ANCHOR_UNIX_SECONDS,
  DATA_VERSION,
  FIXTURE_SOURCE,
  MAX_BARS,
  MAX_VOLUME,
  type RangeId,
  intervalForRange,
  isFixtureId,
} from "./ids";

export type CatalogEntry = {
  id: string;
  symbol: string;
  name: string;
  currency: string;
  kind: string;
};

export type ValidCandle = {
  time: number;
  open: string;
  high: string;
  low: string;
  close: string;
  openCents: number;
  highCents: number;
  lowCents: number;
  closeCents: number;
  volume: number;
};

export type CandleSeries = {
  instrumentId: string;
  currency: string;
  range: RangeId;
  interval: "1h" | "1d";
  candles: ValidCandle[];
};

export type ChartBar = {
  time: number;
  open: number;
  high: number;
  low: number;
  close: number;
  volume: number;
};

const DECIMAL = /^(\d{1,7})\.(\d{2})$/;
const CURRENCY = /^[A-Z]{3}$/;
const MAX_TIME = ANCHOR_UNIX_SECONDS + 400 * 86_400;

export function decimalToCents(value: string): number | null {
  const match = DECIMAL.exec(value);
  if (match === null) {
    return null;
  }
  const whole = Number(match[1]);
  const fraction = Number(match[2]);
  if (!Number.isInteger(whole) || !Number.isInteger(fraction)) {
    return null;
  }
  const cents = whole * 100 + fraction;
  if (!Number.isSafeInteger(cents) || cents <= 0) {
    return null;
  }
  return cents;
}

export function parseInstrumentList(value: unknown): CatalogEntry[] | null {
  if (!isRecord(value) || !isFixtureEnvelope(value) || !Array.isArray(value.items)) {
    return null;
  }
  if (value.items.length > 50) {
    return null;
  }
  const items: CatalogEntry[] = [];
  for (const item of value.items) {
    const parsed = parseCatalogEntry(item);
    if (parsed === null) {
      return null;
    }
    items.push(parsed);
  }
  return items;
}

export function parseCandleSeries(
  value: unknown,
  expected: { instrumentId: string; range: RangeId },
): { ok: true; series: CandleSeries } | { ok: false; reason: "invalid" | "empty" } {
  if (!isRecord(value) || !isFixtureEnvelope(value)) {
    return { ok: false, reason: "invalid" };
  }
  if (value.instrument_id !== expected.instrumentId || value.range !== expected.range) {
    return { ok: false, reason: "invalid" };
  }
  if (value.interval !== intervalForRange(expected.range)) {
    return { ok: false, reason: "invalid" };
  }
  if (typeof value.currency !== "string" || !CURRENCY.test(value.currency)) {
    return { ok: false, reason: "invalid" };
  }
  if (!Array.isArray(value.candles) || value.candles.length > MAX_BARS) {
    return { ok: false, reason: "invalid" };
  }
  if (value.candles.length === 0) {
    return { ok: false, reason: "empty" };
  }
  const candles: ValidCandle[] = [];
  let previousTime = ANCHOR_UNIX_SECONDS;
  for (const item of value.candles) {
    const candle = parseCandle(item, previousTime);
    if (candle === null) {
      return { ok: false, reason: "invalid" };
    }
    previousTime = candle.time;
    candles.push(candle);
  }
  return {
    ok: true,
    series: {
      instrumentId: expected.instrumentId,
      currency: value.currency,
      range: expected.range,
      interval: intervalForRange(expected.range),
      candles,
    },
  };
}

/** Finite numbers for the chart only. Text stays on the original decimal strings. */
export function visualizationBars(candles: readonly ValidCandle[]): ChartBar[] | null {
  const bars: ChartBar[] = [];
  for (const candle of candles) {
    const open = candle.openCents / 100;
    const high = candle.highCents / 100;
    const low = candle.lowCents / 100;
    const close = candle.closeCents / 100;
    if (![open, high, low, close, candle.volume].every(Number.isFinite)) {
      return null;
    }
    bars.push({ time: candle.time, open, high, low, close, volume: candle.volume });
  }
  return bars;
}

function parseCatalogEntry(value: unknown): CatalogEntry | null {
  if (!isRecord(value) || value.source !== FIXTURE_SOURCE || !isFixtureId(value.id)) {
    return null;
  }
  if (!isShortText(value.symbol) || !isShortText(value.name) || !isShortText(value.kind)) {
    return null;
  }
  if (typeof value.currency !== "string" || !CURRENCY.test(value.currency)) {
    return null;
  }
  return {
    id: value.id,
    symbol: value.symbol,
    name: value.name,
    currency: value.currency,
    kind: value.kind,
  };
}

function parseCandle(value: unknown, previousTime: number): ValidCandle | null {
  if (!isRecord(value)) {
    return null;
  }
  if (typeof value.time !== "number" || !Number.isInteger(value.time)) {
    return null;
  }
  if (value.time <= previousTime || value.time <= ANCHOR_UNIX_SECONDS || value.time >= MAX_TIME) {
    return null;
  }
  if (
    typeof value.open !== "string" ||
    typeof value.high !== "string" ||
    typeof value.low !== "string" ||
    typeof value.close !== "string"
  ) {
    return null;
  }
  const openCents = decimalToCents(value.open);
  const highCents = decimalToCents(value.high);
  const lowCents = decimalToCents(value.low);
  const closeCents = decimalToCents(value.close);
  if (openCents === null || highCents === null || lowCents === null || closeCents === null) {
    return null;
  }
  const bodyLow = Math.min(openCents, closeCents);
  const bodyHigh = Math.max(openCents, closeCents);
  if (lowCents > bodyLow || highCents < bodyHigh) {
    return null;
  }
  if (typeof value.volume !== "number" || !Number.isInteger(value.volume)) {
    return null;
  }
  if (value.volume < 0 || value.volume > MAX_VOLUME) {
    return null;
  }
  return {
    time: value.time,
    open: value.open,
    high: value.high,
    low: value.low,
    close: value.close,
    openCents,
    highCents,
    lowCents,
    closeCents,
    volume: value.volume,
  };
}

function isFixtureEnvelope(value: Record<string, unknown>): boolean {
  return value.source === FIXTURE_SOURCE && value.synthetic === true && value.data_version === DATA_VERSION;
}

function isShortText(value: unknown): value is string {
  return typeof value === "string" && value.length > 0 && value.length <= 80 && !/[\u0000-\u001f]/.test(value);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
