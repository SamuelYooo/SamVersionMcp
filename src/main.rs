mod config;
mod image;
mod server;
mod vision;

use anyhow::Result;
use clap::Parser;
use rmcp::ServiceExt;
use tokio::io::{stdin, stdout};

use crate::config::AppConfig;
use crate::server::SamVersionMcpServer;
use crate::vision::VisionClient;

#[derive(Parser, Debug)]
#[command(
    name = "sam-version-mcp",
    about = "A local MCP server for image recognition via custom vision API URLs"
)]
struct Cli {
    #[arg(short, long, help = "Path to config file")]
    config: Option<String>,
    #[arg(long, help = "Override vision API URL")]
    api_url: Option<String>,
    #[arg(long, help = "Override vision API key")]
    api_key: Option<String>,
    #[arg(long, help = "Override model ID")]
    model_id: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();

    let mut config = AppConfig::load(cli.config.as_deref())?;

    if let Some(url) = cli.api_url {
        config.vision.api_url = url;
    }
    if let Some(key) = cli.api_key {
        config.vision.api_key = Some(key);
    }
    if let Some(id) = cli.model_id {
        config.vision.model_id = id;
    }

    tracing::info!(
        api_url = %config.vision.api_url,
        model_id = %config.vision.model_id,
        api_format = ?config.vision.api_format,
        "Starting sam-version-mcp server"
    );

    let vision_client = VisionClient::new(config.vision)?;
    let server = SamVersionMcpServer::new(vision_client);

    let transport = (stdin(), stdout());
    let service = server.serve(transport).await?;

    service.waiting().await?;

    Ok(())
}
