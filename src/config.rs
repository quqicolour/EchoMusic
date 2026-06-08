/// EchoMusic configuration — loaded from .env and CLI flags
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(default = "default_provider")]
    pub default_provider: String,

    // MiniMax
    pub minimax_api_key: String,
    #[serde(default)]
    pub minimax_group_id: String,
    #[serde(default = "default_minimax_url")]
    pub minimax_url: String,

    // DeepSeek
    #[serde(default)]
    pub deepseek_api_key: String,
    #[serde(default = "default_deepseek_url")]
    pub deepseek_url: String,

    // Stable Audio (Stability AI)
    #[serde(default)]
    pub stable_audio_api_key: String,

    // HuggingFace
    #[serde(default)]
    pub huggingface_api_key: String,

    // Replicate
    #[serde(default)]
    pub replicate_api_key: String,
}

fn default_provider() -> String {
    "minimax".into()
}
fn default_minimax_url() -> String {
    "https://api.minimax.chat".into()
}
fn default_deepseek_url() -> String {
    "https://api.deepseek.com".into()
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let _ = dotenvy::dotenv();
        Ok(envy::prefixed("ECHO_").from_env()?)
    }
}

mod envy {
    use std::env;

    pub fn prefixed(prefix: &str) -> PrefixedLoader {
        PrefixedLoader {
            prefix: prefix.to_string(),
        }
    }

    pub struct PrefixedLoader {
        prefix: String,
    }

    impl PrefixedLoader {
        pub fn from_env<T: serde::de::DeserializeOwned>(&self) -> Result<T, Error> {
            let mut map = serde_json::Map::new();
            for (key, val) in env::vars() {
                if let Some(stripped) = key.strip_prefix(&self.prefix) {
                    let lower = stripped.to_lowercase();
                    map.insert(lower, serde_json::Value::String(val));
                }
            }
            for (key, val) in env::vars() {
                let lower = key.to_lowercase();
                if !map.contains_key(&lower) {
                    map.entry(lower)
                        .or_insert(serde_json::Value::String(val));
                }
            }
            serde_json::from_value(serde_json::Value::Object(map))
                .map_err(|e| Error(e.to_string()))
        }
    }

    #[derive(Debug)]
    pub struct Error(pub String);

    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{}", self.0)
        }
    }

    impl std::error::Error for Error {}
}
