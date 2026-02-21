use crate::error::{Result, RunicError};
use crate::tools::ToolHandler;
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;
use tracing::{debug, instrument};

/// Write file tool
pub struct WriteFileTool;

#[async_trait]
impl ToolHandler for WriteFileTool {
    fn name(&self) -> &str {
        "write_file"
    }

    fn description(&self) -> &str {
        "Write content to a file at the specified path"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The path to the file to write"
                },
                "content": {
                    "type": "string",
                    "description": "The content to write to the file"
                }
            },
            "required": ["path", "content"]
        })
    }

    #[instrument(skip(self, args), fields(path = %args["path"].as_str().unwrap_or("unknown"), content_len = args["content"].as_str().map(|s| s.len()).unwrap_or(0)))]
    async fn execute(&self, args: Value) -> Result<String> {
        let path = args["path"].as_str().ok_or_else(|| {
            RunicError::ToolExecution {
                tool_name: self.name().to_string(),
                message: "Missing required parameter 'path'".to_string(),
            }
        })?;

        let content = args["content"].as_str().ok_or_else(|| {
            RunicError::ToolExecution {
                tool_name: self.name().to_string(),
                message: "Missing required parameter 'content'".to_string(),
            }
        })?;

        debug!(event = "write_file_start", path = %path, content_len = content.len(), "starting file write");

        let path = Path::new(path);

        // Create parent directories if they don't exist
        if let Some(parent) = path.parent() {
            debug!(event = "write_file_create_dirs", parent = %parent.display(), "creating parent directories");
            tokio::fs::create_dir_all(parent).await?;
        }

        // Write the file
        tokio::fs::write(path, content).await?;

        debug!(event = "write_file_success", path = %path.display(), "file written successfully");

        Ok(format!("File written successfully: {}", path.display()))
    }
}
