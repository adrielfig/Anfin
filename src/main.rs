//! Anfin plays songs from a folder while nothing else on the PC is making sound.
//!
//! `--background` starts it without the window. `--config <file>` uses another settings file. `--log` writes what happens beside the settings.
#![windows_subsystem = "windows"]

mod canvas;
mod config;
mod gate;
mod i18n;
mod loudness;
mod media;
mod menu;
mod monitor;
mod player;
mod playlist;
mod shell;
mod song;
mod update;
mod window;

use config::{Config, Rule};
use gate::{Gate, Reason};
use i18n::{Language, with};
use media::Media;
use menu::Command;
use monitor::{Monitor, Snapshot};
use player::{Event, Player};
use playlist::Playlist;
use std::cell::RefCell;
use std::f64::consts::FRAC_PI_2;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use update::Update;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, Result, w};

const WM_TRAY: u32 = WM_APP;
const WM_SNAPSHOT: u32 = WM_APP + 1;
const WM_PLAYER: u32 = WM_APP + 2;
const WM_ALREADY_OPEN: u32 = WM_APP + 3;
const WM_UPDATE: u32 = WM_APP + 4;
const WM_MEDIA: u32 = WM_APP + 5;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const FADE_TIMER: usize = 1;
const FADE_STEP_MS: u32 = 30;
const FADE_IN_MS: f64 = 1500.0;
const FADE_OUT_MS: f64 = 400.0;
const CROSSFADE_MS: f64 = 6000.0;

/// After this long paused, the song is put away to save memory.
const PUT_AWAY_TIMER: usize = 2;
const PUT_AWAY_AFTER_MS: u32 = 30_000;

const UPDATE_TIMER: usize = 3;
const FIRST_UPDATE_CHECK_MS: u32 = 60_000;
const UPDATE_CHECK_EVERY_MS: u32 = 6 * 60 * 60 * 1000;

/// Exit codes of the message loop.
const RESTART: i32 = 1;
const RESTART_WITH_WINDOW: i32 = 2;

const MAX_FAILURES: u32 = 10;
const RETRY_AFTER_MS: u64 = 30_000;

const WINDOW_CLASS: PCWSTR = w!("AnfinWindow");

static LATEST_SNAPSHOT: Mutex<Option<Snapshot>> = Mutex::new(None);
static LATEST_UPDATE: Mutex<Option<Result<Update>>> = Mutex::new(None);
static MONITOR_EVERY_MS: AtomicU32 = AtomicU32::new(500);
static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

struct App {
    window: HWND,
    config: Config,
    config_path: PathBuf,
    log: Option<File>,
    clock: Instant,
    monitor_thread: std::thread::Thread,
    snapshot: Snapshot,
    gate: Gate,
    playlist: Playlist,
    player: Player,
    tray: shell::Tray,
    /// None if this Windows has no media controls.
    media: Option<Media>,
    /// None while the window is closed.
    view: Option<window::View>,
    /// False while only the user can bring the music back.
    enabled: bool,
    running: bool,
    /// From 0, silent, to 1, full volume.
    fade: f64,
    /// Brings the current song to the same loudness as the others.
    loudness: f64,
    /// From 0, when the next song begins over the end of the last, to 1, when it plays alone.
    crossfade: f64,
    outgoing_loudness: f64,
    failures: u32,
    retry_at: u64,
    /// A new version took the place of this program and waits for a restart.
    updated: bool,
    exit_code: i32,
}

impl App {
    fn now(&self) -> u64 {
        self.clock.elapsed().as_millis() as u64
    }

    fn log(&mut self, text: &str) {
        let seconds = self.clock.elapsed().as_secs_f64();
        if let Some(file) = &mut self.log {
            let _ = writeln!(file, "{seconds:9.2} {text}");
        }
    }

    fn texts(&self) -> &'static Language {
        i18n::language(&self.config.language)
    }

    /// Saves the settings and the place in the current song.
    fn save(&mut self) {
        self.config.last_song = self.player.song().cloned();
        self.config.last_position = self.player.position();
        if let Err(e) = self.config.save(&self.config_path) {
            self.tray.balloon(&with(self.texts().save_failed, e));
        }
    }

    fn should_play(&self) -> bool {
        self.enabled && self.gate.playing && self.now() >= self.retry_at
    }

    fn update_volume(&mut self) {
        // Squared, so that the steps sound even.
        let volume = (self.config.volume as f64 / 100.0).powi(2) * self.fade;
        // With sine and cosine, both songs together sound as loud as one.
        let (incoming, outgoing) = (self.crossfade * FRAC_PI_2).sin_cos();
        self.player.set_volume(volume * self.loudness * incoming);
        self.player.set_outgoing_volume(volume * self.outgoing_loudness * outgoing);
    }

    fn measure_loudness(&mut self) {
        self.loudness = match self.player.song() {
            Some(song) if self.config.same_loudness => loudness::correction(song),
            _ => 1.0,
        };
        self.log(&format!("loudness: x{:.2}", self.loudness));
    }

    fn on_snapshot(&mut self, snapshot: Snapshot) {
        let was_playing = self.gate.playing;
        let echo = self.gate.update(self.now(), &snapshot, &self.config);
        if self.gate.playing != was_playing {
            self.log(&match &self.gate.paused_by {
                Some(reason) => format!("pause: {reason:?}"),
                None => "nothing in the way: may play".into(),
            });
            if !self.gate.playing && !self.config.resume {
                self.enabled = false;
            }
        }
        if let Some(app) = echo {
            self.log(&format!("echo: {app}"));
            self.config.set_rule(&app, Rule::Ignore);
            self.save();
            self.tray.balloon(&with(self.texts().echo_found, app));
        }

        let old = std::mem::replace(&mut self.snapshot, snapshot);
        let default_changed = self.player.output.is_empty()
            && !old.default_output.is_empty()
            && old.default_output != self.snapshot.default_output;
        if default_changed || self.player.output != self.output() {
            self.change_output();
        }
        // While the user paused it, a restart would bring the music back.
        if self.updated && self.enabled && !self.running && self.view.is_none() {
            self.restart();
        }
        self.refresh();
    }

    /// The chosen output, or empty for the one of Windows, also while the chosen one is away.
    fn output(&self) -> &str {
        let chosen = &self.config.output;
        if self.snapshot.outputs.iter().any(|output| output.id == *chosen) { chosen } else { "" }
    }

    /// Goes on with the song in the current output.
    fn change_output(&mut self) {
        self.player.output = self.output().into();
        self.log(&format!("output: {}", self.player.output));
        if self.player.is_open() {
            self.player.put_away();
            self.end_crossfade();
            if self.running {
                self.start();
            }
        }
    }

    fn on_player_event(&mut self, event: Event) {
        match event {
            Event::Playing => {
                self.failures = 0;
                self.log(&format!("playing from {:.1} s", self.player.position()));
            }
            Event::Ended => self.song_ended(),
            Event::Failed
                if !self.player.output.is_empty()
                    && !monitor::is_connected(&self.player.output) =>
            {
                self.snapshot.outputs.retain(|output| output.id != self.player.output);
                self.change_output();
            }
            Event::Failed => {
                self.failures += 1;
                self.next_song();
            }
        }
        self.refresh();
    }

    fn song_ended(&mut self) {
        if self.config.repeat {
            self.change_song(self.player.song().cloned());
        } else {
            self.next_song();
        }
    }

    fn next_song(&mut self) {
        self.change_song(None);
    }

    /// Goes back to the song before, or to the beginning of the first one.
    fn previous_song(&mut self) {
        let song = self.playlist.previous().or_else(|| self.player.song().cloned());
        self.change_song(song);
    }

    /// Without a song, the next one plays.
    fn change_song(&mut self, song: Option<PathBuf>) {
        self.player.set_song(song, 0.0);
        self.retry_at = 0;
        if self.running {
            self.start();
        }
    }

    /// Plays the current song, or the next one that opens.
    fn start(&mut self) {
        while self.failures < MAX_FAILURES {
            if self.player.song().is_none() {
                let Some(song) = self.playlist.next() else {
                    break;
                };
                self.log(&format!("song: {}", playlist::title(&song)));
                self.player.set_song(Some(song), 0.0);
                self.save();
            }
            if !self.player.is_open() {
                self.measure_loudness();
            }
            self.update_volume();
            match self.player.play() {
                Ok(()) => {
                    self.running = true;
                    return;
                }
                Err(e) => {
                    self.log(&format!("could not open the song: {e}"));
                    self.failures += 1;
                    self.player.set_song(None, 0.0);
                }
            }
        }
        self.log("no song to play, trying again later");
        self.failures = 0;
        self.running = false;
        self.fade = 0.0;
        self.retry_at = self.now() + RETRY_AFTER_MS;
    }

    /// Begins the next song over the end of the current one.
    fn begin_crossfade(&mut self) {
        self.player.make_outgoing();
        self.outgoing_loudness = self.loudness;
        self.crossfade = 0.0;
        self.log("crossfade");
        self.song_ended();
    }

    fn end_crossfade(&mut self) {
        self.crossfade = 1.0;
        self.player.stop_outgoing();
    }

    fn set_folder(&mut self, folder: PathBuf) {
        if !self.config.folders.contains(&folder) {
            self.config.folders.push(folder.clone());
        }
        self.config.folder = folder.clone();
        self.playlist.set_folder(folder);
        self.next_song();
        self.save();
        self.refresh();
    }

    /// Brings the music, the monitor and the tray in line with the current state.
    fn refresh(&mut self) {
        if self.should_play() && !self.running {
            let _ = unsafe { KillTimer(Some(self.window), PUT_AWAY_TIMER) };
            self.start();
        }
        let is_ending = self.player.seconds_left().is_some_and(|left| left < CROSSFADE_MS / 1000.0);
        if self.config.crossfade && self.running && self.should_play() && is_ending {
            self.begin_crossfade();
        }
        self.update_volume();
        let target = if self.should_play() { 1.0 } else { 0.0 };
        if self.running && (self.fade != target || self.crossfade < 1.0) {
            unsafe { SetTimer(Some(self.window), FADE_TIMER, FADE_STEP_MS, None) };
        }

        let monitor_every = match (self.enabled, self.gate.playing) {
            (true, true) => 200, // to pause without delay
            (true, false) => 500,
            (false, _) => 3000, // only for the list of apps in the settings
        };
        if MONITOR_EVERY_MS.swap(monitor_every, Ordering::Relaxed) > monitor_every {
            self.monitor_thread.unpark();
        }

        let status = self.status();
        let playing = self.running && self.should_play();
        self.tray.show(playing, &status);
        if let (Some(media), Some(song)) = (&mut self.media, self.player.song()) {
            media.show(song, playing, self.player.position());
        }
    }

    fn on_media_event(&mut self, event: media::Event) {
        match event {
            media::Event::Play if self.enabled => self.gate.play_soon(),
            media::Event::Pause if !self.enabled => {}
            media::Event::Play | media::Event::Pause => self.run_command(Command::PauseOrResume),
            media::Event::Next => self.run_command(Command::NextSong),
            media::Event::Previous => self.run_command(Command::PreviousSong),
            media::Event::Seek(seconds) => {
                self.player.seek(seconds);
                self.refresh();
            }
            media::Event::Read(details) => {
                if let Some(media) = &mut self.media
                    && let Err(e) = media.show_details(&details, self.player.position())
                {
                    self.log(&format!("could not show the song in the media controls: {e}"));
                }
            }
        }
    }

    fn on_fade_timer(&mut self) {
        let should_play = self.should_play();
        let step = FADE_STEP_MS as f64;
        self.fade = if should_play {
            (self.fade + step / FADE_IN_MS).min(1.0)
        } else {
            (self.fade - step / FADE_OUT_MS).max(0.0)
        };
        self.crossfade += step / CROSSFADE_MS;
        if self.crossfade >= 1.0 {
            self.end_crossfade();
        }
        self.update_volume();

        if self.fade == 0.0 && !should_play {
            self.player.pause();
            self.end_crossfade();
            self.running = false;
            self.save();
            unsafe { SetTimer(Some(self.window), PUT_AWAY_TIMER, PUT_AWAY_AFTER_MS, None) };
        }
        if !self.running || (should_play && self.fade == 1.0 && self.crossfade == 1.0) {
            let _ = unsafe { KillTimer(Some(self.window), FADE_TIMER) };
        }
    }

    fn on_put_away_timer(&mut self) {
        let _ = unsafe { KillTimer(Some(self.window), PUT_AWAY_TIMER) };
        if !self.running {
            self.player.put_away();
            self.log("song put away");
        }
    }

    /// Asks on a thread of its own, because the answer can take a while.
    fn look_for_updates(&self, asked_by_user: bool) {
        let window = self.window.0 as isize;
        let install = self.config.auto_update && update::can_install();
        std::thread::spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            *LATEST_UPDATE.lock().unwrap() = Some(update::look(install));
            let window = HWND(window as *mut _);
            let _ =
                PostMessageW(Some(window), WM_UPDATE, WPARAM(asked_by_user as usize), LPARAM(0));
        });
    }

    fn on_update(&mut self, update: Result<Update>, asked_by_user: bool) {
        self.log(&format!("update: {update:?}"));
        self.updated |= matches!(update, Ok(Update::Installed));
        if !asked_by_user {
            return;
        }
        let t = self.texts();
        match update {
            Ok(Update::Installed) => self.restart(),
            Ok(Update::Found(version)) => {
                self.tray.balloon(&with(t.update_found, version));
                shell::open("https://github.com/adrielfig/Anfin/releases/latest");
            }
            Ok(Update::UpToDate) => self.tray.balloon(t.up_to_date),
            Err(_) => self.tray.balloon(t.update_failed),
        }
    }

    fn restart(&mut self) {
        self.exit_code = if self.view.is_some() { RESTART_WITH_WINDOW } else { RESTART };
        // Not destroyed here, because closing also needs the app.
        let _ = unsafe { PostMessageW(Some(self.window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }

    fn status(&self) -> String {
        let t = self.texts();
        if !self.enabled {
            return t.paused.into();
        }
        if self.now() < self.retry_at {
            return t.no_songs.into();
        }
        match &self.gate.paused_by {
            Some(Reason::Sound(app)) => with(t.paused_for, app),
            Some(Reason::Microphone(app)) => with(t.paused_for_microphone, app),
            Some(Reason::FullScreen(app)) => with(t.paused_for_full_screen, app),
            None if !self.gate.playing => t.waiting.into(),
            None => {
                let title = self.player.song().map(|s| playlist::title(s)).unwrap_or_default();
                with(t.playing, if title.is_empty() { t.untitled } else { &title })
            }
        }
    }
}

/// Runs `f` with the app, unless it is closed or already in use.
fn with_app<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|app| app.try_borrow_mut().ok()?.as_mut().map(f))
}

unsafe extern "system" fn window_proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_SNAPSHOT => {
            let snapshot = LATEST_SNAPSHOT.lock().unwrap().take();
            if let Some(snapshot) = snapshot {
                with_app(|app| app.on_snapshot(snapshot));
            }
        }
        WM_PLAYER => {
            with_app(|app| app.player.event(wp, lp).map(|event| app.on_player_event(event)));
        }
        WM_TIMER if wp.0 == FADE_TIMER => {
            with_app(App::on_fade_timer);
        }
        WM_TIMER if wp.0 == PUT_AWAY_TIMER => {
            with_app(App::on_put_away_timer);
        }
        WM_TRAY => match lp.0 as u32 {
            WM_RBUTTONUP | WM_CONTEXTMENU => menu::open(window),
            WM_LBUTTONUP => window::open(),
            _ => {}
        },
        WM_HOTKEY => menu::run_shortcut(wp.0),
        WM_ALREADY_OPEN => window::open(),
        WM_TIMER if wp.0 == UPDATE_TIMER => {
            unsafe { SetTimer(Some(window), UPDATE_TIMER, UPDATE_CHECK_EVERY_MS, None) };
            with_app(|app| {
                if app.config.auto_update && update::can_install() {
                    app.look_for_updates(false);
                }
            });
        }
        WM_UPDATE => {
            let update = LATEST_UPDATE.lock().unwrap().take();
            if let Some(update) = update {
                with_app(|app| app.on_update(update, wp.0 != 0));
            }
        }
        WM_MEDIA => {
            with_app(|app| media::events().into_iter().for_each(|event| app.on_media_event(event)));
        }
        // Windows is shutting down.
        WM_ENDSESSION => {
            with_app(App::save);
        }
        WM_DESTROY => {
            let exit_code = with_app(|app| {
                app.save();
                app.tray.remove();
                app.exit_code
            });
            APP.with(|app| app.take());
            unsafe { PostQuitMessage(exit_code.unwrap_or_default()) };
        }
        _ if Some(&msg) == TASKBAR_CREATED.get() => {
            with_app(|app| app.tray.add());
        }
        _ => return unsafe { DefWindowProcW(window, msg, wp, lp) },
    }
    LRESULT(0)
}

/// Runs on a thread of its own, because the audio service can be slow to answer.
fn watch_other_apps(window: isize) {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut monitor = None;
    loop {
        if monitor.is_none() {
            monitor = Monitor::new().ok();
        }
        match monitor.as_mut().map(Monitor::read) {
            Some(Ok(snapshot)) => {
                *LATEST_SNAPSHOT.lock().unwrap() = Some(snapshot);
                let window = HWND(window as *mut _);
                let _ = unsafe { PostMessageW(Some(window), WM_SNAPSHOT, WPARAM(0), LPARAM(0)) };
            }
            _ => monitor = None, // the audio service restarted
        }
        let pause = MONITOR_EVERY_MS.load(Ordering::Relaxed);
        std::thread::park_timeout(Duration::from_millis(pause as u64));
    }
}

fn run() -> Result<()> {
    let mut config_path = shell::program().with_file_name("anfin.ini");
    let mut uses_own_config = true;
    let mut logging = false;
    let mut in_background = false;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--log" {
            logging = true;
        } else if arg == "--background" {
            in_background = true;
        } else if arg == "--config"
            && let Some(path) = args.next()
        {
            config_path = path.into();
            uses_own_config = false;
        }
    }

    unsafe {
        let single_instance = CreateMutexW(None, false, w!("Anfin.SingleInstance"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(other) = FindWindowW(WINDOW_CLASS, None) {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                let _ = PostMessageW(Some(other), WM_ALREADY_OPEN, WPARAM(0), LPARAM(0));
            }
            return Ok(());
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;

        let instance = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: WINDOW_CLASS,
            ..Default::default()
        });
        let _ = TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        // Never shown, but not a message-only window: those do not hear "TaskbarCreated".
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            WINDOW_CLASS,
            w!("Anfin"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )?;

        let config = Config::load(&config_path);
        let seed = std::time::UNIX_EPOCH.elapsed().map_or(1, |time| time.as_nanos() as u64);
        let mut playlist = Playlist::new(config.folder.clone(), config.shuffle, seed);
        let mut player = Player::new(window, WM_PLAYER)?;
        if let Some(song) = config.last_song.clone().filter(|s| s.starts_with(&config.folder)) {
            playlist.last = Some(song.clone());
            player.set_song(Some(song), config.last_position);
        }

        let window_id = window.0 as isize;
        let app = App {
            window,
            log: logging.then(|| File::create(config_path.with_extension("log")).ok()).flatten(),
            config,
            config_path,
            clock: Instant::now(),
            monitor_thread: std::thread::spawn(move || watch_other_apps(window_id))
                .thread()
                .clone(),
            snapshot: Snapshot::default(),
            gate: Gate::default(),
            playlist,
            player,
            tray: shell::Tray::new(window, WM_TRAY)?,
            media: Media::new(window, WM_MEDIA).ok(),
            view: None,
            enabled: true,
            running: false,
            fade: 0.0,
            loudness: 1.0,
            crossfade: 1.0,
            outgoing_loudness: 1.0,
            failures: 0,
            retry_at: 0,
            updated: false,
            exit_code: 0,
        };
        APP.set(Some(app));

        with_app(|app| {
            if !shell::register_shortcuts(window, &app.config.shortcuts) {
                app.log("another app uses the same shortcuts");
            }
        });

        // If the program was moved, this corrects its place in the startup list.
        if uses_own_config && shell::starts_with_windows() {
            shell::set_start_with_windows(true);
        }

        update::remove_old_program();
        SetTimer(Some(window), UPDATE_TIMER, FIRST_UPDATE_CHECK_MS, None);

        if !in_background {
            window::open();
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let exit_code = msg.wParam.0 as i32;
        if exit_code != 0 {
            CloseHandle(single_instance)?;
            let args = std::env::args_os().skip(1).filter(|arg| arg != "--background");
            let mut program = std::process::Command::new(shell::program());
            program.args(args);
            if exit_code == RESTART {
                program.arg("--background");
            }
            program.spawn()?;
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        let text = HSTRING::from(with(i18n::language("auto").launch_failed, e));
        unsafe { MessageBoxW(None, &text, w!("Anfin"), MB_ICONERROR) };
    }
}
