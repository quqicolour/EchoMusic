/// Music generation pipeline: lyrics → content filter → music API
pub mod lyrics;
pub mod filter;
pub mod generator;

use crate::llm::LlmProvider;

/// Represents a generated song (lyrics + metadata)
#[derive(Debug, Clone)]
pub struct Song {
    pub title: String,
    pub category: String,
    pub lyrics: String,
    pub style_tags: Vec<String>,
    pub tempo: String,     // e.g. "120 BPM"
    pub key: String,       // e.g. "C major"
    pub structure: String, // e.g. "intro → verse → chorus → verse → bridge → chorus → outro"
}

/// Represents the final generated music
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct GeneratedMusic {
    pub song: Song,
    /// URL to the generated audio file, or local path
    pub audio_url: Option<String>,
    /// Raw audio bytes if downloaded
    pub audio_data: Option<Vec<u8>>,
    /// Duration in seconds
    pub duration_secs: f64,
}

/// Music generation orchestrator
pub struct MusicPipeline {
    filter: filter::ContentFilter,
}

impl MusicPipeline {
    pub fn new() -> Self {
        Self {
            filter: filter::ContentFilter::new(),
        }
    }

    /// Step 1: Generate lyrics + run content filter
    pub async fn generate_lyrics(
        &self,
        llm: &dyn LlmProvider,
        title: &str,
        category: &str,
        style_hint: Option<&str>,
    ) -> anyhow::Result<Song> {
        tracing::info!("📝 Generating lyrics...");
        let song = lyrics::generate_lyrics(llm, title, category, style_hint).await?;

        tracing::info!("🔍 Running content safety filter...");
        self.filter.check(&song.lyrics)?;

        tracing::info!("✅ Lyrics approved — {} lines", song.lyrics.lines().count());
        Ok(song)
    }

    /// Step 2: Generate audio from a song
    pub async fn generate_audio(
        &self,
        generator: &dyn generator::MusicGenerator,
        song: &Song,
    ) -> anyhow::Result<GeneratedMusic> {
        tracing::info!("🎧 Calling music generation API...");
        let audio = generator.generate(song).await?;

        Ok(GeneratedMusic {
            song: song.clone(),
            audio_url: audio.url,
            audio_data: audio.data,
            duration_secs: audio.duration_secs,
        })
    }

    /// Full pipeline: lyrics → filter → audio (convenience)
    #[allow(dead_code)]
    pub async fn generate(
        &self,
        llm: &dyn LlmProvider,
        generator: &dyn generator::MusicGenerator,
        title: &str,
        category: &str,
        style_hint: Option<&str>,
    ) -> anyhow::Result<GeneratedMusic> {
        tracing::info!(title, category, "🎵 Starting music generation pipeline");

        let song = self.generate_lyrics(llm, title, category, style_hint).await?;
        self.generate_audio(generator, &song).await
    }
}
