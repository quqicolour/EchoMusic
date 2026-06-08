use async_trait::async_trait;
use serde_json::json;

use super::{LlmProvider, LlmResponse, Message, Usage};
use crate::config::Config;

pub struct MiniMaxProvider {
    client: reqwest::Client,
    api_key: String,
    group_id: String,
    base_url: String,
}

impl MiniMaxProvider {
    pub fn new(config: &Config) -> anyhow::Result<Self> {
        Ok(Self {
            client: reqwest::Client::new(),
            api_key: config.minimax_api_key.clone(),
            group_id: config.minimax_group_id.clone(),
            base_url: config.minimax_url.clone(),
        })
    }
}

#[async_trait]
impl LlmProvider for MiniMaxProvider {
    fn name(&self) -> &str {
        "minimax"
    }

    async fn chat(
        &self,
        messages: &[Message],
        temperature: Option<f32>,
        max_tokens: Option<u32>,
    ) -> anyhow::Result<LlmResponse> {
        let msgs: Vec<serde_json::Value> = messages
            .iter()
            .map(|m| json!({"role": m.role, "content": m.content}))
            .collect();

        let mut body = json!({
            "model": "abab7-chat",
            "messages": msgs,
            "temperature": temperature.unwrap_or(0.7),
            "max_tokens": max_tokens.unwrap_or(4096),
        });

        // Inject group_id if available
        if !self.group_id.is_empty() {
            if let Some(obj) = body.as_object_mut() {
                obj.insert("group_id".into(), json!(self.group_id));
            }
        }

        let resp = self
            .client
            .post(format!("{}/v1/text/chatcompletion_v2", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("MiniMax API error {status}: {text}");
        }

        let json: serde_json::Value = resp.json().await?;
        let base = &json["base_resp"];
        let code = base["status_code"].as_i64().unwrap_or(-1);
        if code != 0 {
            anyhow::bail!(
                "MiniMax API error: code={}, msg={}",
                code,
                base["status_msg"].as_str().unwrap_or("unknown")
            );
        }

        let choices = &json["choices"];
        let content = choices[0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let usage = json["usage"].clone();
        Ok(LlmResponse {
            content,
            model: "abab7-chat".into(),
            usage: Usage {
                prompt_tokens: usage["prompt_tokens"].as_u64().unwrap_or(0),
                completion_tokens: usage["completion_tokens"].as_u64().unwrap_or(0),
                total_tokens: usage["total_tokens"].as_u64().unwrap_or(0),
            },
        })
    }
}
