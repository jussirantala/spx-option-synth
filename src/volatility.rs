use crate::types::{ModelConfig, Right, VolMethod};

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum VolatilityError {
    #[error("fixed volatility or missing VIX requires iv")]
    MissingIv,
}
/// Missing VIX falls back to request IV, independently of the configured method.
pub fn base_volatility(
    vix: Option<f64>,
    iv: Option<f64>,
    ttm_years: f64,
    config: &ModelConfig,
) -> Result<f64, VolatilityError> {
    if config.vol_method == VolMethod::Fixed || vix.is_none() {
        return iv.ok_or(VolatilityError::MissingIv);
    }
    let v = vix.unwrap() / 100.0;
    let ratio = ttm_years * 365.25 / config.blend_threshold_days;
    Ok(match config.vol_method {
        VolMethod::VixRaw => v,
        VolMethod::VixDteInterpolation => v * ratio.sqrt(),
        VolMethod::VixDteBlend => {
            let w = ratio.min(1.0);
            v * (1.0 - w) + v * ratio.sqrt() * w
        }
        VolMethod::Fixed => unreachable!(),
    })
}
pub fn skew_factor(
    right: Right,
    spot: f64,
    strike: f64,
    days: f64,
    enabled: bool,
    config: &ModelConfig,
) -> f64 {
    if !enabled || !config.skew_enabled {
        return 1.0;
    }
    let bucket = config
        .bucket_edges
        .iter()
        .position(|edge| days <= *edge)
        .unwrap_or(4);
    let m = strike / spot;
    match right {
        Right::Put if m < 1.0 => 1.0 + config.put_betas[bucket] * (1.0 - m),
        Right::Call if m > 1.0 => 1.0 - config.call_betas[bucket] * (m - 1.0),
        _ => 1.0,
    }
}
pub fn adjusted_volatility(base: f64, factor: f64, config: &ModelConfig) -> f64 {
    (base * factor).max(config.min_volatility)
}
