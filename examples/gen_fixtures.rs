//! Deterministic synthetic fixtures; fixed-seed LCG, no market observations.
use chrono::{NaiveDate, TimeZone};
use chrono_tz::America::New_York;
use std::{fmt::Write, fs};
fn main() {
    let mut seed = 61_u64;
    let mut spx = String::from("timestamp,open,high,low,close\n");
    let mut vix = spx.clone();
    let mut daily = spx.clone();
    let mut no_vix = spx.clone();
    for date in [
        "2024-01-05",
        "2024-03-08",
        "2024-03-11",
        "2024-03-12",
        "2024-11-29",
    ] {
        let d = NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap();
        let start = New_York
            .from_local_datetime(&d.and_hms_opt(9, 30, 0).unwrap())
            .unwrap()
            .timestamp_millis();
        writeln!(daily, "{},20,22,18,21", start - 3_600_000).unwrap();
        let minutes: Vec<_> = if date == "2024-03-11" {
            std::iter::once(-90).chain(0..=390).collect()
        } else {
            vec![-90, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 209, 210, 390]
        };
        for minute in minutes {
            if date == "2024-11-29" && minute >= 210 {
                continue;
            }
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let p = 4700 + seed % 50;
            let ts = start + minute * 60_000;
            let close = if date == "2024-03-11" && minute == 0 {
                p + 10
            } else {
                p
            };
            writeln!(spx, "{ts},{p},{},{},{close}", close + 2, p - 2).unwrap();
            if date == "2024-03-11" && (0..2).contains(&minute) {
                writeln!(no_vix, "{ts},{p},{},{},{close}", close + 2, p - 2).unwrap();
            }
            writeln!(vix, "{ts},20,22,18,21").unwrap();
        }
    }
    fs::create_dir_all("tests/fixtures/daily").unwrap();
    fs::create_dir_all("tests/fixtures/no-vix").unwrap();
    fs::write("tests/fixtures/no-vix/spx.csv", no_vix).unwrap();
    for (name, data) in [
        ("spx.csv", spx.clone()),
        ("vix.csv", vix),
        (
            "treasury.csv",
            "date,yield_percent\n2024-01-05,5.55\n2024-03-08,5.4\n".into(),
        ),
        (
            "dividends.csv",
            "date,yield\n2024-01-05,0.0135\n2024-03-08,0.014\n".into(),
        ),
    ] {
        fs::write(format!("tests/fixtures/{name}"), data).unwrap();
    }
    fs::write("tests/fixtures/daily/spx.csv", spx).unwrap();
    fs::write("tests/fixtures/daily/vix.csv", daily).unwrap();
}
