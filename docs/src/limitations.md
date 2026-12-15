# Limitations

These are deliberate scope limits of the first version, not bugs.

## Theoretical prices only

Every candle is a Black-Scholes-Merton model output. Real option markets differ from the model —
implied volatility surfaces are not flat across strikes, actual VIX term structures differ from
one VIX number scaled by DTE, and American-style features, liquidity, spreads and trading halts
all move real quotes. The series is best for backtests and tooling that need a consistent,
explainable *theoretical* reference, not for reproducing what the market traded at.

## Model and market conventions

- **European exercise only.** SPX options are American-style in some contracts; the model prices
  European payoffs. No early-exercise boundary, no dividends-with-jumps.
- **One volatility number per bar.** The model derives volatility from a single daily VIX close
  scaled by DTE. There is no volatility smile across strikes (moneyness skew is a heuristic
  factor, not a surface) and no term structure beyond the DTE scaling.
- **VIX look-ahead within the day.** The VIX close for a bar's day is used for every bar of that
  day (as the ported model does), so intraday bars see a value not known at that moment. For
  intraday realism, be aware the same VIX close is applied to the whole session.
- **365.25-day years** throughout; no business-day calendar for expiry counting.
- **Settlement-time conventions:** 16:00 ET (PM) or 09:30 ET (AM, third Fridays only). Expirations
  on other weekly/monthly variants are handled by the same rule, not by contract-specific rules.
- **Single underlying: SPX.** No other symbols, no options on other products.

## Data

- The repo ships **no market data**; quality of everything downstream depends entirely on the CSV
  files you provide.
- SPX is RTH-filtered to 09:30–16:00 ET; no pre-market/after-hours pricing.
- No corporate-action calendar beyond the continuous dividend-yield file.
- No survivorship/point-in-time concerns because no data is shipped — but if you download
  historical data today, remember it may be revised relative to what was known then.

## Server and API

- **No persistence:** all data lives in memory, loaded at startup. Changing a CSV file requires a
  restart.
- **No authentication, no rate limiting, no CORS policy** in v1; it is meant to be self-hosted
  (default bind `127.0.0.1:8080`).
- **Single-node:** no clustering, no horizontal scaling.
- **No volume or open interest** — options candles carry no volume column.
- **No websocket/streaming**; polling only.
- **`max_candles` (default 100000)** bounds a single request; very long spans with fine intervals
  will be rejected rather than served.

## What this is not

Not financial advice, not a trading system, not a market-data vendor. See the disclaimer in the
README.