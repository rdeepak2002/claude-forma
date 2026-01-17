mod mcp;
mod platform;
mod server;
mod templates;
mod window;

use log::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging to stderr (stdout is reserved for MCP protocol)
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Stderr)
        .init();

    // Check platform (macOS only)
    if let Err(e) = platform::check_supported_os() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    info!("Starting claude-forma MCP server...");

    // Run the MCP server (handles JSON-RPC over stdio)
    mcp::run_mcp_server().await?;

    info!("MCP server shut down.");
    Ok(())
}
