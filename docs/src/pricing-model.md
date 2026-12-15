# Pricing model

This page documents the pricing, volatility and candle rules. The model is a port of the ta-quant option-bot
theoretical pricing model; where this project deliberately differs from option-bot, that is stated
explicitly (see also [Limitations](./limitations.md)).

All math below is plain-text/code notation: `ln` is the natural logarithm, `e^x` the exponential,
`Φ` the standard normal CDF, `√` the square root.

## Black-Scholes-Merton

European pricing with a continuous dividend yield `q`:

```
d1 = (ln(S/K) + (r - q + sigma^2/2) * t) / (sigma * sqrt(t))
d2 = d1 - sigma * sqrt(t)

call = S * e^(-q*t) * Phi(d1) - K * e^(-r*t) * Phi(d2)
put  = K * e^(-r*t) * Phi(-d2) - S * e^(-q*t) * Phi(-d1)
```

where `S` is the SPX level, `K` the strike, `r` the continuously compounded rate, `q` the
continuous dividend yield, `sigma` the volatility used, and `t` the time to maturity in years (see
below).

The normal CDF is implemented in the server itself as `Phi(x) = 0.5 * erfc(-x / sqrt(2))` with a
double-precision `erfc` (rational approximation, absolute error below 1e-15), so no statistical
crate is needed.

Reference values (from the spec's tests): with `S=42, K=40, r=0.10, q=0, sigma=0.20, t=0.5` the
call is `4.7594` and the put is `0.8086` (each within 1e-4), and put-call parity
`call - put = S*e^(-q*t) - K*e^(-r*t)` holds.

## Greeks

Computed per candle at its close point:

- `delta` — the option delta;
- `gamma` — the option gamma;
- `theta` — theta **per calendar day** (the annual theta divided by 365);
- `vega` — vega **per one volatility point** (the per-1.00-volatility vega divided by 100);
- `iv` — the volatility actually used for that candle (after the volatility method, skew and floor).

Greeks are BSM sensitivities of the unrounded price at the close, holding the resolved inputs
fixed except for the variable being differentiated. The pricing tests compare them with central
finite differences within 1e-4 relative; this is not a guarantee for rounded output or for
rerunning the whole model with a changed spot. Greeks are returned only with `greeks=true`.

## Time to maturity, settlement times

```
t = max( (expiry_ms - ts_ms) / (365.25 * 86_400_000), min_ttm_years )
```

- `ts_ms` is the price point timestamp (UTC ms).
- `expiry_ms` is the expiration date at the **settlement time** in America/New_York:
  - `pm` (default): 16:00 ET on the expiration date;
  - `am`: 09:30 ET on the expiration date (only valid for third-Friday monthly expirations; other
    dates are rejected with HTTP 400).
  - Daylight saving is handled with a real timezone database. PM settlement is 20:00 UTC during
    EDT and 21:00 UTC during EST; e.g. 2024-03-15 PM settles at
    `2024-03-15T20:00:00Z`, and 2024-01-19 AM at `2024-01-19T14:30:00Z`.
- `min_ttm_years` defaults to `0.0001` (the option-bot value) and floors `t`; a timestamp at or
  after the settlement instant therefore yields exactly the floor.
- Time to maturity uses 365.25-day years; theta uses the separate `÷365` reporting convention.

**Difference from option-bot:** option-bot uses 23:59:59 local time on the expiration date; this
server uses 16:00 ET PM or 09:30 ET AM settlement instead and applies a configurable
`min_volatility` floor (default 0.01). These are model conventions, not a contract-specific
holiday or early-close calendar.

## Volatility methods

Let:

- `v = VIX / 100` (the VIX bar's **close**, expressed as a decimal volatility);
- `d = t * 365.25` (days to expiry, using the floored `t` above);
- `B = blend_threshold_days` (config, default 30).

Methods (select with `vol_method`):

```
vix-raw:              sigma = v

vix-dte-interpolation: sigma = v * sqrt(d / B)

vix-dte-blend:        w = min(d / B, 1)
                      sigma = v * (1 - w) + v * sqrt(d / B) * w      (default method)

fixed:                sigma = iv                                      (iv from the request)
```

Worked examples (from the spec's tests, `B = 30`):

- VIX 20, 15 days, `vix-dte-blend`: `sigma = 0.2*0.5 + 0.2*sqrt(0.5)*0.5`.
- VIX 20, 60 days, `vix-dte-blend`: `w = min(2, 1) = 1`, so `sigma = 0.2*sqrt(2)`.
- `fixed` with `iv=0.25`: `sigma = 0.25` regardless of VIX.

For covered SPX bars, VIX-based requests fail with HTTP 422 when no usable VIX bar is available.
To price without VIX, explicitly set `vol_method=fixed&iv=0.25`; fixed mode is never automatic.
Option-bot hard-codes 30 in both the square-root and weight. With `B=30`, this server reproduces
option-bot’s blend formula exactly, not the full pricing pipeline.

## Moneyness skew

Skew is **enabled by default**. Let `m = K/S` (moneyness) and `f` the skew factor:

```
put,  m < 1:  f = 1 + beta_put(d)  * (1 - m)
call, m > 1:  f = 1 - beta_call(d) * (m - 1)
otherwise:    f = 1
```

`beta_put(d)` / `beta_call(d)` are chosen from DTE buckets by days `d`:

```
d <= 1   -> dte0 bucket
1 < d <= 7   -> dte7 bucket
7 < d <= 30  -> dte30 bucket
30 < d <= 90 -> dte90 bucket
d > 90   -> dte91plus bucket
```

Default beta tables (option-bot values):

| Bucket | `beta_put` | `beta_call` |
| --- | --- | --- |
| dte0 (≤ 1 d) | 0.15 | 0.075 |
| dte7 (1 < d ≤ 7) | 0.3 | 0.15 |
| dte30 (7 < d ≤ 30) | 0.5 | 0.25 |
| dte90 (30 < d ≤ 90) | 0.7 | 0.35 |
| dte91plus (> 90 d) | 1.0 | 0.5 |

The bucket edges (1, 7, 30, 90) and the beta tables are configurable (`model.bucket_edges`, `model.put_betas`, `model.call_betas`). The adjusted volatility is:

```
sigma_adj = max( sigma * f, min_volatility )
```

with `min_volatility` default `0.01`, a deliberate difference from option-bot. The floor exists because a deep OTM call can drive
`1 - beta_call*(m - 1)` to zero or below; without the floor the model would produce nonsense.
Example: a put with `K/S = 0.9` and 15 days to expiry gets `f = 1 + 0.5*0.1 = 1.05` (dte30 bucket).
ATM/ITM options (`m >= 1` for puts, `m <= 1` for calls) get `f = 1`. Skew can be disabled in
config or per request, which forces `f = 1` everywhere.

## Rates and dividends

From `treasury.csv` (`date,yield_percent`, percent):

```
r = ln(1 + y / 100)
```

From `dividends.csv` (`date,yield`, decimal) the value is used directly as the continuous `q`.

Lookup by the **UTC calendar date** of the timestamp; if missing, walk back up to
`max_lookback_days` (default 7) days to the latest earlier date; otherwise use the config defaults
`r = 0.04` and `q = 0.015` (the option-bot defaults). `rate` and `div_yield` request parameters
override both for a single request.

## VIX lookup

For each SPX bar the server uses the VIX bar with the **same start timestamp**; if there is none,
the most recent earlier VIX bar within `vix_max_staleness` (default 1 day — so daily VIX files
work against minute SPX data). If no VIX bar exists within that window, a VIX-based request
covering that bar fails with HTTP 422 naming the timestamp. The VIX bar's **close** is used for
the whole bar (as option-bot does; see the look-ahead note in [Limitations](./limitations.md)).

## Candle construction from four price points

For each SPX base bar `[t0, t1)` (where `t1 = t0 + base step`), let `tm` be the bar midpoint.
Volatility, rate and dividend are fixed once per base bar.

At each SPX base bar’s start `t0`, select the VIX bar by its start timestamp and use its close,
compute DTE at `t0`, and compute skew from `K / S_open`. Hold the resulting adjusted IV for all
four price points and the close greeks; each price point still uses its own spot and time to
settlement. Aggregated candle greeks and IV come from the last included base bar at its close,
using that bar’s held IV.

```
O    = price(S_open,  t0)     # option price at the bar's open, at bar start
C    = price(S_close, t1)     # option price at the bar's close, at bar end
x_hi = price(S_high,  tm)     # option price at the bar's high, at bar midpoint
x_lo = price(S_low,   tm)     # option price at the bar's low, at bar midpoint

H = max(O, C, x_hi, x_lo)
L = min(O, C, x_hi, x_lo)
```

Taking the max/min over all four keeps the invariant `L <= O, C <= H` true by construction.
(For a call `x_hi` is the natural high candidate and for a put `x_lo` is; the symmetric
max/min simply guarantees the invariant.)

## Aggregation and session alignment

Base bars are grouped into output buckets:

- buckets are aligned to the **09:30 ET session open**; bucket length = the requested `interval`
  (`Nm` or `Nh`); the last bucket of a session is cut at the session end (16:00 ET). Example: on
  1-minute data with `interval=1h`, buckets start at 09:30, 10:30, … 15:30 ET and the last covers
  15:30–16:00.
- `1d` is one bucket per session and is not checked for base-step divisibility.
- output OHLC: open of the first base bar, max of the highs, min of the lows, close of the last
  base bar; the candle's `t` is the bucket **start** in UTC ms.
- only base bars with `t0 >= start`, `t0 < end` and `t0 < expiry (settlement instant)` are used;
  partial buckets at the span edges are returned as they are, and a span with no data returns an
  empty `candles` list (HTTP 200).

## Tick rounding

Tick rounding is on by default (`tick_round=false` disables it) and is applied to every OHLC value
after aggregation:

```
price < 3.00  -> round to the nearest 0.05
price >= 3.00 -> round to the nearest 0.10
```

Examples (from the spec's tests): `2.12 -> 2.10`, `2.98 -> 3.00`, `12.34 -> 12.30`.