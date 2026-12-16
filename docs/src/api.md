# API reference

The server exposes these GET endpoints without authentication. API error responses use JSON:

```json
{"error": {"code": "invalid_strike", "message": "strike must be a positive multiple of strike_step"}}
```

## `GET /v1/candles`

Synthetic option OHLC candles for one strike/expiration/right over a time span.

### Parameters

| Parameter | Required | Default | Meaning |
| --- | --- | --- | --- |
| `strike` | yes | — | Strike price; a positive multiple of `strike_step` (default 5) |
| `expiration` | yes | — | Expiration date, `YYYY-MM-DD`; settlement must be at most 3652.5 days (10 model years) after `start` |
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

Each query key may appear at most once. Duplicate keys return `invalid_parameter` with the
message `invalid query parameter: query`. Unknown keys are ignored if not duplicated, even
when their values are malformed (for example `&foo=%ZZ` or `&foo`). A **missing required
parameter** returns the error code of that parameter:
`invalid_strike`, `invalid_expiration`, `invalid_right`, `invalid_span` (for `start` or `end`) or
`invalid_interval`. Optional numeric and boolean parameters that cannot be parsed return
`invalid_parameter`.

Value ranges: `iv` in (0, 5]; `rate` in [-0.1, 0.5]; `div_yield` in [0, 0.2]; `strike` at most
100000; `skew`, `greeks` and `tick_round` are `true` or `false`. Violations return
`invalid_parameter`.

### Successful response (JSON, 200)

The body has `meta` and `candles`. Each candle has `t` (bucket start, UTC ms) and `o`, `h`, `l`, `c`.
With `greeks=true` each candle also carries `delta`, `gamma`, `theta`, `vega` and `iv`.

`meta` has four parts:

- `request`: the parsed request. Overrides you did not send are `null`, so `vol_method: null` means
  the config default was used.
- `model`: the effective model settings after applying per-request overrides (`min_ttm_years`,
  `blend_threshold_days`, `vol_method`, `skew_enabled`, `put_betas`, `call_betas`, `bucket_edges`,
  `min_volatility`, `tick_round`).
- `expiry_ms`: the settlement instant, Unix UTC ms.
- `base_step_ms`: the base step of the loaded SPX data.

The example below is real output of the server run against the repo's **synthetic** test fixtures
(`tests/fixtures`), for the request
`strike=5000&expiration=2024-03-15&right=call&start=1710163800000&end=1710164400000&interval=5m`.
The numbers are model output on made-up data, not market prices.

```json
{
  "meta": {
    "request": {
      "strike": 5000.0, "expiration": "2024-03-15", "right": "call",
      "start": 1710163800000, "end": 1710164400000, "interval": "5m",
      "settlement": "pm", "vol_method": null, "iv": null, "rate": null,
      "div_yield": null, "skew": null, "greeks": false, "tick_round": null,
      "format": "json"
    },
    "model": {
      "min_ttm_years": 0.0001, "blend_threshold_days": 30.0,
      "vol_method": "vix-dte-blend", "skew_enabled": true,
      "put_betas": [0.15, 0.3, 0.5, 0.7, 1.0],
      "call_betas": [0.075, 0.15, 0.25, 0.35, 0.5],
      "bucket_edges": [1.0, 7.0, 30.0, 90.0],
      "min_volatility": 0.01, "tick_round": true
    },
    "expiry_ms": 1710532800000,
    "base_step_ms": 60000
  },
  "candles": [
    {"t": 1710163800000, "o": 0.05, "h": 0.1, "l": 0.05, "c": 0.1},
    {"t": 1710164100000, "o": 0.1, "h": 0.2, "l": 0.05, "c": 0.05}
  ]
}
```

With `vol_method=fixed&iv=0.25&greeks=true` on the same span, the candles are (greeks are taken at
the last base bar's close of each candle):

```json
{"t": 1710163800000, "o": 0.6, "h": 0.95, "l": 0.6, "c": 0.9, "delta": 0.01942386487495694, "gamma": 0.00037298297966816457, "theta": -0.7108087451129458, "vega": 0.24131855370310615, "iv": 0.24783425005288767}
```

### Successful response (CSV, `format=csv`, 200)

`Content-Type: text/csv`, header `t,o,h,l,c` (plus `delta,gamma,theta,vega,iv` when
`greeks=true`). There is no `meta` in CSV output. Real output for the same synthetic fixture
request as above:

```csv
t,o,h,l,c
1710163800000,0.05,0.1,0.05,0.1
1710164100000,0.1,0.2,0.05,0.05
```

### Errors

| HTTP | `code` | When |
| --- | --- | --- |
| 400 | `invalid_strike` | `strike` missing, not a number, or not a positive multiple of `strike_step` |
| 400 | `invalid_expiration` | `expiration` missing, not a valid `YYYY-MM-DD` date, or settlement more than 3652.5 days after `start` |
| 400 | `invalid_right` | `right` missing, or neither `call` nor `put` |
| 400 | `invalid_span` | `start` or `end` missing or not an integer, or `start >= end` |
| 400 | `invalid_interval` | `interval` missing, not of the form `Nm`, `Nh` or `1d`, or an `Nm`/`Nh` interval that is not a multiple of the base step |
| 400 | `invalid_settlement` | unknown `settlement`, or `am` on a date that is not the third Friday of its month |
| 400 | `invalid_parameter` | `iv` outside (0, 5], `rate` outside [-0.1, 0.5], `div_yield` outside [0, 0.2], `strike` above 100000, a bad boolean, `vol_method` or `format` value, or a duplicate query key (the message names `query` rather than the key) |
| 400 | `too_many_candles` | the request would produce more than `api.max_candles` (default 100000) candles |
| 400 | `too_much_work` | the request selects more than `api.max_base_bars` (default 200000) SPX base bars; checked before any pricing |
| 422 | `missing_iv` | `vol_method=fixed` (requested or the config default) without `iv` |
| 422 | `missing_vix` | a VIX-based method is used but no VIX bar exists within `vix_max_staleness` for a bar (the message names the timestamp), or no VIX file is loaded; the server never silently falls back to the request `iv` |
| 404 | `not_found` | unknown route |
| 500 | `internal_error` | unexpected server failure, including a non-finite price or greek (also for `format=csv`) |

Example (real output, `strike=5001`):

```json
{"error":{"code":"invalid_strike","message":"strike must be a positive multiple of strike_step"}}
```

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

Reports what data was loaded at startup: the first and last SPX bar timestamps (`null` when there
are no bars), the base step in ms, loaded flags for `vix`, `treasury` and `dividends`, and the
configured `source_url` (see [Licensing](./licensing.md)). Real output against the synthetic test
fixtures:

```json
{
  "spx_first_ts": 1704465000000,
  "spx_last_ts": 1732903140000,
  "base_step_ms": 60000,
  "vix_loaded": true,
  "treasury_loaded": true,
  "dividends_loaded": true,
  "source_url": "https://github.com/jussirantala/spx-option-synth"
}
```

## `GET /healthz`

Liveness probe. Returns 200 with `{"status":"ok"}` when the server is up.

## `GET /openapi.json` and `GET /docs`

`/openapi.json` serves the OpenAPI 3 JSON description of this API (its `info.description` names
the configured `source_url`); `/docs` serves Swagger UI rendering it.

## Note

Every price returned is **theoretical model output**, not market data. See
[Limitations](./limitations.md).