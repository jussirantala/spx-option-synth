use crate::{data::DataConfig, types::ModelConfig};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub model: ModelConfig,
    pub data: DataConfig,
    pub api: ApiConfig,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ApiConfig {
    pub max_candles: usize,
    pub max_base_bars: usize,
    pub strike_step: f64,
    pub source_url: String,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            max_candles: 100_000,
            max_base_bars: 200_000,
            strike_step: 5.0,
            source_url: "https://github.com/jussirantala/spx-option-synth".to_owned(),
        }
    }
}

// Convert only cent-aligned values within the exact integer range of f64.
pub(crate) fn positive_cents(value: f64) -> Option<u64> {
    let cents = (value * 100.0).round();
    (cents >= 1.0 && cents <= (1_u64 << 53) as f64 && cents / 100.0 == value)
        .then_some(cents as u64)
}

#[derive(Debug, thiserror::Error)]
#[error("invalid TOML key {0}: {1}")]
pub struct ConfigError(&'static str, &'static str);

impl Config {
    pub fn validate(&self) -> Result<(), ConfigError> {
        let model = &self.model;
        for (key, value) in [
            ("model.min_ttm_years", model.min_ttm_years),
            ("model.blend_threshold_days", model.blend_threshold_days),
            ("model.min_volatility", model.min_volatility),
        ] {
            if !value.is_finite() || value <= 0.0 {
                return Err(ConfigError(key, "must be positive and finite"));
            }
        }
        let edges = model.bucket_edges;
        if edges.iter().any(|e| !e.is_finite() || *e <= 0.0)
            || edges.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(ConfigError(
                "model.bucket_edges",
                "must be finite, positive and strictly increasing",
            ));
        }
        for (key, betas) in [
            ("model.put_betas", model.put_betas),
            ("model.call_betas", model.call_betas),
        ] {
            if betas.iter().any(|b| !b.is_finite() || *b < 0.0) {
                return Err(ConfigError(key, "must be finite and nonnegative"));
            }
        }
        for (key, value) in [
            ("data.default_rate", self.data.default_rate),
            (
                "data.default_dividend_yield",
                self.data.default_dividend_yield,
            ),
        ] {
            if !value.is_finite() {
                return Err(ConfigError(key, "must be finite"));
            }
        }
        if self.data.base_step.is_some_and(|step| step <= 0) {
            return Err(ConfigError("data.base_step", "must be positive"));
        }
        if self.data.vix_max_staleness < 0 {
            return Err(ConfigError("data.vix_max_staleness", "must be nonnegative"));
        }
        if positive_cents(self.api.strike_step).is_none() {
            return Err(ConfigError(
                "api.strike_step",
                "must be a positive increment representable in integer cents",
            ));
        }
        let url = &self.api.source_url;
        // The URL parser normalizes extra slashes for HTTP(S); require an explicit scheme.
        let has_explicit_scheme = url
            .get(..7)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("http://"))
            || url
                .get(..8)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://"));
        // Require an explicit authority.
        let has_authority = url
            .split_once("://")
            .is_some_and(|(_, rest)| !rest.is_empty() && !rest.starts_with(['/', '?', '#']));
        let is_http_url = url::Url::parse(url)
            .is_ok_and(|parsed| matches!(parsed.scheme(), "http" | "https") && parsed.has_host());
        if !has_explicit_scheme
            || !has_authority
            || !is_http_url
            || url
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
        {
            return Err(ConfigError(
                "api.source_url",
                "must be an absolute HTTP(S) URL with a host",
            ));
        }
        for (key, value) in [
            ("api.max_candles", self.api.max_candles),
            ("api.max_base_bars", self.api.max_base_bars),
        ] {
            if value == 0 {
                return Err(ConfigError(key, "must be positive"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_toml_values_name_the_key() {
        for (section, key, value) in [
            ("model", "min_ttm_years", "0.0"),
            ("model", "min_ttm_years", "inf"),
            ("model", "blend_threshold_days", "-1.0"),
            ("model", "blend_threshold_days", "nan"),
            ("model", "min_volatility", "0.0"),
            ("model", "min_volatility", "inf"),
            ("model", "bucket_edges", "[0.0, 7.0, 30.0, 90.0]"),
            ("model", "bucket_edges", "[1.0, 1.0, 30.0, 90.0]"),
            ("model", "bucket_edges", "[1.0, 7.0, 30.0, inf]"),
            ("model", "put_betas", "[0.0, 0.0, -0.1, 0.0, 0.0]"),
            ("model", "call_betas", "[0.0, 0.0, nan, 0.0, 0.0]"),
            ("api", "strike_step", "-1.0"),
            ("api", "strike_step", "nan"),
            ("api", "strike_step", "0.001"),
            ("api", "max_candles", "0"),
            ("api", "source_url", "\"\""),
            ("api", "source_url", "\"https://\""),
            ("api", "source_url", "\"https:///\""),
            ("api", "source_url", "\"https:///example.com\""),
            ("api", "source_url", "\"https://:443\""),
            ("api", "source_url", "\"ftp://example.com/src\""),
            (
                "api",
                "source_url",
                "\"https:example.com/source?next=https://other.example\"",
            ),
            ("api", "source_url", "\"https://example.com/a b\""),
            ("api", "max_base_bars", "0"),
            ("data", "base_step", "0"),
            ("data", "vix_max_staleness", "-1"),
            ("data", "default_rate", "inf"),
            ("data", "default_dividend_yield", "nan"),
        ] {
            let config: Config = toml::from_str(&format!(
                "[{section}]
{key} = {value}"
            ))
            .unwrap();
            let error = config.validate().unwrap_err().to_string();
            assert!(error.contains(&format!("{section}.{key}")), "{error}");
        }
        Config::default().validate().unwrap();
    }

    #[test]
    fn unknown_toml_sections_and_keys_are_rejected() {
        for (input, unknown) in [
            ("[ap1]", "ap1"),
            (
                "[api]
source_ur1 = 'https://example.com'",
                "source_ur1",
            ),
            (
                "[data]
base_st3p = 60000",
                "base_st3p",
            ),
            (
                "[model]
tick_r0und = false",
                "tick_r0und",
            ),
        ] {
            let error = toml::from_str::<Config>(input).unwrap_err().to_string();
            assert!(
                error.contains(&format!("unknown field `{unknown}`")),
                "{error}"
            );
        }
    }

    #[test]
    fn source_url_accepts_absolute_http_and_https() {
        for url in [
            "http://[::1]:8080",
            "HTTPS://example.com/source?ref=main#code",
        ] {
            let config: Config = toml::from_str(&format!(
                "[api]
source_url = '{url}'"
            ))
            .unwrap();
            config.validate().unwrap();
        }
    }

    #[test]
    fn config_example_documents_defaults() {
        let example: Config = toml::from_str(include_str!("../config.example.toml")).unwrap();
        assert_eq!(example, Config::default());
        assert_eq!(toml::from_str::<Config>("").unwrap(), example);
    }

    #[test]
    fn partial_config_preserves_other_defaults() {
        let parsed: Config = toml::from_str("[model]\ntick_round = false").unwrap();
        let mut expected = Config::default();
        expected.model.tick_round = false;
        assert_eq!(parsed, expected);
    }
}
