"use client";

import { useEffect, useRef } from "react";
import type { ChartBar } from "../lib/validate";

type ChartHandle = { remove(): void };

/**
 * Renders validated bars with TradingView Lightweight Charts.
 * The value import stays inside the effect so the server render does not touch the canvas.
 * The call shape matches lightweight-charts 5 (`addSeries`). If the installed types differ, this file is the only chart adapter.
 */
export function CandleChart({ bars, label }: { bars: readonly ChartBar[]; label: string }) {
  const container = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const element = container.current;
    if (element === null || bars.length === 0) {
      return undefined;
    }
    let chart: ChartHandle | null = null;
    let cancelled = false;
    void import("lightweight-charts").then((charts) => {
      if (cancelled) {
        return;
      }
      chart = mountChart(charts, element, bars);
    });
    return () => {
      cancelled = true;
      chart?.remove();
    };
  }, [bars]);

  const series = JSON.stringify(bars.map((bar) => [bar.time, bar.close]));
  return (
    <div
      ref={container}
      className="chart"
      data-testid="chart"
      aria-hidden="true"
      data-summary={label}
      data-series={series}
    />
  );
}

function mountChart(
  charts: typeof import("lightweight-charts"),
  element: HTMLElement,
  bars: readonly ChartBar[],
): ChartHandle {
  const chart = charts.createChart(element, {
    autoSize: true,
    layout: {
      background: { type: charts.ColorType.Solid, color: "#0c1016" },
      textColor: "#eef2f6",
      fontFamily: "Segoe UI, Helvetica Neue, Helvetica, Arial, sans-serif",
      attributionLogo: false,
    },
    grid: {
      vertLines: { color: "#243041" },
      horzLines: { color: "#243041" },
    },
    rightPriceScale: { borderColor: "#3a4a5e" },
    timeScale: { borderColor: "#3a4a5e", timeVisible: true, secondsVisible: false },
  });
  const candleSeries = chart.addSeries(charts.CandlestickSeries, {
    upColor: "#3dd68c",
    downColor: "#ff6b6b",
    borderVisible: false,
    wickUpColor: "#3dd68c",
    wickDownColor: "#ff6b6b",
  });
  const volumeSeries = chart.addSeries(charts.HistogramSeries, {
    priceFormat: { type: "volume" },
    priceScaleId: "volume",
  });
  chart.priceScale("volume").applyOptions({
    scaleMargins: { top: 0.78, bottom: 0 },
  });
  candleSeries.priceScale().applyOptions({
    scaleMargins: { top: 0.08, bottom: 0.28 },
  });
  candleSeries.setData(
    bars.map((bar) => ({
      time: bar.time as import("lightweight-charts").UTCTimestamp,
      open: bar.open,
      high: bar.high,
      low: bar.low,
      close: bar.close,
    })),
  );
  volumeSeries.setData(
    bars.map((bar) => ({
      time: bar.time as import("lightweight-charts").UTCTimestamp,
      value: bar.volume,
      color: bar.close >= bar.open ? "rgba(61, 214, 140, 0.45)" : "rgba(255, 107, 107, 0.45)",
    })),
  );
  chart.timeScale().fitContent();
  return chart;
}
