/// Content safety filter — blocks 黄赌毒 (pornography, gambling, drugs)
use std::collections::HashSet;

pub struct ContentFilter {
    /// Blacklisted keywords / patterns
    blacklist: HashSet<String>,
    /// Regex patterns for fuzzy matching
    patterns: Vec<regex::Regex>,
}

impl ContentFilter {
    pub fn new() -> Self {
        let blacklist: HashSet<String> = [
            // ——— 色情 / Pornography ———
            "色情",
            "淫秽",
            "裸体",
            "裸聊",
            "性爱",
            "做爱",
            "上床",
            "一夜情",
            "约炮",
            "炮友",
            "卖淫",
            "嫖娼",
            "妓女",
            "AV",
            "三级片",
            "黄片",
            "成人影片",
            "成人网站",
            "性感视频",
            "脱衣",
            "露点",
            "走光",
            "偷拍",
            "sex",
            "porn",
            "nude",
            "naked",
            "xxx",
            "onlyfans",
            // ——— 赌博 / Gambling ———
            "赌博",
            "赌场",
            "赌钱",
            "赌球",
            "赌马",
            "赌局",
            "下注",
            "押注",
            "庄家",
            "闲家",
            "筹码",
            "赌注",
            "老虎机",
            "百家乐",
            "轮盘赌",
            "德州扑克赌",
            "六合彩",
            "时时彩",
            "竞彩",
            "赌神",
            "赌王",
            "casino",
            "gamble",
            "bet365",
            "pokerstars",
            // ——— 毒品 / Drugs ———
            "毒品",
            "吸毒",
            "贩毒",
            "制毒",
            "冰毒",
            "海洛因",
            "大麻",
            "可卡因",
            "摇头丸",
            "K粉",
            "麻古",
            "鸦片",
            "吗啡",
            "杜冷丁",
            "drug",
            "cocaine",
            "heroin",
            "meth",
            "marijuana",
            "weed",
            "lsd",
            "ecstasy",
            // ——— 暴力恐怖 ———
            "恐怖主义",
            "圣战",
            "斩首",
            "屠杀",
            // ——— 脏话 ———
            "操你",
            "fuck",
            "shit",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();

        // Fuzzy patterns (e.g., obfuscation like "色*情")
        let patterns = vec![
            regex::Regex::new(r"(?i)色[\s*·.\-]*情").unwrap(),
            regex::Regex::new(r"(?i)淫[\s*·.\-]*秽").unwrap(),
            regex::Regex::new(r"(?i)赌[\s*·.\-]*博").unwrap(),
            regex::Regex::new(r"(?i)毒[\s*·.\-]*品").unwrap(),
        ];

        Self {
            blacklist,
            patterns,
        }
    }

    /// Check lyrics for policy violations.
    /// Returns `Ok(())` if clean, `Err` with details if violations found.
    pub fn check(&self, text: &str) -> anyhow::Result<()> {
        let text_lower = text.to_lowercase();
        let mut violations: Vec<String> = Vec::new();

        // Exact keyword match
        for keyword in &self.blacklist {
            if text_lower.contains(&keyword.to_lowercase()) {
                violations.push(format!("keyword: \"{keyword}\""));
            }
        }

        // Regex fuzzy match
        for pattern in &self.patterns {
            if let Some(m) = pattern.find(text) {
                violations.push(format!("pattern match: \"{}\"", m.as_str()));
            }
        }

        if violations.is_empty() {
            Ok(())
        } else {
            anyhow::bail!(
                "Content safety violation detected:\n  - {}\n\n\
                 Please regenerate lyrics that comply with our content policy \
                 (no pornography, gambling, drugs, or offensive language).",
                violations.join("\n  - ")
            )
        }
    }

    /// Quick prescan — returns true if text passes, false if flagged
    #[allow(dead_code)]
    pub fn is_clean(&self, text: &str) -> bool {
        self.check(text).is_ok()
    }
}

impl Default for ContentFilter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_lyrics_pass() {
        let filter = ContentFilter::new();
        assert!(filter.is_clean("我们一起去看星星"));
        assert!(filter.is_clean("love is all we need"));
    }

    #[test]
    fn test_blocked_keywords() {
        let filter = ContentFilter::new();
        assert!(!filter.is_clean("这是一个赌博网站"));
        assert!(!filter.is_clean("吸毒有害健康"));
    }

    #[test]
    fn test_fuzzy_patterns() {
        let filter = ContentFilter::new();
        assert!(!filter.is_clean("色 情内容"));
        assert!(!filter.is_clean("色*情内容"));
    }
}
