# Configuration

The server can run entirely on built-in defaults. A TOML config file lets you override any of
them; a few key settings can also be overridden **per request** through the API (marked below).
The repo ships a `config.example.toml` that documents every key with its default — that file is
the authoritative key list; the table here documents every setting and its default.

## CLI flags

| Flag | Default | Meaning |
| --- | --- | --- |
| `--data-dir <DIR>` | (required) | Directory containing `spx.csv` (required) and `vix.csv`, `treasury.csv`, `dividends.csv` (optional) |
| `--config <FILE>` | `./config.toml` | Path to the TOML config file; the file is optional — if absent, built-in defaults are used |
| `--bind <ADDR>` | `127.0.0.1:8080` | Address and port to listen on |

There is no environment-variable override layer in v1.

## Every setting and its default

| Setting | Default | Per-request override | Meaning |
| --- | --- | --- | --- |
| `data.base_step` | auto-detected | — | Base step in ms. Auto-detected as the most common in-session gap between SPX bars; set this only to override detection. |
| `data.vix_max_staleness` | 1 day | — | How far back the server looks for a VIX bar when none shares the SPX bar's start timestamp. |
| `data.max_lookback_days` | 7 | — | How far back the server looks for a rate/dividend row when the UTC date has none. |
| Default volatility method | `vix-dte-blend` | `vol_method` | Method used when the request omits `vol_method`; consult `config.example.toml` for the TOML key. |
| default rate `r` | 0.04 | `rate` | Continuous rate used when no Treasury row is found within the lookback (option-bot default). |
| default dividend yield `q` | 0.015 | `div_yield` | Continuous dividend yield used when no dividend row is found within the lookback (option-bot default). |
| `min_ttm_years` | 0.0001 | — | Floor for time to maturity, in years (option-bot value). |
| `blend_threshold_days` | 30 | — | `B` in the VIX/DTE volatility methods (option-bot hard-codes 30; defaults reproduce it exactly). |
| `min_volatility` | 0.01 | — | Floor applied to the volatility after skew (`sigma_adj = max(sigma*f, min_volatility)`). |
| skew enabled | `true` | `skew` | Whether the moneyness skew is applied at all. |
| skew bucket edges | 1, 7, 30, 90 (days) | — | DTE bucket boundaries for the beta tables. |
| put betas (`dte0, dte7, dte30, dte90, dte91plus`) | 0.15, 0.3, 0.5, 0.7, 1.0 | — | `beta_put` table (option-bot defaults). |
| call betas (`dte0, dte7, dte30, dte90, dte91plus`) | 0.075, 0.15, 0.25, 0.35, 0.5 | — | `beta_call` table (option-bot defaults). |
| `strike_step` | 5 | — | Strikes must be positive multiples of this (API validation). |
| `max_candles` | 100000 | — | Maximum number of candles one `/v1/candles` request may produce. |
| tick rounding | `true` | `tick_round` | Round output prices (< 3.00 to 0.05, otherwise 0.10). |

## Example `config.toml` (every key optional)

The exact TOML structure is defined by `config.example.toml` in the repo; the following shows the
shape of the settings below. Values shown are defaults; the default volatility method is listed
in the table above, and its TOML key must be checked against `config.example.toml` when available:

```toml
[data]
# base_step = 60000          # ms; omit to auto-detect from the SPX file
vix_max_staleness = 86400000 # ms (default: 1 day)
max_lookback_days = 7
default_rate = 0.04
default_div_yield = 0.015

[pricing]
min_ttm_years = 0.0001
blend_threshold_days = 30
min_volatility = 0.01
strike_step = 5
max_candles = 100000
tick_rounding = true

[skew]
enabled = true
bucket_edges_days = [1, 7, 30, 90]
beta_put = [0.15, 0.3, 0.5, 0.7, 1.0]
beta_call = [0.075, 0.15, 0.25, 0.35, 0.5]
```

See [Pricing model](./pricing-model.md) for what each setting does to the math.