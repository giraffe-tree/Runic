use crate::config::Config;
use crate::error::{Result, RunicError};
use crate::model::ModelProvider;
use crate::session::Session;
use crate::tools::ToolRegistry;
use crate::types::ChatRequest;
use std::time::Instant;
use tracing::{debug, error, info, info_span, warn};
use uuid::Uuid;

/// Core agent that coordinates LLM and tool execution
pub struct Agent {
    model: Box<dyn ModelProvider>,
    tools: ToolRegistry,
    session: Session,
    config: Config,
    max_turns: usize,
    session_id: String,
}

impl Agent {
    /// Create a new agent
    pub fn new(
        model: Box<dyn ModelProvider>,
        config: Config,
        system_prompt: Option<String>,
    ) -> Self {
        let session_id = Uuid::new_v4().to_string();
        Self {
            model,
            tools: ToolRegistry::new(),
            session: Session::new(system_prompt),
            config,
            max_turns: 10,
            session_id,
        }
    }

    /// Run a single user query through the agent loop
    pub async fn run(&mut self, user_input: impl Into<String>) -> Result<String> {
        let user_input = user_input.into();
        let start_time = Instant::now();
        let session_id = self.session_id.clone();

        // Create a span for the entire agent run
        let span = info_span!(
            "agent_run",
            session_id = %session_id,
            max_turns = self.max_turns
        );
        let _enter = span.enter();

        info!(
            event = "agent_start",
            session_id = %session_id,
            max_turns = self.max_turns,
            input_len = user_input.len(),
            "agent run started"
        );

        // Add user message
        self.session.add_user_message(user_input);

        // Agent loop
        for turn in 0..self.max_turns {
            debug!(
                event = "agent_turn_start",
                session_id = %session_id,
                turn = turn,
                "starting agent turn"
            );

            let request = ChatRequest {
                model: self.config.model.model.clone(),
                messages: self.session.get_messages().to_vec(),
                tools: Some(self.tools.get_tool_definitions()),
            };

            // Call LLM with timing
            let llm_start = Instant::now();
            let response = match self.model.chat(request).await {
                Ok(resp) => {
                    let duration_ms = llm_start.elapsed().as_millis() as u64;
                    info!(
                        event = "llm_response",
                        model = %self.config.model.model,
                        duration_ms = duration_ms,
                        choices_count = resp.choices.len(),
                        "received response from LLM"
                    );
                    resp
                }
                Err(e) => {
                    error!(
                        event = "llm_error",
                        model = %self.config.model.model,
                        error = %e,
                        "LLM request failed"
                    );
                    return Err(e);
                }
            };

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
                    info!(
                        event = "tool_calls_detected",
                        session_id = %session_id,
                        turn = turn,
                        tool_count = tool_calls.len(),
                        "LLM requested tool calls"
                    );

                    // Execute tools
                    for tool_call in tool_calls {
                        let tool_name = &tool_call.function.name;
                        info!(
                            event = "tool_call",
                            tool_name = %tool_name,
                            session_id = %session_id,
                            turn = turn,
                            tool_call_id = %tool_call.id,
                            "calling tool"
                        );

                        let tool_start = Instant::now();
                        match self.tools.execute(tool_call).await {
                            Ok(result) => {
                                let duration_ms = tool_start.elapsed().as_millis() as u64;
                                info!(
                                    event = "tool_result",
                                    tool_name = %tool_name,
                                    success = !result.is_error,
                                    duration_ms = duration_ms,
                                    output_len = result.output.len(),
                                    "tool execution completed"
                                );
                                self.session.add_tool_result(&result);
                            }
                            Err(e) => {
                                let duration_ms = tool_start.elapsed().as_millis() as u64;
                                error!(
                                    event = "tool_error",
                                    tool_name = %tool_name,
                                    error = %e,
                                    duration_ms = duration_ms,
                                    "tool execution failed"
                                );
                                return Err(e);
                            }
                        }
                    }
                    // Continue loop to send results back to LLM
                }
                _ => {
                    // No tool calls, return the response
                    let duration_ms = start_time.elapsed().as_millis() as u64;
                    info!(
                        event = "agent_finish",
                        session_id = %session_id,
                        duration_ms = duration_ms,
                        turns = turn + 1,
                        result_type = "response",
                        response_len = message.content.len(),
                        "agent run completed successfully"
                    );
                    return Ok(message.content);
                }
            }
        }

        // Max turns reached
        warn!(
            event = "max_turns_reached",
            session_id = %session_id,
            turns = self.max_turns,
            "agent reached maximum turns"
        );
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
