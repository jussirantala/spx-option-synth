# spx-option-synth

`spx-option-synth` is an open-source, self-hosted Rust server that generates synthetic (theoretical)
SPX option OHLC candles using Black-Scholes-Merton pricing with a VIX-based volatility model, moneyness
skew and configurable defaults. You point it at a data directory containing your own SPX, VIX,
Treasury-yield and dividend-yield CSV files, and it serves theoretical option candles over HTTP
(`GET /v1/candles`) as JSON or CSV. The pricing model is a port of the ta-quant option-bot model, so
the numbers are explainable and reproducible — but they are model output, not exchange prints.

**Disclaimer: All output prices are theoretical model prices, not exchange quotes or market data.
Nothing here is financial advice. Prices can differ substantially from market quotes, especially
deep out of the money and near expiration.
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
  Swagger UI. Model settings are configurable via TOML; selected settings can be overridden per request.
- SPX only; no other underlyings are supported.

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

Copy these three **made-up** one-minute rows into `data/spx.csv` before starting the server:

```csv
timestamp,open,high,low,close
1709649000000,4945.5,4948.2,4944.9,4947.8
1709649060000,4947.8,4950.1,4947.0,4949.6
1709649120000,4949.6,4951.4,4948.8,4950.9
```

Run the server:

```sh
./target/release/spx-option-synth --data-dir ./data
```

It listens on `127.0.0.1:8080` by default. Request synthetic candles:

```sh
curl "http://127.0.0.1:8080/v1/candles?strike=4500&expiration=2024-03-15&right=call&start=1709649000000&end=1709650800000&interval=5m&vol_method=fixed&iv=0.25"
```

Copy the three made-up rows into `data/spx.csv` and run the request in a second terminal. The query covers 09:30–10:00 ET and returns **one partial five-minute bucket** from the three available one-minute bars. Fixed IV lets this example run without `vix.csv`.

## Documentation

Full documentation (quick start, data format, free data sources and their terms, the pricing model
with the pricing, volatility and candle rules, configuration reference, API reference and limitations) is published at:

**<https://jussirantala.github.io/spx-option-synth/>**

## License

Copyright (C) 2026 Jussi Rantala

`spx-option-synth` is dual-licensed:

- **GNU Affero General Public License v3.0 only (AGPL-3.0-only)** for everyone — see [LICENSE](LICENSE).
  If you run a modified version as a network service, AGPL section 13 requires you to offer its source
  to your users; set `api.source_url` in the config to where they can get it.
- **A commercial licence** from the author, for use without the AGPL obligations (for example running
  a modified version as a closed service). To ask for one, contact the author via
  <https://github.com/jussirantala>.

Contributions are accepted under the [Contributor License Agreement](CLA.md), which lets the author
offer the project under both licences. See the
[licensing page](https://jussirantala.github.io/spx-option-synth/licensing.html) for details.
