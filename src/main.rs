mod agent;
mod cli;
mod config;
mod error;
mod model;
mod session;
mod tools;
mod types;

use agent::Agent;
use cli::Cli;
use config::Config;
use model::create_provider;
use tracing::{error, info};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    info!("Starting Runic");

    // Parse CLI arguments
    let cli = Cli::parse_args();

    // Load configuration
    let config = Config::load()?;

    // Create model provider
    let api_key = cli.api_key.unwrap_or_else(|| config.model.api_key.clone());
    let model = cli.model.unwrap_or_else(|| config.model.model.clone());
    let base_url = config.model.base_url.clone();

    let provider = create_provider("kimi", api_key, base_url, model)?;

    // Create agent
    let system_prompt = Some(
        "You are Runic, a helpful coding assistant. You can read, write, and execute files."
            .to_string(),
    );
    let mut agent = Agent::new(provider, config, system_prompt);

    // Run based on mode
    match cli.command {
        Some(command) => {
            // Single command mode
            match agent.run(command).await {
                Ok(response) => println!("{}", response),
                Err(e) => {
                    error!("Agent error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        None => {
            // TODO: REPL mode
            println!("REPL mode not yet implemented. Use -c to run a single command.");
        }
    }

    Ok(())
}
