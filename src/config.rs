//! Settings, kept in a small text file beside the program.

use crate::i18n::Lang;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub folder: PathBuf,
    pub volume: u32,
    pub shuffle: bool,
    pub resume_after_s: u32,
    /// None follows the language of Windows.
    pub language: Option<Lang>,
    /// Apps never taken for other media.
    pub ignored: Vec<String>,
    /// Apps with only their short sounds (notifications) ignored.
    pub short_ignored: Vec<String>,
}

/// What an app's sound does to the music.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    Pause,
    IgnoreShort,
    Ignore,
}

impl Default for Config {
    fn default() -> Self {
        let home = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default());
        Config {
            folder: home.join("Music"),
            volume: 50,
            shuffle: true,
            resume_after_s: 8,
            language: None,
            // Apps known to capture the PC's audio. Others are found while running.
            ignored: ["AutumnDeck", "FxSound", "HasteClip", "obs64"].map(String::from).to_vec(),
            short_ignored: Vec::new(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).map(|t| Self::parse(&t)).unwrap_or_default()
    }

    /// Lines that are missing or make no sense keep their default.
    fn parse(text: &str) -> Self {
        let mut c = Config::default();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let value = value.trim();
            match key.trim() {
                "folder" if !value.is_empty() => c.folder = value.into(),
                "volume" => c.volume = value.parse().unwrap_or(c.volume).min(100),
                "shuffle" => c.shuffle = value != "0",
                "resume_after_seconds" => {
                    c.resume_after_s = value.parse().unwrap_or(c.resume_after_s).clamp(1, 3600)
                }
                "language" => c.language = Lang::from_code(value),
                "ignored_apps" => c.ignored = names(value),
                "ignored_notifications" => c.short_ignored = names(value),
                _ => {}
            }
        }
        c
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, self.to_text())
    }

    fn to_text(&self) -> String {
        format!(
            "folder={}\r\nvolume={}\r\nshuffle={}\r\nresume_after_seconds={}\r\nlanguage={}\r\nignored_apps={}\r\nignored_notifications={}\r\n",
            self.folder.display(),
            self.volume,
            self.shuffle as u8,
            self.resume_after_s,
            self.language.map_or("auto", Lang::code),
            self.ignored.join(";"),
            self.short_ignored.join(";")
        )
    }

    pub fn rule(&self, name: &str) -> Rule {
        let has = |list: &[String]| list.iter().any(|n| same(n, name));
        if has(&self.ignored) {
            Rule::Ignore
        } else if has(&self.short_ignored) {
            Rule::IgnoreShort
        } else {
            Rule::Pause
        }
    }

    pub fn set_rule(&mut self, name: &str, rule: Rule) {
        self.ignored.retain(|n| !same(n, name));
        self.short_ignored.retain(|n| !same(n, name));
        match rule {
            Rule::Pause => {}
            Rule::IgnoreShort => self.short_ignored.push(name.to_string()),
            Rule::Ignore => self.ignored.push(name.to_string()),
        }
    }
}

pub fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn names(value: &str) -> Vec<String> {
    value.split(';').map(clean_name).filter(|n| !n.is_empty()).collect()
}

fn clean_name(raw: &str) -> String {
    let name = raw.trim();
    match name.len().checked_sub(4).and_then(|at| name.split_at_checked(at)) {
        Some((front, ext)) if ext.eq_ignore_ascii_case(".exe") => front.to_string(),
        _ => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_a_round_trip() {
        let c = Config {
            folder: r"C:\Músicas\Calm = good".into(),
            volume: 35,
            shuffle: false,
            resume_after_s: 15,
            language: Some(Lang::Spanish),
            ignored: vec!["HasteClip".into(), "My App".into()],
            short_ignored: vec!["Discord".into()],
        };
        assert_eq!(Config::parse(&c.to_text()), c);
        assert_eq!(Config::parse(&Config::default().to_text()), Config::default());
    }

    #[test]
    fn bad_values_keep_the_defaults() {
        let c = Config::parse("volume=abc\nresume_after_seconds=0\njunk\nlanguage=xx\nignored_apps=OBS64.exe; ;é");
        assert_eq!((c.volume, c.resume_after_s, c.language), (50, 1, None));
        assert_eq!(c.ignored, ["OBS64", "é"]);
        assert_eq!(c.rule("obs64"), Rule::Ignore);
    }

    #[test]
    fn an_app_has_one_rule_at_a_time() {
        let mut c = Config::default();
        for rule in [Rule::IgnoreShort, Rule::Ignore, Rule::Pause, Rule::IgnoreShort] {
            c.set_rule("Discord", rule);
            assert_eq!(c.rule("discord"), rule);
        }
        assert_eq!(c.short_ignored, ["Discord"]);
        assert_eq!(c.rule("HasteClip"), Rule::Ignore);
    }
}
