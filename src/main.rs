mod agent;
mod config;
mod llm;
mod music;

use clap::{Parser, Subcommand};
use music::generator::MusicGeneratorKind;

/// EchoMusic — AI Agent for professional music generation
#[derive(Parser)]
#[command(name = "echo", about = "AI-powered professional music generation")]
struct Cli {
    #[command(subcommand)]
    command: Command,

    /// LLM provider: minimax (default) | deepseek
    #[arg(short, long, default_value = "minimax")]
    provider: String,

    /// Music generator: minimax | stable-audio | huggingface | replicate | mock
    #[arg(short = 'g', long, default_value = "minimax")]
    generator: MusicGeneratorKind,
}

#[derive(Subcommand)]
enum Command {
    /// Generate a song — lyrics via LLM, then audio via music generator
    Generate {
        #[arg(short, long)]
        title: String,
        #[arg(short, long)]
        category: String,
        #[arg(short, long)]
        style: Option<String>,
        /// Output file name prefix (saved to music/ directory)
        #[arg(short, long, default_value = "output")]
        output: String,
    },

    /// Show current configuration
    Status,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "echo=info,info".to_string()),
        )
        .init();

    let cli = Cli::parse();

    let config = match config::Config::load() {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Failed to load config: {e}");
            eprintln!(
                "\n🔧 Set environment variables in .env:\n\
                   ECHO_MINIMAX_API_KEY     (MiniMax LLM + music)\n\
                   ECHO_DEEPSEEK_API_KEY    (DeepSeek LLM)\n\
                   ECHO_STABLE_AUDIO_API_KEY (Stability AI music)\n\
                   ECHO_HUGGINGFACE_API_KEY  (HuggingFace music)\n\
                   ECHO_REPLICATE_API_KEY    (Replicate music)\n"
            );
            std::process::exit(1);
        }
    };

    let agent = agent::EchoAgent::new(config, Some(&cli.provider))?;

    match cli.command {
        Command::Generate {
            title,
            category,
            style,
            output,
        } => {
            let out_dir = std::path::Path::new("music");
            std::fs::create_dir_all(out_dir)?;

            let safe_name = sanitize_filename(&output);
            let lyrics_path = out_dir.join(format!("{safe_name}.txt"));
            let audio_path = out_dir.join(format!("{safe_name}.mp3"));

            println!("╔══════════════════════════════════════════╗");
            println!("║       🎵 EchoMusic Generator 🎵         ║");
            println!("╠══════════════════════════════════════════╣");
            println!("║  Title:     {title:<30} ║");
            println!("║  Category:  {category:<30} ║");
            println!("║  LLM:       {:<30} ║", agent.current_provider());
            println!(
                "║  Generator: {:<30} ║",
                format!("{:?}", cli.generator).to_lowercase()
            );
            println!("║  Output:    music/{safe_name}.*            ║");
            println!("╚══════════════════════════════════════════╝\n");

            // Step 1: Generate lyrics
            println!("─── 📝 Step 1/2: Lyrics via {}...", agent.current_provider());
            let song = match agent
                .generate_lyrics(&title, &category, style.as_deref())
                .await
            {
                Ok(s) => {
                    println!("   ✅ {}-line lyrics | {} | {} | {}",
                        s.lyrics.lines().count(), s.key, s.tempo, s.structure);
                    s
                }
                Err(e) => {
                    eprintln!("\n❌ Lyrics failed: {e:#}");
                    std::process::exit(1);
                }
            };

            std::fs::write(&lyrics_path, &song.lyrics)?;
            println!("   💾 Saved → {}\n", lyrics_path.display());

            // Show lyrics
            println!("{}", song.lyrics);
            println!();

            // Step 2: Generate audio
            println!(
                "─── 🎧 Step 2/2: Audio via {:?}...",
                cli.generator
            );
            match agent.generate_music(&song, Some(cli.generator)).await {
                Ok(result) => {
                    if let Some(ref data) = result.audio_data {
                        std::fs::write(&audio_path, data)?;
                        println!("   ✅ Audio saved → {} ({:.1}s)",
                            audio_path.display(), result.duration_secs);
                    }
                    if let Some(ref url) = result.audio_url {
                        println!("   🔗 URL: {url}");
                    }
                    println!("\n✨ Done!");
                }
                Err(e) => {
                    println!(
                        "   ⚠️  Audio skipped: {}",
                        format!("{e:#}").lines().next().unwrap_or("API error")
                    );
                    println!("\n✨ Lyrics ready! Audio needs a working API key.");
                }
            }
        }

        Command::Status => {
            println!("╔══════════════════════════════════════════╗");
            println!("║       EchoMusic Agent Status            ║");
            println!("╠══════════════════════════════════════════╣");
            println!("║  LLM:       {:<30} ║", agent.current_provider());
            println!("║  Generator: {:<30} ║", format!("{:?}", cli.generator));
            println!("║  Output:    music/                        ║");
            println!("╚══════════════════════════════════════════╝");
        }
    }

    Ok(())
}

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            other => other,
        })
        .collect()
}
