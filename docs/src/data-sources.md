# Free data sources

The repository redistributes **no market data**. Everything below is a place you can download data
yourself and convert into the CSV formats from [Data format](./data-format.md). Each section
summarises the terms of use **as read on the date of writing**; the terms change, so always check
the source's own terms page yourself before relying on the data.

> **Heads-up on SPX intraday data.** There is **no free intraday SPX data**. Free daily SPX index
> closes exist (FRED series `SP500`), but the server prices *candles*, so for anything below daily
> resolution you must bring your own intraday data — from your broker (for example
> Interactive Brokers' API/data subscriptions) or a paid vendor. Daily SPX closes are only enough
> for `1d`-interval output and give a 1-day base step.

## Cboe VIX historical data (daily)

- **Where:** Cboe's "VIX Historical Data" page,
  <https://www.cboe.com/tradable_products/vix/vix_historical_data/>, links a daily-updated CSV of
  the VIX index from 1990 to the present (direct link:
  <https://cdn-api.cboe.com/api/global/us_indices/daily_prices/VIX_History.csv>).
- **What you get:** a CSV with header `DATE,OPEN,HIGH,LOW,CLOSE` and one row per day (dates in
  `MM/DD/YYYY`). This was verified by downloading the file.
- **Conversion to `vix.csv`:** rename/reformat the header to
  `timestamp,open,high,low,close`, convert `DATE` (`MM/DD/YYYY`) to the **bar-start timestamp in
  UTC milliseconds** (for a daily bar, use midnight UTC of that date — or any convention you keep
  consistent; the server only needs the most recent VIX close within `vix_max_staleness`), and keep
  the four prices in index points. The server uses the VIX bar's **close** (see
  [Pricing model](./pricing-model.md)).
- **Terms (read on 2025-12-15, from <https://www.cboe.com/terms/> and
  <https://www.cboe.com/global-disclaimers/>):** the Cboe website terms ("Terms and Conditions for
  Use of Cboe Websites", last updated November 16, 2022) allow you to "view, print and download one
  copy of the Materials for your personal non-commercial use", keeping all copyright, trademark and
  other notices. Otherwise you may not copy, reproduce, alter, store, publish, sublicense,
  distribute, or create a derivative work "(for example, a financial product, service or index)"
  from the Materials without Cboe's prior written consent, except fair use. The terms also state
  that Cboe "does not guarantee the accuracy, completeness, or timeliness of the information
  provided" and that content is provided "AS IS". The global disclaimers note that the VIX Index is
  calculated and administered by Cboe Global Indices, LLC, that "S&P 500" and "SPX" are trademarks
  of S&P, and that the VIX historical data "is compiled for the convenience of site visitors and is
  furnished without responsibility for accuracy". Note the derivative-work restriction: running the
  data through a model that produces a derived price series is arguably a derivative work, so if you
  plan a commercial use, get Cboe's permission.

## FRED (St. Louis Fed)

- **Where:** <https://fred.stlouisfed.org/>. Relevant series:
  - `SP500` — S&P 500 daily index **close** (source: S&P Dow Jones Indices LLC). Daily only, close
    only — enough for a 1-day base step, not for intraday candles.
  - `VIXCLS` — CBOE VIX daily close (source: CBOE). Alternative to the Cboe page above.
  - `DGS1MO` — 1-month Treasury constant maturity yield, percent (source: Federal Reserve H.15).
  - `DGS3MO` — 3-month Treasury constant maturity yield, percent (source: Federal Reserve H.15).
- **Conversion:**
  - `SP500` → `spx.csv`: FRED gives only the daily close, so every row becomes a daily bar whose
    open, high and low all equal the close (the OHLC invariant then holds trivially). Convert the
    date to a UTC-ms bar-start timestamp. Label the result honestly: a flat bar is not intraday
    price action.
  - `VIXCLS` → `vix.csv`: same flat-bar treatment from the daily close.
  - `DGS1MO` / `DGS3MO` → `treasury.csv`: two columns, `date,yield_percent`, copying the date and
    the percent value as-is. Use one series, not both.
- **Terms (read on 2025-12-15, from <https://fred.stlouisfed.org/legal/>):** FRED data is free for
  **non-commercial, educational and personal use**; you should cite FRED and keep any copyright
  notices. Prohibited uses include claiming all of FRED's data as your own unique product,
  redistributing third parties' proprietary content commercially without written permission from
  the data provider, disruptive scraping, and (per the current full terms) using FRED content "in
  connection with the development or training of any software program or system or machine
  learning, including … large language models". Some series carry copyright notices; FRED labels
  them in three categories — *Copyrighted: Pre-approval required*, *Copyrighted: Citation
  required*, and *Public Domain: Citation requested*. As read from the series pages: `SP500` is
  "Copyrighted: Citation required" (© 2016 S&P Dow Jones Indices LLC), `VIXCLS` is "Copyrighted:
  Citation required" (© 2016 CBOE), and `DGS1MO`/`DGS3MO` are "Public Domain: Citation requested".
  For personal backtesting this is fine; cite the series; if you commercialise, check the labels
  and, where required, contact the underlying rights holder (FRED cannot grant permission for you).

## US Treasury daily yield curve

- **Where:** the Treasury's Daily Treasury Rates page,
  <https://home.treasury.gov/resource-center/data-chart-center/interest-rates/>, which offers CSV
  and XML downloads of the par yield curve (columns `Date`, `1 Mo`, `2 Mo`, `3 Mo`, … `30 Yr`, in
  percent). A direct CSV endpoint was verified to work, e.g.
  `https://home.treasury.gov/resource-center/data-chart-center/interest-rates/daily-treasury-rates.csv/2024/all?type=daily_treasury_yield_curve&field_tdr_date_value=2024&page&_format=csv`.
  The FRED series `DGS1MO`/`DGS3MO` above carry the same underlying data.
- **Conversion to `treasury.csv`:** keep only the date and one tenor column (`1 Mo` or `3 Mo`),
  rename the header to `date,yield_percent`, and keep the percent values as-is.
- **Terms:** the Treasury's website carries no standalone terms-of-use page that could be located
  (the older `home.treasury.gov/about/website-policies` URL returned 404 at the time of writing;
  only the site home page and the rates pages could be fetched). Works of the US government are
  generally not subject to copyright in the United States, but **check the Treasury site's own
  notices yourself** before relying on this.

## Bring your own: intraday SPX

Free intraday SPX data does not exist. Options:

- **Broker:** Interactive Brokers (IBKR) provides historical SPX option and index trade data
  through its API and Client Portal for eligible accounts; export it to
  `timestamp,open,high,low,close` with UTC-ms bar starts. Check IBKR's own data-redistribution
  terms for your account type.
- **Paid vendors:** any vendor selling SPX index intraday OHLC (minute bars are ideal). Convert to
  the format above; the server RTH-filters the result automatically.

## Check the terms yourself; this project redistributes no data

`spx-option-synth` never bundles or ships any of the data above — you download it from the sources
and place it in your own data directory. The summaries here were paraphrased from the pages linked
above at the time of writing and may be out of date: **read each source's terms page yourself**,
especially before any commercial use.