//! The tray menu, and what each command of the menu, the window and the shortcuts does.

use crate::config::Rule;
use crate::{App, shell, window, with_app};
use std::path::PathBuf;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Result};

#[derive(Clone)]
pub enum Command {
    PauseOrResume,
    NextSong,
    PreviousSong,
    ToggleRepeat,
    SetRule(String, Rule),
    ToggleMicrophone(String),
    TogglePauseForMicrophone,
    TogglePauseForFullScreen,
    ChangeVolume(i32),
    SetOutput(String),
    ToggleResume,
    SetResumeAfter(u32),
    ToggleSameLoudness,
    ToggleCrossfade,
    ToggleShuffle,
    SetFolder(PathBuf),
    AddFolder,
    AddSong,
    OpenFolder,
    RemoveFolder,
    SetShortcuts(&'static str),
    ToggleStartWithWindows,
    SetLanguage(String),
    ToggleAutoUpdate,
    CheckForUpdates,
    OpenWindow,
    Exit,
}

/// Opens the tray menu at the pointer and carries out the choice.
pub fn open(window: HWND) {
    // The menu handles messages while open, so the app must not be borrowed.
    let Some(items) = with_app(|app| app.menu_items()) else {
        return;
    };
    if let Ok(Some(command)) = choose(window, &items) {
        carry_out(window, command);
    }
}

pub fn carry_out(window: HWND, command: Command) {
    match command {
        Command::OpenWindow => window::open(),
        Command::Exit => {
            let _ = unsafe { DestroyWindow(window) };
        }
        Command::AddFolder | Command::AddSong => {
            let song = matches!(command, Command::AddSong);
            let current = with_app(|app| {
                let t = app.texts();
                let title = if song { t.song_window } else { t.folder_window };
                (app.config.folder_to_open().to_path_buf(), title)
            });
            if let Some((folder, title)) = current
                && let Some(chosen) = shell::pick(window, &folder, title, song)
            {
                with_app(|app| app.set_folder(chosen));
            }
        }
        command => {
            with_app(|app| app.run_command(command));
        }
    }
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
    /// Texts without a command are gray, and an empty one is a line.
    fn menu_items(&self) -> Vec<(String, Option<Command>)> {
        let t = self.texts();
        let keys = shell::shortcuts(&self.config.shortcuts);
        let pause = if self.enabled { t.pause } else { t.resume };
        vec![
            (self.status(), None),
            (format!("{pause}\t{}", keys.map_or("", |s| s.pause)), Some(Command::PauseOrResume)),
            (format!("{}\t{}", t.next, keys.map_or("", |s| s.next)), Some(Command::NextSong)),
            (t.previous.into(), Some(Command::PreviousSong)),
            (String::new(), None),
            (t.open_window.into(), Some(Command::OpenWindow)),
            (t.exit.into(), Some(Command::Exit)),
        ]
    }

    pub fn run_command(&mut self, command: Command) {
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
            Command::PreviousSong => {
                self.enabled = true;
                self.gate.play_soon();
                self.previous_song();
            }
            Command::ToggleRepeat => config.repeat = !config.repeat,
            Command::SetRule(app, rule) => config.set_rule(&app, rule),
            Command::ToggleMicrophone(app) => config.toggle_microphone(&app),
            Command::TogglePauseForMicrophone => {
                config.pause_for_microphone = !config.pause_for_microphone
            }
            Command::TogglePauseForFullScreen => {
                config.pause_for_full_screen = !config.pause_for_full_screen
            }
            Command::ChangeVolume(step) => {
                config.volume = config.volume.saturating_add_signed(step).clamp(10, 100)
            }
            Command::SetOutput(id) => {
                config.output = id;
                self.change_output();
            }
            Command::ToggleSameLoudness => {
                config.same_loudness = !config.same_loudness;
                self.measure_loudness();
            }
            Command::ToggleResume => {
                config.resume = !config.resume;
                if !config.resume && self.gate.paused_by.is_some() {
                    self.enabled = false;
                }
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
            Command::SetShortcuts(name) => {
                config.shortcuts = name.into();
                if !shell::register_shortcuts(self.window, name) {
                    self.tray.balloon(self.texts().shortcuts_failed);
                }
            }
            Command::SetLanguage(code) => config.language = code,
            Command::ToggleAutoUpdate => config.auto_update = !config.auto_update,
            Command::CheckForUpdates if self.updated => self.restart(),
            Command::CheckForUpdates => self.look_for_updates(true),
            Command::OpenFolder => shell::open(config.folder_to_open()),
            Command::ToggleStartWithWindows => {
                if !shell::set_start_with_windows(!shell::starts_with_windows()) {
                    self.tray.balloon(self.texts().startup_failed);
                }
            }
            // Done in `carry_out`.
            Command::AddFolder | Command::AddSong | Command::OpenWindow | Command::Exit => {}
        }
        self.save();
        self.refresh();
    }
}

fn choose(window: HWND, items: &[(String, Option<Command>)]) -> Result<Option<Command>> {
    unsafe {
        let menu = CreatePopupMenu()?;
        for (i, (text, command)) in items.iter().enumerate() {
            let flags = match command {
                Some(_) => MF_STRING,
                None if text.is_empty() => MF_SEPARATOR,
                None => MF_GRAYED,
            };
            AppendMenuW(menu, flags, i + 1, &HSTRING::from(text.replace('&', "&&")))?;
        }
        let mut pointer = POINT::default();
        let _ = GetCursorPos(&mut pointer);
        // Without this and the message below, the menu stays open on a click elsewhere.
        let _ = SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let id = TrackPopupMenu(menu, flags, pointer.x, pointer.y, None, window, None);
        let _ = PostMessageW(Some(window), WM_NULL, Default::default(), Default::default());
        let _ = DestroyMenu(menu);
        Ok((id.0 as usize).checked_sub(1).and_then(|i| items[i].1.clone()))
    }
}
