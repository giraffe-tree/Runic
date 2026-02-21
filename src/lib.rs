// ============================================================================
// Runic Library
// ============================================================================
// lib.rs 定义了 library crate 的公共 API
// 集成测试（tests/ 目录）只能通过这里暴露的 pub 项来访问内部
// ============================================================================

pub mod agent;
pub mod cli;
pub mod config;
pub mod error;
pub mod logger;
pub mod model;
pub mod session;
pub mod tools;
pub mod types;

// 重新导出常用类型，让外部使用更方便
// 例如：use runic::Session; 而不是 use runic::session::Session;
pub use agent::Agent;
pub use session::Session;
pub use types::{Message, Role, Tool, ToolCall, ToolResult};

// Re-export logging utilities
pub use logger::init_logging;
