# Quick start

## 1. Build

Requires a stable Rust toolchain (the repo uses edition 2024).

```sh
cargo build --release
```

The binary is `target/release/spx-option-synth`.

## 2. Prepare a data directory

The repo ships **no market data**. Create a directory (for example `./data`) with your own CSV
files. Only `spx.csv` is required; see [Data format](./data-format.md) for the exact columns.

```
data/
  spx.csv        # required
  vix.csv        # optional (needed for VIX-based volatility methods)
  treasury.csv   # optional (interest-rate source)
  dividends.csv  # optional (dividend yield source)
```

A minimal `spx.csv` looks like this (header required; timestamps are bar start in UTC
milliseconds; these example rows are made up):

```csv
timestamp,open,high,low,close
1709649000000,4945.5,4948.2,4944.9,4947.8
1709649060000,4947.8,4950.1,4947.0,4949.6
1709649120000,4949.6,4951.4,4948.8,4950.9
```

See [Data sources](./data-sources.md) for optional inputs and how to obtain intraday SPX data.

## 3. (Optional) configuration

Copy `config.example.toml` from the repo to `./config.toml` and edit it if you want to change any
model default. Every key is optional; without a config file the built-in defaults are used. See
[Configuration](./configuration.md) for every key.

## 4. Run

```sh
./target/release/spx-option-synth --data-dir ./data
```

CLI flags:

| Flag | Default | Meaning |
| --- | --- | --- |
| `--data-dir` | (required) | Directory containing the CSV files (env `SPX_SYNTH_DATA_DIR`) |
| `--config` | `./config.toml` | Optional TOML config file (env `SPX_SYNTH_CONFIG`) |
| `--bind` | `127.0.0.1:8080` | Address to listen on (env `SPX_SYNTH_BIND`) |
| `--log` | `info` | Tracing filter (env `SPX_SYNTH_LOG`) |

`spx-option-synth print-config` prints the default configuration as TOML and exits. Flags take
precedence over environment variables.

The server loads all data into memory at startup and refuses to start with a clear message if
`spx.csv` is missing or any file fails validation.

## 5. Request candles

```sh
curl "http://127.0.0.1:8080/v1/candles?strike=4500&expiration=2024-03-15&right=call&start=1709649000000&end=1709650800000&interval=5m&vol_method=fixed&iv=0.25"
```

Copy the three made-up rows into `data/spx.csv` and run the request in a second terminal. The query covers 09:30–10:00 ET and returns **one partial five-minute bucket** from the three available one-minute bars. Fixed IV lets this example run without `vix.csv`.

Other endpoints:

```sh
curl "http://127.0.0.1:8080/v1/data"    # what data is loaded, and its coverage
curl "http://127.0.0.1:8080/healthz"    # liveness probe
```

Open <http://127.0.0.1:8080/docs> for Swagger UI, or `/openapi.json` for the OpenAPI spec.

Remember: the prices in the response are **theoretical**, not market data.