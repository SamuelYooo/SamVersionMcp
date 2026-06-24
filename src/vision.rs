use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiFormat {
    OpenAI,
    JsonBody,
}

impl Default for ApiFormat {
    fn default() -> Self {
        Self::OpenAI
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisionConfig {
    pub api_url: String,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default = "default_model_id")]
    pub model_id: String,
    #[serde(default)]
    pub api_format: ApiFormat,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
    #[serde(default = "default_prompt")]
    pub default_prompt: String,
}

fn default_model_id() -> String {
    "gpt-4o".to_string()
}

fn default_timeout() -> u64 {
    120
}

fn default_prompt() -> String {
    "请描述这张图片的内容".to_string()
}

impl Default for VisionConfig {
    fn default() -> Self {
        Self {
            api_url: "https://api.example.com/v1/chat/completions".to_string(),
            api_key: None,
            model_id: default_model_id(),
            api_format: ApiFormat::default(),
            timeout_seconds: default_timeout(),
            default_prompt: default_prompt(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct VisionClient {
    config: VisionConfig,
    http: Client,
}

impl VisionClient {
    pub fn new(config: VisionConfig) -> Result<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            .build()
            .context("Failed to create HTTP client")?;
        Ok(Self { config, http })
    }

    pub fn config(&self) -> &VisionConfig {
        &self.config
    }

    pub async fn recognize(
        &self,
        image_base64: &str,
        mime_type: &str,
        prompt: &str,
        api_url: Option<&str>,
        api_key: Option<&str>,
    ) -> Result<String> {
        let url = api_url.unwrap_or(&self.config.api_url);
        let key = api_key.or(self.config.api_key.as_deref());

        let result_text = match self.config.api_format {
            ApiFormat::OpenAI => {
                self.call_openai_format(url, key, image_base64, mime_type, prompt)
                    .await?
            }
            ApiFormat::JsonBody => {
                self.call_json_body_format(url, key, image_base64, mime_type, prompt)
                    .await?
            }
        };

        Ok(result_text)
    }

    async fn call_openai_format(
        &self,
        url: &str,
        api_key: Option<&str>,
        image_base64: &str,
        mime_type: &str,
        prompt: &str,
    ) -> Result<String> {
        let data_url = format!("data:{};base64,{}", mime_type, image_base64);

        let body = serde_json::json!({
            "model": self.config.model_id,
            "messages": [
                {
                    "role": "user",
                    "content": [
                        {
                            "type": "text",
                            "text": prompt
                        },
                        {
                            "type": "image_url",
                            "image_url": {
                                "url": data_url
                            }
                        }
                    ]
                }
            ],
            "max_tokens": 4096
        });

        let mut req = self.http.post(url).json(&body);

        if let Some(key) = api_key {
            req = req.bearer_auth(key);
        }

        let resp = req
            .send()
            .await
            .context("Failed to send request to vision model")?;

        let status = resp.status();
        if !status.is_success() {
            let err_body = resp.text().await.unwrap_or_default();
            anyhow::bail!("Vision API returned {}: {}", status, err_body);
        }

        let resp_json: serde_json::Value = resp
            .json()
            .await
            .context("Failed to parse vision API response")?;

        extract_openai_text(&resp_json)
    }

    async fn call_json_body_format(
        &self,
        url: &str,
        api_key: Option<&str>,
        image_base64: &str,
        mime_type: &str,
        prompt: &str,
    ) -> Result<String> {
        let body = serde_json::json!({
            "model_id": self.config.model_id,
            "image": image_base64,
            "mime_type": mime_type,
            "prompt": prompt
        });

        let mut req = self.http.post(url).json(&body);

        if let Some(key) = api_key {
            req = req.bearer_auth(key);
        }

        let resp = req
            .send()
            .await
            .context("Failed to send request to vision model")?;

        let status = resp.status();
        if !status.is_success() {
            let err_body = resp.text().await.unwrap_or_default();
            anyhow::bail!("Vision API returned {}: {}", status, err_body);
        }

        let resp_json: serde_json::Value = resp
            .json()
            .await
            .context("Failed to parse vision API response")?;

        if let Some(text) = resp_json.get("text").and_then(|v| v.as_str()) {
            return Ok(text.to_string());
        }

        if let Some(content) = resp_json.get("content").and_then(|v| v.as_str()) {
            return Ok(content.to_string());
        }

        if let Some(result) = resp_json.get("result").and_then(|v| v.as_str()) {
            return Ok(result.to_string());
        }

        Ok(serde_json::to_string_pretty(&resp_json)?)
    }
}

fn extract_openai_text(resp: &serde_json::Value) -> Result<String> {
    if let Some(choices) = resp.get("choices").and_then(|v| v.as_array()) {
        if let Some(first) = choices.first() {
            if let Some(message) = first.get("message") {
                if let Some(content) = message.get("content") {
                    if let Some(s) = content.as_str() {
                        return Ok(s.to_string());
                    }
                    if let Some(arr) = content.as_array() {
                        let texts: Vec<&str> = arr
                            .iter()
                            .filter_map(|part| {
                                if part.get("type").and_then(|t| t.as_str()) == Some("text") {
                                    part.get("text").and_then(|t| t.as_str())
                                } else {
                                    None
                                }
                            })
                            .collect();
                        if !texts.is_empty() {
                            return Ok(texts.join("\n"));
                        }
                    }
                }
            }
        }
    }

    Ok(serde_json::to_string_pretty(resp)?)
}
