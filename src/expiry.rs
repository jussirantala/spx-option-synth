use crate::types::Settlement;
use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc, Weekday};
use chrono_tz::America::New_York;

pub fn settlement_instant(date: NaiveDate, settlement: Settlement) -> DateTime<Utc> {
    let (hour, minute) = match settlement {
        Settlement::Pm => (16, 0),
        Settlement::Am => (9, 30),
    };
    New_York
        .from_local_datetime(&date.and_hms_opt(hour, minute, 0).unwrap())
        .single()
        .expect("settlement is outside DST transitions")
        .with_timezone(&Utc)
}
pub fn time_to_maturity(timestamp_ms: i64, expiry_ms: i64, min_ttm_years: f64) -> f64 {
    ((expiry_ms as f64 - timestamp_ms as f64) / (365.25 * 86_400_000.0)).max(min_ttm_years)
}
pub fn is_third_friday(date: NaiveDate) -> bool {
    date.weekday() == Weekday::Fri && (15..=21).contains(&date.day())
}
