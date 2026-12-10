import type { ReactNode } from "react";
import "./globals.css";

export const metadata = {
  title: "Synthetic market workspace",
  description: "Local synthetic fixture charts. Not real market prices. Trading is disabled.",
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body>
        <a className="skip" href="#workspace">
          Skip to workspace
        </a>
        <p className="banner" role="note">
          SYNTHETIC DATA — NOT REAL MARKET PRICES
        </p>
        <header className="top">
          <h1>Market workspace</h1>
          <p className="trading-disabled" data-testid="trading-disabled">
            Trading disabled
          </p>
        </header>
        {children}
        <noscript>
          <p className="panel">The synthetic workspace needs JavaScript to load fixture data. Trading stays disabled.</p>
        </noscript>
      </body>
    </html>
  );
}
