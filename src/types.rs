use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Right {
    #[default]
    Call,
    Put,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Settlement {
    #[default]
    Pm,
    Am,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "kebab-case")]
pub enum VolMethod {
    VixRaw,
    VixDteInterpolation,
    #[default]
    VixDteBlend,
    Fixed,
}
/// Inputs must have positive spot, strike, volatility and time, and finite rates.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct PricingInputs {
    pub spot: f64,
    pub strike: f64,
    pub rate: f64,
    pub dividend: f64,
    pub volatility: f64,
    pub ttm_years: f64,
    pub right: Right,
}
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Greeks {
    pub delta: f64,
    pub gamma: f64,
    pub theta: f64,
    pub vega: f64,
    pub volatility: f64,
}
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ModelConfig {
    pub min_ttm_years: f64,
    pub blend_threshold_days: f64,
    pub vol_method: VolMethod,
    pub skew_enabled: bool,
    pub put_betas: [f64; 5],
    pub call_betas: [f64; 5],
    pub bucket_edges: [f64; 4],
    pub min_volatility: f64,
    pub tick_round: bool,
}
impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            min_ttm_years: 0.0001,
            blend_threshold_days: 30.0,
            vol_method: VolMethod::default(),
            skew_enabled: true,
            put_betas: [0.15, 0.3, 0.5, 0.7, 1.0],
            call_betas: [0.075, 0.15, 0.25, 0.35, 0.5],
            bucket_edges: [1.0, 7.0, 30.0, 90.0],
            min_volatility: 0.01,
            tick_round: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum CandleFormat {
    #[default]
    Json,
    Csv,
}

#[derive(Debug, Clone, Deserialize, Serialize, utoipa::IntoParams, utoipa::ToSchema)]
#[into_params(parameter_in = Query)]
pub struct CandleRequest {
    pub strike: f64,
    pub expiration: chrono::NaiveDate,
    pub right: Right,
    pub start: i64,
    pub end: i64,
    pub interval: String,
    #[serde(default)]
    #[param(required = false)]
    pub settlement: Settlement,
    pub vol_method: Option<VolMethod>,
    pub iv: Option<f64>,
    pub rate: Option<f64>,
    pub div_yield: Option<f64>,
    pub skew: Option<bool>,
    #[serde(default)]
    #[param(required = false)]
    pub greeks: bool,
    pub tick_round: Option<bool>,
    #[serde(default)]
    #[param(required = false)]
    pub format: CandleFormat,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, utoipa::ToSchema)]
pub struct Candle {
    pub t: i64,
    pub o: f64,
    pub h: f64,
    pub l: f64,
    pub c: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = f64)]
    pub delta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = f64)]
    pub gamma: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = f64)]
    pub theta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = f64)]
    pub vega: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = f64)]
    pub iv: Option<f64>,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct CandleMeta {
    pub request: CandleRequest,
    pub model: ModelConfig,
    pub expiry_ms: i64,
    pub base_step_ms: i64,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct CandleResponse {
    pub meta: CandleMeta,
    pub candles: Vec<Candle>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ApiError {
    #[error("strike must be a positive multiple of strike_step")]
    InvalidStrike,
    #[error("expiration must be a date in YYYY-MM-DD format")]
    InvalidExpiration,
    #[error("expiration settlement must be at most 3652.5 days after start")]
    ExpirationTooFar,
    #[error("right must be call or put")]
    InvalidRight,
    #[error("settlement must be pm, or am on the third Friday of the month")]
    InvalidSettlement,
    #[error("start and end must be UTC milliseconds with start < end")]
    InvalidSpan,
    #[error("interval must be Nm, Nh or 1d and a multiple of the base step")]
    InvalidInterval,
    #[error("request exceeds the configured maximum of {0} candles")]
    TooManyCandles(usize),
    #[error("request selects {count} base bars, exceeding the configured limit of {limit}")]
    TooMuchWork { count: usize, limit: usize },
    #[error("invalid query parameter: {0}")]
    InvalidParameter(&'static str),
    #[error("fixed volatility requires iv")]
    MissingIv,
    #[error("no usable VIX bar at {0} (UTC ms); use vol_method=fixed with iv")]
    MissingVix(i64),
    #[error("route not found")]
    NotFound,
    #[error("internal server error")]
    Internal,
}

impl ApiError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidStrike => "invalid_strike",
            Self::InvalidExpiration | Self::ExpirationTooFar => "invalid_expiration",
            Self::InvalidRight => "invalid_right",
            Self::InvalidSettlement => "invalid_settlement",
            Self::InvalidSpan => "invalid_span",
            Self::InvalidInterval => "invalid_interval",
            Self::TooManyCandles(_) => "too_many_candles",
            Self::TooMuchWork { .. } => "too_much_work",
            Self::InvalidParameter(_) => "invalid_parameter",
            Self::MissingIv => "missing_iv",
            Self::MissingVix(_) => "missing_vix",
            Self::NotFound => "not_found",
            Self::Internal => "internal_error",
        }
    }

    pub fn status(&self) -> u16 {
        match self {
            Self::MissingIv | Self::MissingVix(_) => 422,
            Self::NotFound => 404,
            Self::Internal => 500,
            _ => 400,
        }
    }
}
