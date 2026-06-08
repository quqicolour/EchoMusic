/// LLM provider abstraction — MiniMax / DeepSeek / extensible
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::config::Config;

pub mod deepseek;
pub mod minimax;

// ── Messages ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String, // "system" | "user" | "assistant"
    pub content: String,
}

impl Message {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".into(),
            content: content.into(),
        }
    }
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: content.into(),
        }
    }
    #[allow(dead_code)]
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".into(),
            content: content.into(),
        }
    }
}

// ── Response ──────────────────────────────────────────────

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct LlmResponse {
    pub content: String,
    pub model: String,
    pub usage: Usage,
}

#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct Usage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
}

// ── Trait ─────────────────────────────────────────────────

#[async_trait]
pub trait LlmProvider: Send + Sync {
    /// Provider name (for logging / display)
    fn name(&self) -> &str;

    /// Send a chat completion request
    async fn chat(
        &self,
        messages: &[Message],
        temperature: Option<f32>,
        max_tokens: Option<u32>,
    ) -> anyhow::Result<LlmResponse>;

    /// Convenience: single-prompt chat
    async fn prompt(&self, system: &str, user: &str) -> anyhow::Result<String> {
        let msgs = &[Message::system(system), Message::user(user)];
        self.chat(msgs, Some(0.7), None).await.map(|r| r.content)
    }
}

// ── Factory ───────────────────────────────────────────────

pub fn create_provider(
    config: &Config,
    provider: Option<&str>,
) -> anyhow::Result<Box<dyn LlmProvider>> {
    let name = provider.unwrap_or(&config.default_provider);
    match name.to_lowercase().as_str() {
        "minimax" => Ok(Box::new(minimax::MiniMaxProvider::new(config)?)),
        "deepseek" => Ok(Box::new(deepseek::DeepSeekProvider::new(config)?)),
        other => anyhow::bail!("Unknown LLM provider: {other}. Supported: minimax, deepseek"),
    }
}
