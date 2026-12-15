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
#[serde(default)]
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
