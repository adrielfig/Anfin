//! Anfin: plays songs from a folder while nothing else on the PC is making sound.
//!
//! Options: `--config <file>` uses another settings file, `--log` writes what happens to a
//! ".log" file beside the settings.
#![windows_subsystem = "windows"]

mod config;
mod gate;
mod i18n;
mod levels;
mod player;
mod playlist;
mod shell;

use config::{Config, Rule, same};
use gate::Gate;
use i18n::{Lang, Texts, with};
use levels::Snapshot;
use player::{Event, Player};
use playlist::Playlist;
use std::cell::RefCell;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

const WM_TRAY: u32 = WM_APP;
const WM_LEVELS: u32 = WM_APP + 1;
const WM_MEDIA: u32 = WM_APP + 2;
const WM_ANOTHER_COPY: u32 = WM_APP + 3;

/// How often to read the levels: fast while playing, to stop soon; slower while waiting; rarely
/// while paused by the user, only to keep the list of apps in the menu fresh.
const READ_PLAYING_MS: u32 = 200;
const READ_WAITING_MS: u32 = 500;
const READ_PAUSED_MS: u32 = 3000;
/// After this long paused, the song is put away to free memory.
const SLEEP_AFTER_MS: u32 = 30_000;
const FADE_TIMER: usize = 1;
const SLEEP_TIMER: usize = 2;
const FADE_STEP_MS: u32 = 30;
const FADE_IN_MS: f64 = 1500.0;
const FADE_OUT_MS: f64 = 400.0;
const MAX_FAILURES: u32 = 10;
const RETRY_AFTER_MS: u64 = 30_000;

const CLASS: PCWSTR = w!("AnfinWindow");
const VOLUMES: [u32; 10] = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100];
const SILENCES: [u32; 6] = [3, 5, 8, 15, 30, 60];

const ID_TOGGLE: usize = 1;
const ID_NEXT: usize = 2;
const ID_SHUFFLE: usize = 3;
const ID_PICK: usize = 4;
const ID_OPEN: usize = 5;
const ID_STARTUP: usize = 6;
const ID_EXIT: usize = 7;
const ID_VOLUME: usize = 100; // + percent
const ID_SILENCE: usize = 300; // + position in SILENCES
const ID_LANGUAGE: usize = 400; // automatic, then + 1 + position in Lang::ALL
const ID_APP: usize = 1000; // + 3 * position in App::menu_apps + position in RULES
const RULES: [Rule; 3] = [Rule::Pause, Rule::IgnoreShort, Rule::Ignore];

static LATEST: Mutex<Option<Snapshot>> = Mutex::new(None);
static READ_EVERY_MS: AtomicU32 = AtomicU32::new(READ_WAITING_MS);
static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

struct App {
    window: HWND,
    reader: Option<std::thread::Thread>,
    cfg: Config,
    cfg_path: PathBuf,
    log: Option<std::fs::File>,
    clock: Instant,
    gate: Gate,
    list: Playlist,
    player: Player,
    tray: shell::Tray,
    enabled: bool,
    running: bool,
    fade: f64, // 0 silent, 1 full volume
    failures: u32,
    retry_at: u64,
    apps: Vec<(String, bool)>, // apps with an audio session, and whether each sounds now
    menu_apps: Vec<String>,
    output: String,
    shown: (bool, String),
}

impl App {
    fn now(&self) -> u64 {
        self.clock.elapsed().as_millis() as u64
    }

    fn texts(&self) -> &'static Texts {
        self.cfg.language.unwrap_or_else(Lang::of_windows).texts()
    }

    fn log(&mut self, text: &str) {
        let now = self.now();
        if let Some(file) = &mut self.log {
            let _ = writeln!(file, "{:9.2} {text}", now as f64 / 1000.0);
        }
    }

    fn save(&mut self) {
        if let Err(e) = self.cfg.save(&self.cfg_path) {
            self.tray.balloon(&with(self.texts().save_failed, e));
        }
    }

    fn wanted(&self) -> bool {
        self.enabled && self.gate.playing() && self.now() >= self.retry_at
    }

    fn on_levels(&mut self, snap: Snapshot) {
        let was = self.gate.playing();
        let echo = self.gate.update(self.now(), &snap.others, snap.own > 0.001);
        if self.gate.playing() != was {
            let text = match self.gate.culprit() {
                Some(app) => format!("pause: {app}"),
                None => "silence: may play".to_string(),
            };
            self.log(&text);
        }
        if let Some(name) = echo {
            self.log(&format!("echo found: {name}"));
            self.set_rule(&name, Rule::Ignore);
            self.tray.balloon(&with(self.texts().echo_found, name));
        }
        self.apps.clear();
        for app in snap.others {
            let loud = app.peak > 0.001;
            match self.apps.iter_mut().find(|(n, _)| same(n, &app.name)) {
                Some(known) => known.1 |= loud,
                None => self.apps.push((app.name, loud)),
            }
        }
        if !snap.output.is_empty() && snap.output != self.output {
            let first = self.output.is_empty();
            self.output = snap.output;
            if !first {
                self.follow_output();
            }
        }
        self.refresh();
    }

    /// The default output changed: reopen the song there, at the same point.
    fn follow_output(&mut self) {
        self.log("default output changed");
        if !self.player.awake() {
            return; // it will open on the new output when it wakes
        }
        if let Some(song) = self.player.song.clone() {
            let at = self.player.position();
            if self.player.load(&song, self.gain(), at).is_ok() && self.running {
                self.player.play();
            }
        }
    }

    fn on_media(&mut self, event: Event) {
        match event {
            Event::Playing => {
                self.failures = 0;
                self.log(&format!("playing from {:.1} s", self.player.position()));
            }
            Event::Ended => {
                self.next_song();
            }
            Event::Failed => {
                let song = self.player.song.as_deref().map(playlist::title).unwrap_or_default();
                self.log(&format!("could not play: {song}"));
                self.failures += 1;
                self.next_song();
            }
        }
        self.refresh();
    }

    /// Loads the next song that opens, and plays it if music is running.
    fn next_song(&mut self) -> bool {
        self.player.unload();
        while self.failures < MAX_FAILURES {
            let Some(song) = self.list.next() else { break };
            match self.player.load(&song, self.gain(), 0.0) {
                Ok(()) => {
                    self.log(&format!("song: {}", playlist::title(&song)));
                    if self.running {
                        self.player.play();
                    }
                    return true;
                }
                Err(e) => {
                    self.log(&format!("could not open {}: {e}", song.display()));
                    self.failures += 1;
                }
            }
        }
        self.failures = 0;
        self.running = false;
        self.fade = 0.0;
        self.retry_at = self.now() + RETRY_AFTER_MS;
        self.log("nothing to play, trying again later");
        false
    }

    /// Volume the player should have now. Squared, so that the steps sound even.
    fn gain(&self) -> f64 {
        (self.cfg.volume as f64 / 100.0).powi(2) * self.fade
    }

    /// Brings the player and the tray icon in line with what is wanted.
    fn refresh(&mut self) {
        if self.wanted() && !self.running {
            let ready = self.player.song.is_some() && self.player.wake(self.gain()).is_ok();
            if ready || self.next_song() {
                self.running = true;
                self.player.play();
                let _ = unsafe { KillTimer(Some(self.window), SLEEP_TIMER) };
            }
        }
        self.set_pace();
        let target = if self.wanted() { 1.0 } else { 0.0 };
        if self.running && self.fade != target {
            unsafe { SetTimer(Some(self.window), FADE_TIMER, FADE_STEP_MS, None) };
        }
        let status = (self.running && self.wanted(), self.status());
        if status != self.shown {
            self.tray.show(status.0, &status.1);
            self.shown = status;
        }
    }

    fn set_pace(&self) {
        let pace = match (self.enabled, self.gate.playing()) {
            (false, _) => READ_PAUSED_MS,
            (true, false) => READ_WAITING_MS,
            (true, true) => READ_PLAYING_MS,
        };
        if READ_EVERY_MS.swap(pace, Ordering::Relaxed) > pace
            && let Some(reader) = &self.reader
        {
            reader.unpark(); // do not wait for the end of a longer pause
        }
    }

    fn on_sleep(&mut self) {
        let _ = unsafe { KillTimer(Some(self.window), SLEEP_TIMER) };
        if !self.running && self.player.awake() {
            self.player.sleep();
            self.log("asleep");
        }
    }

    fn on_fade(&mut self) {
        let step = FADE_STEP_MS as f64;
        let wanted = self.wanted();
        self.fade = if wanted {
            (self.fade + step / FADE_IN_MS).min(1.0)
        } else {
            (self.fade - step / FADE_OUT_MS).max(0.0)
        };
        self.player.set_volume(self.gain());
        if self.fade == 0.0 && !wanted {
            self.player.pause();
            self.running = false;
            unsafe { SetTimer(Some(self.window), SLEEP_TIMER, SLEEP_AFTER_MS, None) };
        }
        if !self.running || (wanted && self.fade == 1.0) {
            let _ = unsafe { KillTimer(Some(self.window), FADE_TIMER) };
        }
    }

    fn status(&self) -> String {
        let t = self.texts();
        if !self.enabled {
            t.paused_by_user.to_string()
        } else if self.now() < self.retry_at {
            t.no_songs.to_string()
        } else if self.gate.playing() {
            let title = self.player.song.as_deref().map(playlist::title).unwrap_or_default();
            with(t.playing, if title.is_empty() { t.untitled } else { &title })
        } else if let Some(app) = self.gate.culprit() {
            with(t.paused_for, app)
        } else {
            t.waiting.to_string()
        }
    }

    fn set_rule(&mut self, name: &str, rule: Rule) {
        self.cfg.set_rule(name, rule);
        self.gate.set_rules(&self.cfg.ignored, &self.cfg.short_ignored);
        self.save();
    }

    fn build_menu(&mut self) -> Result<shell::Menu> {
        let t = self.texts();
        let menu = shell::Menu::new()?;
        menu.label(&self.status());
        menu.item(ID_TOGGLE, if self.enabled { t.pause } else { t.resume }, false);
        menu.item(ID_NEXT, t.next, false);
        menu.separator();

        // Every app with an audio session now, plus those that already have a rule.
        let known = self.cfg.ignored.iter().chain(&self.cfg.short_ignored);
        let mut names: Vec<String> = known.cloned().collect();
        for (app, _) in &self.apps {
            if !names.iter().any(|n| same(n, app)) {
                names.push(app.clone());
            }
        }
        names.sort_by_key(|n| n.to_lowercase());
        let apps = shell::Menu::new()?;
        for (i, name) in names.iter().enumerate() {
            let current = self.cfg.rule(name);
            let choices = shell::Menu::new()?;
            for (r, rule) in RULES.into_iter().enumerate() {
                let text = match rule {
                    Rule::Pause => t.rule_pause,
                    Rule::IgnoreShort => t.rule_ignore_short,
                    Rule::Ignore => t.rule_ignore,
                };
                choices.item(ID_APP + 3 * i + r, text, rule == current);
            }
            let loud = self.apps.iter().any(|(n, loud)| *loud && same(n, name));
            let mark = if loud { " ♪" } else { "" };
            let note = match current {
                Rule::Pause => t.note_pause,
                Rule::IgnoreShort => t.note_ignore_short,
                Rule::Ignore => t.note_ignore,
            };
            apps.submenu(&format!("{name}{mark}\t{note}"), choices);
        }
        apps.separator();
        apps.label(t.app_sounds_hint);
        menu.submenu(t.app_sounds, apps);
        self.menu_apps = names;

        let volume = shell::Menu::new()?;
        for v in VOLUMES {
            volume.item(ID_VOLUME + v as usize, &format!("{v}%"), v == self.cfg.volume);
        }
        menu.submenu(t.volume, volume);
        let silence = shell::Menu::new()?;
        for (i, s) in SILENCES.iter().enumerate() {
            silence.item(ID_SILENCE + i, &with(t.seconds, s), *s == self.cfg.resume_after_s);
        }
        menu.submenu(t.resume_after, silence);
        menu.item(ID_SHUFFLE, t.shuffle, self.cfg.shuffle);
        menu.separator();
        menu.item(ID_PICK, t.choose_folder, false);
        menu.item(ID_OPEN, t.open_folder, false);
        menu.item(ID_STARTUP, t.start_with_windows, shell::starts_with_windows());
        let languages = shell::Menu::new()?;
        languages.item(ID_LANGUAGE, t.language_auto, self.cfg.language.is_none());
        languages.separator();
        for (i, lang) in Lang::ALL.into_iter().enumerate() {
            languages.item(ID_LANGUAGE + 1 + i, lang.name(), self.cfg.language == Some(lang));
        }
        menu.submenu(t.language, languages);
        menu.separator();
        menu.item(ID_EXIT, t.exit, false);
        Ok(menu)
    }

    fn command(&mut self, id: usize) {
        match id {
            ID_TOGGLE => {
                self.enabled = !self.enabled;
                self.retry_at = 0;
                if self.enabled {
                    self.gate.reset(true);
                }
            }
            ID_NEXT => {
                self.retry_at = 0;
                self.next_song();
                if !self.enabled {
                    self.enabled = true;
                    self.gate.reset(true);
                }
            }
            ID_SHUFFLE => {
                self.cfg.shuffle = !self.cfg.shuffle;
                self.list.set_shuffle(self.cfg.shuffle);
                self.save();
            }
            ID_OPEN => shell::open_folder(&self.cfg.folder),
            ID_STARTUP => {
                if !shell::set_start_with_windows(!shell::starts_with_windows()) {
                    self.tray.balloon(self.texts().startup_failed);
                }
            }
            _ if id >= ID_APP => {
                let (app, rule) = ((id - ID_APP) / 3, (id - ID_APP) % 3);
                if let Some(name) = self.menu_apps.get(app).cloned() {
                    self.set_rule(&name, RULES[rule]);
                }
            }
            _ if id >= ID_LANGUAGE => {
                // The first choice, "automatic", wraps to a position that does not exist.
                self.cfg.language = Lang::ALL.get((id - ID_LANGUAGE).wrapping_sub(1)).copied();
                self.save();
            }
            _ if id >= ID_SILENCE => {
                if let Some(s) = SILENCES.get(id - ID_SILENCE) {
                    self.cfg.resume_after_s = *s;
                    self.gate.resume_after_ms = *s as u64 * 1000;
                    self.save();
                }
            }
            _ if id >= ID_VOLUME => {
                self.cfg.volume = (id - ID_VOLUME).min(100) as u32;
                self.player.set_volume(self.gain());
                self.save();
            }
            _ => {}
        }
        self.refresh();
    }

    fn set_folder(&mut self, folder: PathBuf) {
        self.cfg.folder = folder.clone();
        self.save();
        self.list.set_folder(folder);
        self.retry_at = 0;
        self.next_song();
        self.refresh();
    }
}

/// Runs `f` with the app. None while it is being set up, torn down or already in use.
fn with_app<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|app| app.try_borrow_mut().ok()?.as_mut().map(f))
}

fn open_menu(window: HWND) {
    // The menu and the folder picker run message loops, so the app is not held during them.
    let Some(Ok(menu)) = with_app(App::build_menu) else { return };
    match menu.choose(window) {
        0 => {}
        ID_EXIT => {
            let _ = unsafe { DestroyWindow(window) };
        }
        ID_PICK => {
            let Some((current, title)) =
                with_app(|a| (a.cfg.folder.clone(), a.texts().folder_window))
            else {
                return;
            };
            if let Some(folder) = shell::pick_folder(window, &current, title) {
                with_app(|a| a.set_folder(folder));
            }
        }
        id => {
            with_app(|a| a.command(id));
        }
    }
}

unsafe extern "system" fn window_proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_LEVELS => {
            let snap = LATEST.lock().ok().and_then(|mut l| l.take());
            if let Some(snap) = snap {
                with_app(|a| a.on_levels(snap));
            }
        }
        WM_MEDIA => {
            with_app(|a| a.player.event(wp, lp).map(|e| a.on_media(e)));
        }
        WM_TIMER if wp.0 == FADE_TIMER => {
            with_app(App::on_fade);
        }
        WM_TIMER if wp.0 == SLEEP_TIMER => {
            with_app(App::on_sleep);
        }
        WM_TRAY => match lp.0 as u32 {
            WM_RBUTTONUP | WM_CONTEXTMENU => open_menu(window),
            WM_LBUTTONDBLCLK => {
                with_app(|a| a.command(ID_TOGGLE));
            }
            _ => {}
        },
        WM_ANOTHER_COPY => {
            with_app(|a| a.tray.balloon(a.texts().already_open));
        }
        WM_DESTROY => {
            APP.with(|app| {
                if let Some(app) = app.borrow_mut().take() {
                    app.tray.remove();
                }
            });
            unsafe { PostQuitMessage(0) };
        }
        _ if Some(&msg) == TASKBAR_CREATED.get() => {
            with_app(|a| a.tray.add());
        }
        _ => return unsafe { DefWindowProcW(window, msg, wp, lp) },
    }
    LRESULT(0)
}

fn read_levels(window: isize) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let mut reader = None;
    loop {
        if reader.is_none() {
            reader = levels::Reader::new().ok();
        }
        match reader.as_mut().map(|r| r.read()) {
            Some(Ok(snap)) => {
                if let Ok(mut latest) = LATEST.lock() {
                    *latest = Some(snap);
                }
                let window = HWND(window as *mut _);
                let _ = unsafe { PostMessageW(Some(window), WM_LEVELS, WPARAM(0), LPARAM(0)) };
            }
            _ => reader = None, // the audio service restarted: connect again
        }
        std::thread::park_timeout(Duration::from_millis(
            READ_EVERY_MS.load(Ordering::Relaxed) as u64
        ));
    }
}

fn run() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mut custom = None;
    let mut logging = false;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--config") => custom = args.next().map(PathBuf::from),
            Some("--log") => logging = true,
            _ => {}
        }
    }

    unsafe {
        let _single = CreateMutexW(None, false, w!("Anfin.SingleInstance"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(other) = FindWindowW(CLASS, None) {
                let _ = PostMessageW(Some(other), WM_ANOTHER_COPY, WPARAM(0), LPARAM(0));
            }
            return Ok(());
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;

        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassW(&class);
        let _ = TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        // Hidden, but a normal window: message-only ones do not hear "TaskbarCreated".
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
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

        let is_custom = custom.is_some();
        let cfg_path = custom.unwrap_or_else(|| {
            std::env::current_exe().unwrap_or_default().with_file_name("anfin.ini")
        });
        let cfg = Config::load(&cfg_path);
        let seed = std::time::UNIX_EPOCH.elapsed().map_or(1, |d| d.as_nanos() as u64);
        let mut gate = Gate::new(cfg.resume_after_s as u64 * 1000);
        gate.set_rules(&cfg.ignored, &cfg.short_ignored);
        let log =
            if logging { std::fs::File::create(cfg_path.with_extension("log")).ok() } else { None };
        let app = App {
            window,
            reader: None,
            log,
            clock: Instant::now(),
            gate,
            list: Playlist::new(cfg.folder.clone(), cfg.shuffle, seed),
            player: Player::new(window, WM_MEDIA)?,
            tray: shell::Tray::new(window, WM_TRAY)?,
            enabled: true,
            running: false,
            fade: 0.0,
            failures: 0,
            retry_at: 0,
            apps: Vec::new(),
            menu_apps: Vec::new(),
            output: String::new(),
            shown: Default::default(),
            cfg,
            cfg_path,
        };
        APP.with(|slot| *slot.borrow_mut() = Some(app));
        // If the program was moved, point the startup entry at the new place.
        if !is_custom && shell::starts_with_windows() {
            shell::set_start_with_windows(true);
        }

        let target = window.0 as isize;
        let reader = std::thread::spawn(move || read_levels(target)).thread().clone();
        with_app(|a| a.reader = Some(reader));

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        let text = windows::core::HSTRING::from(with(Lang::of_windows().texts().launch_failed, e));
        unsafe { MessageBoxW(None, &text, w!("Anfin"), MB_ICONERROR) };
    }
}
