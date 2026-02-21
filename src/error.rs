use thiserror::Error;

/// Runic error types
#[derive(Error, Debug)]
pub enum RunicError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Model API error (status {status}): {message}")]
    ModelApi { status: u16, message: String },

    #[error("Tool execution error [{tool_name}]: {message}")]
    ToolExecution { tool_name: String, message: String },

    #[error("Unknown tool: {0}")]
    UnknownTool(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("TOML error: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("Session error: {0}")]
    Session(String),

    #[error("Maximum turns exceeded")]
    MaxTurnsExceeded,
}

/// Result type alias
pub type Result<T> = std::result::Result<T, RunicError>;
