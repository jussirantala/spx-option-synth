# Data sources

The repo ships **no market data**. Download your own inputs only after checking the applicable
terms yourself. No-cost access is not a license to reproduce, redistribute, or use data for
software development. Use synthetic fixtures to develop and test this server.

## Intraday SPX input

No free intraday SPX source is available for this workflow. This is a practical sourcing constraint,
not proof that no free offer could ever exist. FRED’s `SP500` is a daily closing index value, not a
supported `spx.csv` input. Bring licensed intraday SPX index OHLC; `interval=1d` aggregates those
intraday bars into one candle per session. Daily closes cannot determine an in-session base step,
and a daily input bar cannot fit inside the 09:30–16:00 ET session.

Ask your broker or a paid vendor for intraday SPX index OHLC and check the applicable account,
model-use and redistribution terms. Convert licensed inputs to `timestamp,open,high,low,close`
with UTC-millisecond bar starts; see [Data format](./data-format.md).

## Cboe VIX historical data (daily)

- **Where:** [VIX Historical Data](https://www.cboe.com/tradable-products/vix/vix-historical-data),
  with a [direct CSV](https://cdn-api.cboe.com/api/global/us_indices/daily_prices/VIX_History.csv).
  Its header is `DATE,OPEN,HIGH,LOW,CLOSE`, dates are `MM/DD/YYYY`, and observations begin in 1990.
- **Conversion:** emit `timestamp,open,high,low,close`, keeping prices in index points. Use UTC
  milliseconds, not seconds. For a retrospective midnight-UTC convention,
  `2024-03-05T00:00:00Z` is `1709596800000`; this exposes the same day’s close before it is known.
  For point-in-time work, use inputs aligned to when their values were actually available, and
  check the staleness window. VIX is not RTH-filtered; the server selects by bar start and uses
  the selected bar’s close.
- **Terms:** [Cboe website terms](https://www.cboe.com/terms/) grant a limited right to view,
  print, or download one copy for personal, non-commercial use in connection with Cboe offerings,
  with notices intact. Do not assume that converting the file, using it in a model, publishing
  derived output, or redistributing it is permitted. Check the applicable terms and obtain written
  permission where required, even for non-commercial use. Cboe provides the materials as is and
  does not intend them for trading. Accuracy disclaimers appear in the
  [global disclaimers](https://www.cboe.com/global-disclaimers/); the history page describes the
  data as compiled for the convenience of site visitors.

## FRED (St. Louis Fed)

Relevant series and their series-page labels, as checked by the independent documentation review:

| Series | Contents | Rights label |
| --- | --- | --- |
| [SP500](https://fred.stlouisfed.org/series/SP500) | Daily S&P 500 close; not supported SPX candle input | Copyrighted: Pre-Approval Required |
| [VIXCLS](https://fred.stlouisfed.org/series/VIXCLS) | Daily VIX close | Copyrighted: Citation Required |
| [DGS1MO](https://fred.stlouisfed.org/series/DGS1MO) | 1-month Treasury yield, percent | Public Domain: Citation Requested |
| [DGS3MO](https://fred.stlouisfed.org/series/DGS3MO) | 3-month Treasury yield, percent | Public Domain: Citation Requested |

Select Download → CSV. Read `observation_date` and the selected series column. Skip missing
observations (the SP500 export included a blank on January 15, 2024); never replace them with zero.
For `DGS1MO` or `DGS3MO`, keep the date and percent value as-is under `date,yield_percent` and use
one series. For `VIXCLS`, a flat OHLC bar can represent the daily close in `vix.csv`; use the
availability and timestamp caveats above. Do not convert `SP500` into flat SPX bars.

**Terms:** Review the [full FRED terms](https://fred.stlouisfed.org/legal/) and linked series notes
for your intended use. The terms restrict use in connection with software development or training,
not just AI training. For third-party data, contact the rights holder before any use beyond personal
use; FRED cannot grant that permission. S&P’s `SP500` notes separately require prior written
permission for reproduction (`index_services@spdji.com`). Cite the original source and FRED as
applicable. No-cost access does not establish permission for personal backtesting, reproduction,
redistribution or software development. Use synthetic fixtures to develop and test this server.

## US Treasury daily yield curve

- **Where:** [Daily Treasury Par Yield Curve Rates](https://home.treasury.gov/resource-center/data-chart-center/interest-rates/TextView?type=daily_treasury_yield_curve&field_tdr_date_value=2024).
  Columns include `Date`, `1 Mo`, `2 Mo`, `3 Mo`, … `30 Yr` in percent.
  [Direct CSV for 2024](https://home.treasury.gov/resource-center/data-chart-center/interest-rates/daily-treasury-rates.csv/2024/all?type=daily_treasury_yield_curve&field_tdr_date_value=2024&page&_format=csv).
- **Conversion:** Parse `Date` as `MM/DD/YYYY`, emit `YYYY-MM-DD`, keep one tenor and skip unavailable
  values. Emit `date,yield_percent`; do not divide by 100. The server does that in `ln(1+y/100)`.
- **Terms:** The live [Privacy Policy](https://home.treasury.gov/subfooter/privacy-policy) is not a
  data redistribution license. Works of the U.S. government are generally not subject to copyright
  in the United States, but check source-specific notices and the Treasury site’s own notices
  yourself before relying on this. Do not infer permission from a privacy policy.

## Check the terms yourself; this repo ships no market data

These summaries reflect the pages checked by the independent documentation review and may become
outdated. Read each source’s terms and series notes yourself for your intended use, including
non-commercial use. This project redistributes none of the data above.
