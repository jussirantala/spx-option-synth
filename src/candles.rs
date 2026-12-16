use crate::{
    config::{ApiConfig, positive_cents},
    data::{Bar, MarketData, rth_session},
    expiry::{is_third_friday, settlement_instant, time_to_maturity},
    pricing::{bsm_price, greeks, round_to_tick},
    types::{
        ApiError, Candle, CandleMeta, CandleRequest, CandleResponse, ModelConfig, PricingInputs,
        Settlement, VolMethod,
    },
    volatility::{VolatilityError, adjusted_volatility, base_volatility, skew_factor},
};
use chrono::Datelike;

const SESSION_MS: i64 = 390 * 60_000;
const MAX_MATURITY_MS: i64 = 7305 * 43_200_000; // 3652.5 days (10 model years)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interval {
    Intraday(i64),
    Session,
}

impl Interval {
    pub fn parse(value: &str, base_step_ms: i64) -> Result<Self, ApiError> {
        if value == "1d" {
            // A daily bucket is bounded by the RTH session, not a calendar day.
            return Ok(Self::Session);
        }
        let (digits, scale) = if let Some(n) = value.strip_suffix('m') {
            (n, 60_000)
        } else if let Some(n) = value.strip_suffix('h') {
            (n, 3_600_000)
        } else {
            return Err(ApiError::InvalidInterval);
        };
        let ms = digits
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| digits.parse::<i64>().ok()?.checked_mul(scale))
            .flatten()
            .filter(|&ms| ms > 0 && base_step_ms > 0 && ms % base_step_ms == 0)
            .ok_or(ApiError::InvalidInterval)?;
        Ok(Self::Intraday(ms))
    }

    fn bucket_start(self, timestamp: i64) -> i64 {
        let session = rth_session(timestamp).expect("loaded SPX bars have RTH bounds");
        let width = match self {
            Self::Intraday(ms) => ms.min(SESSION_MS),
            Self::Session => SESSION_MS,
        };
        session.open_ms + (timestamp - session.open_ms) / width * width
    }
}

fn price_bar(
    data: &MarketData,
    bar: &Bar,
    req: &CandleRequest,
    model: &ModelConfig,
    expiry_ms: i64,
    bucket: i64,
) -> Result<Candle, ApiError> {
    let t0 = bar.timestamp;
    let step = data.base_step_ms();
    let ttm = |ts| time_to_maturity(ts, expiry_ms, model.min_ttm_years);
    let vix = (model.vol_method != VolMethod::Fixed)
        .then(|| data.vix_close_at(t0))
        .flatten();
    let open_ttm = ttm(t0);
    let base = base_volatility(vix, req.iv, open_ttm, model).map_err(|error| match error {
        VolatilityError::MissingIv => ApiError::MissingIv,
        VolatilityError::MissingVix => ApiError::MissingVix(t0),
    })?;
    let factor = skew_factor(req.right, bar.open, req.strike, open_ttm * 365.25, model);
    let inputs = PricingInputs {
        spot: bar.open,
        strike: req.strike,
        right: req.right,
        rate: req.rate.unwrap_or_else(|| data.rate_at(t0)),
        dividend: req.div_yield.unwrap_or_else(|| data.dividend_at(t0)),
        volatility: adjusted_volatility(base, factor, model),
        ttm_years: open_ttm,
    };
    let at = |spot, ts| PricingInputs {
        spot,
        ttm_years: ttm(ts),
        ..inputs
    };
    if !inputs.volatility.is_finite() {
        return Err(ApiError::Internal);
    }
    let close = at(bar.close, t0 + step);
    let o = bsm_price(&inputs);
    let c = bsm_price(&close);
    let hi = bsm_price(&at(bar.high, t0 + step / 2));
    let lo = bsm_price(&at(bar.low, t0 + step / 2));
    if ![o, c, hi, lo].into_iter().all(f64::is_finite) {
        return Err(ApiError::Internal);
    }
    let greeks = if req.greeks {
        let g = greeks(&close);
        if ![g.delta, g.gamma, g.theta, g.vega, g.volatility]
            .into_iter()
            .all(f64::is_finite)
        {
            return Err(ApiError::Internal);
        }
        Some(g)
    } else {
        None
    };
    Ok(Candle {
        t: bucket,
        o,
        h: o.max(c).max(hi).max(lo),
        l: o.min(c).min(hi).min(lo),
        c,
        delta: greeks.map(|g| g.delta),
        gamma: greeks.map(|g| g.gamma),
        theta: greeks.map(|g| g.theta),
        vega: greeks.map(|g| g.vega),
        iv: greeks.map(|g| g.volatility),
    })
}

pub fn build_candles(
    data: &MarketData,
    model: &ModelConfig,
    api: &ApiConfig,
    request: CandleRequest,
) -> Result<CandleResponse, ApiError> {
    if request.strike > 100_000.0 {
        return Err(ApiError::InvalidParameter("strike"));
    }
    let strike = positive_cents(request.strike).ok_or(ApiError::InvalidStrike)?;
    let step = positive_cents(api.strike_step).ok_or(ApiError::Internal)?;
    if strike % step != 0 {
        return Err(ApiError::InvalidStrike);
    }
    if !(0..=9999).contains(&request.expiration.year()) {
        return Err(ApiError::InvalidExpiration);
    }
    if request.settlement == Settlement::Am && !is_third_friday(request.expiration) {
        return Err(ApiError::InvalidSettlement);
    }
    if request.start >= request.end {
        return Err(ApiError::InvalidSpan);
    }
    if request.iv.is_some_and(|iv| !(iv > 0.0 && iv <= 5.0)) {
        return Err(ApiError::InvalidParameter("iv"));
    }
    for (name, value, range) in [
        ("rate", request.rate, -0.1..=0.5),
        ("div_yield", request.div_yield, 0.0..=0.2),
    ] {
        if value.is_some_and(|v| !range.contains(&v)) {
            return Err(ApiError::InvalidParameter(name));
        }
    }
    let base_step_ms = data.base_step_ms();
    let interval = Interval::parse(&request.interval, base_step_ms)?;
    let expiry_ms = settlement_instant(request.expiration, request.settlement).timestamp_millis();
    if expiry_ms.saturating_sub(request.start) > MAX_MATURITY_MS {
        return Err(ApiError::ExpirationTooFar);
    }
    let mut model = model.clone();
    model.vol_method = request.vol_method.unwrap_or(model.vol_method);
    model.skew_enabled = request.skew.unwrap_or(model.skew_enabled);
    model.tick_round = request.tick_round.unwrap_or(model.tick_round);
    if model.vol_method == VolMethod::Fixed && request.iv.is_none() {
        return Err(ApiError::MissingIv);
    }

    let bars = data.spx_bars_in(request.start, request.end.min(expiry_ms));
    if bars.len() > api.max_base_bars {
        return Err(ApiError::TooMuchWork {
            count: bars.len(),
            limit: api.max_base_bars,
        });
    }
    let mut bucket_count = 0;
    let mut previous = None;
    for bar in bars {
        let bucket = interval.bucket_start(bar.timestamp);
        if previous != Some(bucket) {
            bucket_count += 1;
            if bucket_count > api.max_candles {
                return Err(ApiError::TooManyCandles(api.max_candles));
            }
            previous = Some(bucket);
        }
    }
    let mut candles = Vec::<Candle>::with_capacity(bucket_count);
    for bar in bars {
        let t = interval.bucket_start(bar.timestamp);
        let priced = price_bar(data, bar, &request, &model, expiry_ms, t)?;
        if let Some(last) = candles.last_mut().filter(|last| last.t == t) {
            *last = Candle {
                o: last.o,
                h: last.h.max(priced.h),
                l: last.l.min(priced.l),
                ..priced
            };
        } else {
            candles.push(priced);
        }
    }
    if model.tick_round {
        for candle in &mut candles {
            for price in [&mut candle.o, &mut candle.h, &mut candle.l, &mut candle.c] {
                *price = round_to_tick(*price);
                if !price.is_finite() {
                    return Err(ApiError::Internal);
                }
            }
        }
    }
    Ok(CandleResponse {
        meta: CandleMeta {
            request,
            model,
            expiry_ms,
            base_step_ms,
        },
        candles,
    })
}
