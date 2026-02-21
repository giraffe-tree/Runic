use crate::error::{Result, RunicError};
use crate::tools::ToolHandler;
use async_trait::async_trait;
use serde_json::Value;
use tracing::{debug, instrument, warn};

/// Read file tool
pub struct ReadFileTool;

#[async_trait]
impl ToolHandler for ReadFileTool {
    fn name(&self) -> &str {
        "read_file"
    }

    fn description(&self) -> &str {
        "Read the contents of a file at the specified path"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The path to the file to read"
                }
            },
            "required": ["path"]
        })
    }

    #[instrument(skip(self, args), fields(path = %args["path"].as_str().unwrap_or("unknown")))]
    async fn execute(&self, args: Value) -> Result<String> {
        let path = args["path"].as_str().ok_or_else(|| {
            RunicError::ToolExecution {
                tool_name: self.name().to_string(),
                message: "Missing required parameter 'path'".to_string(),
            }
        })?;

        debug!(event = "read_file_start", path = %path, "starting file read");

        const MAX_FILE_SIZE: u64 = 1024 * 1024; // 1MB limit

        // Check file size before reading
        let metadata = tokio::fs::metadata(path).await?;
        if metadata.len() > MAX_FILE_SIZE {
            warn!(
                event = "read_file_too_large",
                path = %path,
                file_size = metadata.len(),
                max_size = MAX_FILE_SIZE,
                "file exceeds maximum size limit"
            );
            return Err(RunicError::ToolExecution {
                tool_name: self.name().to_string(),
                message: format!(
                    "File size ({} bytes) exceeds maximum allowed size ({} bytes)",
                    metadata.len(),
                    MAX_FILE_SIZE
                ),
            });
        }

        let content = tokio::fs::read_to_string(path).await?;

        debug!(
            event = "read_file_success",
            path = %path,
            content_len = content.len(),
            "file read successfully"
        );

        Ok(content)
    }
}
