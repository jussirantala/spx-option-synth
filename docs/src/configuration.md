# Configuration

The server runs on built-in defaults. A TOML config file overrides any of them, and a few
settings can also be overridden **per request** through the API (see the table below). The repo
ships `config.example.toml`, which lists every key with its default and a one-line comment; a test
checks that it parses to exactly the built-in defaults. `spx-option-synth print-config` prints the
same defaults as TOML.

## Command line and environment

```text
spx-option-synth [OPTIONS] --data-dir <DATA_DIR>
spx-option-synth print-config
```

| Flag | Environment variable | Default | Meaning |
| --- | --- | --- | --- |
| `--data-dir <DIR>` | `SPX_SYNTH_DATA_DIR` | (required) | Directory containing `spx.csv` (required) and `vix.csv`, `treasury.csv`, `dividends.csv` (optional) |
| `--config <FILE>` | `SPX_SYNTH_CONFIG` | `./config.toml` if present | Path to the TOML config file. If you pass it explicitly and the file is missing, startup fails; the default `./config.toml` is optional, and built-in defaults are used when it is absent |
| `--bind <ADDR>` | `SPX_SYNTH_BIND` | `127.0.0.1:8080` | Address and port to listen on |
| `--log <FILTER>` | `SPX_SYNTH_LOG` | `info` | Tracing filter, e.g. `info` or `spx_option_synth=debug` |

A CLI flag wins over its environment variable. The `print-config` subcommand prints the default
configuration as TOML and exits; it needs no data directory.

## Config file

Every key is optional; omitted keys keep their defaults. The file has three sections, `[model]`,
`[data]` and `[api]`. Unknown sections and keys cause startup to fail.

Startup fails with a message naming the offending key (for example `api.max_base_bars`) if a value
is invalid, before any data is loaded.

### `[model]`

| Key | Default | Per-request override | Meaning and validation |
| --- | --- | --- | --- |
| `min_ttm_years` | `0.0001` | — | Floor for time to maturity, in years. Positive and finite. Settlement more than 3652.5 days (10 model years) after the request `start` is rejected with HTTP 400 `invalid_expiration` (see [API reference](./api.md)); this limit is separate from the `min_ttm_years` floor. |
| `blend_threshold_days` | `30.0` | — | `B` in the VIX/DTE volatility methods and the interpolation reference, in days. Positive and finite. |
| `vol_method` | `"vix-dte-blend"` | `vol_method` | Default volatility method: `vix-raw`, `vix-dte-interpolation`, `vix-dte-blend` or `fixed`. |
| `skew_enabled` | `true` | `skew` | Whether the moneyness skew is applied. |
| `put_betas` | `[0.15, 0.3, 0.5, 0.7, 1.0]` | — | Skew betas for puts, one per DTE bucket (ascending). Finite and nonnegative. |
| `call_betas` | `[0.075, 0.15, 0.25, 0.35, 0.5]` | — | Skew betas for calls, one per DTE bucket (ascending). Finite and nonnegative. |
| `bucket_edges` | `[1.0, 7.0, 30.0, 90.0]` | — | Inclusive upper edges of the first four DTE buckets, in days; the fifth bucket has no upper edge. Finite, positive and strictly increasing. |
| `min_volatility` | `0.01` | — | Floor applied to the volatility after skew, in decimal units. Positive and finite. |
| `tick_round` | `true` | `tick_round` | Round output prices to option ticks (below 3.00 to 0.05, otherwise 0.10). |

`put_betas` and `call_betas` always have exactly five entries and `bucket_edges` exactly four.

### `[data]`

| Key | Default | Per-request override | Meaning and validation |
| --- | --- | --- | --- |
| `vix_max_staleness` | `86400000` (1 day) | — | Maximum age of the last VIX bar, in milliseconds, when none shares the SPX bar's start. Nonnegative. |
| `max_lookback_days` | `7` | — | How many calendar days back to look for a Treasury or dividend row when the UTC date has none. |
| `default_rate` | `0.04` | `rate` | Continuously compounded risk-free rate used when no Treasury row is found. Finite. |
| `default_dividend_yield` | `0.015` | `div_yield` | Annual dividend yield used when no dividend row is found. Finite. |
| `base_step` | auto-detected | — | Base-bar duration in milliseconds. Omit it to detect the most common in-session gap between SPX bars. Positive. |

### `[api]`

| Key | Default | Meaning and validation |
| --- | --- | --- |
| `max_candles` | `100000` | Maximum output candles per request (HTTP 400 `too_many_candles` beyond it). Positive. |
| `max_base_bars` | `200000` | Maximum SPX base bars a request may select before pricing (HTTP 400 `too_much_work` beyond it). Positive. |
| `strike_step` | `5.0` | Strikes must be positive multiples of this, in index points. It must be positive and representable in whole cents. |
| `source_url` | `"https://github.com/jussirantala/spx-option-synth"` | Where users of this server can get its source. Returned as `source_url` by `/v1/data` and shown in the OpenAPI description. Must be an absolute HTTP(S) URL with a host and no whitespace, control characters or backslashes. Set it if you run a modified version as a network service; see [Licensing](./licensing.md). |

## Defaults as TOML

This is the output of `spx-option-synth print-config`:

```toml
[model]
min_ttm_years = 0.0001
blend_threshold_days = 30.0
vol_method = "vix-dte-blend"
skew_enabled = true
put_betas = [0.15, 0.3, 0.5, 0.7, 1.0]
call_betas = [0.075, 0.15, 0.25, 0.35, 0.5]
bucket_edges = [1.0, 7.0, 30.0, 90.0]
min_volatility = 0.01
tick_round = true

[data]
vix_max_staleness = 86400000
max_lookback_days = 7
default_rate = 0.04
default_dividend_yield = 0.015
# base_step = 60000   # omitted by default: auto-detect

[api]
max_candles = 100000
max_base_bars = 200000
strike_step = 5.0
source_url = "https://github.com/jussirantala/spx-option-synth"
```

(The command prints the arrays one element per line; the content is the same.)

See [Pricing model](./pricing-model.md) for what each setting does to the math.
