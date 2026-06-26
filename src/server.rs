use std::sync::Arc;

use rmcp::{
    handler::server::wrapper::Parameters, model::*, schemars, tool, tool_handler, tool_router,
    ErrorData as McpError, ServerHandler,
};
use serde_json::json;

use crate::vision::VisionClient;

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct RecognizeParams {
    #[schemars(description = "Local image file path")]
    pub image_path: String,
    #[schemars(description = "Recognition prompt, defaults to '请描述这张图片的内容'")]
    pub prompt: Option<String>,
    #[schemars(description = "Override the default vision API URL")]
    pub api_url: Option<String>,
    #[schemars(description = "Override the default API key")]
    pub api_key: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct RecognizeBase64Params {
    #[schemars(description = "Base64-encoded image data")]
    pub image_base64: String,
    #[schemars(description = "MIME type, e.g. image/png, image/jpeg")]
    pub mime_type: Option<String>,
    #[schemars(description = "Recognition prompt")]
    pub prompt: Option<String>,
    #[schemars(description = "Override the default vision API URL")]
    pub api_url: Option<String>,
    #[schemars(description = "Override the default API key")]
    pub api_key: Option<String>,
}

#[derive(Clone)]
pub struct SamVersionMcpServer {
    vision: Arc<VisionClient>,
    tool_router: rmcp::handler::server::tool::ToolRouter<Self>,
}

#[tool_router]
impl SamVersionMcpServer {
    pub fn new(vision: VisionClient) -> Self {
        Self {
            vision: Arc::new(vision),
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Recognize an image from a local file path using a vision model. Returns the recognition result as text."
    )]
    async fn vision_recognize(
        &self,
        Parameters(params): Parameters<RecognizeParams>,
    ) -> Result<CallToolResult, McpError> {
        let img = crate::image::load_image_from_path(&params.image_path)
            .map_err(|e| McpError::invalid_params(e.to_string(), None))?;

        let prompt = params
            .prompt
            .unwrap_or_else(|| self.vision.config().default_prompt.clone());

        let result = self
            .vision
            .recognize(
                &img.base64,
                &img.mime_type,
                &prompt,
                params.api_url.as_deref(),
                params.api_key.as_deref(),
            )
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result)]))
    }

    #[tool(
        description = "Recognize an image from base64-encoded data using a vision model. Returns the recognition result as text."
    )]
    async fn vision_recognize_base64(
        &self,
        Parameters(params): Parameters<RecognizeBase64Params>,
    ) -> Result<CallToolResult, McpError> {
        let img =
            crate::image::decode_base64_image(&params.image_base64, params.mime_type.as_deref())
                .map_err(|e| McpError::invalid_params(e.to_string(), None))?;

        let prompt = params
            .prompt
            .unwrap_or_else(|| self.vision.config().default_prompt.clone());

        let result = self
            .vision
            .recognize(
                &img.base64,
                &img.mime_type,
                &prompt,
                params.api_url.as_deref(),
                params.api_key.as_deref(),
            )
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result)]))
    }

    #[tool(
        description = "List the current vision model configuration (API URL, model ID, API format, etc.)"
    )]
    fn vision_config(&self) -> Result<CallToolResult, McpError> {
        let cfg = self.vision.config();
        let info = json!({
            "api_url": cfg.api_url,
            "model_id": cfg.model_id,
            "api_format": cfg.api_format,
            "has_api_key": cfg.api_key.is_some(),
            "timeout_seconds": cfg.timeout_seconds,
            "default_prompt": cfg.default_prompt,
        });
        Ok(CallToolResult::success(vec![Content::text(
            serde_json::to_string_pretty(&info).unwrap_or_default(),
        )]))
    }
}

#[tool_handler]
impl ServerHandler for SamVersionMcpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation {
                name: "sam-version-mcp".to_string(),
                title: Some("Sam Version MCP".to_string()),
                version: "0.0.1".to_string(),
                description: Some(
                    "A local MCP server for image recognition via custom vision API URLs."
                        .to_string(),
                ),
                icons: None,
                website_url: None,
            },
            instructions: Some(
                "Sam Version MCP Server provides image recognition tools powered by a configurable vision model.\n\
                 Tools:\n\
                 - vision_recognize: Recognize an image from a local file path\n\
                 - vision_recognize_base64: Recognize an image from base64-encoded data\n\
                 - vision_config: Show current vision model configuration\n\
                 Use these tools when you need to understand the content of an image."
                    .to_string(),
            ),
            ..Default::default()
        }
    }
}
