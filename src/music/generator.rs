/// Music generation API abstraction — pluggable backends
/// Supported: MiniMax, Stable Audio, HuggingFace, Replicate, Mock
use async_trait::async_trait;
use std::time::Duration;

use super::Song;

// ── Common types ────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct MusicAudio {
    pub url: Option<String>,
    pub data: Option<Vec<u8>>,
    pub duration_secs: f64,
}

#[async_trait]
pub trait MusicGenerator: Send + Sync {
    #[allow(dead_code)]
    fn name(&self) -> &str;
    async fn generate(&self, song: &Song) -> anyhow::Result<MusicAudio>;
}

// ── HTTP helpers ────────────────────────────────────────

fn build_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .unwrap_or_default()
}

fn hex_to_bytes(hex: &str) -> anyhow::Result<Vec<u8>> {
    let hex = hex.trim();
    if hex.len() % 2 != 0 {
        anyhow::bail!("Hex string has odd length");
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(Into::into))
        .collect()
}

/// Build style + genre prompt for music generation APIs
fn build_style_prompt(song: &Song) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if !song.category.is_empty() {
        parts.push(&song.category);
    }
    parts.extend(song.style_tags.iter().map(|s| s.as_str()));
    if !song.tempo.is_empty() {
        // tempo is already in the vec, push at end via format
    }
    if parts.is_empty() {
        "pop".to_string()
    } else {
        parts.join(", ")
    }
}

// ── 1. MiniMax Music Generator ──────────────────────────

pub struct MiniMaxMusic {
    client: reqwest::Client,
    api_key: String,
    group_id: String,
    base_url: String,
}

impl MiniMaxMusic {
    pub fn new(api_key: String, group_id: String, base_url: String) -> Self {
        Self { client: build_client(), api_key, group_id, base_url }
    }
}

#[async_trait]
impl MusicGenerator for MiniMaxMusic {
    fn name(&self) -> &str {
        "minimax"
    }

    async fn generate(&self, song: &Song) -> anyhow::Result<MusicAudio> {
        let body = serde_json::json!({
            "model": "music-01",
            "lyrics": song.lyrics,
            "style": build_style_prompt(song),
            "title": song.title,
            "audio_format": "mp3",
        });

        // Try v1 first, then v2
        let urls = [
            format!("{}/v1/music/generation", self.base_url),
            format!("{}/v2/music/generation", self.base_url),
        ];

        let mut last_err = None;
        for url in &urls {
            match self
                .client
                .post(url)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .json(&body)
                .send()
                .await
            {
                Ok(resp) => {
                    if resp.status().is_success() {
                        let json: serde_json::Value = resp.json().await?;
                        // Check MiniMax base_resp
                        let base = &json["base_resp"];
                        let code = base["status_code"].as_i64().unwrap_or(0);
                        if code == 0 {
                            let audio_hex = json["data"]["audio"].as_str().map(|s| s.to_string());
                            let audio_url = json["data"]["audio_url"].as_str().map(|s| s.to_string());
                            let duration = json["data"]["duration"].as_f64().unwrap_or(0.0);
                            let audio_data = audio_hex.and_then(|h| hex_to_bytes(&h).ok());
                            return Ok(MusicAudio { url: audio_url, data: audio_data, duration_secs: duration });
                        }
                        last_err = Some(anyhow::anyhow!(
                            "MiniMax error: code={}, msg={}",
                            code,
                            base["status_msg"].as_str().unwrap_or("unknown")
                        ));
                    } else {
                        let status = resp.status();
                        let text = resp.text().await.unwrap_or_default();
                        if status.as_u16() == 404 {
                            continue; // try next URL
                        }
                        last_err = Some(anyhow::anyhow!("MiniMax HTTP {status}: {text}"));
                    }
                }
                Err(e) => {
                    last_err = Some(anyhow::anyhow!("MiniMax connection error: {e}"));
                }
            }
        }

        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("MiniMax Music API: all endpoints failed")))
    }
}

// ── 2. Stable Audio Generator (Stability AI) ────────────

pub struct StableAudio {
    client: reqwest::Client,
    api_key: String,
}

impl StableAudio {
    pub fn new(api_key: String) -> Self {
        Self { client: build_client(), api_key }
    }
}

#[async_trait]
impl MusicGenerator for StableAudio {
    fn name(&self) -> &str {
        "stable-audio"
    }

    async fn generate(&self, song: &Song) -> anyhow::Result<MusicAudio> {
        let prompt = format!(
            "{} — {} style music. Tempo: {}. Key: {}.",
            song.title, build_style_prompt(song), song.tempo, song.key
        );

        let body = serde_json::json!({
            "prompt": prompt,
            "duration": 180,
            "output_format": "mp3",
        });

        let resp = self
            .client
            .post("https://api.stability.ai/v2beta/stable-audio/generate")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Accept", "audio/*")
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("Stable Audio HTTP {status}: {text}");
        }

        let data = resp.bytes().await?.to_vec();
        let duration = estimate_mp3_duration(data.len());

        Ok(MusicAudio {
            url: None,
            data: Some(data),
            duration_secs: duration,
        })
    }
}

// ── 3. HuggingFace Inference Generator ──────────────────

pub struct HuggingFaceMusic {
    client: reqwest::Client,
    api_key: String,
    model: String,
}

impl HuggingFaceMusic {
    pub fn new(api_key: String, model: Option<String>) -> Self {
        Self {
            client: build_client(),
            api_key,
            model: model.unwrap_or_else(|| "facebook/musicgen-small".into()),
        }
    }
}

#[async_trait]
impl MusicGenerator for HuggingFaceMusic {
    fn name(&self) -> &str {
        "huggingface"
    }

    async fn generate(&self, song: &Song) -> anyhow::Result<MusicAudio> {
        let prompt = format!(
            "{} — genre: {}, style: {}",
            song.title, song.category, build_style_prompt(song)
        );

        let payload = serde_json::json!({
            "inputs": prompt,
            "parameters": {
                "max_new_tokens": 1500,
                "do_sample": true,
                "temperature": 0.9,
            }
        });

        let url = format!(
            "https://api-inference.huggingface.co/models/{}",
            self.model
        );

        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("HuggingFace HTTP {status}: {text}");
        }

        let data = resp.bytes().await?.to_vec();
        let duration = estimate_wav_duration(data.len());

        Ok(MusicAudio {
            url: None,
            data: Some(data),
            duration_secs: duration,
        })
    }
}

// ── 4. Replicate Generator (MusicGen via Replicate) ─────

pub struct ReplicateMusic {
    client: reqwest::Client,
    api_key: String,
}

impl ReplicateMusic {
    pub fn new(api_key: String) -> Self {
        Self { client: build_client(), api_key }
    }
}

#[async_trait]
impl MusicGenerator for ReplicateMusic {
    fn name(&self) -> &str {
        "replicate"
    }

    async fn generate(&self, song: &Song) -> anyhow::Result<MusicAudio> {
        let prompt = format!(
            "{} — genre: {}, style: {}. Tempo: {}. Key: {}.",
            song.title, song.category, build_style_prompt(song), song.tempo, song.key
        );

        // Step 1: Create prediction
        let body = serde_json::json!({
            "version": "671ac645ce5cb5524d8bb85be4697c35ecf22dd1236a3f3f2e7c81e75a4a82e2",
            "input": {
                "prompt": prompt,
                "duration": 30,
                "temperature": 0.9,
                "top_k": 250,
                "top_p": 0.95,
            }
        });

        let create_resp = self
            .client
            .post("https://api.replicate.com/v1/predictions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await?;

        if !create_resp.status().is_success() {
            let status = create_resp.status();
            let text = create_resp.text().await.unwrap_or_default();
            anyhow::bail!("Replicate create error {status}: {text}");
        }

        let create_json: serde_json::Value = create_resp.json().await?;
        let get_url = create_json["urls"]["get"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("No get URL in Replicate response"))?;

        // Step 2: Poll until complete (max 5 minutes)
        let start = std::time::Instant::now();
        let timeout = Duration::from_secs(300);
        loop {
            if start.elapsed() > timeout {
                anyhow::bail!("Replicate generation timed out after 5 minutes");
            }

            let poll_resp = self
                .client
                .get(get_url)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .send()
                .await?;

            let poll_json: serde_json::Value = poll_resp.json().await?;

            match poll_json["status"].as_str() {
                Some("succeeded") => {
                    // Output is a URL to the audio file
                    let audio_url = poll_json["output"]
                        .as_str()
                        .or_else(|| poll_json["output"].as_array()
                            .and_then(|a| a.first())
                            .and_then(|v| v.as_str()))
                        .ok_or_else(|| anyhow::anyhow!("No output in Replicate response"))?;

                    // Download the audio
                    let audio_resp = self.client.get(audio_url).send().await?;
                    let data = audio_resp.bytes().await?.to_vec();

                    return Ok(MusicAudio {
                        url: Some(audio_url.to_string()),
                        data: Some(data),
                        duration_secs: 30.0,
                    });
                }
                Some("failed") | Some("canceled") => {
                    let error = poll_json["error"].as_str().unwrap_or("unknown error");
                    anyhow::bail!("Replicate generation failed: {error}");
                }
                _ => {
                    // Still processing — wait and retry
                    tokio::time::sleep(Duration::from_secs(3)).await;
                }
            }
        }
    }
}

// ── 5. Mock Generator ───────────────────────────────────

pub struct MockMusicGenerator;

#[async_trait]
impl MusicGenerator for MockMusicGenerator {
    fn name(&self) -> &str {
        "mock"
    }

    async fn generate(&self, _song: &Song) -> anyhow::Result<MusicAudio> {
        tracing::info!("🎭 MockMusicGenerator: simulating music generation...");
        tokio::time::sleep(Duration::from_millis(500)).await;
        Ok(MusicAudio {
            url: Some("https://example.com/mock-audio.mp3".into()),
            data: None,
            duration_secs: 180.0,
        })
    }
}

// ── Duration estimates (rough) ──────────────────────────

fn estimate_mp3_duration(bytes: usize) -> f64 {
    // ~16 KB/s for 128kbps MP3
    bytes as f64 / 16_000.0
}

fn estimate_wav_duration(bytes: usize) -> f64 {
    // 44100 Hz * 2 channels * 2 bytes = 176400 bytes/s
    bytes as f64 / 176_400.0
}

// ── Factory ─────────────────────────────────────────────

use crate::config::Config;

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum MusicGeneratorKind {
    Minimax,
    #[clap(name = "stable-audio")]
    StableAudio,
    Huggingface,
    Replicate,
    Mock,
}

pub fn create_generator(config: &Config, kind: Option<MusicGeneratorKind>) -> Box<dyn MusicGenerator> {
    let kind = kind.unwrap_or(MusicGeneratorKind::Minimax);

    match kind {
        MusicGeneratorKind::Minimax => {
            if config.minimax_api_key.is_empty() {
                tracing::warn!("⚠️  No MiniMax API key — falling back to mock");
                Box::new(MockMusicGenerator)
            } else {
                Box::new(MiniMaxMusic::new(
                    config.minimax_api_key.clone(),
                    config.minimax_group_id.clone(),
                    config.minimax_url.clone(),
                ))
            }
        }
        MusicGeneratorKind::StableAudio => {
            if config.stable_audio_api_key.is_empty() {
                tracing::warn!("⚠️  No Stable Audio API key — falling back to mock");
                Box::new(MockMusicGenerator)
            } else {
                Box::new(StableAudio::new(config.stable_audio_api_key.clone()))
            }
        }
        MusicGeneratorKind::Huggingface => {
            if config.huggingface_api_key.is_empty() {
                tracing::warn!("⚠️  No HuggingFace API key — falling back to mock");
                Box::new(MockMusicGenerator)
            } else {
                Box::new(HuggingFaceMusic::new(
                    config.huggingface_api_key.clone(),
                    None,
                ))
            }
        }
        MusicGeneratorKind::Replicate => {
            if config.replicate_api_key.is_empty() {
                tracing::warn!("⚠️  No Replicate API key — falling back to mock");
                Box::new(MockMusicGenerator)
            } else {
                Box::new(ReplicateMusic::new(config.replicate_api_key.clone()))
            }
        }
        MusicGeneratorKind::Mock => Box::new(MockMusicGenerator),
    }
}
