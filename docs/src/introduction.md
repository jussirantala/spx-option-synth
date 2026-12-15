# Introduction

`spx-option-synth` is an open-source, self-hosted server that generates synthetic (theoretical) SPX
option OHLC candles. It prices European SPX options with Black-Scholes-Merton and a VIX-based
volatility model, and serves the result over a small HTTP API. The pricing model is a port of the
ta-quant option-bot theoretical pricing model, so the pricing, volatility and candle rules are documented and reproducible.

**All prices are theoretical model prices, not market data and not financial advice.** The
repository ships no market data: you provide your own SPX, VIX, Treasury-yield and dividend-yield
CSV files.

## What it does

- Loads SPX candles (required) plus optional VIX, Treasury-yield and dividend-yield CSV files from a
  data directory you point at with `--data-dir`.
- Prices each SPX bar with Black-Scholes-Merton (continuous dividend yield), a volatility model
  (raw VIX, VIX/DTE interpolation, VIX/DTE blend, or fixed IV) and a configurable moneyness skew.
- Builds synthetic option OHLC candles from the priced SPX bars, aligned to the 09:30 ET session
  open, with tick rounding.
- Serves them via `GET /v1/candles` as JSON or CSV, plus `/v1/data` (data coverage), `/healthz`,
  OpenAPI JSON at `/openapi.json` and Swagger UI at `/docs`.

## What it is not

- **Not market data.** Every candle is model output. Real quotes will differ, most of all for deep
  OTM strikes and near expiry. See [Limitations](./limitations.md).
- **SPX only; no other underlyings are supported.**
- **Not an exchange feed:** no volume, no open interest, no American exercise, no persistence
  beyond the in-memory data loaded at startup, no authentication or rate limiting in v1.
- **Not financial advice.**

## Who it is for

Backtests, research and tooling that need a consistent, explainable *theoretical* price series for
SPX options without buying an expensive historical option data feed.

## Source and license

Source: <https://github.com/jussirantala/spx-option-synth>. Licensed under AGPL-3.0-only, with a commercial licence available from the author; see [Licensing](./licensing.md).