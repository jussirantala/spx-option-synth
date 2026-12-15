use super::*;
use std::{
    fs,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(std::path::PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "spx-data-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
    fn write(&self, name: &str, data: &str) {
        fs::write(self.0.join(name), data).unwrap();
    }
    fn bars(&self, times: &[i64]) {
        let mut s = "timestamp,open,high,low,close\n".to_string();
        for t in times {
            s.push_str(&format!("{t},100,102,98,101\n"));
        }
        self.write("spx.csv", &s);
    }
    fn load(&self) -> Result<MarketData, DataError> {
        MarketData::load(&self.0, &DataConfig::default())
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn start() -> i64 {
    New_York
        .with_ymd_and_hms(2024, 3, 11, 9, 30, 0)
        .unwrap()
        .timestamp_millis()
}
#[test]
fn missing_spx() {
    assert!(
        Temp::new()
            .load()
            .unwrap_err()
            .to_string()
            .contains("spx.csv")
    );
}
#[test]
fn optional_missing() {
    let t = Temp::new();
    t.bars(&[start(), start() + 60000]);
    let m = t.load().unwrap();
    assert_eq!(m.rate_at(start()), 0.04);
    assert_eq!(m.dividend_at(start()), 0.015);
    assert_eq!(m.vix_close_at(start()), None);
    assert!(!m.coverage().vix_loaded);
}
#[test]
fn invalid_row() {
    let t = Temp::new();
    t.write(
        "spx.csv",
        "timestamp,open,high,low,close\n1710163800000,100,99,98,101\n",
    );
    let e = t.load().unwrap_err().to_string();
    assert!(e.contains("spx.csv:2:"), "{e}");
}
#[test]
fn duplicate() {
    let t = Temp::new();
    t.bars(&[start(), start()]);
    assert!(
        t.load()
            .unwrap_err()
            .to_string()
            .contains("spx.csv:3: duplicate")
    );
}
#[test]
fn sorting_and_ranges() {
    let t = Temp::new();
    let s = start();
    t.bars(&[s + 120000, s, s + 60000]);
    let m = t.load().unwrap();
    assert_eq!(m.spx_bars_in(s, s + 120000).len(), 2);
    assert_eq!(m.spx_bars_in(s, s + 1)[0].timestamp, s);
}
#[derive(Clone, Default)]
struct CapturedLog(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for CapturedLog {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn rth_filter_and_count() {
    let t = Temp::new();
    let s = start();
    t.bars(&[s - 5400000, s, s + 60000, s + 390 * 60000]);
    let log = CapturedLog::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::set_global_default(subscriber).unwrap();
    let m = t.load().unwrap();
    assert_eq!(m.dropped_spx_rows, 2);
    let timestamps: Vec<_> = m
        .spx_bars_in(i64::MIN, i64::MAX)
        .iter()
        .map(|bar| bar.timestamp)
        .collect();
    assert_eq!(timestamps, [s, s + 60000]);
    let log = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    assert!(
        log.lines()
            .any(|line| line.contains("dropped SPX rows outside RTH")
                && line.contains(&t.0.display().to_string())
                && line.contains("dropped=2")),
        "{log}"
    );
}
#[test]
fn five_minute() {
    let t = Temp::new();
    let s = start();
    t.bars(&[s, s + 300000, s + 600000]);
    assert_eq!(t.load().unwrap().base_step_ms(), 300000);
}
#[test]
fn full_bar_and_override() {
    let t = Temp::new();
    let s = start();
    t.bars(&[s, s + 389 * 60000]);
    let c = DataConfig {
        base_step: Some(300000),
        ..Default::default()
    };
    let m = MarketData::load(&t.0, &c).unwrap();
    assert_eq!(m.dropped_spx_rows, 1);
}
#[test]
fn daily_vix_and_stale() {
    let t = Temp::new();
    let s = start();
    t.bars(&[s, s + 60000]);
    t.write(
        "vix.csv",
        &format!(
            "timestamp,open,high,low,close\n{},20,22,18,21\n",
            s - 3600000
        ),
    );
    let m = t.load().unwrap();
    assert_eq!(m.vix_close_at(s + 60000), Some(21.));
    assert_eq!(m.vix_close_at(s - 3600001), None);
    assert_eq!(m.vix_close_at(s + 86400000), None);
}
#[test]
fn weekend_yields_and_defaults() {
    let t = Temp::new();
    t.bars(&[start(), start() + 60000]);
    t.write("treasury.csv", "date,yield_percent\n2024-03-08,5.55\n");
    t.write("dividends.csv", "date,yield\n2024-03-08,0.0135\n");
    let m = t.load().unwrap();
    let sunday = DateTime::parse_from_rfc3339("2024-03-10T23:59:00Z")
        .unwrap()
        .timestamp_millis();
    assert_eq!(m.rate_at(sunday), (1.0_f64 + 5.55 / 100.).ln());
    assert_eq!(m.dividend_at(sunday), 0.0135);
    assert_eq!(m.rate_at(sunday + 10 * 86400000), 0.04);
}
#[test]
fn dst_sessions() {
    for (date, utc) in [("2024-01-05T14:30:00Z", 14), ("2024-03-11T13:30:00Z", 13)] {
        let t = DateTime::parse_from_rfc3339(date)
            .unwrap()
            .timestamp_millis();
        let s = rth_session(t).unwrap();
        assert_eq!(s.open_ms, t);
        use chrono::Timelike;
        assert_eq!(
            DateTime::from_timestamp_millis(s.open_ms).unwrap().hour(),
            utc
        );
        assert_eq!(s.close_ms - s.open_ms, 390 * 60000);
    }
}
#[test]
fn fixtures_load() {
    for dir in ["tests/fixtures", "tests/fixtures/daily"] {
        let m = MarketData::load(Path::new(dir), &DataConfig::default()).unwrap();
        assert_eq!(m.base_step_ms(), 60000);
        assert!(m.dropped_spx_rows > 0);
    }
}

#[test]
fn spx_bar_off_session_grid_names_original_csv_line() {
    let t = Temp::new();
    let s = start();
    t.bars(&[s + 300_000, s + 180_000, s]);
    let cfg = DataConfig {
        base_step: Some(300_000),
        ..Default::default()
    };
    let e = MarketData::load(&t.0, &cfg).unwrap_err();
    assert!(e.file.ends_with("spx.csv"));
    assert_eq!(e.line, 3);
    assert!(e.message.contains("session grid"));
}

#[test]
fn optional_coverage_distinguishes_empty_loaded_and_failed_reads() {
    let t = Temp::new();
    t.bars(&[start(), start() + 60_000]);
    t.write("vix.csv", "timestamp,open,high,low,close\n");
    assert!(t.load().unwrap().coverage().vix_loaded);
    fs::create_dir(t.0.join("treasury.csv")).unwrap();
    assert!(t.load().unwrap_err().file.ends_with("treasury.csv"));
}

#[test]
fn yields_use_utc_date_and_include_exact_lookback_boundary() {
    let t = Temp::new();
    t.bars(&[start(), start() + 60_000]);
    t.write(
        "treasury.csv",
        "date,yield_percent\n2024-03-08,4\n2024-03-09,5\n",
    );
    t.write(
        "dividends.csv",
        "date,yield\n2024-03-08,0.01\n2024-03-09,0.02\n",
    );
    let m = t.load().unwrap();
    let ts = |iso| {
        DateTime::parse_from_rfc3339(iso)
            .unwrap()
            .timestamp_millis()
    };
    for stamp in ["2024-03-09T00:00:00Z", "2024-03-16T23:59:59Z"] {
        assert_eq!(m.rate_at(ts(stamp)), 1.05_f64.ln());
        assert_eq!(m.dividend_at(ts(stamp)), 0.02);
    }
    let stale = ts("2024-03-17T00:00:00Z");
    assert_eq!(m.rate_at(stale), 0.04);
    assert_eq!(m.dividend_at(stale), 0.015);
}
