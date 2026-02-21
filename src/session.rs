use crate::types::{Message, Role, ToolResult};

/// Session for managing conversation history
pub struct Session {
    messages: Vec<Message>,
    max_history: usize,
}

impl Default for Session {
    fn default() -> Self {
        Self::new(None)
    }
}

impl Session {
    /// Create a new session with optional system prompt
    pub fn new(system_prompt: Option<String>) -> Self {
        let mut messages = Vec::new();

        if let Some(prompt) = system_prompt {
            messages.push(Message::new(Role::System, prompt));
        }

        Self {
            messages,
            max_history: 100,
        }
    }

    /// Add a message to the session
    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
        self.truncate_if_needed();
    }

    /// Add a user message
    pub fn add_user_message(&mut self, content: impl Into<String>) {
        self.add_message(Message::new(Role::User, content));
    }

    /// Add an assistant message
    pub fn add_assistant_message(&mut self, content: impl Into<String>) {
        self.add_message(Message::new(Role::Assistant, content));
    }

    /// Add a tool result message
    pub fn add_tool_result(&mut self, result: &ToolResult) {
        let msg = Message::new(Role::Tool, &result.output)
            .with_tool_call_id(&result.tool_call_id);
        self.add_message(msg);
    }

    /// Get all messages
    pub fn get_messages(&self) -> &[Message] {
        &self.messages
    }

    /// Clear all messages except system prompt
    pub fn clear(&mut self) {
        let system_msg = self
            .messages
            .first()
            .filter(|m| m.role == Role::System)
            .cloned();
        self.messages.clear();
        if let Some(msg) = system_msg {
            self.messages.push(msg);
        }
    }

    /// Truncate history if it exceeds max limit
    fn truncate_if_needed(&mut self) {
        if self.messages.len() <= self.max_history {
            return;
        }

        // Keep system message and recent messages
        let system_msg = self
            .messages
            .first()
            .filter(|m| m.role == Role::System)
            .cloned();

        let start = self
            .messages
            .len()
            .saturating_sub(self.max_history)
            .max(system_msg.as_ref().map(|_| 1).unwrap_or(0));

        let mut new_messages: Vec<_> = self.messages.drain(start..).collect();

        if let Some(sys) = system_msg {
            new_messages.insert(0, sys);
        }

        self.messages = new_messages;
    }
}
