## Why

Historical SPX option candles are expensive and hard to get, but many backtests only need a consistent,
explainable *theoretical* price series. The ta-quant option-bot already prices SPX options with
Black-Scholes-Merton and a VIX-based volatility model; this project turns that model into a small,
open-source, self-hosted Rust server that anyone can run against their own SPX/VIX data.

## What Changes

- New public repo `jussirantala/spx-option-synth` dual-licensed: GNU AGPL-3.0-only for everyone,
  plus a separate commercial license from the author for those who do not want the AGPL obligations
  (owner decision 2026-12-15), Rust (edition 2024), `axum` HTTP server.
- **SPX only.** No other underlyings, now or as a hidden option.
- Pricing core: European Black-Scholes-Merton with continuous dividend yield, ported from option-bot,
  plus greeks. Every model setting (volatility method, blend threshold, skew on/off, skew beta tables,
  floors, defaults) is configurable in a TOML config file, and the key ones can be overridden per request.
- Data loading: the user points the server at a data directory with SPX candles (required),
  VIX candles (optional), Treasury yields (optional) and dividend yields (optional), all CSV.
  The repo ships **no market data**; tests use small, clearly labelled synthetic fixtures.
- HTTP API `GET /v1/candles` returning synthetic option OHLC candles for a strike, expiration, call/put,
  UTC-ms time span and candle interval; plus `/v1/data` (coverage), `/healthz`, OpenAPI JSON and Swagger UI.
- Documentation site (mdBook) published on GitHub Pages: quick start, data format, free data sources
  and their terms, the pricing model with formulas, configuration, API reference, limitations.
- Repo hygiene: meaningful unit + integration + property tests, a pre-commit hook (fmt, clippy, tests),
  a PR template, CODEOWNERS (`* @jussirantala`), CI, a Pages deploy workflow, a Dockerfile, and
  branch protection on `main`.

## Capabilities

### New Capabilities
- `option-pricing`: Black-Scholes-Merton pricing, greeks, volatility models (VIX raw / DTE blend / DTE interpolation / fixed IV), moneyness skew, time-to-expiry with AM/PM settlement, tick rounding.
- `market-data`: loading and validating user-provided SPX, VIX, Treasury-yield and dividend-yield CSV files; RTH filtering; base-step detection; as-of lookups.
- `candle-api`: the HTTP API, request validation, candle construction and aggregation, response formats, errors.
- `project-tooling`: tests, pre-commit hook, PR template, CODEOWNERS, CI, docs site, Docker, licenses, branch protection.

### Modified Capabilities
- (none — new project)

## Impact

- New repository at `Z:\GitHub\spx-option-synth` and `https://github.com/jussirantala/spx-option-synth`.
- Dependencies (planned): `axum`, `tokio`, `serde`, `serde_json`, `toml`, `csv`, `chrono`, `chrono-tz`,
  `clap`, `tracing`, `tracing-subscriber`, `thiserror`, `utoipa` + `utoipa-swagger-ui`;
  dev: `proptest`, `tower` (for in-process HTTP tests), `approx`.
- No change to ta-quant/option-bot.

## Open questions

0. **Dual licensing.** Recommended: AGPL-3.0-only (not -or-later, so future license choices stay with the
   author); the README explains the commercial license and points to the author's GitHub profile (no email
   published); contributors accept an in-repo CLA.md based on the Apache Individual CLA v2.2 (copyright and
   patent license incl. the right to sublicense, so the author can relicense commercially) via a PR template
   checkbox; no external CLA bot. The CLA text is adapted from a known template, not legal advice.

1. **Parquet input?** Recommended: no in v1, CSV only (keeps dependencies small); add later if asked.
2. **Candle alignment for intraday intervals.** Recommended: align to the 09:30 ET session open
   (09:30–10:30 for `1h`), last bucket of the day cut at session end; `1d` = one candle per session.
3. **Deep OTM call skew can drive volatility to ≤ 0** (option-bot formula `1 − β·(m − 1)`).
   Recommended: keep the formula, add a configurable `min_volatility` floor (default 0.01).
4. **Expiry time.** option-bot uses 23:59:59 local time on the expiration date. Recommended: use the
   real settlement time instead (PM: 16:00 ET, AM: 09:30 ET) and document the difference.
