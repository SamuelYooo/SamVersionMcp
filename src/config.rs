use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::vision::VisionConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_server_name")]
    pub server_name: String,
    #[serde(default = "default_server_version")]
    pub server_version: String,
    #[serde(default = "default_upload_dir")]
    pub image_upload_dir: PathBuf,
    #[serde(default = "default_max_image_bytes")]
    pub max_image_bytes: u64,
    #[serde(default)]
    pub vision: VisionConfig,
}

fn default_server_name() -> String {
    "sam-version-mcp".to_string()
}

fn default_server_version() -> String {
    "0.0.1".to_string()
}

fn default_upload_dir() -> PathBuf {
    PathBuf::from("uploads")
}

fn default_max_image_bytes() -> u64 {
    20 * 1024 * 1024
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server_name: default_server_name(),
            server_version: default_server_version(),
            image_upload_dir: default_upload_dir(),
            max_image_bytes: default_max_image_bytes(),
            vision: VisionConfig::default(),
        }
    }
}

impl AppConfig {
    pub fn load(path: Option<&str>) -> Result<Self> {
        let config_path = match path {
            Some(p) => PathBuf::from(p),
            None => default_config_path()?,
        };

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path).with_context(|| {
                format!("Failed to read config file: {}", config_path.display())
            })?;
            let mut config: Self = serde_json::from_str(&content).with_context(|| {
                format!("Failed to parse config file: {}", config_path.display())
            })?;

            config.apply_env_overrides();
            return Ok(config);
        }

        let mut default = Self::default();
        default.apply_env_overrides();
        Ok(default)
    }

    fn apply_env_overrides(&mut self) {
        if let Ok(url) = std::env::var("VISION_API_URL") {
            self.vision.api_url = url;
        }
        if let Ok(key) = std::env::var("VISION_API_KEY") {
            self.vision.api_key = Some(key);
        }
        if let Ok(id) = std::env::var("VISION_MODEL_ID") {
            self.vision.model_id = id;
        }
        if let Ok(fmt) = std::env::var("VISION_API_FORMAT") {
            match fmt.as_str() {
                "openai" => self.vision.api_format = crate::vision::ApiFormat::OpenAI,
                "json_body" | "json" => self.vision.api_format = crate::vision::ApiFormat::JsonBody,
                _ => tracing::warn!("Unknown VISION_API_FORMAT: {}", fmt),
            }
        }
        if let Ok(prompt) = std::env::var("VISION_DEFAULT_PROMPT") {
            self.vision.default_prompt = prompt;
        }
    }
}

fn default_config_path() -> Result<PathBuf> {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    Ok(base.join("sam-version-mcp").join("config.json"))
}
