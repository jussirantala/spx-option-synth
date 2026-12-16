use chrono::{DateTime, NaiveDate, TimeZone};
use chrono_tz::America::New_York;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs::File, io, path::Path};

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Bar {
    pub timestamp: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}
pub type Series = Vec<Bar>;
pub type YieldTable = BTreeMap<NaiveDate, f64>;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct DataConfig {
    /// Maximum VIX age in milliseconds.
    pub vix_max_staleness: i64,
    pub max_lookback_days: u64,
    pub default_rate: f64,
    pub default_dividend_yield: f64,
    /// Explicit base-bar duration in milliseconds; required when no gap is observable.
    pub base_step: Option<i64>,
}
impl Default for DataConfig {
    fn default() -> Self {
        Self {
            vix_max_staleness: 86_400_000,
            max_lookback_days: 7,
            default_rate: 0.04,
            default_dividend_yield: 0.015,
            base_step: None,
        }
    }
}
#[derive(Debug, thiserror::Error)]
#[error("{file}:{line}: {message}")]
pub struct DataError {
    pub file: String,
    pub line: u64,
    pub message: String,
}
fn error(path: &Path, line: u64, message: impl ToString) -> DataError {
    DataError {
        file: path.display().to_string(),
        line,
        message: message.to_string(),
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Session {
    pub open_ms: i64,
    pub close_ms: i64,
}
/// Nominal RTH bounds for the timestamp's New York date (not a holiday calendar).
pub fn rth_session(ts_ms: i64) -> Option<Session> {
    let date = DateTime::from_timestamp_millis(ts_ms)?
        .with_timezone(&New_York)
        .date_naive();
    let at = |h, m| {
        New_York
            .from_local_datetime(&date.and_hms_opt(h, m, 0)?)
            .single()
            .map(|t| t.timestamp_millis())
    };
    Some(Session {
        open_ms: at(9, 30)?,
        close_ms: at(16, 0)?,
    })
}
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct Coverage {
    pub spx_first_ts: Option<i64>,
    pub spx_last_ts: Option<i64>,
    pub base_step_ms: i64,
    pub vix_loaded: bool,
    pub treasury_loaded: bool,
    pub dividends_loaded: bool,
}
#[derive(Debug)]
pub struct MarketData {
    spx: Series,
    vix: Series,
    treasury: YieldTable,
    dividends: YieldTable,
    cfg: DataConfig,
    coverage: Coverage,
    pub dropped_spx_rows: usize,
}
fn optional_file(path: &Path) -> Result<Option<File>, DataError> {
    match File::open(path) {
        Ok(file) => Ok(Some(file)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(error(path, 0, e)),
    }
}

fn candles(path: &Path, file: File) -> Result<Vec<(Bar, u64)>, DataError> {
    let mut reader = csv::Reader::from_reader(file);
    if reader
        .headers()
        .map_err(|e| error(path, 1, e))?
        .iter()
        .collect::<Vec<_>>()
        != ["timestamp", "open", "high", "low", "close"]
    {
        return Err(error(path, 1, "expected timestamp,open,high,low,close"));
    }
    let mut rows = Vec::new();
    for row in reader.records() {
        let row = row.map_err(|e| error(path, e.position().map_or(0, |p| p.line()), &e))?;
        let line = row.position().map_or(0, |p| p.line());
        let bar: Bar = row.deserialize(None).map_err(|e| error(path, line, e))?;
        if [bar.open, bar.high, bar.low, bar.close]
            .iter()
            .any(|v| !v.is_finite() || *v <= 0.0)
            || bar.high < bar.open.max(bar.close)
            || bar.low > bar.open.min(bar.close)
            || rth_session(bar.timestamp).is_none()
        {
            return Err(error(path, line, "invalid candle"));
        }
        rows.push((bar, line));
    }
    rows.sort_by_key(|(b, _)| b.timestamp);
    for pair in rows.windows(2) {
        if pair[0].0.timestamp == pair[1].0.timestamp {
            return Err(error(path, pair[1].1, "duplicate timestamp"));
        }
    }
    Ok(rows)
}
fn yields(path: &Path, file: File, treasury: bool) -> Result<YieldTable, DataError> {
    let mut reader = csv::Reader::from_reader(file);
    let expected = if treasury { "yield_percent" } else { "yield" };
    if reader
        .headers()
        .map_err(|e| error(path, 1, e))?
        .iter()
        .collect::<Vec<_>>()
        != ["date", expected]
    {
        return Err(error(path, 1, "invalid yield header"));
    }
    let mut table = YieldTable::new();
    for record in reader.records() {
        let record = record.map_err(|e| error(path, e.position().map_or(0, |p| p.line()), &e))?;
        let line = record.position().map_or(0, |p| p.line());
        let date =
            NaiveDate::parse_from_str(&record[0], "%Y-%m-%d").map_err(|e| error(path, line, e))?;
        let value: f64 = record[1].parse().map_err(|e| error(path, line, e))?;
        if !value.is_finite() || (treasury && value <= -100.0) {
            return Err(error(path, line, "invalid yield"));
        }
        let value = if treasury {
            (1.0 + value / 100.0).ln()
        } else {
            value
        };
        if table.insert(date, value).is_some() {
            return Err(error(path, line, "duplicate date"));
        }
    }
    Ok(table)
}
impl MarketData {
    pub fn load(dir: &Path, cfg: &DataConfig) -> Result<MarketData, DataError> {
        let path = dir.join("spx.csv");
        let mut rows = candles(&path, File::open(&path).map_err(|e| error(&path, 0, e))?)?;
        let mut gaps = BTreeMap::<i64, usize>::new();
        let inside = |b: &Bar| {
            let s = rth_session(b.timestamp).unwrap();
            b.timestamp >= s.open_ms && b.timestamp < s.close_ms
        };
        let eligible: Vec<_> = rows.iter().map(|(b, _)| b).filter(|b| inside(b)).collect();
        for pair in eligible.windows(2) {
            if rth_session(pair[0].timestamp).unwrap().open_ms
                == rth_session(pair[1].timestamp).unwrap().open_ms
            {
                *gaps
                    .entry(pair[1].timestamp - pair[0].timestamp)
                    .or_default() += 1;
            }
        }
        // BTreeMap order makes ties deterministic, preferring the shorter gap.
        let step = cfg
            .base_step
            .or_else(|| {
                gaps.iter()
                    .max_by_key(|(gap, n)| (**n, -**gap))
                    .map(|(gap, _)| *gap)
            })
            .ok_or_else(|| error(&path, 0, "cannot detect base step; set data.base_step"))?;
        if step <= 0 || cfg.vix_max_staleness < 0 {
            return Err(error(
                &path,
                0,
                "durations must be positive (staleness may be zero)",
            ));
        }
        let before = rows.len();
        rows.retain(|(b, _)| {
            inside(b)
                && b.timestamp
                    .checked_add(step)
                    .is_some_and(|end| end <= rth_session(b.timestamp).unwrap().close_ms)
        });
        let dropped = before - rows.len();
        let mut spx = Series::with_capacity(rows.len());
        for (bar, line) in rows {
            let session = rth_session(bar.timestamp).unwrap();
            if (bar.timestamp - session.open_ms) % step != 0 {
                return Err(error(
                    &path,
                    line,
                    "SPX bar start is not on the session grid",
                ));
            }
            spx.push(bar);
        }
        tracing::info!(file = %path.display(), dropped, "dropped SPX rows outside RTH");
        let vp = dir.join("vix.csv");
        let tp = dir.join("treasury.csv");
        let dp = dir.join("dividends.csv");
        let vix = optional_file(&vp)?
            .map(|file| candles(&vp, file))
            .transpose()?;
        let treasury = optional_file(&tp)?
            .map(|file| yields(&tp, file, true))
            .transpose()?;
        let dividends = optional_file(&dp)?
            .map(|file| yields(&dp, file, false))
            .transpose()?;
        let coverage = Coverage {
            spx_first_ts: spx.first().map(|b| b.timestamp),
            spx_last_ts: spx.last().map(|b| b.timestamp),
            base_step_ms: step,
            vix_loaded: vix.is_some(),
            treasury_loaded: treasury.is_some(),
            dividends_loaded: dividends.is_some(),
        };
        Ok(Self {
            spx,
            vix: vix
                .unwrap_or_default()
                .into_iter()
                .map(|(b, _)| b)
                .collect(),
            treasury: treasury.unwrap_or_default(),
            dividends: dividends.unwrap_or_default(),
            cfg: cfg.clone(),
            coverage,
            dropped_spx_rows: dropped,
        })
    }
    pub fn spx_bars_in(&self, start_ms: i64, end_ms: i64) -> &[Bar] {
        let start = self.spx.partition_point(|b| b.timestamp < start_ms);
        let end = self
            .spx
            .partition_point(|b| b.timestamp < end_ms)
            .max(start);
        &self.spx[start..end]
    }
    pub fn base_step_ms(&self) -> i64 {
        self.coverage.base_step_ms
    }
    pub fn vix_close_at(&self, ts_ms: i64) -> Option<f64> {
        let idx = self.vix.partition_point(|b| b.timestamp <= ts_ms);
        let b = self.vix.get(idx.checked_sub(1)?)?;
        (ts_ms.checked_sub(b.timestamp)? <= self.cfg.vix_max_staleness).then_some(b.close)
    }
    fn yield_at(&self, table: &YieldTable, ts: i64, default: f64) -> f64 {
        let Some(date) = DateTime::from_timestamp_millis(ts).map(|d| d.date_naive()) else {
            return default;
        };
        table
            .range(..=date)
            .next_back()
            .filter(|(d, _)| {
                date.signed_duration_since(**d).num_days() as u64 <= self.cfg.max_lookback_days
            })
            .map_or(default, |(_, v)| *v)
    }
    pub fn rate_at(&self, ts_ms: i64) -> f64 {
        self.yield_at(&self.treasury, ts_ms, self.cfg.default_rate)
    }
    pub fn dividend_at(&self, ts_ms: i64) -> f64 {
        self.yield_at(&self.dividends, ts_ms, self.cfg.default_dividend_yield)
    }
    pub fn coverage(&self) -> Coverage {
        self.coverage.clone()
    }
}
#[cfg(test)]
mod tests;
