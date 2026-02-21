use crate::error::{Result, RunicError};
use crate::tools::ToolHandler;
use async_trait::async_trait;
use serde_json::Value;
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;
use tracing::{debug, error, instrument, warn};

/// Execute shell command tool
pub struct ExecuteCommandTool;

#[async_trait]
impl ToolHandler for ExecuteCommandTool {
    fn name(&self) -> &str {
        "execute_command"
    }

    fn description(&self) -> &str {
        "Execute a shell command"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "The command to execute"
                },
                "working_dir": {
                    "type": "string",
                    "description": "Optional working directory for the command"
                }
            },
            "required": ["command"]
        })
    }

    #[instrument(skip(self, args), fields(command = %args["command"].as_str().unwrap_or("unknown"), working_dir = %args["working_dir"].as_str().unwrap_or("default")))]
    async fn execute(&self, args: Value) -> Result<String> {
        let command_str = args["command"].as_str().ok_or_else(|| {
            RunicError::ToolExecution {
                tool_name: self.name().to_string(),
                message: "Missing required parameter 'command'".to_string(),
            }
        })?;

        debug!(event = "execute_command_start", command = %command_str, "starting command execution");

        // Parse the command (use shell for complex commands)
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(command_str);

        // Set working directory if provided
        if let Some(working_dir) = args["working_dir"].as_str() {
            debug!(event = "execute_command_dir", working_dir = %working_dir, "setting working directory");
            cmd.current_dir(Path::new(working_dir));
        }

        // Execute with timeout (60 seconds)
        const TIMEOUT_SECONDS: u64 = 60;
        let result = timeout(Duration::from_secs(TIMEOUT_SECONDS), cmd.output()).await;

        match result {
            Ok(Ok(output)) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                let exit_code = output.status.code();

                debug!(
                    event = "execute_command_completed",
                    exit_code = ?exit_code,
                    stdout_len = stdout.len(),
                    stderr_len = stderr.len(),
                    "command execution completed"
                );

                if output.status.success() {
                    let mut result = stdout.to_string();
                    if !stderr.is_empty() {
                        result.push_str("\n[stderr]: ");
                        result.push_str(&stderr);
                    }
                    Ok(result)
                } else {
                    let code = exit_code.unwrap_or(-1);
                    Err(RunicError::ToolExecution {
                        tool_name: self.name().to_string(),
                        message: format!(
                            "Command failed with exit code {}:\nstdout: {}\nstderr: {}",
                            code, stdout, stderr
                        ),
                    })
                }
            }
            Ok(Err(e)) => {
                error!(event = "execute_command_failed", error = %e, "command execution failed");
                Err(RunicError::ToolExecution {
                    tool_name: self.name().to_string(),
                    message: format!("Failed to execute command: {}", e),
                })
            }
            Err(_) => {
                warn!(
                    event = "execute_command_timeout",
                    timeout_secs = TIMEOUT_SECONDS,
                    command = %command_str,
                    "command execution timed out"
                );
                Err(RunicError::ToolExecution {
                    tool_name: self.name().to_string(),
                    message: format!("Command timed out after {} seconds", TIMEOUT_SECONDS),
                })
            }
        }
    }
}
