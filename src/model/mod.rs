use crate::types::{ChatRequest, ChatResponse};
use async_trait::async_trait;

pub mod openai;

pub use openai::OpenAIProvider;

/// Model provider trait for LLM API
#[async_trait]
pub trait ModelProvider: Send + Sync {
    /// Send a chat completion request
    async fn chat(&self, request: ChatRequest) -> crate::error::Result<ChatResponse>;
}

/// Create a model provider based on configuration
pub fn create_provider(
    provider_type: &str,
    api_key: String,
    base_url: Option<String>,
    model: String,
) -> crate::error::Result<Box<dyn ModelProvider>> {
    match provider_type {
        "openai" | "kimi" => Ok(Box::new(OpenAIProvider::new(api_key, base_url, model))),
        _ => Err(crate::error::RunicError::Config(format!(
            "Unknown provider: {}",
            provider_type
        ))),
    }
}
