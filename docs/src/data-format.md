# Data format

The server loads everything from the directory given by `--data-dir` at startup. One file is
required, three are optional. All files are plain CSV. The repo ships no data; every example row on
this page is **made up** and labelled as such.

## Candle files: `spx.csv` (required) and `vix.csv` (optional)

Header, exactly:

```csv
timestamp,open,high,low,close
```

| Column | Unit / meaning |
| --- | --- |
| `timestamp` | Bar **start** time, Unix time in **UTC milliseconds** |
| `open`, `high`, `low`, `close` | Prices of the underlying (SPX index level for `spx.csv`, VIX index level for `vix.csv`), in index points |

- `spx.csv` is required. If it is missing, startup fails with an error naming `spx.csv`.
- `vix.csv` is optional. It is needed for the VIX-based volatility methods
  (`vix-raw`, `vix-dte-interpolation`, `vix-dte-blend`). Without it those methods report that VIX
  is unavailable (HTTP 422) for covered SPX bars. To price without VIX, explicitly set
  `vol_method=fixed&iv=0.25`.
- Rows are sorted on load, so the file need not be sorted, but timestamps must be unique.
- Timestamps are bar starts: a bar with `timestamp = T` covers `[T, T + base step)`.

Example `spx.csv` rows (**made up**; 1-minute bars, UTC ms; the values are not real SPX prints):

```csv
timestamp,open,high,low,close
1709649000000,4945.5,4948.2,4944.9,4947.8
1709649060000,4947.8,4950.1,4947.0,4949.6
1709649120000,4949.6,4951.4,4948.8,4950.9
```

Example `vix.csv` rows (**made up**; the same timestamp convention works for daily bars — a daily
VIX bar simply carries the timestamp of its start):

```csv
timestamp,open,high,low,close
1709596800000,13.1,13.9,12.8,13.0
```

### RTH filtering (SPX only)

SPX is only calculated in regular trading hours, so an SPX bar is used only if it lies **fully
inside 09:30–16:00 America/New_York** on its date. The server has no early-close calendar: on a
half day it prices whatever bars your file contains, so early closes are handled only by the data
ending early. Pre-market, post-market and overnight bars are
dropped, and the number of dropped bars is written to the log at startup. VIX files are not RTH
filtered.

### Base step

The **base step** is the interval between consecutive SPX bars used as the atomic pricing unit. It
is detected automatically as the most common gap between consecutive bars of the same session (so
1-minute data yields a 1-minute base step, 5-minute data a 5-minute base step). It can be overridden
with `data.base_step` in the config file (see [Configuration](./configuration.md)).

`Nm` and `Nh` output candle intervals must be a multiple of the base step (for example, with a 5-minute base
step, `interval=3m` is rejected with HTTP 400). `1d` is one bucket per session and is not
checked for base-step divisibility; it still requires intraday SPX bars.

### Validation errors

Startup fails, naming the file and the line number, when a candle file contains:

- duplicate timestamps;
- non-positive prices (`open`, `high`, `low` or `close` ≤ 0);
- `high < max(open, close)` or `low > min(open, close)`.

After RTH filtering, every SPX bar must start on the session grid, that is, a whole number of base
steps after 09:30 ET. A bar that does not fails startup with `spx.csv:<line>: SPX bar start is not on
the session grid`, naming the line in the original file.

An unparseable row (bad number, wrong column count) also fails startup with the file and line.

## Rate file: `treasury.csv` (optional)

Header:

```csv
date,yield_percent
```

| Column | Unit / meaning |
| --- | --- |
| `date` | Calendar date `YYYY-MM-DD` |
| `yield_percent` | Annualized yield in **percent**, e.g. `5.55` for 5.55 % |

Intended contents: a 1-month or 3-month US Treasury bill yield (for example the FRED series DGS1MO
or DGS3MO, or the Treasury par yield curve). The server converts it to a continuously compounded
rate with `r = ln(1 + y/100)` (see [Pricing model](./pricing-model.md)).

Example rows (**made up**):

```csv
date,yield_percent
2024-01-02,5.36
2024-01-03,5.37
```

Lookup: the server uses the row for the **UTC calendar date** of each timestamp; if that date has
no row (weekends, holidays), it walks back up to `max_lookback_days` (default 7) days to the most
recent earlier date; if nothing is found it falls back to the config default rate (0.04).

## Dividend file: `dividends.csv` (optional)

Header:

```csv
date,yield
```

| Column | Unit / meaning |
| --- | --- |
| `date` | Calendar date `YYYY-MM-DD` |
| `yield` | Continuous dividend yield as a **decimal**, e.g. `0.0135` for 1.35 % |

Example rows (**made up**):

```csv
date,yield
2024-01-02,0.0135
2024-01-03,0.0135
```

Lookup rules are the same as for the rate file (UTC date, lookback up to `max_lookback_days`,
default 7 days, then the config default `q` of 0.015).

## Optional files missing

If `vix.csv`, `treasury.csv` or `dividends.csv` are absent, startup still succeeds: rates and
dividends use the config defaults, and VIX-based volatility methods report that VIX is unavailable
(HTTP 422) for covered SPX bars. To price without VIX, explicitly set
`vol_method=fixed&iv=0.25`. `GET /v1/data` tells you which files were
loaded.