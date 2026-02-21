use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Model configuration
    #[serde(default)]
    pub model: ModelConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            model: ModelConfig::default(),
        }
    }
}

/// Model provider configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    /// API key for the model provider
    pub api_key: String,
    /// Model name
    pub model: String,
    /// Base URL for API (optional, for custom endpoints)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            model: "kimi-k2-5".to_string(),
            base_url: Some("https://api.moonshot.cn/v1".to_string()),
        }
    }
}

impl Config {
    /// Load configuration from environment variables and config file
    /// Priority: environment variables > config file > defaults
    pub fn load() -> Result<Self> {
        // Start with default config
        let mut config = Config::default();

        // Load from config file if exists (lower priority than env vars)
        if let Some(config_path) = Self::config_path() {
            if config_path.exists() {
                let content = std::fs::read_to_string(&config_path)?;
                config = toml::from_str(&content)?;
            }
        }

        // Override with environment variables (highest priority)
        if let Ok(api_key) = std::env::var("RUNIC_API_KEY") {
            if !api_key.is_empty() {
                config.model.api_key = api_key;
            }
        }

        if let Ok(model) = std::env::var("RUNIC_MODEL") {
            if !model.is_empty() {
                config.model.model = model;
            }
        }

        if let Ok(base_url) = std::env::var("RUNIC_BASE_URL") {
            if !base_url.is_empty() {
                config.model.base_url = Some(base_url);
            }
        }

        Ok(config)
    }

    /// Get the config file path
    pub fn config_path() -> Option<PathBuf> {
        dirs::home_dir().map(|home| home.join(".runic").join("config.toml"))
    }
}
