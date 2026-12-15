# API reference

The server exposes these GET endpoints without authentication. API error responses use JSON:

```json
{"error": {"code": "invalid_strike", "message": "strike must be a positive multiple of 5"}}
```

## `GET /v1/candles`

Synthetic option OHLC candles for one strike/expiration/right over a time span.

### Parameters

| Parameter | Required | Default | Meaning |
| --- | --- | --- | --- |
| `strike` | yes | — | Strike price; a positive multiple of `strike_step` (default 5) |
| `expiration` | yes | — | Expiration date, `YYYY-MM-DD` |
| `right` | yes | — | `call` or `put` |
| `start` | yes | — | Span start, Unix UTC milliseconds (inclusive) |
| `end` | yes | — | Span end, Unix UTC milliseconds (exclusive) |
| `interval` | yes | — | Candle interval: `Nm` or `Nh` (a multiple of the base step) or `1d` |
| `settlement` | no | `pm` | `pm` (16:00 ET) or `am` (09:30 ET, third-Friday dates only) |
| `vol_method` | no | `vix-dte-blend` | `vix-raw`, `vix-dte-interpolation`, `vix-dte-blend` or `fixed` |
| `iv` | for `fixed` | — | Fixed volatility as a decimal (e.g. `0.25`) |
| `rate` | no | config default 0.04 | Continuous risk-free rate override |
| `div_yield` | no | config default 0.015 | Continuous dividend yield override |
| `skew` | no | `true` | Set `false` to disable the moneyness skew |
| `greeks` | no | `false` | `true` adds delta, gamma, theta, vega and iv per candle |
| `tick_round` | no | `true` | `false` disables tick rounding |
| `format` | no | `json` | `json` or `csv` |

Only base bars with `t0 >= start`, `t0 < end` and `t0 < the settlement instant` are
used; a span with no matching data returns HTTP 200 with an empty `candles` list.

### Successful response (JSON, 200)

`meta` echoes the inputs and the model settings used; each candle has `t` (bucket start, UTC ms)
and OHLC. With `greeks=true` each candle also carries `delta`, `gamma`, `theta`, `vega` and `iv`.
(The values below are made up for illustration from a separate dataset, not the quick-start fixture.)

```json
{
  "meta": {
    "strike": 4500,
    "expiration": "2024-03-15",
    "right": "call",
    "start": 1709649000000,
    "end": 1709650800000,
    "interval": "5m",
    "settlement": "pm",
    "vol_method": "vix-dte-blend",
    "skew": true,
    "tick_round": true
  },
  "candles": [
    {"t": 1709649000000, "o": 612.4, "h": 618.9, "l": 610.2, "c": 615.7},
    {"t": 1709649300000, "o": 615.7, "h": 620.1, "l": 614.8, "c": 619.3}
  ]
}
```

### Successful response (CSV, `format=csv`, 200)

`Content-Type: text/csv`, header `t,o,h,l,c` (plus `delta,gamma,theta,vega,iv` when
`greeks=true`). Values made up:

```csv
t,o,h,l,c
1709649000000,612.40,618.90,610.20,615.70
1709649300000,615.70,620.10,614.80,619.30
```

### Errors

| HTTP | `code` | When |
| --- | --- | --- |
| 400 | `invalid_strike` | `strike` not a positive multiple of `strike_step` |
| 400 | `invalid_expiration` | `expiration` not parseable as `YYYY-MM-DD` |
| 400 | `invalid_right` | `right` neither `call` nor `put` |
| 400 | `invalid_time_range` | `start >= end` |
| 400 | `invalid_interval` | `interval` not of the form `Nm`, `Nh` or `1d`, or an `Nm`/`Nh` interval not a multiple of the base step |
| 400 | `invalid_settlement` | unknown `settlement`, or `am` on a date that is not the third Friday of its month |
| 400 | `too_many_candles` | the request would produce more than `max_candles` (default 100000) candles |
| 422 | `missing_iv` | `vol_method=fixed` without `iv` |
| 422 | `vix_unavailable` | a VIX-based method is requested but no VIX bar exists within `vix_max_staleness` before a bar (the message names the timestamp); also when no VIX file is loaded at all |
| 404 | `not_found` | unknown route |
| 500 | `internal_error` | Unexpected server failure |

### curl examples

```sh
# 5-minute calls, 09:30–10:00 ET
curl "http://127.0.0.1:8080/v1/candles?strike=4500&expiration=2024-03-15&right=call&start=1709649000000&end=1709650800000&interval=5m&vol_method=fixed&iv=0.25"

# daily puts with greeks, CSV output (requires intraday SPX bars)
curl "http://127.0.0.1:8080/v1/candles?strike=4400&expiration=2024-03-15&right=put&start=1709217000000&end=1710423000000&interval=1d&vol_method=fixed&iv=0.25&greeks=true&format=csv"

# fixed volatility, skew off, no tick rounding
curl "http://127.0.0.1:8080/v1/candles?strike=4500&expiration=2024-03-15&right=call&start=1709649000000&end=1709735400000&interval=1h&vol_method=fixed&iv=0.25&skew=false&tick_round=false"
```

## `GET /v1/data`

Reports what data was loaded at startup: the SPX first and last timestamps, the base step in ms,
and loaded flags for `vix`, `treasury` and `dividends`. Response (200, values made up):

```json
{
  "spx": {"first": 1709217000000, "last": 1710336600000},
  "base_step_ms": 60000,
  "vix_loaded": true,
  "treasury_loaded": true,
  "dividends_loaded": false
}
```

## `GET /healthz`

Liveness probe. Returns 200 when the server is up.

## `GET /openapi.json` and `GET /docs`

`/openapi.json` serves the OpenAPI 3 JSON description of this API; `/docs` serves Swagger UI
rendering it.

## Note

Every price returned is **theoretical model output**, not market data. See
[Limitations](./limitations.md).