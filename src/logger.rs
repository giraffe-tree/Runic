// ============================================================================
// Runic Logging System
// ============================================================================
// Event-driven structured logging based on tracing framework
//
// Design principles:
// - Logs = Events + Dimension Tags
// - Level controls whether to output (filtering)
// - Event Type controls how to analyze (aggregation)
// ============================================================================

use std::env;
use tracing_subscriber::{
    fmt::{self},
    layer::SubscriberExt,
    util::SubscriberInitExt,
    EnvFilter,
};

/// Initialize the logging system with console and optional file output
pub fn init_logging() {
    // Create env filter from RUST_LOG or default to info
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    // Console layer - human readable with colors
    let console_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(false)
        .with_level(true)
        .with_ansi(true)
        .compact();

    // Check if file logging is enabled via RUNIC_LOG_FILE
    if let Ok(log_file) = env::var("RUNIC_LOG_FILE") {
        let file_appender = tracing_appender::rolling::never(
            std::path::Path::new(&log_file).parent().unwrap_or(std::path::Path::new(".")),
            std::path::Path::new(&log_file).file_name().unwrap_or(std::ffi::OsStr::new("runic.log")),
        );
        let file_layer = fmt::layer()
            .json()
            .with_writer(file_appender)
            .with_target(true)
            .with_level(true)
            .with_current_span(false)
            .with_span_list(false);

        tracing_subscriber::registry()
            .with(filter)
            .with(console_layer)
            .with(file_layer)
            .init();
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(console_layer)
            .init();
    }
}

/// Initialize logging for test environments (no stdout noise)
pub fn init_test_logging() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("warn"));

    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_test_writer()
        .try_init();
}

// Re-export tracing macros for convenience
pub use tracing::{debug, error, info, span, trace, warn, Level};
