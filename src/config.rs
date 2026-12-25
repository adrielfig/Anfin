//! Settings, kept in a small text file beside the program.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The folder that plays, which is one of `folders`.
    pub folder: PathBuf,
    pub folders: Vec<PathBuf>,
    pub volume: u32,
    pub same_loudness: bool,
    pub crossfade: bool,
    pub shuffle: bool,
    pub resume_after_seconds: u32,
    pub pause_for_microphone: bool,
    pub pause_for_full_screen: bool,
    /// The day goes from one hour to the other, and may cross midnight.
    pub day_starts: u32,
    pub day_ends: u32,
    pub at_night: AtNight,
    /// The first keys of one of `shell::SHORTCUTS`, or "off".
    pub shortcuts: String,
    /// A code from `i18n`, or "auto" to follow Windows.
    pub language: String,
    pub ignored_apps: Vec<String>,
    pub ignored_notifications: Vec<String>,
    pub ignored_microphones: Vec<String>,
    pub last_song: Option<PathBuf>,
    pub last_position: f64,
}

/// What the sound of an app does to the music.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    Pause,
    IgnoreNotifications,
    Ignore,
}

/// What the music does outside the hours of the day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AtNight {
    Play,
    PlayQuietly,
    Pause,
}

impl Default for Config {
    fn default() -> Self {
        let home = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default());
        Config {
            folder: home.join("Music"),
            folders: vec![home.join("Music")],
            volume: 50,
            same_loudness: true,
            crossfade: true,
            shuffle: true,
            resume_after_seconds: 8,
            pause_for_microphone: true,
            pause_for_full_screen: true,
            day_starts: 8,
            day_ends: 22,
            at_night: AtNight::Play,
            shortcuts: "Ctrl+Alt+F9".into(),
            language: "auto".into(),
            ignored_apps: parse_names("AutumnDeck;FxSound;HasteClip;obs64"),
            ignored_notifications: Vec::new(),
            ignored_microphones: parse_names("HasteClip;obs64"),
            last_song: None,
            last_position: 0.0,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).map(|text| Self::parse(&text)).unwrap_or_default()
    }

    /// Settings that are missing or make no sense keep their default.
    fn parse(text: &str) -> Self {
        let mut c = Config::default();
        c.folders.clear();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "folder" if !value.is_empty() => c.folder = value.into(),
                "folders" => {
                    let folders = value.split('|').filter(|folder| !folder.is_empty());
                    c.folders = folders.map(PathBuf::from).collect();
                }
                "volume" => c.volume = value.parse().unwrap_or(c.volume).min(100),
                "same_loudness" => c.same_loudness = value != "0",
                "crossfade" => c.crossfade = value != "0",
                "shuffle" => c.shuffle = value != "0",
                "resume_after_seconds" => {
                    let seconds = value.parse().unwrap_or(c.resume_after_seconds);
                    c.resume_after_seconds = seconds.clamp(1, 3600);
                }
                "pause_for_microphone" => c.pause_for_microphone = value != "0",
                "pause_for_full_screen" => c.pause_for_full_screen = value != "0",
                "day_starts" => c.day_starts = value.parse().unwrap_or(c.day_starts).min(23),
                "day_ends" => c.day_ends = value.parse().unwrap_or(c.day_ends).min(23),
                "at_night" => {
                    c.at_night = match value {
                        "quiet" => AtNight::PlayQuietly,
                        "pause" => AtNight::Pause,
                        _ => AtNight::Play,
                    }
                }
                "shortcuts" => c.shortcuts = value.into(),
                "language" => c.language = value.into(),
                "ignored_apps" => c.ignored_apps = parse_names(value),
                "ignored_notifications" => c.ignored_notifications = parse_names(value),
                "ignored_microphones" => c.ignored_microphones = parse_names(value),
                "last_song" if !value.is_empty() => c.last_song = Some(value.into()),
                "last_position" => c.last_position = value.parse().unwrap_or(0.0),
                _ => {}
            }
        }
        if !c.folders.contains(&c.folder) {
            c.folders.push(c.folder.clone());
        }
        c
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, self.to_text())
    }

    fn to_text(&self) -> String {
        let folders: Vec<_> = self.folders.iter().map(|f| f.display().to_string()).collect();
        let at_night = match self.at_night {
            AtNight::Play => "play",
            AtNight::PlayQuietly => "quiet",
            AtNight::Pause => "pause",
        };
        let last_song = self.last_song.as_deref().unwrap_or(Path::new(""));
        [
            format!("folder={}", self.folder.display()),
            format!("folders={}", folders.join("|")),
            format!("volume={}", self.volume),
            format!("same_loudness={}", self.same_loudness as u8),
            format!("crossfade={}", self.crossfade as u8),
            format!("shuffle={}", self.shuffle as u8),
            format!("resume_after_seconds={}", self.resume_after_seconds),
            format!("pause_for_microphone={}", self.pause_for_microphone as u8),
            format!("pause_for_full_screen={}", self.pause_for_full_screen as u8),
            format!("day_starts={}", self.day_starts),
            format!("day_ends={}", self.day_ends),
            format!("at_night={at_night}"),
            format!("shortcuts={}", self.shortcuts),
            format!("language={}", self.language),
            format!("ignored_apps={}", self.ignored_apps.join(";")),
            format!("ignored_notifications={}", self.ignored_notifications.join(";")),
            format!("ignored_microphones={}", self.ignored_microphones.join(";")),
            format!("last_song={}", last_song.display()),
            format!("last_position={:.1}", self.last_position),
        ]
        .map(|line| line + "\r\n")
        .concat()
    }

    pub fn is_night(&self, hour: u32) -> bool {
        if self.day_starts < self.day_ends {
            hour < self.day_starts || hour >= self.day_ends
        } else {
            hour < self.day_starts && hour >= self.day_ends
        }
    }

    pub fn rule(&self, app: &str) -> Rule {
        if contains(&self.ignored_apps, app) {
            Rule::Ignore
        } else if contains(&self.ignored_notifications, app) {
            Rule::IgnoreNotifications
        } else {
            Rule::Pause
        }
    }

    pub fn set_rule(&mut self, app: &str, rule: Rule) {
        self.ignored_apps.retain(|name| !same(name, app));
        self.ignored_notifications.retain(|name| !same(name, app));
        match rule {
            Rule::Pause => {}
            Rule::IgnoreNotifications => self.ignored_notifications.push(app.into()),
            Rule::Ignore => self.ignored_apps.push(app.into()),
        }
    }

    pub fn toggle_microphone(&mut self, app: &str) {
        if contains(&self.ignored_microphones, app) {
            self.ignored_microphones.retain(|name| !same(name, app));
        } else {
            self.ignored_microphones.push(app.into());
        }
    }
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

pub fn contains(names: &[String], app: &str) -> bool {
    names.iter().any(|name| same(name, app))
}

/// Reads names separated by ";", with or without ".exe".
fn parse_names(value: &str) -> Vec<String> {
    let names = value.split(';').map(str::trim);
    names
        .map(|name| name.strip_suffix(".exe").unwrap_or(name).to_string())
        .filter(|name| !name.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_saving_and_loading() {
        let c = Config {
            folder: r"C:\Músicas\Calm = good".into(),
            folders: vec![r"D:\a;b".into(), r"C:\Músicas\Calm = good".into()],
            volume: 35,
            same_loudness: false,
            crossfade: false,
            shuffle: false,
            resume_after_seconds: 15,
            pause_for_microphone: false,
            pause_for_full_screen: false,
            day_starts: 20,
            day_ends: 6,
            at_night: AtNight::PlayQuietly,
            shortcuts: "off".into(),
            language: "es".into(),
            ignored_apps: vec!["HasteClip".into(), "My App".into()],
            ignored_notifications: vec!["Discord".into()],
            ignored_microphones: vec![],
            last_song: Some(r"C:\Músicas\a=b.mp3".into()),
            last_position: 61.5,
        };
        assert_eq!(Config::parse(&c.to_text()), c);
        assert_eq!(Config::parse(&Config::default().to_text()), Config::default());
    }

    #[test]
    fn bad_values_keep_the_defaults() {
        let c =
            Config::parse("volume=abc\nresume_after_seconds=0\njunk\nignored_apps=OBS64.exe; ;é");
        assert_eq!((c.volume, c.resume_after_seconds), (50, 1));
        assert_eq!(c.ignored_apps, ["OBS64", "é"]);
        assert_eq!(c.rule("obs64"), Rule::Ignore);
    }

    #[test]
    fn settings_from_before_there_were_folders_keep_theirs() {
        let c = Config::parse(r"folder=C:\Calm");
        assert_eq!(c.folders, [PathBuf::from(r"C:\Calm")]);
    }

    #[test]
    fn the_day_can_cross_midnight() {
        let night = |day_starts, day_ends, hour| {
            Config { day_starts, day_ends, ..Default::default() }.is_night(hour)
        };
        assert!(!night(8, 22, 8) && !night(8, 22, 21) && night(8, 22, 22) && night(8, 22, 7));
        assert!(!night(20, 6, 20) && !night(20, 6, 5) && night(20, 6, 6) && night(20, 6, 19));
        assert!((0..24).all(|hour| !night(8, 8, hour)));
    }

    #[test]
    fn an_app_has_one_rule_at_a_time() {
        let mut c = Config::default();
        for rule in [Rule::IgnoreNotifications, Rule::Ignore, Rule::Pause] {
            c.set_rule("Discord", rule);
            assert_eq!(c.rule("discord"), rule);
        }
        assert_eq!(c, Config::default());
    }
}
