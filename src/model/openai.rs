use crate::error::{Result, RunicError};
use crate::model::ModelProvider;
use crate::types::{ChatRequest, ChatResponse};
use async_trait::async_trait;
use std::time::Instant;
use tracing::{debug, error, info, instrument};

/// OpenAI-compatible API provider
/// Works with OpenAI, Kimi, and other OpenAI-compatible APIs
pub struct OpenAIProvider {
    api_key: String,
    base_url: String,
    model: String,
    client: reqwest::Client,
}

impl OpenAIProvider {
    /// Create a new OpenAI provider
    pub fn new(api_key: String, base_url: Option<String>, model: String) -> Self {
        Self {
            api_key,
            base_url: base_url.unwrap_or_else(|| "https://api.openai.com/v1".to_string()),
            model,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl ModelProvider for OpenAIProvider {
    #[instrument(skip(self, request), fields(model = %self.model, message_count = request.messages.len()))]
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        let start_time = Instant::now();

        info!(
            event = "llm_request",
            model = %self.model,
            messages_count = request.messages.len(),
            has_tools = request.tools.is_some(),
            tools_count = request.tools.as_ref().map(|t| t.len()).unwrap_or(0),
            "sending request to LLM"
        );

        // Convert messages to OpenAI format
        let messages: Vec<serde_json::Value> = request
            .messages
            .into_iter()
            .map(|msg| {
                let mut obj = serde_json::json!({
                    "role": msg.role,
                    "content": msg.content,
                });

                // Add tool_calls if present
                if let Some(tool_calls) = msg.tool_calls {
                    let tool_calls_json: Vec<serde_json::Value> = tool_calls
                        .into_iter()
                        .map(|tc| {
                            serde_json::json!({
                                "id": tc.id,
                                "type": tc.call_type,
                                "function": {
                                    "name": tc.function.name,
                                    "arguments": tc.function.arguments.to_string(),
                                }
                            })
                        })
                        .collect();
                    obj["tool_calls"] = serde_json::json!(tool_calls_json);
                }

                // Add tool_call_id if present (for tool messages)
                if let Some(tool_call_id) = msg.tool_call_id {
                    obj["tool_call_id"] = serde_json::json!(tool_call_id);
                }

                obj
            })
            .collect();

        // Convert tools to OpenAI format
        let tools: Option<Vec<serde_json::Value>> = request.tools.map(|tool_list| {
            tool_list
                .into_iter()
                .map(|tool| {
                    serde_json::json!({
                        "type": "function",
                        "function": {
                            "name": tool.name,
                            "description": tool.description,
                            "parameters": tool.parameters,
                        }
                    })
                })
                .collect()
        });

        let openai_request = OpenAIChatRequest {
            model: request.model.clone(),
            messages,
            tools,
            tool_choice: None, // Let the model decide
        };

        let url = format!("{}/chat/completions", self.base_url);

        debug!(
            event = "llm_request_details",
            url = %url,
            base_url = %self.base_url,
            "sending HTTP request"
        );

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&openai_request)
            .send()
            .await?;

        let status = response.status();
        let duration_ms = start_time.elapsed().as_millis() as u64;

        if status.is_success() {
            let chat_response: ChatResponse = response.json().await?;

            info!(
                event = "llm_response",
                model = %self.model,
                response_id = %chat_response.id,
                choices_count = chat_response.choices.len(),
                created = chat_response.created,
                duration_ms = duration_ms,
                "received successful response from LLM"
            );

            debug!(
                event = "llm_response_details",
                finish_reason = ?chat_response.choices.first().and_then(|c| c.finish_reason.as_ref()),
                "LLM response details"
            );

            Ok(chat_response)
        } else {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());

            error!(
                event = "llm_error",
                model = %self.model,
                status = status.as_u16(),
                duration_ms = duration_ms,
                error_preview = %error_text.chars().take(200).collect::<String>(),
                "LLM request failed"
            );

            Err(RunicError::ModelApi {
                status: status.as_u16(),
                message: error_text,
            })
        }
    }
}

#[derive(serde::Serialize)]
struct OpenAIChatRequest {
    model: String,
    messages: Vec<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_choice: Option<String>,
}
