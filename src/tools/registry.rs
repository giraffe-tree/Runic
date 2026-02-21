use crate::error::{Result, RunicError};
use crate::tools::{ExecuteCommandTool, ReadFileTool, ToolHandler, WriteFileTool};
use crate::types::{Tool, ToolCall, ToolResult};
use std::collections::HashMap;
use tracing::{debug, error, info, instrument};

/// Tool registry for managing and dispatching tools
pub struct ToolRegistry {
    handlers: HashMap<String, Box<dyn ToolHandler>>,
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ToolRegistry {
    /// Create a new registry with built-in tools
    pub fn new() -> Self {
        let mut registry = Self {
            handlers: HashMap::new(),
        };

        // Register built-in tools
        registry.register(Box::new(ReadFileTool));
        registry.register(Box::new(WriteFileTool));
        registry.register(Box::new(ExecuteCommandTool));

        debug!(
            event = "tool_registry_init",
            tool_count = registry.handlers.len(),
            tools = ?registry.handlers.keys().collect::<Vec<_>>(),
            "tool registry initialized"
        );

        registry
    }

    /// Register a tool handler
    pub fn register(&mut self, handler: Box<dyn ToolHandler>) {
        let name = handler.name().to_string();
        debug!(
            event = "tool_registered",
            tool_name = %name,
            "tool registered"
        );
        self.handlers.insert(name, handler);
    }

    /// Get tool definitions for LLM
    pub fn get_tool_definitions(&self) -> Vec<Tool> {
        self.handlers
            .values()
            .map(|h| Tool {
                name: h.name().to_string(),
                description: h.description().to_string(),
                parameters: h.parameters(),
            })
            .collect()
    }

    /// Execute a tool call
    #[instrument(skip(self, call), fields(tool_name = %call.function.name, tool_call_id = %call.id))]
    pub async fn execute(&self, call: &ToolCall) -> Result<ToolResult> {
        let tool_name = &call.function.name;

        let handler = self.handlers.get(tool_name).ok_or_else(|| {
            error!(
                event = "tool_not_found",
                tool_name = %tool_name,
                "unknown tool requested"
            );
            RunicError::UnknownTool(tool_name.clone())
        })?;

        debug!(
            event = "tool_execution_start",
            tool_name = %tool_name,
            tool_call_id = %call.id,
            arguments = %call.function.arguments,
            "starting tool execution"
        );

        match handler.execute(call.function.arguments.clone()).await {
            Ok(output) => {
                info!(
                    event = "tool_execution_success",
                    tool_name = %tool_name,
                    tool_call_id = %call.id,
                    output_len = output.len(),
                    "tool execution successful"
                );
                Ok(ToolResult::success(&call.id, output))
            }
            Err(e) => {
                error!(
                    event = "tool_execution_failed",
                    tool_name = %tool_name,
                    tool_call_id = %call.id,
                    error = %e,
                    "tool execution failed"
                );
                Err(e)
            }
        }
    }
}
