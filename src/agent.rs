use crate::config::Config;
use crate::error::{Result, RunicError};
use crate::model::ModelProvider;
use crate::session::Session;
use crate::tools::ToolRegistry;
use crate::types::{ChatRequest, Message, Role};

/// Core agent that coordinates LLM and tool execution
pub struct Agent {
    model: Box<dyn ModelProvider>,
    tools: ToolRegistry,
    session: Session,
    config: Config,
    max_turns: usize,
}

impl Agent {
    /// Create a new agent
    pub fn new(
        model: Box<dyn ModelProvider>,
        config: Config,
        system_prompt: Option<String>,
    ) -> Self {
        Self {
            model,
            tools: ToolRegistry::new(),
            session: Session::new(system_prompt),
            config,
            max_turns: 10,
        }
    }

    /// Run a single user query through the agent loop
    pub async fn run(&mut self, user_input: impl Into<String>) -> Result<String> {
        // Add user message
        self.session.add_user_message(user_input);

        // Agent loop
        for _ in 0..self.max_turns {
            let request = ChatRequest {
                model: self.config.model.model.clone(),
                messages: self.session.get_messages().to_vec(),
                tools: Some(self.tools.get_tool_definitions()),
            };

            // Call LLM
            let response = self.model.chat(request).await?;

            // Get the first choice
            let choice = response
                .choices
                .into_iter()
                .next()
                .ok_or_else(|| RunicError::ModelApi {
                    status: 200,
                    message: "No choices in response".to_string(),
                })?;

            let message = choice.message;

            // Add assistant message to session
            self.session.add_message(message.clone());

            // Check for tool calls
            match &message.tool_calls {
                Some(tool_calls) if !tool_calls.is_empty() => {
                    // Execute tools
                    for tool_call in tool_calls {
                        let result = self.tools.execute(tool_call).await?;
                        self.session.add_tool_result(&result);
                    }
                    // Continue loop to send results back to LLM
                }
                _ => {
                    // No tool calls, return the response
                    return Ok(message.content);
                }
            }
        }

        Err(RunicError::MaxTurnsExceeded)
    }

    /// Get a reference to the session
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// Get a mutable reference to the session
    pub fn session_mut(&mut self) -> &mut Session {
        &mut self.session
    }
}
