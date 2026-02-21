// Binary crate 入口
// 使用 runic lib 暴露的 API
use runic::agent::Agent;
use runic::cli::Cli;
use runic::config::Config;
use runic::init_logging;
use runic::model::create_provider;
use tracing::{error, info};
use std::io::{self, Write};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging system
    init_logging();

    info!(event = "runic_start", version = env!("CARGO_PKG_VERSION"), "Runic starting");

    // Parse CLI argumen嗯ts
    let cli = Cli::parse_args();

    // Load configuration
    let config = Config::load()?;

    // Create model provider
    let api_key = cli.api_key.unwrap_or_else(|| config.model.api_key.clone());
    println!("DEBUG: api_key length = {}, first 4 chars = {:?}", api_key.len(), &api_key[..4.min(api_key.len())]);
    println!("DEBUG: base_url = {:?}", config.model.base_url);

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
            // REPL mode
            println!("Runic REPL - Type 'exit' or 'quit' to exit\n");

            loop {
                // Print prompt
                print!("> ");
                io::stdout().flush().expect("Failed to flush stdout");

                // Read input
                let mut input = String::new();
                match io::stdin().read_line(&mut input) {
                    Ok(0) => {
                        // EOF (Ctrl+D)
                        println!("\nExiting...");
                        break;
                    }
                    Ok(_) => {
                        let input = input.trim();

                        // Skip empty input
                        if input.is_empty() {
                            continue;
                        }

                        // Exit commands
                        if input.eq_ignore_ascii_case("exit")
                            || input.eq_ignore_ascii_case("quit")
                        {
                            println!("Exiting...");
                            break;
                        }

                        // Process the command
                        match agent.run(input).await {
                            Ok(response) => {
                                println!("{}", response);
                            }
                            Err(e) => {
                                error!("Agent error: {}", e);
                                eprintln!("Error: {}", e);
                            }
                        }

                        println!();
                    }
                    Err(e) => {
                        error!("Failed to read input: {}", e);
                        eprintln!("Error reading input: {}", e);
                    }
                }
            }
        }
    }

    Ok(())
}
