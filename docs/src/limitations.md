# Limitations

These are deliberate scope limits of the first version, not bugs.

## Theoretical prices only

Every candle is a Black-Scholes-Merton model output. Real option markets differ from the model —
implied volatility surfaces are not flat across strikes, actual VIX term structures differ from
one VIX number scaled by DTE, and liquidity, spreads and trading halts
all move real quotes. The series is best for backtests and tooling that need a consistent,
explainable *theoretical* reference, not for reproducing what the market traded at. Prices can
differ substantially from market quotes, especially deep out of the money and near expiration.

## Model and market conventions

- **European exercise only.** SPX options are European-style; the model prices European payoffs. No early-exercise boundary, no dividends-with-jumps.
- **One volatility number per bar.** The model derives volatility from a single selected VIX bar close
  scaled by DTE. There is no volatility smile across strikes (moneyness skew is a heuristic
  factor, not a surface) and no term structure beyond the DTE scaling.
- **VIX look-ahead.** Matching on VIX bar start can select a close not yet known at the SPX
  bar open. A daily VIX close stamped at midnight UTC exposes that day’s closing value throughout
  the SPX session. Use point-in-time inputs for point-in-time work. IV and skew are resolved at
  `t0` using SPX open and held for all four price points and close greeks.
- **365.25-day years** for maturity (theta uses ÷365); no business-day calendar for expiry counting.
- **Settlement-time conventions:** 16:00 ET (PM) or 09:30 ET (AM, third Fridays only). Expirations
  on other weekly/monthly variants are handled by the same rule, not by contract-specific rules.
  Unlike option-bot’s 23:59:59 local expiry, this server uses these settlement times and adds a
  configurable `min_volatility` floor (default 0.01). These are model conventions, not a
  contract-specific holiday or early-close calendar.
- **Single underlying: SPX.** No other symbols, no options on other products.

## Data

- The repo ships **no market data**; quality of everything downstream depends entirely on the CSV
  files you provide.
- SPX is RTH-filtered to 09:30–16:00 ET; no pre-market/after-hours pricing.
- No corporate-action calendar beyond the continuous dividend-yield file.
- No data are shipped; your inputs may contain revisions or information unavailable at the pricing
  timestamp. Bringing your own data does not eliminate point-in-time bias.

## Server and API

- **No persistence:** all data lives in memory, loaded at startup. Changing a CSV file requires a
  restart.
- **No authentication, no rate limiting** in v1; it is meant to be self-hosted
  (default bind `127.0.0.1:8080`).
- **Single-node:** no clustering, no horizontal scaling.
- **No volume or open interest** — options candles carry no volume column.
- **`api.max_candles` (default 100000)** bounds the output candles of a single request, and
  **`api.max_base_bars` (default 200000)** bounds the SPX base bars it may select, checked before
  any pricing; requests over either limit are rejected (HTTP 400) rather than served.
- **No early-close calendar:** half-day sessions are handled only by the SPX data ending early.

## What this is not

Not financial advice, not a trading system, not a market-data vendor. See the disclaimer in the
README.