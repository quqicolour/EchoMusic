use super::Song;
/// Lyrics generation — uses LLM to write professional-quality lyrics
use crate::llm::{LlmProvider, Message};

/// Prompt template for professional lyrics generation
const LYRIC_SYSTEM_PROMPT: &str = r#"你是一位世界顶级的专业音乐创作人，精通流行、摇滚、民谣、电子、R&B、古典、嘻哈等所有音乐类型。

你需要为用户创作一首专业级别的歌词。要求：

## 核心要求
1. **专业结构**：必须有清晰的段落结构（intro → verse → chorus → verse → bridge → chorus → outro）
2. **韵律工整**：押韵自然流畅，不强行押韵但也不放飞自我
3. **情感层次**：歌词要有情绪的推进和起伏
4. **记忆点**：副歌（chorus）必须有洗脑的记忆点/金句
5. **可唱性**：歌词必须适合演唱，音节数自然流畅，不会出现拗口或无法唱出的句子

## 严格禁止
- ❌ 任何与色情相关的内容
- ❌ 任何与赌博相关的内容
- ❌ 任何与毒品、药物滥用相关的内容
- ❌ 任何暴力、血腥、恐怖内容
- ❌ 任何政治敏感内容
- ❌ 脏话、侮辱性语言

## 输出格式
请严格按以下格式输出：

[TITLE]: 歌曲名
[CATEGORY]: 音乐分类
[STYLE]: 风格标签1, 风格标签2, 风格标签3
[TEMPO]: BPM速度
[KEY]: 调性（如 C major, A minor）

[LYRICS]
（歌词内容，标注段落名如 [Intro] [Verse 1] [Chorus] [Bridge] [Outro]）

请确保：
- 歌词与伴奏严格对应，每个段落标注清晰
- 中文歌词为主，可以适当使用英文
- 每行歌词的音节数大致均匀，方便配曲
"#;

pub async fn generate_lyrics(
    llm: &dyn LlmProvider,
    title: &str,
    category: &str,
    style_hint: Option<&str>,
) -> anyhow::Result<Song> {
    let style_part = style_hint
        .map(|s| format!("\n音乐风格参考：{s}"))
        .unwrap_or_default();

    let user_prompt = format!(
        "请为我创作一首歌曲：\n歌曲名：{title}\n音乐分类：{category}{style_part}\n\n请务必严格遵守系统提示中的所有要求。"
    );

    let messages = &[
        Message::system(LYRIC_SYSTEM_PROMPT),
        Message::user(&user_prompt),
    ];

    let response = llm.chat(messages, Some(0.85), Some(4096)).await?;
    parse_lyrics_response(&response.content, title, category)
}

/// Parse LLM response into a structured Song
fn parse_lyrics_response(
    raw: &str,
    fallback_title: &str,
    fallback_category: &str,
) -> anyhow::Result<Song> {
    let mut title = fallback_title.to_string();
    let mut category = fallback_category.to_string();
    let mut style_tags = Vec::new();
    let mut tempo = String::new();
    let mut key = String::new();
    let mut lyrics = String::new();
    let mut structure = String::new();
    let mut in_lyrics = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if in_lyrics {
                lyrics.push('\n');
            }
            continue;
        }

        if trimmed.starts_with("[TITLE]:") || trimmed.starts_with("[TITLE]：") {
            title = trimmed
                .split_once(':')
                .or_else(|| trimmed.split_once('：'))
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or(title);
        } else if trimmed.starts_with("[CATEGORY]:") || trimmed.starts_with("[CATEGORY]：") {
            category = trimmed
                .split_once(':')
                .or_else(|| trimmed.split_once('：'))
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or(category);
        } else if trimmed.starts_with("[STYLE]:") || trimmed.starts_with("[STYLE]：") {
            style_tags = trimmed
                .split_once(':')
                .or_else(|| trimmed.split_once('：'))
                .map(|(_, v)| v.split(',').map(|s| s.trim().to_string()).collect())
                .unwrap_or_default();
        } else if trimmed.starts_with("[TEMPO]:") || trimmed.starts_with("[TEMPO]：") {
            tempo = trimmed
                .split_once(':')
                .or_else(|| trimmed.split_once('：'))
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or_default();
        } else if trimmed.starts_with("[KEY]:") || trimmed.starts_with("[KEY]：") {
            key = trimmed
                .split_once(':')
                .or_else(|| trimmed.split_once('：'))
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or_default();
        } else if trimmed.eq_ignore_ascii_case("[LYRICS]") || trimmed.starts_with("[LYRICS]") {
            in_lyrics = true;
        } else if in_lyrics {
            lyrics.push_str(trimmed);
            lyrics.push('\n');

            // Extract structure markers
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                if !structure.is_empty() {
                    structure.push_str(" → ");
                }
                structure.push_str(&trimmed[1..trimmed.len() - 1]);
            }
        }
    }

    let lyrics = lyrics.trim().to_string();

    if lyrics.is_empty() {
        anyhow::bail!("LLM returned empty lyrics");
    }

    Ok(Song {
        title,
        category,
        lyrics,
        style_tags,
        tempo,
        key,
        structure,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_lyrics() {
        let raw = r#"[TITLE]: 星辰大海
[CATEGORY]: 流行
[STYLE]: 流行摇滚, 电子, 中国风
[TEMPO]: 128 BPM
[KEY]: D major

[LYRICS]
[Intro]
星光洒落在大地上

[Verse 1]
我曾迷失在黑夜中
找不到回家的方向

[Chorus]
我要奔向那星辰大海
追逐属于我的光"#;

        let song = parse_lyrics_response(raw, "test", "pop").unwrap();
        assert_eq!(song.title, "星辰大海");
        assert_eq!(song.category, "流行");
        assert_eq!(song.style_tags, vec!["流行摇滚", "电子", "中国风"]);
        assert_eq!(song.tempo, "128 BPM");
        assert_eq!(song.key, "D major");
        assert_eq!(song.structure, "Intro → Verse 1 → Chorus");
        assert!(song.lyrics.contains("星辰大海"));
    }
}
