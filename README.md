# EchoMusic 🎵

> AI Agent for professional music generation — one prompt, one song.

EchoMusic is a Rust-based AI agent that orchestrates LLMs and music generation APIs to produce professional-quality songs from natural language descriptions. Just provide a song title and category, and EchoMusic handles the rest: lyrics writing, content safety filtering, structural analysis, and audio generation.

---

## Table of Contents

- [Features](#features)
- [Architecture](#architecture)
- [Quick Start](#quick-start)
- [Configuration](#configuration)
- [CLI Usage](#cli-usage)
- [Music Generation Pipeline](#music-generation-pipeline)
- [Content Safety](#content-safety)
- [Project Structure](#project-structure)
- [Supported Providers](#supported-providers)
- [Development](#development)
- [Roadmap](#roadmap)
- [License](#license)

---

## Features

- 🤖 **Multi-LLM Support** — MiniMax (default), DeepSeek, extensible via trait
- 📝 **Professional Lyrics** — Structured output with verse/chorus/bridge, rhyme scheme, emotional arc
- 🎧 **Music Audio Generation** — MiniMax Music API integration for real audio output
- 🛡️ **Content Safety** — Built-in filter blocks pornography, gambling, drugs, violence, and hate speech
- 🏷️ **Style & Key Aware** — Generates tempo, key signature, and style tags alongside lyrics
- 🔄 **Hot Provider Swapping** — Switch LLM at runtime without restart
- ✅ **Clean by Default** — Mock generator for development without API keys
- 🧪 **Tested** — Unit tests for lyrics parsing and content filtering

---

## Architecture

```
┌──────────────────────────────────────────────────────────┐
│                      EchoAgent                            │
│  ┌─────────┐   ┌──────────────┐   ┌──────────────────┐  │
│  │  Config  │──▶│  LLM Provider │──▶│  Music Generator │  │
│  └─────────┘   │  (trait)      │   │  (trait)         │  │
│                ├──────────────┤   ├──────────────────┤  │
│                │ MiniMax      │   │ MiniMax Music API│  │
│                │ DeepSeek     │   │ Mock (dev)       │  │
│                │ (extensible) │   │ (extensible)     │  │
│                └──────────────┘   └──────────────────┘  │
│                                                           │
│  ┌──────────────────────────────────────────────────┐    │
│  │               MusicPipeline                        │    │
│  │   Lyrics Gen ──▶ ContentFilter ──▶ Audio Gen      │    │
│  └──────────────────────────────────────────────────┘    │
└──────────────────────────────────────────────────────────┘
```

---

## Quick Start

### Prerequisites

- Rust 1.85+ (edition 2021)
- MiniMax API Key (for LLM + music generation)
- DeepSeek API Key (optional, for LLM switching)

### Installation

```bash
git clone <your-repo-url>
cd EchoMusic/echo

# Copy and edit environment config
cp .env.example .env
# Edit .env with your API keys

# Build
cargo build --release

# Run
./target/release/echo generate -t "星辰大海" -c "流行"
```

### Quick Test (no API keys needed)

```bash
# The mock generator works without any API keys
cargo run -- generate -t "Starfall" -c "electronic"
# Output: lyrics only (mock audio URL), content filter still active
```

---

## Configuration

All configuration is done via environment variables (or `.env` file), prefixed with `ECHO_`:

| Variable | Required | Default | Description |
|---|---|---|---|
| `ECHO_MINIMAX_API_KEY` | **Yes** | — | MiniMax API key for LLM + music generation |
| `ECHO_MINIMAX_GROUP_ID` | No | — | MiniMax group ID (if applicable) |
| `ECHO_DEEPSEEK_API_KEY` | No | — | DeepSeek API key for LLM switching |
| `ECHO_DEFAULT_PROVIDER` | No | `minimax` | Default LLM: `minimax` or `deepseek` |
| `ECHO_MINIMAX_URL` | No | `https://api.minimax.chat` | MiniMax API base URL |
| `ECHO_DEEPSEEK_URL` | No | `https://api.deepseek.com` | DeepSeek API base URL |
| `RUST_LOG` | No | `echo=info,info` | Tracing log level |

Example `.env`:

```env
ECHO_DEFAULT_PROVIDER=minimax
ECHO_MINIMAX_API_KEY=eyJhbGciOi...
ECHO_MINIMAX_GROUP_ID=123456
ECHO_DEEPSEEK_API_KEY=sk-...
RUST_LOG=echo=info,info
```

---

## CLI Usage

```
echo [OPTIONS] <COMMAND>

Options:
  -p, --provider <PROVIDER>  LLM provider: minimax (default) | deepseek

Commands:
  generate   Generate a song by name and category
  chat       Chat with the AI music assistant
  status     Show current configuration
  help       Print this message or the help of the given subcommand(s)
```

### `generate`

```bash
echo generate [OPTIONS] --title <TITLE> --category <CATEGORY>

Options:
  -t, --title <TITLE>       Song title
  -c, --category <CATEGORY> Music category: pop, rock, r&b, electronic,
                            classical, hip-hop, folk, jazz, country, etc.
  -s, --style <STYLE>       Optional style hint (e.g., "电子+中国风+管弦乐")
  -o, --output <OUTPUT>     Output file prefix (default: output)
```

Examples:

```bash
# Basic generation
cargo run -- generate -t "星辰大海" -c "流行"

# With style hints
cargo run -- generate -t "Neon Rain" -c "electronic" -s "synthwave+retro+80s"

# Switch to DeepSeek
cargo run -- -p deepseek generate -t "樱花飘落" -c "民谣" -s "吉他+口琴"

# Custom output path
cargo run -- generate -t "Firebird" -c "rock" -o ./music/firebird
```

Output files:
- `{output}.txt` — Full lyrics with structure markers
- `{output}.mp3` — Generated audio (if API key configured)

### `chat`

```bash
echo chat [OPTIONS] --prompt <PROMPT>

Options:
  -p, --prompt <PROMPT>  Your message or question
```

Examples:

```bash
cargo run -- chat -p "What chord progression works best for a sad ballad?"
cargo run -- chat -p "推荐几种适合中国风的编曲元素"
```

### `status`

```bash
cargo run -- status
# Displays: current provider, connection status
```

---

## Music Generation Pipeline

The pipeline runs in three stages:

### Stage 1 — Lyrics Generation (LLM)

The LLM receives a detailed system prompt instructing it to write professional lyrics with:

- Clear structure: `[Intro] → [Verse] → [Chorus] → [Bridge] → [Outro]`
- Natural rhyme scheme
- Emotional arc and dynamics
- Memorable chorus hook
- Singable syllable counts
- Strict content policy compliance

Output is parsed into a structured `Song` object with title, category, style tags, tempo, key signature, and section breakdown.

### Stage 2 — Content Safety Filter

The `ContentFilter` scans every line for policy violations. See [Content Safety](#content-safety) for details.

If violations are found, the pipeline **aborts with a clear error** — it does not silently sanitize or rewrite, ensuring full transparency.

### Stage 3 — Music Audio Generation

The structured `Song` is sent to the music generation API (MiniMax Music) with:

- Full lyrics
- Style tags
- Tempo (BPM)
- Key signature
- Desired audio format (mp3)

The API returns audio data or a download URL.

---

## Content Safety

EchoMusic implements a **defense-in-depth** content safety strategy:

### Layer 1 — Prompt Engineering

The lyrics generation system prompt explicitly instructs the LLM to avoid:

- ❌ Pornography / sexual content
- ❌ Gambling
- ❌ Drugs / substance abuse
- ❌ Violence and gore
- ❌ Political extremism
- ❌ Profanity and slurs

### Layer 2 — Keyword Blacklist

100+ blacklisted keywords across categories (Chinese + English):

| Category | Examples |
|---|---|
| Pornography | 色情, 淫秽, sex, porn, nude, onlyfans |
| Gambling | 赌博, 赌场, casino, gamble, bet365 |
| Drugs | 毒品, 海洛因, cocaine, heroin, meth |
| Violence | 恐怖主义, 斩首, 屠杀 |
| Profanity | 操你, fuck, shit |

### Layer 3 — Fuzzy Pattern Matching

Regex patterns catch obfuscation attempts like:

- `色 情`, `色*情`, `色·情` → caught by `色[\s*·.\-]*情`
- `毒 品`, `毒*品` → caught by `毒[\s*·.\-]*品`

---

## Project Structure

```
echo/
├── Cargo.toml                  # Dependencies: tokio, reqwest, clap, serde, etc.
├── .env.example                # Environment config template
├── .gitignore
└── src/
    ├── main.rs                 # CLI (clap derive), async main
    ├── config.rs               # Env-based config with dotenvy
    ├── agent.rs                # EchoAgent: orchestration, provider management
    ├── llm/
    │   ├── mod.rs              # LlmProvider trait, Message, LlmResponse, factory
    │   ├── minimax.rs          # MiniMax abab7-chat provider
    │   └── deepseek.rs         # DeepSeek deepseek-chat provider
    └── music/
        ├── mod.rs              # MusicPipeline, Song, GeneratedMusic
        ├── lyrics.rs           # Lyrics generation + structured parsing
        ├── filter.rs           # Content safety filter (keywords + regex)
        └── generator.rs        # MusicGenerator trait + MiniMax Music + Mock
```

---

## Supported Providers

### LLM Providers

| Provider | Model | API |
|---|---|---|
| MiniMax | abab7-chat | `/v1/text/chatcompletion_v2` |
| DeepSeek | deepseek-chat | `/v1/chat/completions` |

Adding a new provider is straightforward — implement `LlmProvider` trait (3 methods) and register in the factory function.

### Music Generators

| Generator | API | Description |
|---|---|---|
| MiniMax Music | `/v1/music/generation` | Real audio generation via MiniMax |
| Mock | — | Development/testing, returns placeholder data |

Adding a new music generator — implement `MusicGenerator` trait (2 methods).

---

## Development

### Running Tests

```bash
cargo test                      # All tests
cargo test -- music::filter     # Only content filter tests
cargo test -- music::lyrics     # Only lyrics parsing tests
```

### Logging

Set `RUST_LOG` for different verbosity:

```bash
RUST_LOG=echo=debug cargo run -- generate -t "test" -c "pop"
RUST_LOG=trace cargo run -- status
```

### Linting & Formatting

```bash
cargo fmt --check
cargo clippy -- -D warnings
```

### Adding a New LLM Provider

1. Create `src/llm/your_provider.rs`
2. Implement `LlmProvider` trait
3. Register in `src/llm/mod.rs` factory function

```rust
// src/llm/mod.rs
"your_provider" => Ok(Box::new(your_provider::YourProvider::new(config)?)),
```

### Adding a New Music Generator

1. Create struct in `src/music/generator.rs` (or new file)
2. Implement `MusicGenerator` trait
3. Wire up in `src/agent.rs` `create_generator()` method

---

## Roadmap

- [ ] Suno API integration
- [ ] Udio API integration
- [ ] Streaming audio output
- [ ] Interactive REPL mode
- [ ] Music theory validation (detect key/lyrics mismatch)
- [ ] Multi-language lyrics support
- [ ] Style transfer between songs
- [ ] Batch generation from CSV/playlist
- [ ] Web UI frontend
- [ ] WASM build for browser

---

## License

MIT
