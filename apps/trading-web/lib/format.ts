import { decimalToCents, type ValidCandle } from "./validate";

const PLACEHOLDER = "—";

/** Selected-interval change from the last two displayed closes. Not a daily return. */
export function formatSelectedIntervalChange(closes: readonly string[]): string {
  const previous = closes.length >= 2 ? closes[closes.length - 2] : undefined;
  const latest = closes.length >= 1 ? closes[closes.length - 1] : undefined;
  if (previous === undefined || latest === undefined) {
    return PLACEHOLDER;
  }
  const previousCents = decimalToCents(previous);
  const latestCents = decimalToCents(latest);
  if (previousCents === null || latestCents === null || previousCents === 0) {
    return PLACEHOLDER;
  }
  const delta = BigInt(latestCents) - BigInt(previousCents);
  const hundredths = (delta * 10_000n) / BigInt(previousCents);
  return formatHundredths(hundredths);
}

export function candleSummary(input: {
  symbol: string;
  range: string;
  interval: string;
  candles: readonly Pick<ValidCandle, "close">[];
}): string {
  if (input.candles.length === 0) {
    return `${input.symbol} ${input.range}: no synthetic bars.`;
  }
  const last = input.candles[input.candles.length - 1];
  if (last === undefined) {
    return `${input.symbol} ${input.range}: no synthetic bars.`;
  }
  const change = formatSelectedIntervalChange(input.candles.map((candle) => candle.close));
  return `${input.symbol} ${input.range} (${input.interval}): ${String(input.candles.length)} synthetic bars, last close ${last.close}, selected-interval change ${change}. Not a real daily return.`;
}

function formatHundredths(hundredths: bigint): string {
  const negative = hundredths < 0n;
  const absolute = negative ? -hundredths : hundredths;
  const whole = absolute / 100n;
  const fraction = (absolute % 100n).toString().padStart(2, "0");
  const sign = negative ? "-" : hundredths > 0n ? "+" : "";
  return `${sign}${whole.toString()}.${fraction}%`;
}
