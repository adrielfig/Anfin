//! The tray menu: what it shows and what each choice does.
//!
//! To add an option, add a [`Command`], show it in `menu_items` and carry it out in `run_command`.

use crate::config::{AtNight, Rule, contains};
use crate::i18n::{LANGUAGES, with};
use crate::{App, shell, with_app};
use std::path::PathBuf;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Result};

#[derive(Clone)]
enum Command {
    PauseOrResume,
    NextSong,
    SetRule(String, Rule),
    ToggleMicrophone(String),
    TogglePauseForMicrophone,
    TogglePauseForFullScreen,
    SetVolume(u32),
    ChangeVolume(i32),
    SetResumeAfter(u32),
    ToggleSameLoudness,
    ToggleCrossfade,
    ToggleShuffle,
    SetFolder(PathBuf),
    AddFolder,
    OpenFolder,
    RemoveFolder,
    SetDayStart(u32),
    SetDayEnd(u32),
    SetAtNight(AtNight),
    SetShortcuts(&'static str),
    ToggleStartWithWindows,
    SetLanguage(String),
    Exit,
}

enum Item {
    Separator,
    Label(String),
    Choice { text: String, checked: bool, command: Command },
    Submenu(String, Vec<Item>),
}
use Item::*;

fn label(text: &str) -> Item {
    Label(text.into())
}

fn choice(text: &str, command: Command) -> Item {
    check(text, false, command)
}

fn check(text: &str, checked: bool, command: Command) -> Item {
    Choice { text: text.into(), checked, command }
}

fn submenu(text: &str, items: Vec<Item>) -> Item {
    Submenu(text.into(), items)
}

/// Opens the menu at the pointer and carries out the choice.
pub fn open(window: HWND) {
    // The menu and the folder window handle messages while open, so the app must not be borrowed.
    let Some(items) = with_app(|app| app.menu_items()) else {
        return;
    };
    match choose(window, &items) {
        Some(Command::Exit) => {
            let _ = unsafe { DestroyWindow(window) };
        }
        Some(Command::AddFolder) => {
            let current = with_app(|app| (app.config.folder.clone(), app.texts().folder_window));
            if let Some((folder, title)) = current
                && let Some(folder) = shell::pick_folder(window, &folder, title)
            {
                with_app(|app| app.set_folder(folder));
            }
        }
        Some(command) => {
            with_app(|app| app.run_command(command));
        }
        None => {}
    }
}

pub fn pause_or_resume() {
    with_app(|app| app.run_command(Command::PauseOrResume));
}

/// Carries out the shortcut with this place in `shell::Shortcuts::keys`.
pub fn run_shortcut(place: usize) {
    let command = match place {
        0 => Command::PauseOrResume,
        1 => Command::NextSong,
        2 => Command::ChangeVolume(-10),
        3 => Command::ChangeVolume(10),
        _ => return,
    };
    with_app(|app| app.run_command(command));
}

impl App {
    fn menu_items(&self) -> Vec<Item> {
        let t = self.texts();
        let config = &self.config;

        let mut app_sounds = Vec::new();
        let mut names = [&config.ignored_apps[..], &config.ignored_notifications].concat();
        names.extend(self.snapshot.apps.iter().map(|app| app.name.clone()));
        for name in sort_names(names) {
            let current = config.rule(&name);
            let rule =
                |text, rule| check(text, rule == current, Command::SetRule(name.clone(), rule));
            let rules = vec![
                rule(t.rule_pause, Rule::Pause),
                rule(t.rule_ignore_short, Rule::IgnoreNotifications),
                rule(t.rule_ignore, Rule::Ignore),
            ];
            let note = match current {
                Rule::Pause => t.note_pause,
                Rule::IgnoreNotifications => t.note_ignore_short,
                Rule::Ignore => t.note_ignore,
            };
            app_sounds.push(submenu(&format!("{name}\t{note}"), rules));
        }
        app_sounds.push(Separator);
        app_sounds.push(label(t.app_sounds_hint));

        let mut microphone = vec![
            check(
                t.pause_for_microphone,
                config.pause_for_microphone,
                Command::TogglePauseForMicrophone,
            ),
            Separator,
            label(t.ignored_microphones),
        ];
        let names = [&config.ignored_microphones[..], &self.snapshot.microphone_users].concat();
        for name in sort_names(names) {
            let ignored = contains(&config.ignored_microphones, &name);
            microphone.push(check(&name, ignored, Command::ToggleMicrophone(name.clone())));
        }
        microphone.push(Separator);
        microphone.push(label(t.microphone_hint));

        let mut resume_after = Vec::new();
        for seconds in [3, 5, 8, 15, 30, 60] {
            let checked = seconds == config.resume_after_seconds;
            let text = with(t.seconds, seconds);
            resume_after.push(check(&text, checked, Command::SetResumeAfter(seconds)));
        }

        let current = shell::shortcuts(&config.shortcuts);
        let keys = |keys: fn(&shell::Shortcuts) -> &'static str| current.map_or("", keys);
        let next = format!("{}\t{}", t.next, keys(|s| s.next));
        let volume_down = format!("{}\t{}", t.volume_down, keys(|s| s.volume_down));
        let volume_up = format!("{}\t{}", t.volume_up, keys(|s| s.volume_up));

        let mut volume = vec![
            choice(&volume_up, Command::ChangeVolume(10)),
            choice(&volume_down, Command::ChangeVolume(-10)),
            Separator,
        ];
        for percent in (10..=100).step_by(10) {
            let checked = percent == config.volume;
            volume.push(check(&format!("{percent}%"), checked, Command::SetVolume(percent)));
        }

        let mut folders = Vec::new();
        for folder in &config.folders {
            let name = folder.file_name().unwrap_or(folder.as_os_str()).to_string_lossy();
            let checked = *folder == config.folder;
            folders.push(check(&name, checked, Command::SetFolder(folder.clone())));
        }
        folders.push(Separator);
        folders.push(choice(t.add_folder, Command::AddFolder));
        folders.push(choice(t.open_folder, Command::OpenFolder));
        if config.folders.len() > 1 {
            folders.push(choice(t.remove_folder, Command::RemoveFolder));
        }

        let mut day_starts = Vec::new();
        let mut day_ends = Vec::new();
        for hour in 0..24 {
            let text = format!("{hour}:00");
            day_starts.push(check(&text, hour == config.day_starts, Command::SetDayStart(hour)));
            day_ends.push(check(&text, hour == config.day_ends, Command::SetDayEnd(hour)));
        }
        let night =
            |text, choice| check(text, choice == config.at_night, Command::SetAtNight(choice));
        let schedule = vec![
            submenu(&format!("{}\t{}:00", t.day_starts, config.day_starts), day_starts),
            submenu(&format!("{}\t{}:00", t.day_ends, config.day_ends), day_ends),
            Separator,
            label(t.at_night),
            night(t.night_play, AtNight::Play),
            night(t.night_quiet, AtNight::PlayQuietly),
            night(t.night_pause, AtNight::Pause),
        ];

        let mut shortcuts = vec![
            choice(
                &format!("{}\t{}", t.pause_or_resume, keys(|s| s.pause)),
                Command::PauseOrResume,
            ),
            choice(&next, Command::NextSong),
            choice(&volume_down, Command::ChangeVolume(-10)),
            choice(&volume_up, Command::ChangeVolume(10)),
            Separator,
            label(t.shortcuts_choose),
        ];
        for s in &shell::SHORTCUTS {
            let checked = s.pause == config.shortcuts;
            shortcuts.push(check(s.name, checked, Command::SetShortcuts(s.pause)));
        }
        shortcuts.push(check(t.shortcuts_off, current.is_none(), Command::SetShortcuts("off")));

        let mut languages = Vec::new();
        for (code, name) in [("auto", t.language_auto)]
            .into_iter()
            .chain(LANGUAGES.iter().map(|l| (l.code, l.name)))
        {
            let checked = code == config.language;
            languages.push(check(name, checked, Command::SetLanguage(code.into())));
        }

        let pause = if self.enabled { t.pause } else { t.resume };
        vec![
            label(&self.status()),
            choice(&format!("{pause}\t{}", keys(|s| s.pause)), Command::PauseOrResume),
            choice(&next, Command::NextSong),
            Separator,
            submenu(t.folders, folders),
            submenu(t.volume, volume),
            check(t.same_loudness, config.same_loudness, Command::ToggleSameLoudness),
            check(t.crossfade, config.crossfade, Command::ToggleCrossfade),
            check(t.shuffle, config.shuffle, Command::ToggleShuffle),
            Separator,
            submenu(t.app_sounds, app_sounds),
            submenu(t.microphone, microphone),
            check(
                t.pause_for_full_screen,
                config.pause_for_full_screen,
                Command::TogglePauseForFullScreen,
            ),
            submenu(t.resume_after, resume_after),
            submenu(t.schedule, schedule),
            Separator,
            submenu(t.shortcuts, shortcuts),
            check(
                t.start_with_windows,
                shell::starts_with_windows(),
                Command::ToggleStartWithWindows,
            ),
            submenu(t.language, languages),
            choice(t.exit, Command::Exit),
        ]
    }

    fn run_command(&mut self, command: Command) {
        let config = &mut self.config;
        match command {
            Command::PauseOrResume => {
                self.enabled = !self.enabled;
                self.retry_at = 0;
                self.gate.play_soon();
            }
            Command::NextSong => {
                self.enabled = true;
                self.gate.play_soon();
                self.next_song();
            }
            Command::SetRule(app, rule) => config.set_rule(&app, rule),
            Command::ToggleMicrophone(app) => config.toggle_microphone(&app),
            Command::TogglePauseForMicrophone => {
                config.pause_for_microphone = !config.pause_for_microphone
            }
            Command::TogglePauseForFullScreen => {
                config.pause_for_full_screen = !config.pause_for_full_screen
            }
            Command::SetVolume(percent) => config.volume = percent,
            Command::ChangeVolume(step) => {
                config.volume = config.volume.saturating_add_signed(step).clamp(10, 100)
            }
            Command::ToggleSameLoudness => {
                config.same_loudness = !config.same_loudness;
                self.measure_loudness();
            }
            Command::SetResumeAfter(seconds) => config.resume_after_seconds = seconds,
            Command::ToggleCrossfade => config.crossfade = !config.crossfade,
            Command::ToggleShuffle => {
                config.shuffle = !config.shuffle;
                self.playlist.set_shuffle(config.shuffle);
            }
            Command::SetFolder(folder) => self.set_folder(folder),
            Command::RemoveFolder => {
                config.folders.retain(|folder| *folder != config.folder);
                if let Some(folder) = config.folders.first().cloned() {
                    self.set_folder(folder);
                }
            }
            Command::SetDayStart(hour) => config.day_starts = hour,
            Command::SetDayEnd(hour) => config.day_ends = hour,
            Command::SetAtNight(choice) => config.at_night = choice,
            Command::SetShortcuts(name) => {
                config.shortcuts = name.into();
                if !shell::register_shortcuts(self.window, name) {
                    self.tray.balloon(self.texts().shortcuts_failed);
                }
            }
            Command::SetLanguage(code) => config.language = code,
            Command::OpenFolder => shell::open_folder(&config.folder),
            Command::ToggleStartWithWindows => {
                if !shell::set_start_with_windows(!shell::starts_with_windows()) {
                    self.tray.balloon(self.texts().startup_failed);
                }
            }
            Command::AddFolder | Command::Exit => {} // done in `open`
        }
        self.save();
        self.refresh();
    }
}

/// Sorts, and leaves out names that differ only in upper and lower case.
fn sort_names(mut names: Vec<String>) -> Vec<String> {
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup_by_key(|name| name.to_lowercase());
    names
}

/// Shows the menu and waits for a choice.
fn choose(window: HWND, items: &[Item]) -> Option<Command> {
    let mut commands = Vec::new();
    unsafe {
        let menu = build(items, &mut commands).ok()?;
        let mut pointer = POINT::default();
        let _ = GetCursorPos(&mut pointer);
        // Without this and the message below, the menu stays open on a click elsewhere.
        let _ = SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let id = TrackPopupMenu(menu, flags, pointer.x, pointer.y, None, window, None);
        let _ = PostMessageW(Some(window), WM_NULL, Default::default(), Default::default());
        let _ = DestroyMenu(menu);
        commands.get((id.0 as usize).checked_sub(1)?).cloned()
    }
}

/// The id of each choice is its place in `commands`, counted from 1.
unsafe fn build(items: &[Item], commands: &mut Vec<Command>) -> Result<HMENU> {
    unsafe {
        let menu = CreatePopupMenu()?;
        for item in items {
            let (flags, id, text) = match item {
                Separator => (MF_SEPARATOR, 0, ""),
                Label(text) => (MF_GRAYED, 0, text.as_str()),
                Submenu(text, items) => {
                    (MF_POPUP, build(items, commands)?.0 as usize, text.as_str())
                }
                Choice { text, checked, command } => {
                    commands.push(command.clone());
                    let flags = if *checked { MF_CHECKED } else { MF_STRING };
                    (flags, commands.len(), text.as_str())
                }
            };
            AppendMenuW(menu, flags, id, &HSTRING::from(text.replace('&', "&&")))?;
        }
        Ok(menu)
    }
}
