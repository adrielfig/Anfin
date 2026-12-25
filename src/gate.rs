//! Decides when the background music may play. No audio or UI in here, so it can be tested alone.
//!
//! Apps that capture system audio (replay buffers, equalizers) own an audio session whose meter
//! shows the sound they capture, ours included. Taking that for "other media" makes a player
//! pause, hear silence, resume and pause again, forever. Two things prevent it: a list of apps to
//! ignore, and echo detection, which spots an app that starts and stops together with us.
//!
//! An app can also have only its short sounds ignored, so that a chat notification does not stop
//! the music but a call does.

use std::collections::{HashMap, HashSet};

/// One app with an audio session, and the level it shows right now.
#[derive(Clone, Debug, PartialEq)]
pub struct AppLevel {
    pub name: String,
    pub peak: f32,
}

const AUDIBLE: f32 = 0.001;
/// An echo becomes audible this close to our own start...
const ECHO_START_MS: u64 = 700;
/// ...and falls silent this soon after we do.
const ECHO_STOP_MS: u64 = 1500;
/// Times in a row before the app is ignored.
const ECHO_STRIKES: u32 = 2;
/// Sounds shorter than this, such as notifications, do not pause the music.
const PAUSE_AFTER_MS: u64 = 600;
/// An app with only its short sounds ignored counts as media after sounding for this long...
const LONG_SOUND_MS: u64 = 4000;
/// ...and stops counting after up to three times this long in silence, so that the pauses in a
/// call do not bring the music back.
const LONG_SOUND_CAP_MS: u64 = 6000;
/// A longer hole between two readings (the PC slept) counts as this much time.
const MAX_STEP_MS: u64 = 1000;

pub struct Gate {
    /// Silence needed before the music returns.
    pub resume_after_ms: u64,
    ignored: HashSet<String>,
    short_ignored: HashSet<String>,
    /// For the apps in `short_ignored`: sound accumulated, and whether they count as media.
    sounding: HashMap<String, (u64, bool)>,
    names: HashMap<String, String>,
    playing: bool,
    culprit: Option<String>,
    audible_since: HashMap<String, u64>,
    strikes: HashMap<String, u32>,
    suspects: Vec<String>,
    last: Option<u64>,
    loud_ms: u64,
    quiet_ms: u64,
    own_since: Option<u64>,
    own_silent_at: Option<u64>,
}

impl Gate {
    pub fn new(resume_after_ms: u64) -> Self {
        Gate {
            resume_after_ms,
            ignored: HashSet::new(),
            short_ignored: HashSet::new(),
            sounding: HashMap::new(),
            names: HashMap::new(),
            playing: false,
            culprit: None,
            audible_since: HashMap::new(),
            strikes: HashMap::new(),
            suspects: Vec::new(),
            last: None,
            loud_ms: 0,
            quiet_ms: 0,
            own_since: None,
            own_silent_at: None,
        }
    }

    /// Sets the apps never taken for media, and those whose short sounds alone are ignored.
    pub fn set_rules(&mut self, ignored: &[String], short_ignored: &[String]) {
        let lower = |names: &[String]| names.iter().map(|n| n.to_lowercase()).collect();
        self.ignored = lower(ignored);
        self.short_ignored = lower(short_ignored);
        let keep = &self.short_ignored;
        self.sounding.retain(|k, _| keep.contains(k));
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    /// The app that is keeping the music paused, if any.
    pub fn culprit(&self) -> Option<&str> {
        self.culprit.as_deref()
    }

    /// Feeds one reading. Returns the name of an app just found to be an echo of our own music;
    /// it is already ignored, and the caller may want to save that.
    pub fn update(&mut self, now: u64, others: &[AppLevel], own_audible: bool) -> Option<String> {
        let step = self.last.map_or(0, |l| now.saturating_sub(l).min(MAX_STEP_MS));
        self.last = Some(now);

        // Keyed in lower case; `names` keeps the original spelling for messages.
        let mut loud = HashSet::new();
        for app in others.iter().filter(|o| o.peak > AUDIBLE) {
            let key = app.name.to_lowercase();
            self.names.entry(key.clone()).or_insert_with(|| app.name.clone());
            self.audible_since.entry(key.clone()).or_insert(now);
            loud.insert(key);
        }
        self.audible_since.retain(|k, _| loud.contains(k));
        for key in &self.short_ignored {
            let (sound, counts) = self.sounding.entry(key.clone()).or_default();
            if loud.contains(key) {
                *sound = (*sound + step).min(LONG_SOUND_CAP_MS);
                *counts |= *sound >= LONG_SOUND_MS;
            } else {
                *sound = sound.saturating_sub(step.div_ceil(3));
                *counts &= *sound > 0;
            }
        }

        if own_audible {
            self.own_since.get_or_insert(now);
            self.own_silent_at = None;
        } else {
            self.own_silent_at.get_or_insert(now);
        }

        if self.playing {
            let real = self.real(&loud);
            self.loud_ms = if real.is_empty() { 0 } else { self.loud_ms + step };
            if self.loud_ms >= PAUSE_AFTER_MS {
                let (echoes, genuine): (Vec<_>, Vec<_>) =
                    real.iter().cloned().partition(|n| self.started_with_us(n));
                for name in &genuine {
                    self.strikes.remove(name);
                }
                self.suspects = echoes;
                self.culprit = real.first().map(|n| self.names[n].clone());
                self.playing = false;
                self.quiet_ms = 0;
            }
            return None;
        }

        let found = self.judge_suspects(now, &loud);
        let real = self.real(&loud);
        if let Some(name) = real.first() {
            self.quiet_ms = 0;
            self.culprit = Some(self.names[name].clone());
        } else {
            self.quiet_ms += step;
            if self.quiet_ms >= self.resume_after_ms {
                self.playing = true;
                self.culprit = None;
                self.loud_ms = 0;
                self.own_since = None;
                self.suspects.clear();
            }
        }
        found
    }

    /// Starts over. The music returns at the next silent reading, or after the usual silence.
    pub fn reset(&mut self, resume_at_once: bool) {
        self.playing = false;
        self.culprit = None;
        self.loud_ms = 0;
        self.own_since = None;
        self.suspects.clear();
        self.quiet_ms = if resume_at_once { self.resume_after_ms } else { 0 };
    }

    /// Apps that count as other media now, sorted so that messages are stable.
    fn real(&self, loud: &HashSet<String>) -> Vec<String> {
        let mut names: Vec<String> = loud
            .iter()
            .filter(|k| !self.short_ignored.contains(*k))
            .chain(self.sounding.iter().filter(|(_, s)| s.1).map(|(k, _)| k))
            .filter(|k| !self.ignored.contains(*k))
            .cloned()
            .collect();
        names.sort();
        names
    }

    fn started_with_us(&self, key: &str) -> bool {
        match (self.own_since, self.audible_since.get(key)) {
            (Some(own), Some(&since)) => since.abs_diff(own) <= ECHO_START_MS,
            _ => false,
        }
    }

    fn judge_suspects(&mut self, now: u64, loud: &HashSet<String>) -> Option<String> {
        let silent_at = self.own_silent_at?;
        let mut found = None;
        for key in std::mem::take(&mut self.suspects) {
            if !loud.contains(&key) {
                let count = self.strikes.entry(key.clone()).or_insert(0);
                *count += 1;
                if *count >= ECHO_STRIKES {
                    self.strikes.remove(&key);
                    self.ignored.insert(key.clone());
                    found = self.names.get(&key).cloned();
                }
            } else if now - silent_at > ECHO_STOP_MS {
                self.strikes.remove(&key); // still sounding without us: real media
            } else {
                self.suspects.push(key);
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: u64 = 200;

    fn owned(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    /// Runs the gate against a simulated PC. `other` gives the apps that make their own sound at
    /// a time; `mirrors` are apps that capture audio and so show whatever is sounding.
    struct Sim {
        gate: Gate,
        now: u64,
        mirrors: Vec<&'static str>,
        switches: u32,
        found: Vec<String>,
    }

    impl Sim {
        fn new(ignored: &[&str], mirrors: &[&'static str]) -> Self {
            let mut gate = Gate::new(8000);
            gate.set_rules(&owned(ignored), &[]);
            Sim {
                gate,
                now: 0,
                mirrors: mirrors.to_vec(),
                switches: 0,
                found: vec![],
            }
        }

        fn run(&mut self, ms: u64, other: impl Fn(u64) -> Vec<(&'static str, f32)>) {
            let end = self.now + ms;
            while self.now < end {
                let was = self.gate.playing();
                let own = if was { 0.05 } else { 0.0 };
                let mut apps = other(self.now);
                let mix = apps.iter().map(|a| a.1).fold(own, f32::max);
                apps.extend(self.mirrors.iter().map(|m| (*m, mix)));
                let levels: Vec<AppLevel> =
                    apps.iter().map(|(n, p)| AppLevel { name: n.to_string(), peak: *p }).collect();
                self.found.extend(self.gate.update(self.now, &levels, own > 0.001));
                self.switches += (self.gate.playing() != was) as u32;
                self.now += STEP;
            }
        }
    }

    #[test]
    fn plays_only_after_the_silence() {
        let mut s = Sim::new(&[], &[]);
        s.run(7800, |_| vec![]);
        assert!(!s.gate.playing());
        s.run(600, |_| vec![]);
        assert!(s.gate.playing());
    }

    #[test]
    fn pauses_for_media_and_returns() {
        let mut s = Sim::new(&[], &[]);
        s.run(10_000, |_| vec![]);
        s.run(1000, |_| vec![("vivaldi", 0.2)]);
        assert!(!s.gate.playing());
        assert_eq!(s.gate.culprit(), Some("vivaldi"));
        s.run(60_000, |_| vec![("vivaldi", 0.2)]);
        assert!(!s.gate.playing());
        s.run(9000, |_| vec![]);
        assert!(s.gate.playing());
        assert!(s.found.is_empty());
    }

    #[test]
    fn a_short_notification_does_not_pause() {
        let mut s = Sim::new(&[], &[]);
        s.run(10_000, |_| vec![]);
        s.run(400, |_| vec![("discord", 0.3)]);
        s.run(5000, |_| vec![]);
        assert!(s.gate.playing());
        assert_eq!(s.switches, 1);
    }

    #[test]
    fn a_quiet_scene_does_not_bring_the_music_back() {
        let mut s = Sim::new(&[], &[]);
        s.run(120_000, |t| if t % 10_000 < 5000 { vec![("vlc", 0.1)] } else { vec![] });
        assert_eq!(s.switches, 0);
    }

    #[test]
    fn listed_capture_apps_never_interrupt() {
        let mut s = Sim::new(&["HasteClip", "FxSound"], &["hasteclip", "FxSound"]);
        s.run(600_000, |_| vec![]);
        assert!(s.gate.playing());
        assert_eq!(s.switches, 1);
    }

    #[test]
    fn media_still_pauses_with_capture_apps_open() {
        let mut s = Sim::new(&["HasteClip"], &["hasteclip"]);
        s.run(10_000, |_| vec![]);
        s.run(5000, |_| vec![("vivaldi", 0.2)]);
        assert!(!s.gate.playing());
        assert_eq!(s.gate.culprit(), Some("vivaldi"));
        s.run(9000, |_| vec![]);
        assert!(s.gate.playing());
    }

    #[test]
    fn an_unknown_capture_app_is_found_and_the_loop_ends() {
        let mut s = Sim::new(&[], &["NewRecorder"]);
        s.run(300_000, |_| vec![]);
        assert_eq!(s.found, ["NewRecorder"]);
        assert!(s.gate.playing());
        assert_eq!(s.switches, 5); // play, pause, play, pause, play for good
    }

    #[test]
    fn media_that_happens_to_start_with_us_is_not_an_echo() {
        let mut s = Sim::new(&[], &[]);
        for _ in 0..5 {
            while !s.gate.playing() {
                s.run(STEP, |_| vec![]);
            }
            s.run(30_000, |_| vec![("vivaldi", 0.2)]);
        }
        assert!(s.found.is_empty());
        assert!(!s.gate.playing());
    }

    /// Discord with only its short sounds ignored, music already playing.
    fn chat() -> Sim {
        let mut s = Sim::new(&["HasteClip"], &["hasteclip"]);
        s.gate.set_rules(&owned(&["HasteClip"]), &owned(&["Discord"]));
        s.run(10_000, |_| vec![]);
        assert!(s.gate.playing());
        s
    }

    #[test]
    fn chat_notifications_do_not_pause() {
        let mut s = chat();
        // A two-second sound every 20 s, for ten minutes.
        s.run(600_000, |t| if t % 20_000 < 2000 { vec![("discord", 0.3)] } else { vec![] });
        assert_eq!(s.switches, 1);
    }

    #[test]
    fn a_call_pauses_and_its_silences_do_not_bring_the_music_back() {
        let mut s = chat();
        // Speech: 3 s talking, 5 s silent.
        s.run(300_000, |t| if t % 8000 < 3000 { vec![("discord", 0.2)] } else { vec![] });
        assert!(!s.gate.playing());
        assert_eq!(s.gate.culprit(), Some("discord"));
        assert_eq!(s.switches, 2);
        s.run(28_000, |_| vec![]);
        assert!(s.gate.playing());
    }

    #[test]
    fn a_notification_does_not_delay_the_return() {
        let mut s = chat();
        s.run(5000, |_| vec![("vivaldi", 0.2)]);
        s.run(9000, |t| if t % 4000 < 1000 { vec![("discord", 0.3)] } else { vec![] });
        assert!(s.gate.playing());
    }

    #[test]
    fn reset_can_resume_at_once_but_not_over_media() {
        let mut s = Sim::new(&[], &[]);
        s.gate.reset(true);
        s.run(1000, |_| vec![("vlc", 0.2)]);
        assert!(!s.gate.playing());
        s.gate.reset(true);
        s.run(400, |_| vec![]);
        assert!(s.gate.playing());
    }
}
