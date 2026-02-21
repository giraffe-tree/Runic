use clap::{Parser, Subcommand};

/// Runic - A Rust Code Agent Runtime
#[derive(Parser, Debug)]
#[command(name = "runic")]
#[command(about = "A Rust Code Agent for programming tasks")]
#[command(version)]
pub struct Cli {
    /// Optional command to run (if not provided, starts REPL)
    #[arg(short, long)]
    pub command: Option<String>,

    /// Configuration file path
    #[arg(short, long)]
    pub config: Option<String>,

    /// API key for model provider
    #[arg(long)]
    pub api_key: Option<String>,

    /// Model name
    #[arg(short, long)]
    pub model: Option<String>,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,
}

impl Cli {
    /// Parse command line arguments
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
