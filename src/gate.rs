//! Decides when the music may play. It only looks at snapshots, so it can be tested without audio.
//!
//! Apps that capture the PC's audio seem to play whatever is playing, our music included. Taking
//! that for other media would stop and start the music forever, so an app that starts and stops
//! together with us is reported as an echo, to be ignored.

use crate::config::{AtNight, Config, Rule, contains};
use crate::monitor::Snapshot;
use std::collections::HashMap;

const AUDIBLE: f32 = 0.001;
const PAUSE_AFTER_MS: u64 = 600;
/// Longer than for sounds, because Alt+Tab and screenshots also cover the screen for a moment.
const PAUSE_AFTER_FULL_SCREEN_MS: u64 = 2000;

const ECHO_START_MS: u64 = 700;
const ECHO_STOP_MS: u64 = 1500;
const ECHO_STRIKES: u32 = 2;

/// With only its notifications ignored, an app counts after this much sound...
const LONG_SOUND_MS: u64 = 4000;
/// ...and until this much is used up again, at a third of the speed, to outlast pauses in speech.
const LONG_SOUND_MAX_MS: u64 = 6000;

/// Limits the time between two snapshots, for when the PC sleeps.
const MAX_STEP_MS: u64 = 1000;

#[derive(Clone, Debug, PartialEq)]
pub enum Reason {
    Night,
    Sound(String),
    Microphone(String),
    FullScreen(String),
}

#[derive(Default)]
struct App {
    audible_since: Option<u64>,
    sound_ms: u64,
    long_sound: bool,
    echo_suspect: bool,
    echo_strikes: u32,
}

#[derive(Default)]
pub struct Gate {
    pub playing: bool,
    pub paused_by: Option<Reason>,
    apps: HashMap<String, App>,
    updated_at: Option<u64>,
    busy_ms: u64,
    quiet_ms: u64,
    own_since: Option<u64>,
    own_silent_since: Option<u64>,
}

impl Gate {
    /// Takes the time in milliseconds. Returns an app found to be an echo of our music.
    pub fn update(&mut self, now: u64, snapshot: &Snapshot, config: &Config) -> Option<String> {
        let step = self.updated_at.map_or(0, |at| (now - at).min(MAX_STEP_MS));
        self.updated_at = Some(now);
        self.track_sounds(now, step, snapshot);
        let reason = self.reason_to_pause(snapshot, config);

        if self.playing {
            let limit = match reason {
                Some(Reason::FullScreen(_)) => PAUSE_AFTER_FULL_SCREEN_MS,
                _ => PAUSE_AFTER_MS,
            };
            self.busy_ms = if reason.is_some() { self.busy_ms + step } else { 0 };
            if self.busy_ms >= limit {
                self.playing = false;
                self.paused_by = reason;
                self.quiet_ms = 0;
                self.mark_echo_suspects(config);
            }
            return None;
        }

        let echo = self.find_echo(now);
        if reason.is_some() {
            self.paused_by = reason;
            self.quiet_ms = 0;
        } else {
            self.quiet_ms = self.quiet_ms.saturating_add(step);
            if self.quiet_ms >= config.resume_after_seconds as u64 * 1000 {
                self.playing = true;
                self.paused_by = None;
                self.busy_ms = 0;
                self.own_since = None;
            }
        }
        echo
    }

    /// Skips the wait: the music returns as soon as nothing is in the way.
    pub fn play_soon(&mut self) {
        if !self.playing {
            self.quiet_ms = u64::MAX;
        }
    }

    fn track_sounds(&mut self, now: u64, step: u64, snapshot: &Snapshot) {
        let is_audible =
            |name: &str| snapshot.apps.iter().any(|a| a.name == name && a.peak > AUDIBLE);
        for level in &snapshot.apps {
            if !self.apps.contains_key(&level.name) {
                self.apps.insert(level.name.clone(), App::default());
            }
        }
        for (name, app) in &mut self.apps {
            if is_audible(name) {
                app.audible_since.get_or_insert(now);
                app.sound_ms = (app.sound_ms + step).min(LONG_SOUND_MAX_MS);
            } else {
                app.audible_since = None;
                app.sound_ms = app.sound_ms.saturating_sub(step.div_ceil(3));
            }
            app.long_sound = app.sound_ms >= LONG_SOUND_MS || (app.long_sound && app.sound_ms > 0);
        }
        if snapshot.own_peak > AUDIBLE {
            self.own_since.get_or_insert(now);
            self.own_silent_since = None;
        } else {
            self.own_silent_since.get_or_insert(now);
        }
    }

    fn reason_to_pause(&self, snapshot: &Snapshot, config: &Config) -> Option<Reason> {
        if config.at_night == AtNight::Pause && config.is_night(snapshot.hour) {
            return Some(Reason::Night);
        }
        if config.pause_for_microphone {
            let mut users = snapshot.microphone_users.iter();
            if let Some(app) = users.find(|app| !contains(&config.ignored_microphones, app)) {
                return Some(Reason::Microphone(app.clone()));
            }
        }
        if config.pause_for_full_screen
            && let Some(app) = &snapshot.full_screen_app
        {
            return Some(Reason::FullScreen(app.clone()));
        }
        let sounding = self.apps.iter().filter(|(name, app)| is_media(name, app, config));
        sounding.map(|(name, _)| name).min().map(|name| Reason::Sound(name.clone()))
    }

    fn mark_echo_suspects(&mut self, config: &Config) {
        for (name, app) in &mut self.apps {
            if is_media(name, app, config) {
                app.echo_suspect = match (self.own_since, app.audible_since) {
                    (Some(own), Some(app)) => own.abs_diff(app) <= ECHO_START_MS,
                    _ => false,
                };
                if !app.echo_suspect {
                    app.echo_strikes = 0;
                }
            }
        }
    }

    fn find_echo(&mut self, now: u64) -> Option<String> {
        let silent_since = self.own_silent_since?;
        let mut echo = None;
        for (name, app) in self.apps.iter_mut().filter(|(_, app)| app.echo_suspect) {
            if app.audible_since.is_none() {
                app.echo_suspect = false;
                app.echo_strikes += 1;
                if app.echo_strikes >= ECHO_STRIKES {
                    app.echo_strikes = 0;
                    echo = Some(name.clone());
                }
            } else if now - silent_since > ECHO_STOP_MS {
                app.echo_suspect = false;
                app.echo_strikes = 0;
            }
        }
        echo
    }
}

fn is_media(name: &str, app: &App, config: &Config) -> bool {
    match config.rule(name) {
        Rule::Pause => app.audible_since.is_some(),
        Rule::IgnoreNotifications => app.long_sound,
        Rule::Ignore => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monitor::AppLevel;

    /// A pretend PC, where the `mirrors` are apps that capture audio and repeat whatever plays.
    struct Pc {
        gate: Gate,
        config: Config,
        now: u64,
        mirrors: Vec<&'static str>,
        microphone: Vec<&'static str>,
        full_screen: Option<&'static str>,
        hour: u32,
        switches: u32,
        echoes: Vec<String>,
    }

    impl Pc {
        fn new(mirrors: &[&'static str]) -> Self {
            let mut config = Config::default();
            config.set_rule("Discord", Rule::IgnoreNotifications);
            Pc {
                gate: Gate::default(),
                config,
                now: 0,
                mirrors: mirrors.to_vec(),
                microphone: vec![],
                full_screen: None,
                hour: 12,
                switches: 0,
                echoes: vec![],
            }
        }

        /// A PC where the music is already playing.
        fn playing(mirrors: &[&'static str]) -> Self {
            let mut pc = Pc::new(mirrors);
            pc.silence(10_000);
            assert!(pc.gate.playing);
            pc.switches = 0;
            pc
        }

        fn silence(&mut self, ms: u64) {
            self.sound(ms, "", |_| false);
        }

        /// Runs for a while with `app` making sound whenever `sounds` says so.
        fn sound(&mut self, ms: u64, app: &str, sounds: impl Fn(u64) -> bool) {
            let end = self.now + ms;
            while self.now < end {
                let was_playing = self.gate.playing;
                let own_peak: f32 = if was_playing { 0.05 } else { 0.0 };
                let peak = if sounds(self.now) { 0.2 } else { 0.0 };
                let mut apps = vec![AppLevel { name: app.to_string(), peak }];
                apps.extend(
                    self.mirrors.iter().map(|mirror| AppLevel {
                        name: mirror.to_string(),
                        peak: own_peak.max(peak),
                    }),
                );
                let snapshot = Snapshot {
                    apps,
                    own_peak,
                    microphone_users: self.microphone.iter().map(|m| m.to_string()).collect(),
                    full_screen_app: self.full_screen.map(String::from),
                    hour: self.hour,
                    ..Default::default()
                };
                if let Some(echo) = self.gate.update(self.now, &snapshot, &self.config) {
                    self.config.set_rule(&echo, Rule::Ignore);
                    self.echoes.push(echo);
                }
                self.switches += (self.gate.playing != was_playing) as u32;
                self.now += 200;
            }
        }
    }

    #[test]
    fn plays_only_after_the_silence() {
        let mut pc = Pc::new(&[]);
        pc.silence(7800);
        assert!(!pc.gate.playing);
        pc.silence(600);
        assert!(pc.gate.playing);
    }

    #[test]
    fn pauses_for_media_and_returns() {
        let mut pc = Pc::playing(&[]);
        pc.sound(60_000, "vivaldi", |_| true);
        assert_eq!(pc.gate.paused_by, Some(Reason::Sound("vivaldi".into())));
        pc.silence(9000);
        assert!(pc.gate.playing);
        assert_eq!(pc.switches, 2);
        assert!(pc.echoes.is_empty());
    }

    #[test]
    fn a_very_short_sound_does_not_pause() {
        let mut pc = Pc::playing(&[]);
        pc.sound(400, "vivaldi", |_| true);
        pc.silence(5000);
        assert_eq!(pc.switches, 0);
    }

    #[test]
    fn a_quiet_scene_does_not_bring_the_music_back() {
        let mut pc = Pc::new(&[]);
        pc.sound(120_000, "vlc", |t| t % 10_000 < 5000);
        assert_eq!(pc.switches, 0);
    }

    #[test]
    fn known_capture_apps_do_not_interrupt_but_media_does() {
        let mut pc = Pc::playing(&["hasteclip", "FxSound"]);
        pc.silence(600_000);
        assert_eq!(pc.switches, 0);
        pc.sound(5000, "vivaldi", |_| true);
        assert_eq!(pc.gate.paused_by, Some(Reason::Sound("vivaldi".into())));
        pc.silence(9000);
        assert!(pc.gate.playing);
    }

    #[test]
    fn an_unknown_capture_app_is_found() {
        let mut pc = Pc::new(&["NewRecorder"]);
        pc.silence(300_000);
        assert_eq!(pc.echoes, ["NewRecorder"]);
        assert!(pc.gate.playing);
        assert_eq!(pc.switches, 5); // play, pause, play, pause, and play for good
    }

    #[test]
    fn media_that_starts_with_us_is_not_an_echo() {
        let mut pc = Pc::new(&[]);
        for _ in 0..5 {
            while !pc.gate.playing {
                pc.silence(200);
            }
            pc.sound(30_000, "vivaldi", |_| true);
        }
        assert!(pc.echoes.is_empty());
        assert!(!pc.gate.playing);
    }

    #[test]
    fn ignored_notifications_do_not_pause() {
        let mut pc = Pc::playing(&["hasteclip"]);
        pc.sound(600_000, "Discord", |t| t % 20_000 < 2000);
        assert_eq!(pc.switches, 0);
    }

    #[test]
    fn ignored_notifications_do_not_delay_the_return() {
        let mut pc = Pc::playing(&[]);
        pc.sound(5000, "vivaldi", |_| true);
        pc.sound(9000, "Discord", |t| t % 4000 < 1000);
        assert!(pc.gate.playing);
    }

    #[test]
    fn speech_pauses_even_with_notifications_ignored() {
        let mut pc = Pc::playing(&["hasteclip"]);
        pc.sound(300_000, "Discord", |t| t % 8000 < 3000);
        assert_eq!(pc.gate.paused_by, Some(Reason::Sound("Discord".into())));
        assert_eq!(pc.switches, 1);
        pc.silence(28_000);
        assert!(pc.gate.playing);
    }

    #[test]
    fn a_silent_call_keeps_the_music_paused() {
        let mut pc = Pc::playing(&[]);
        pc.microphone = vec!["HasteClip", "Discord"];
        pc.silence(600_000);
        assert_eq!(pc.gate.paused_by, Some(Reason::Microphone("Discord".into())));
        assert_eq!(pc.switches, 1);
        pc.microphone = vec!["HasteClip"];
        pc.silence(9000);
        assert!(pc.gate.playing);
    }

    #[test]
    fn microphone_detection_can_be_ignored_or_turned_off() {
        let mut pc = Pc::playing(&[]);
        pc.microphone = vec!["discord"];
        pc.config.toggle_microphone("Discord");
        pc.silence(60_000);
        pc.config.toggle_microphone("Discord");
        pc.config.pause_for_microphone = false;
        pc.silence(60_000);
        assert_eq!(pc.switches, 0);
    }

    #[test]
    fn full_screen_pauses_unless_brief_or_turned_off() {
        let mut pc = Pc::playing(&[]);
        pc.full_screen = Some("game");
        pc.silence(1000);
        pc.full_screen = None;
        pc.silence(1000);
        assert_eq!(pc.switches, 0);
        pc.full_screen = Some("game");
        pc.silence(60_000);
        assert_eq!(pc.gate.paused_by, Some(Reason::FullScreen("game".into())));
        pc.config.pause_for_full_screen = false;
        pc.silence(9000);
        assert!(pc.gate.playing);
    }

    #[test]
    fn pauses_at_night_only_if_asked_to() {
        let mut pc = Pc::playing(&[]);
        pc.hour = 23;
        pc.silence(60_000);
        assert_eq!(pc.switches, 0);
        pc.config.at_night = AtNight::Pause;
        pc.silence(60_000);
        assert_eq!(pc.gate.paused_by, Some(Reason::Night));
        pc.hour = 8;
        pc.silence(9000);
        assert!(pc.gate.playing);
    }

    #[test]
    fn play_soon_waits_for_media_to_end() {
        let mut pc = Pc::new(&[]);
        pc.gate.play_soon();
        pc.sound(1000, "vlc", |_| true);
        assert!(!pc.gate.playing);
        pc.gate.play_soon();
        pc.silence(400);
        assert!(pc.gate.playing);
    }
}
