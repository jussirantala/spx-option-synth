# spx-option-synth

`spx-option-synth` is an open-source, self-hosted Rust server that generates synthetic (theoretical)
SPX option OHLC candles using Black-Scholes-Merton pricing with a VIX-based volatility model, moneyness
skew and configurable defaults. You point it at a data directory containing your own SPX, VIX,
Treasury-yield and dividend-yield CSV files, and it serves theoretical option candles over HTTP
(`GET /v1/candles`) as JSON or CSV. The pricing model is a port of the ta-quant option-bot model, so
the numbers are explainable and reproducible — but they are model output, not exchange prints.

**Disclaimer: all prices produced by this server are *theoretical* model prices, not market data and
not exchange quotes. Nothing in the output is market data, and nothing is financial advice.
The repository ships **no market data** — you must bring your own CSV files (see the
[data format](https://jussirantala.github.io/spx-option-synth/data-format.html) and
[data sources](https://jussirantala.github.io/spx-option-synth/data-sources.html) pages).**

## Features

- European Black-Scholes-Merton pricing with continuous dividend yield, plus greeks
  (delta, gamma, theta per calendar day, vega per volatility point).
- Four volatility methods: raw VIX, VIX/DTE interpolation, VIX/DTE blend (default) and fixed IV.
- Moneyness skew with configurable DTE buckets and a `min_volatility` floor.
- User-provided CSV data: SPX candles (required), VIX, Treasury yields and dividend yields (optional).
- Session-aligned candle aggregation (09:30 ET open), tick rounding, JSON and CSV output.
- HTTP API with JSON and CSV responses, `/v1/data` coverage endpoint, `/healthz`, OpenAPI JSON and
  Swagger UI, all model settings configurable via a TOML file and overridable per request.
- SPX only — no other underlyings.

## Quick start

Requires a stable Rust toolchain (edition 2024).

```sh
cargo build --release
```

Prepare a data directory with at least `spx.csv` (see the
[data format docs](https://jussirantala.github.io/spx-option-synth/data-format.html)). The repo
ships no data:

```
data/
  spx.csv        # required: timestamp,open,high,low,close (UTC ms, bar start)
  vix.csv        # optional
  treasury.csv   # optional: date,yield_percent
  dividends.csv  # optional: date,yield
```

Run the server:

```sh
./target/release/spx-option-synth --data-dir ./data
```

It listens on `127.0.0.1:8080` by default. Request synthetic candles:

```sh
curl "http://127.0.0.1:8080/v1/candles?strike=4500&expiration=2024-03-15&right=call&start=1709645400000&end=1709649000000&interval=5m"
```

## Documentation

Full documentation (quick start, data format, free data sources and their terms, the pricing model
with every formula, configuration reference, API reference and limitations) is published at:

**<https://jussirantala.github.io/spx-option-synth/>**

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.