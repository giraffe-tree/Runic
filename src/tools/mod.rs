use crate::error::Result;
use async_trait::async_trait;
use serde_json::Value;

pub mod execute_command;
pub mod read_file;
pub mod registry;
pub mod write_file;

pub use execute_command::ExecuteCommandTool;
pub use read_file::ReadFileTool;
pub use registry::ToolRegistry;
pub use write_file::WriteFileTool;

/// Tool handler trait
#[async_trait]
pub trait ToolHandler: Send + Sync {
    /// Get the tool name
    fn name(&self) -> &str;

    /// Get the tool description
    fn description(&self) -> &str;

    /// Get the tool parameters schema (JSON Schema)
    fn parameters(&self) -> Value;

    /// Execute the tool with given arguments
    async fn execute(&self, args: Value) -> Result<String>;
}
