use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::DateTime;
use http_body_util::BodyExt;
use proptest::prelude::*;
use serde_json::{Value, json};
use spx_option_synth::{
    api::{AppState, router},
    config::Config,
    data::MarketData,
    types::Candle,
};
use std::{collections::BTreeMap, path::Path, sync::OnceLock};
use tower::ServiceExt;

const MIN: i64 = 60_000;

fn ts(iso: &str) -> i64 {
    DateTime::parse_from_rfc3339(iso)
        .unwrap()
        .timestamp_millis()
}

fn open() -> i64 {
    ts("2024-03-11T09:30:00-04:00")
}

fn app_with(fixture: &str, config: Config) -> Router {
    let data = MarketData::load(&Path::new("tests/fixtures").join(fixture), &config.data).unwrap();
    router(AppState::new(data, config))
}

fn app_with_bars(config: Config, starts: &[i64], vix: &[(i64, u8)]) -> Router {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };
    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = Temp(std::env::temp_dir().join(format!(
        "spx-api-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )));
    fs::create_dir(&dir.0).unwrap();
    let header = "timestamp,open,high,low,close
";
    let mut spx = header.to_string();
    for t in starts {
        spx.push_str(&format!(
            "{t},4711,4723,4709,4721
"
        ));
    }
    fs::write(dir.0.join("spx.csv"), spx).unwrap();
    if !vix.is_empty() {
        let mut csv = header.to_string();
        for (t, close) in vix {
            csv.push_str(&format!(
                "{t},20,40,10,{close}
"
            ));
        }
        fs::write(dir.0.join("vix.csv"), csv).unwrap();
    }
    let data = MarketData::load(&dir.0, &config.data).unwrap();
    router(AppState::new(data, config))
}

fn app() -> Router {
    static APP: OnceLock<Router> = OnceLock::new();
    APP.get_or_init(|| app_with("", Config::default())).clone()
}

fn query(overrides: &[(&str, &str)]) -> String {
    let start = open().to_string();
    let end = (open() + 5 * MIN).to_string();
    let mut params = BTreeMap::from([
        ("strike", "4725"),
        ("expiration", "2024-03-15"),
        ("right", "call"),
        ("start", &start),
        ("end", &end),
        ("interval", "1m"),
    ]);
    params.extend(overrides.iter().copied());
    format!(
        "/v1/candles?{}",
        params
            .into_iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("&")
    )
}

async fn get(app: Router, uri: &str) -> (StatusCode, String, String) {
    let res = app
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let mime = res
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|h| h.to_str().unwrap())
        .unwrap_or_default()
        .to_owned();
    let data = res.into_body().collect().await.unwrap().to_bytes();
    (status, mime, String::from_utf8(data.to_vec()).unwrap())
}

async fn request_json(app: Router, uri: &str, expected: StatusCode) -> Value {
    let (status, mime, body) = get(app, uri).await;
    assert_eq!(status, expected, "{uri}: {body}");
    assert_eq!(mime, "application/json");
    serde_json::from_str(&body).unwrap()
}

async fn candle_json(overrides: &[(&str, &str)]) -> Value {
    request_json(app(), &query(overrides), StatusCode::OK).await
}

async fn candles(overrides: &[(&str, &str)]) -> Vec<Candle> {
    serde_json::from_value(candle_json(overrides).await["candles"].take()).unwrap()
}

async fn expect_error(app: Router, overrides: &[(&str, &str)], status: StatusCode, code: &str) {
    let body = request_json(app, &query(overrides), status).await;
    assert_eq!(body["error"]["code"], code);
    assert!(!body["error"]["message"].as_str().unwrap().is_empty());
}

#[tokio::test]
async fn basic_json_echoes_inputs_and_effective_settings() {
    let body = candle_json(&[
        ("vol_method", "vix-raw"),
        ("skew", "false"),
        ("tick_round", "false"),
    ])
    .await;
    assert_eq!(body["meta"]["request"]["strike"], 4725.0);
    assert_eq!(body["meta"]["request"]["settlement"], "pm");
    assert_eq!(body["meta"]["request"]["interval"], "1m");
    assert_eq!(body["meta"]["model"]["vol_method"], "vix-raw");
    assert_eq!(body["meta"]["model"]["skew_enabled"], false);
    assert_eq!(body["meta"]["model"]["tick_round"], false);
    let rows = body["candles"].as_array().unwrap();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0]["t"], open());
    assert_eq!(rows[0].as_object().unwrap().len(), 5);
    assert!(
        ["o", "h", "l", "c"]
            .into_iter()
            .all(|k| rows[0][k].is_number())
    );
}

#[tokio::test]
async fn csv_with_and_without_greeks() {
    for (enabled, expected) in [
        ("false", "t,o,h,l,c"),
        ("true", "t,o,h,l,c,delta,gamma,theta,vega,iv"),
    ] {
        let (status, mime, body) =
            get(app(), &query(&[("format", "csv"), ("greeks", enabled)])).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(mime, "text/csv");
        let json = candle_json(&[("greeks", enabled)]).await;
        let rows = json["candles"].as_array().unwrap();
        let mut reader = csv::Reader::from_reader(body.as_bytes());
        let header = reader.headers().unwrap().clone();
        assert_eq!(header.iter().collect::<Vec<_>>().join(","), expected);
        let records = reader.records().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(records.len(), rows.len());
        for (record, row) in records.iter().zip(rows) {
            for (key, value) in header.iter().zip(record) {
                if key == "t" {
                    assert_eq!(Some(value.parse::<i64>().unwrap()), row[key].as_i64());
                } else {
                    assert_eq!(Some(value.parse::<f64>().unwrap()), row[key].as_f64());
                }
            }
        }
    }
}

#[tokio::test]
async fn greeks_are_at_last_base_bar_close_with_open_iv() {
    use spx_option_synth::{
        expiry::time_to_maturity,
        pricing::greeks,
        types::{PricingInputs, Right},
        volatility::{adjusted_volatility, base_volatility, skew_factor},
    };
    let body = candle_json(&[
        ("interval", "5m"),
        ("greeks", "true"),
        ("rate", "0.03"),
        ("div_yield", "0.02"),
    ])
    .await;
    let config = Config::default();
    let data = MarketData::load(Path::new("tests/fixtures"), &config.data).unwrap();
    let bar = &data.spx_bars_in(open(), open() + 5 * MIN)[4];
    let expiry = ts("2024-03-15T16:00:00-04:00");
    let ttm = |t| time_to_maturity(t, expiry, config.model.min_ttm_years);
    let open_ttm = ttm(bar.timestamp);
    let v = base_volatility(Some(21.0), None, open_ttm, &config.model).unwrap();
    let factor = skew_factor(
        Right::Call,
        bar.open,
        4725.0,
        open_ttm * 365.25,
        &config.model,
    );
    let expected = greeks(&PricingInputs {
        spot: bar.close,
        strike: 4725.0,
        rate: 0.03,
        dividend: 0.02,
        right: Right::Call,
        volatility: adjusted_volatility(v, factor, &config.model),
        ttm_years: ttm(bar.timestamp + MIN),
    });
    for (field, value) in [
        ("delta", expected.delta),
        ("gamma", expected.gamma),
        ("theta", expected.theta),
        ("vega", expected.vega),
        ("iv", expected.volatility),
    ] {
        let actual = body["candles"][0][field].as_f64().unwrap();
        assert!(
            (actual - value).abs() <= 1e-12,
            "{field}: {actual} != {value}"
        );
    }
}

#[tokio::test]
async fn invalid_strike() {
    for strike in ["4502", "0", "NaN", "no"] {
        expect_error(
            app(),
            &[("strike", strike)],
            StatusCode::BAD_REQUEST,
            "invalid_strike",
        )
        .await;
    }
}

#[tokio::test]
async fn invalid_expiration_right_settlement_span_and_interval() {
    let start = open().to_string();
    for (key, value, code) in [
        ("expiration", "2024-02-30", "invalid_expiration"),
        ("expiration", "2024-3-15", "invalid_expiration"),
        ("right", "unknown", "invalid_right"),
        ("settlement", "noon", "invalid_settlement"),
        ("end", &start, "invalid_span"),
        ("start", "not-ms", "invalid_span"),
        ("interval", "1w", "invalid_interval"),
        ("interval", "0m", "invalid_interval"),
        ("interval", "999999999999999999999h", "invalid_interval"),
        ("greeks", "yes", "invalid_parameter"),
        ("iv", "-1", "invalid_parameter"),
    ] {
        expect_error(app(), &[(key, value)], StatusCode::BAD_REQUEST, code).await;
    }
}

#[tokio::test]
async fn interval_must_be_a_multiple_of_the_base_step() {
    let mut config = Config::default();
    config.data.base_step = Some(5 * MIN);
    expect_error(
        app_with_bars(config, &[open(), open() + 5 * MIN], &[]),
        &[("interval", "3m")],
        StatusCode::BAD_REQUEST,
        "invalid_interval",
    )
    .await;
}

#[tokio::test]
async fn max_candles_counts_output_buckets() {
    let mut config = Config::default();
    config.api.max_candles = 1;
    let app = app_with("", config);
    expect_error(
        app.clone(),
        &[],
        StatusCode::BAD_REQUEST,
        "too_many_candles",
    )
    .await;
    let body = request_json(app, &query(&[("interval", "5m")]), StatusCode::OK).await;
    assert_eq!(body["candles"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn am_requires_third_friday() {
    expect_error(
        app(),
        &[("settlement", "am"), ("expiration", "2024-03-14")],
        StatusCode::BAD_REQUEST,
        "invalid_settlement",
    )
    .await;
    let body = candle_json(&[("settlement", "am")]).await;
    assert_eq!(body["meta"]["expiry_ms"], ts("2024-03-15T09:30:00-04:00"));
}

#[tokio::test]
async fn fixed_method_requires_iv() {
    expect_error(
        app(),
        &[("vol_method", "fixed")],
        StatusCode::UNPROCESSABLE_ENTITY,
        "missing_iv",
    )
    .await;
}

#[tokio::test]
async fn missing_or_stale_vix_does_not_fall_back_to_request_iv() {
    let mut stale = Config::default();
    stale.data.vix_max_staleness = 0;
    for app in [
        app_with("no-vix", Config::default()),
        app_with("daily", stale),
    ] {
        expect_error(
            app.clone(),
            &[],
            StatusCode::UNPROCESSABLE_ENTITY,
            "missing_vix",
        )
        .await;
        let error = request_json(
            app.clone(),
            &query(&[("iv", "0.24")]),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await;
        assert_eq!(error["error"]["code"], "missing_vix");
        assert!(
            error["error"]["message"]
                .as_str()
                .unwrap()
                .contains(&open().to_string())
        );
        let body = request_json(
            app,
            &query(&[
                ("vol_method", "fixed"),
                ("iv", "0.24"),
                ("skew", "false"),
                ("greeks", "true"),
            ]),
            StatusCode::OK,
        )
        .await;
        assert_eq!(body["candles"][0]["iv"], 0.24);
    }
}

fn ohlc_valid(c: &Candle) -> bool {
    c.l <= c.o && c.o <= c.h && c.l <= c.c && c.c <= c.h
}

#[tokio::test]
async fn ohlc_invariant_and_direction_on_rising_spx() {
    let end = (open() + MIN).to_string();
    for right in ["call", "put"] {
        let rows = candles(&[("right", right), ("end", &end), ("tick_round", "false")]).await;
        assert_eq!(rows.len(), 1);
        assert!(ohlc_valid(&rows[0]));
        if right == "call" {
            assert!(rows[0].c > rows[0].o);
        } else {
            assert!(rows[0].c < rows[0].o);
        }
    }
}

#[tokio::test]
async fn hourly_alignment_includes_short_final_bucket_and_daily_session() {
    let close = (open() + 390 * MIN).to_string();
    let hours = candles(&[("end", &close), ("interval", "1h"), ("tick_round", "false")]).await;
    assert_eq!(
        hours.iter().map(|c| c.t).collect::<Vec<_>>(),
        (0..7).map(|h| open() + h * 60 * MIN).collect::<Vec<_>>()
    );
    let start = (open() + 360 * MIN).to_string();
    let tail = candles(&[("start", &start), ("end", &close), ("tick_round", "false")]).await;
    assert_eq!(tail.len(), 30);
    assert_aggregation(&tail, &hours[6..], 60);
    let daily = candles(&[("end", &close), ("interval", "1d"), ("tick_round", "false")]).await;
    assert_eq!(daily.len(), 1);
    assert_eq!(daily[0].t, open());
    assert_aggregation(&hours, &daily, 390);
}

fn assert_aggregation(fine: &[Candle], coarse: &[Candle], width_min: i64) {
    let mut matched = 0;
    for bucket in coarse {
        let rows: Vec<_> = fine
            .iter()
            .filter(|c| c.t >= bucket.t && c.t < bucket.t + width_min * MIN)
            .collect();
        assert_eq!(bucket.o, rows.first().unwrap().o);
        assert_eq!(bucket.c, rows.last().unwrap().c);
        assert_eq!(bucket.h, rows.iter().map(|c| c.h).reduce(f64::max).unwrap());
        assert_eq!(bucket.l, rows.iter().map(|c| c.l).reduce(f64::min).unwrap());
        matched += rows.len();
    }
    assert_eq!(matched, fine.len());
}

#[tokio::test]
async fn one_to_five_minute_aggregation_without_tick_rounding() {
    let start = (open() + 2 * MIN).to_string();
    let end = (open() + 12 * MIN).to_string();
    let common = [
        ("start", start.as_str()),
        ("end", end.as_str()),
        ("tick_round", "false"),
    ];
    let fine = candles(&common).await;
    let coarse = candles(&[common.as_slice(), &[("interval", "5m")]].concat()).await;
    assert_eq!(fine.len(), 10);
    assert_eq!(
        coarse.iter().map(|c| c.t).collect::<Vec<_>>(),
        [open(), open() + 5 * MIN, open() + 10 * MIN]
    );
    assert_aggregation(&fine, &coarse, 5);
}

#[tokio::test]
async fn expiry_excludes_later_sessions() {
    let end = ts("2024-03-12T09:35:00-04:00").to_string();
    let rows = candles(&[("end", &end), ("expiration", "2024-03-11")]).await;
    assert_eq!(rows.len(), 390);
    assert!(rows.iter().all(|c| c.t < open() + 390 * MIN));
}

#[tokio::test]
async fn empty_span_returns_an_empty_array_and_csv_header() {
    let start = ts("2024-03-10T09:30:00-04:00").to_string();
    let end = ts("2024-03-10T16:00:00-04:00").to_string();
    let span = [("start", start.as_str()), ("end", end.as_str())];
    assert_eq!(candle_json(&span).await["candles"], json!([]));
    let (status, _, csv) = get(
        app(),
        &query(&[span.as_slice(), &[("format", "csv")]].concat()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(csv, "t,o,h,l,c\n");
}

#[tokio::test]
async fn data_coverage_reports_bounds_step_and_optional_files() {
    let coverage = request_json(app(), "/v1/data", StatusCode::OK).await;
    assert_eq!(
        coverage,
        json!({
            "spx_first_ts": ts("2024-01-05T09:30:00-05:00"),
            "spx_last_ts": ts("2024-11-29T12:59:00-05:00"),
            "base_step_ms": MIN,
            "vix_loaded": true, "treasury_loaded": true, "dividends_loaded": true,
            "source_url": "https://github.com/jussirantala/spx-option-synth"
        })
    );
    let coverage = request_json(
        app_with("no-vix", Config::default()),
        "/v1/data",
        StatusCode::OK,
    )
    .await;
    for key in ["vix_loaded", "treasury_loaded", "dividends_loaded"] {
        assert_eq!(coverage[key], false);
    }
}

#[tokio::test]
async fn source_link_defaults_and_follows_config() {
    let default = request_json(app(), "/v1/data", StatusCode::OK).await;
    assert_eq!(
        default["source_url"],
        "https://github.com/jussirantala/spx-option-synth"
    );
    let mut config = Config::default();
    config.api.source_url = "https://example.com/my-fork".to_owned();
    let app = app_with("", config);
    let data = request_json(app.clone(), "/v1/data", StatusCode::OK).await;
    assert_eq!(data["source_url"], "https://example.com/my-fork");
    let spec = request_json(app, "/openapi.json", StatusCode::OK).await;
    assert!(
        spec["info"]["description"]
            .as_str()
            .unwrap()
            .contains("https://example.com/my-fork")
    );
}

#[tokio::test]
async fn health_and_unknown_route_use_json() {
    assert_eq!(
        request_json(app(), "/healthz", StatusCode::OK).await,
        json!({"status":"ok"})
    );
    let body = request_json(app(), "/unknown", StatusCode::NOT_FOUND).await;
    assert_eq!(body["error"]["code"], "not_found");
}

#[tokio::test]
async fn openapi_and_swagger_ui_are_served() {
    let spec = request_json(app(), "/openapi.json", StatusCode::OK).await;
    for path in ["/v1/candles", "/v1/data", "/healthz"] {
        assert!(spec["paths"][path]["get"].is_object());
    }
    let candle = &spec["paths"]["/v1/candles"]["get"];
    assert!(candle["responses"]["200"]["content"]["text/csv"].is_object());
    assert_eq!(candle["parameters"].as_array().unwrap().len(), 15);
    assert!(
        spec["info"]["description"]
            .as_str()
            .unwrap()
            .contains("https://github.com/jussirantala/spx-option-synth")
    );
    let (redirect, _, _) = get(app(), "/docs").await;
    assert!(redirect.is_redirection());
    let (status, mime, body) = get(app(), "/docs/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(mime.starts_with("text/html"));
    assert!(body.contains("Swagger UI"));
}

proptest! {
    #[test]
    fn ohlc_invariant_for_varied_requests(
        strike in 850_i64..1050, put in any::<bool>(), round in any::<bool>(),
        start_min in 0_i64..370, span_min in 1_i64..21, width in 1_i64..80,
    ) {
        let start = (open() + start_min * MIN).to_string();
        let end = (open() + (start_min + span_min) * MIN).to_string();
        let interval = format!("{width}m");
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let rows = rt.block_on(candles(&[
            ("strike", &(strike * 5).to_string()), ("right", if put { "put" } else { "call" }),
            ("tick_round", if round { "true" } else { "false" }), ("interval", &interval),
            ("start", &start), ("end", &end),
        ]));
        prop_assert!(!rows.is_empty());
        prop_assert!(rows.iter().all(ohlc_valid));
    }

    #[test]
    fn one_to_five_minute_aggregation_for_varied_spans(
        strike in 850_i64..1050, put in any::<bool>(), start_min in 0_i64..370, span_min in 1_i64..21,
    ) {
        let strike = (strike * 5).to_string();
        let start = (open() + start_min * MIN).to_string();
        let end = (open() + (start_min + span_min) * MIN).to_string();
        let common = [
            ("strike", strike.as_str()), ("right", if put { "put" } else { "call" }),
            ("start", &start), ("end", &end), ("tick_round", "false"),
        ];
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let fine = rt.block_on(candles(&common));
        let coarse = rt.block_on(candles(&[common.as_slice(), &[("interval", "5m")]].concat()));
        prop_assert!(!fine.is_empty());
        prop_assert!(!coarse.is_empty());
        assert_aggregation(&fine, &coarse, 5);
    }
}

#[tokio::test]
async fn base_bar_prices_four_points_at_open_midpoint_and_close() {
    use spx_option_synth::{
        expiry::time_to_maturity,
        pricing::bsm_price,
        types::{PricingInputs, Right},
    };
    let end = (open() + MIN).to_string();
    let rows = candles(&[
        ("end", &end),
        ("right", "put"),
        ("vol_method", "fixed"),
        ("iv", "0.19"),
        ("rate", "0.03"),
        ("div_yield", "0.02"),
        ("skew", "false"),
        ("tick_round", "false"),
    ])
    .await;
    let config = Config::default();
    let data = MarketData::load(Path::new("tests/fixtures"), &config.data).unwrap();
    let bar = &data.spx_bars_in(open(), open() + MIN)[0];
    let expiry = ts("2024-03-15T16:00:00-04:00");
    let price = |spot, at| {
        bsm_price(&PricingInputs {
            spot,
            strike: 4725.0,
            rate: 0.03,
            dividend: 0.02,
            right: Right::Put,
            volatility: 0.19,
            ttm_years: time_to_maturity(at, expiry, config.model.min_ttm_years),
        })
    };
    let o = price(bar.open, open());
    let c = price(bar.close, open() + MIN);
    let hi = price(bar.high, open() + MIN / 2);
    let lo = price(bar.low, open() + MIN / 2);
    let actual = rows[0];
    for (got, expected) in [
        (actual.o, o),
        (actual.c, c),
        (actual.h, o.max(c).max(hi).max(lo)),
        (actual.l, o.min(c).min(hi).min(lo)),
    ] {
        assert!((got - expected).abs() <= 1e-12);
    }
}

#[tokio::test]
async fn daily_interval_uses_the_session_without_divisibility_check() {
    let mut config = Config::default();
    config.data.base_step = Some(7 * MIN);
    let body = request_json(
        app_with_bars(config, &[open(), open() + 7 * MIN], &[(open(), 21)]),
        &query(&[("interval", "1d")]),
        StatusCode::OK,
    )
    .await;
    assert_eq!(body["candles"].as_array().unwrap().len(), 1);
    assert_eq!(body["candles"][0]["t"], open());
}

#[tokio::test]
async fn work_limits_precede_pricing() {
    // No VIX matches this span at zero staleness: pricing would return 422.
    let mut config = Config::default();
    config.data.vix_max_staleness = 0;
    config.api.max_base_bars = 2;
    let start = (open() + MIN).to_string();
    let body = request_json(
        app_with("daily", config.clone()),
        &query(&[("start", &start), ("interval", "1d")]),
        StatusCode::BAD_REQUEST,
    )
    .await;
    assert_eq!(body["error"]["code"], "too_much_work");
    assert_eq!(
        body["error"]["message"],
        "request selects 4 base bars, exceeding the configured limit of 2"
    );
    config.api.max_base_bars = 4;
    config.api.max_candles = 1;
    expect_error(
        app_with("daily", config),
        &[("start", &start)],
        StatusCode::BAD_REQUEST,
        "too_many_candles",
    )
    .await;
}

#[tokio::test]
async fn candle_schema_matches_both_greeks_modes() {
    let spec = request_json(app(), "/openapi.json", StatusCode::OK).await;
    let candle = &spec["components"]["schemas"]["Candle"];
    let required = candle["required"].as_array().unwrap();
    let props = candle["properties"].as_object().unwrap();
    assert!(candle.get("allOf").is_none() && candle.get("oneOf").is_none());
    assert_eq!(required.len(), 5);
    for key in ["t", "o", "h", "l", "c"] {
        assert!(required.contains(&Value::from(key)) && props.contains_key(key));
    }
    for key in ["delta", "gamma", "theta", "vega", "iv"] {
        assert_eq!(props[key]["type"], "number");
        assert!(!required.contains(&Value::from(key)));
    }
    for (enabled, count) in [("false", 5), ("true", 10)] {
        let response = candle_json(&[("greeks", enabled)]).await;
        for row in response["candles"].as_array().unwrap() {
            let row = row.as_object().unwrap();
            assert_eq!(row.len(), count);
            assert!(
                row.iter()
                    .all(|(key, value)| props.contains_key(key) && value.is_number())
            );
            assert!(
                required
                    .iter()
                    .all(|key| row.contains_key(key.as_str().unwrap()))
            );
        }
    }
}

#[tokio::test]
async fn numerical_override_bounds() {
    for (key, accepted, rejected) in [
        (
            "iv",
            &["0.0000001", "5"][..],
            &["0", "5.000001", "inf", "NaN"][..],
        ),
        (
            "rate",
            &["-0.1", "0.5"],
            &["-0.100001", "0.500001", "inf", "NaN"],
        ),
        (
            "div_yield",
            &["0", "0.2"],
            &["-0.000001", "0.200001", "inf", "NaN"],
        ),
        ("strike", &["100000"], &["100000.01"]),
    ] {
        for val in accepted {
            request_json(
                app(),
                &query(&[(key, val), ("greeks", "true")]),
                StatusCode::OK,
            )
            .await;
        }
        for val in rejected {
            let response =
                request_json(app(), &query(&[(key, val)]), StatusCode::BAD_REQUEST).await;
            assert_eq!(response["error"]["code"], "invalid_parameter");
            assert_eq!(
                response["error"]["message"],
                format!("invalid query parameter: {key}")
            );
        }
    }
}

#[tokio::test]
async fn expiration_beyond_maturity_horizon_returns_json_400() {
    expect_error(
        app(),
        &[
            ("expiration", "9999-12-31"),
            ("right", "put"),
            ("vol_method", "fixed"),
            ("iv", "0.25"),
            ("rate", "-0.1"),
        ],
        StatusCode::BAD_REQUEST,
        "invalid_expiration",
    )
    .await;
}

#[tokio::test]
async fn strike_step_is_checked_in_integer_cents() {
    let mut config = Config::default();
    config.api.strike_step = 0.03;
    let app = app_with("", config);
    request_json(
        app.clone(),
        &query(&[("strike", "99999.99")]),
        StatusCode::OK,
    )
    .await;
    for strike in ["99999.98", "99999.989999999", "99999.990000001"] {
        expect_error(
            app.clone(),
            &[("strike", strike)],
            StatusCode::BAD_REQUEST,
            "invalid_strike",
        )
        .await;
    }
}

#[tokio::test]
async fn non_finite_pricing_returns_json_internal_error_even_for_csv() {
    let mut config = Config::default();
    config.data.max_lookback_days = 0;
    config.data.default_dividend_yield = -f64::MAX;
    expect_error(
        app_with("daily", config),
        &[
            ("expiration", "2025-03-15"),
            ("format", "csv"),
            ("vol_method", "fixed"),
            ("iv", "0.2"),
        ],
        StatusCode::INTERNAL_SERVER_ERROR,
        "internal_error",
    )
    .await;
}

#[tokio::test]
async fn missing_or_duplicate_query_parameters_return_json_400() {
    let full = query(&[]);
    for field in ["strike", "expiration", "right", "start", "end", "interval"] {
        let params = full
            .split_once('?')
            .unwrap()
            .1
            .split('&')
            .filter(|pair| pair.split_once('=').unwrap().0 != field)
            .collect::<Vec<_>>()
            .join("&");
        assert!(
            request_json(
                app(),
                &format!("/v1/candles?{params}"),
                StatusCode::BAD_REQUEST
            )
            .await["error"]["code"]
                .is_string()
        );
    }
    for extra in ["strike=4725", "strike=5000", "greeks=true&greeks=false"] {
        let body = request_json(app(), &format!("{full}&{extra}"), StatusCode::BAD_REQUEST).await;
        assert_eq!(body["error"]["code"], "invalid_parameter");
        assert_eq!(body["error"]["message"], "invalid query parameter: query");
    }
    for extra in ["foo=%ZZ", "foo"] {
        request_json(app(), &format!("{full}&{extra}"), StatusCode::OK).await;
    }
}

#[tokio::test]
async fn hourly_and_daily_aggregation_on_sparse_half_day() {
    let session = ts("2024-11-29T09:30:00-05:00");
    let start = session.to_string();
    let end = (session + 390 * MIN).to_string();
    let span = [
        ("start", start.as_str()),
        ("end", end.as_str()),
        ("expiration", "2024-11-29"),
        ("tick_round", "false"),
    ];
    let fine = candles(&span).await;
    assert_eq!(
        fine.iter().map(|c| c.t).collect::<Vec<_>>(),
        (0..=10)
            .chain([209])
            .map(|m| session + m * MIN)
            .collect::<Vec<_>>()
    );
    let hours = candles(&[span.as_slice(), &[("interval", "1h")]].concat()).await;
    assert_eq!(
        hours.iter().map(|c| c.t).collect::<Vec<_>>(),
        [session, session + 180 * MIN]
    );
    assert_aggregation(&fine, &hours, 60);
    for interval in ["1d", "7h"] {
        let daily = candles(&[span.as_slice(), &[("interval", interval)]].concat()).await;
        assert_eq!(daily.len(), 1);
        assert_eq!(daily[0].t, session);
        assert_aggregation(&fine, &daily, 390);
    }
}

#[tokio::test]
async fn millisecond_span_edges_select_whole_base_bars_by_start() {
    let start = (open() + 1).to_string();
    let end = (open() + 2 * MIN + 1).to_string();
    let selected = candles(&[("start", &start), ("end", &end), ("tick_round", "false")]).await;
    assert_eq!(
        selected.iter().map(|c| c.t).collect::<Vec<_>>(),
        [open() + MIN, open() + 2 * MIN]
    );
    let bucket = candles(&[
        ("start", &start),
        ("end", &end),
        ("tick_round", "false"),
        ("interval", "5m"),
    ])
    .await;
    assert_eq!(bucket.len(), 1);
    assert_eq!(bucket[0].t, open());
    assert_aggregation(&selected, &bucket, 5);
}

#[tokio::test]
async fn daily_vix_exact_latest_inclusive_and_stale_via_candles() {
    let s = open();
    let day = 24 * 60 * MIN;
    let app = app_with_bars(
        Config::default(),
        &[s, s + MIN, s + day, s + day + MIN],
        &[(s - day, 19), (s, 23)],
    );
    for t in [s, s + MIN, s + day, s + day + MIN] {
        let start = t.to_string();
        let end = (t + MIN).to_string();
        let stale = t > s + day;
        let body = request_json(
            app.clone(),
            &query(&[
                ("start", &start),
                ("end", &end),
                ("vol_method", "vix-raw"),
                ("greeks", "true"),
                ("skew", "false"),
            ]),
            if stale {
                StatusCode::UNPROCESSABLE_ENTITY
            } else {
                StatusCode::OK
            },
        )
        .await;
        if stale {
            assert_eq!(body["error"]["code"], "missing_vix");
            assert!(body["error"]["message"].as_str().unwrap().contains(&start));
        } else {
            assert_eq!(body["candles"][0]["t"], t);
            assert_eq!(body["candles"][0]["iv"], 0.23);
        }
    }
}

#[tokio::test]
async fn am_expiry_excludes_bars_at_settlement_and_later_that_session() {
    let s = ts("2024-03-15T09:30:00-04:00");
    let app = app_with_bars(Config::default(), &[s, s + MIN], &[]);
    let start = s.to_string();
    let end = (s + 2 * MIN).to_string();
    for (settlement, count) in [("am", 0), ("pm", 2)] {
        let body = request_json(
            app.clone(),
            &query(&[
                ("start", &start),
                ("end", &end),
                ("settlement", settlement),
                ("vol_method", "fixed"),
                ("iv", "0.25"),
            ]),
            StatusCode::OK,
        )
        .await;
        assert_eq!(body["candles"].as_array().unwrap().len(), count);
        if settlement == "am" {
            assert_eq!(body["meta"]["expiry_ms"], s);
        }
    }
}
