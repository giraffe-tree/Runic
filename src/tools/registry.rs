use crate::error::{Result, RunicError};
use crate::tools::{ExecuteCommandTool, ReadFileTool, ToolHandler, WriteFileTool};
use crate::types::{Tool, ToolCall, ToolResult};
use std::collections::HashMap;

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

        registry
    }

    /// Register a tool handler
    pub fn register(&mut self, handler: Box<dyn ToolHandler>) {
        let name = handler.name().to_string();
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
    pub async fn execute(&self, call: &ToolCall) -> Result<ToolResult> {
        let handler = self.handlers.get(&call.function.name).ok_or_else(|| {
            RunicError::UnknownTool(call.function.name.clone())
        })?;

        let output = handler.execute(call.function.arguments.clone()).await?;

        Ok(ToolResult::success(&call.id, output))
    }
}
