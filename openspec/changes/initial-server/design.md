## Context

Port of the ta-quant option-bot theoretical pricing (`option-bot/src/services/OptionPricingService.ts`,
`src/utils/option-pricing/pricing-models/BlackScholes.js`, `src/configs/default.json` â†’ `volatility`)
into a standalone Rust server. Users bring their own data; the repo contains none.

## Goals / Non-Goals

**Goals:** correct, explainable, reproducible theoretical SPX option candles; every model knob
configurable; well tested; documented on GitHub Pages.

**Non-Goals:** other underlyings; real market data; American exercise; authentication, rate limiting,
data upload; volume/open interest; persistence beyond the in-memory data loaded at startup.

## Decisions

### Layout
Single crate with a library and a binary: `src/lib.rs` (everything testable), `src/main.rs` (CLI only).
Modules: `pricing` (bsm, greeks, normal cdf/pdf), `volatility` (methods, skew), `expiry` (settlement
times, time to maturity), `data` (loaders, validation, lookups), `candles` (base-bar pricing,
aggregation, tick rounding), `api` (axum router, handlers, errors, OpenAPI), `config`.
The router is built by a function taking loaded state, so integration tests call it in-process
(`tower::ServiceExt::oneshot`) with no network.

### Normal CDF
Own implementation (no stats crate): `Î¦(x) = 0.5Â·erfc(âˆ’x/âˆš2)` with a double-precision `erfc`
(e.g. W. J. Cody's rational approximation, |error| < 1e-15). Tested against reference values.

### Black-Scholes-Merton (ported exactly)
```
d1 = (ln(S/K) + (r âˆ’ q + ÏƒÂ²/2)Â·t) / (ÏƒÂ·âˆšt)
d2 = d1 âˆ’ ÏƒÂ·âˆšt
call = SÂ·e^(âˆ’qÂ·t)Â·Î¦(d1) âˆ’ KÂ·e^(âˆ’rÂ·t)Â·Î¦(d2)
put  = KÂ·e^(âˆ’rÂ·t)Â·Î¦(âˆ’d2) âˆ’ SÂ·e^(âˆ’qÂ·t)Â·Î¦(âˆ’d1)
```
Greeks (per candle, at its close point): delta, gamma, theta per calendar day (Ã·365), vega per
1 volatility point (Ã·100), and the volatility actually used.

### Time to maturity
`t = max((expiry_ms âˆ’ ts_ms) / (365.25Â·86 400 000), min_ttm_years)`, `min_ttm_years` default `0.0001`
(option-bot value). `expiry_ms` = expiration date at 16:00 America/New_York (PM, default) or 09:30
America/New_York (AM). DST handled by `chrono-tz`. Deliberate change from option-bot's 23:59:59 local.

### Volatility methods (option-bot values as defaults)
With `v = VIX/100`, `d = tÂ·365.25` (days), `B = blend_threshold_days` (default 30):
- `vix-raw`: `Ïƒ = v`
- `vix-dte-interpolation`: `Ïƒ = vÂ·âˆš(d/B)`
- `vix-dte-blend` (default): `w = min(d/B, 1)`, `Ïƒ = vÂ·(1 âˆ’ w) + vÂ·âˆš(d/B)Â·w`
- `fixed`: `Ïƒ = iv` from the request (required for this method; it is never chosen automatically: without a usable VIX bar, VIX-based requests fail with 422, and the caller must set `vol_method=fixed&iv=...` explicitly)

Note option-bot hard-codes 30 in both the âˆš and the weight; we use `B` for both, default 30, so
defaults reproduce option-bot's blend formula exactly (the whole pipeline differs by the settlement time and the min_volatility floor).

### Skew (option-bot defaults, `enabled = true`)
`m = K/S`. Put with `m < 1`: `f = 1 + Î²_put(d)Â·(1 âˆ’ m)`. Call with `m > 1`: `f = 1 âˆ’ Î²_call(d)Â·(m âˆ’ 1)`.
Otherwise `f = 1`. `Ïƒ_adj = max(ÏƒÂ·f, min_volatility)`, `min_volatility` default `0.01`.
Î² buckets by days `d`: `â‰¤1 â†’ dte0`, `â‰¤7 â†’ dte7`, `â‰¤30 â†’ dte30`, `â‰¤90 â†’ dte90`, else `dte91plus`.
Defaults â€” put: 0.15, 0.3, 0.5, 0.7, 1.0; call: 0.075, 0.15, 0.25, 0.35, 0.5.
Bucket edges (1, 7, 30, 90) are also configurable.

### Rates and dividends
Treasury CSV `date,yield_percent` (e.g. `2024-01-02,5.55`, a 1-month or 3-month bill yield) â†’
`r = ln(1 + y/100)`. Dividend CSV `date,yield` in decimal (`0.0135`) used as continuous `q`.
Lookup by the UTC calendar date of the timestamp; if missing, walk back up to `max_lookback_days`
(default 7); else the config default (`r` 0.04, `q` 0.015, the option-bot defaults).

### Market data
CSV with header `timestamp,open,high,low,close`, timestamp = bar start in UTC ms. Rows are sorted on
load; duplicate timestamps, non-positive prices or `high < max(open, close)` / `low > min(open, close)`
fail startup with the file and line number. SPX rows whose bar does not lie fully inside
09:30â€“16:00 America/New_York are dropped and counted in a log line (SPX is only calculated in RTH).
Retained SPX bars must start on the grid measured in base steps from the session open.
Early closes are handled only by the input ending early; no trading calendar is consulted.
Base step = the most common gap between consecutive bars of the same session (or `data.base_step`
in config). VIX for a bar: the VIX bar with the same start timestamp, else the most recent earlier
VIX bar within `vix_max_staleness` (default 1 day, so daily VIX files work); the VIX bar's **close**
is used (as option-bot does).

### Candle construction
For each SPX base bar `[t0, t1)` (t1 = t0 + base step):
`O = price(S_open, t0)`, `C = price(S_close, t1)`, and `x_hi = price(S_high, tm)`, `x_lo = price(S_low, tm)`
with `tm` the bar midpoint; `H = max(O, C, x_hi, x_lo)`, `L = min(O, C, x_hi, x_lo)`.
(For a call `x_hi` is the high candidate, for a put `x_lo` is; taking max/min of all four keeps
`L â‰¤ O, C â‰¤ H` always true.) Volatility, rate and dividend are taken once per base bar. Base volatility and skew are resolved
at the bar open (t0 and SPX open), and the same IV is used at all four points and for close greeks.
Base bars are grouped into output buckets aligned to the 09:30 ET session open, bucket length =
`interval`, last bucket cut at the session end; `1d` = one bucket per session. The base-step divisibility rule
applies to `Nm` and `Nh` only. Output OHLC:
open of first bar, max high, min low, close of last bar; candle `t` = bucket start (UTC ms).
Only base bars with `t0 â‰¥ start` and `t0 < end` and `t0 < expiry` are used; partial buckets at the
span edges are returned as they are. Tick rounding (default on): price `< 3.00` â†’ nearest 0.05,
else nearest 0.10 (applied to every OHLC value after aggregation).

### Configuration
`config.toml` (path via `--config`, default `./config.toml`, optional â€” built-in defaults otherwise),
`--data-dir` (required), `--bind` (default `127.0.0.1:8080`). CLI settings also use `SPX_SYNTH_DATA_DIR`, `SPX_SYNTH_CONFIG`, `SPX_SYNTH_BIND`, and `SPX_SYNTH_LOG`
(CLI wins); `--log` defaults to `info`. `print-config` prints the default TOML.
`config.example.toml` documents every key with its default. Reject unknown TOML sections or keys at
parse time, retaining defaults for omitted values. Require an absolute HTTP(S) source URL with a
host; use `url` (already in the lockfile) to parse it rather than maintaining a URL parser.

### Maturity horizon
Settlement can be at most 3652.5 days (10 model years) after the requested `start`. Using the
start rather than the end bounds the time to expiry at every selected bar, so extreme expiration
dates cannot overflow the discount factors in combination with the allowed rate overrides.
Requests beyond the horizon return JSON HTTP 400 `invalid_expiration` before pricing.

### Errors
JSON `{"error": {"code": "<snake_case>", "message": "<human text>"}}` with HTTP 400 for invalid
input, 404 for unknown routes, 422 when the request is valid but the data cannot answer it
(e.g. `fixed` vol missing `iv`, or a VIX-based request without a usable VIX bar), 500 otherwise.

## Risks / Trade-offs

- Theoretical prices can differ a lot from real quotes, most of all for deep OTM strikes and near
  expiry â†’ documented prominently in README and docs ("Limitations").
- Using the VIX bar close for the whole bar mirrors option-bot but is a slight look-ahead inside a bar
  â†’ documented.
- In-memory data: a decade of 1-minute SPX is ~1M rows (~50 MB) â€” fine for v1.
