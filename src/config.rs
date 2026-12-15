use crate::{data::DataConfig, types::ModelConfig};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    pub model: ModelConfig,
    pub data: DataConfig,
    pub api: ApiConfig,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct ApiConfig {
    pub max_candles: usize,
    pub strike_step: f64,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            max_candles: 100_000,
            strike_step: 5.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
