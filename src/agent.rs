/// Agent orchestration
use crate::config::Config;
use crate::llm::{self, LlmProvider};
use crate::music::{self, generator, GeneratedMusic, Song};

pub struct EchoAgent {
    config: Config,
    llm: Box<dyn LlmProvider>,
}

impl EchoAgent {
    pub fn new(config: Config, provider: Option<&str>) -> anyhow::Result<Self> {
        let llm = llm::create_provider(&config, provider)?;
        tracing::info!("🤖 EchoAgent initialized with LLM: {}", llm.name());
        Ok(Self { config, llm })
    }

    pub fn current_provider(&self) -> &str {
        self.llm.name()
    }

    /// Generate lyrics only — always works regardless of music generator
    pub async fn generate_lyrics(
        &self,
        title: &str,
        category: &str,
        style_hint: Option<&str>,
    ) -> anyhow::Result<Song> {
        tracing::info!("📝 Generating lyrics: \"{title}\" [{category}]");
        let pipeline = music::MusicPipeline::new();
        pipeline
            .generate_lyrics(self.llm.as_ref(), title, category, style_hint)
            .await
    }

    /// Generate audio using the specified music generator
    pub async fn generate_music(
        &self,
        song: &Song,
        gen_kind: Option<generator::MusicGeneratorKind>,
    ) -> anyhow::Result<GeneratedMusic> {
        let gen = generator::create_generator(&self.config, gen_kind);
        tracing::info!("🎧 Generating audio via: {}", gen.name());
        let pipeline = music::MusicPipeline::new();
        pipeline.generate_audio(gen.as_ref(), song).await
    }
}
