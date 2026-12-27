//! The window: the song that plays and the settings.
//!
//! Each `draw` lays out the whole window again and notes in `View::areas` what can be clicked, so
//! a new setting is one more line in `draw_music`, `draw_pauses` or `draw_general`.

use crate::canvas::{Align, Canvas, Font, Rect};
use crate::config::{Rule, contains};
use crate::i18n::{LANGUAGES, with};
use crate::menu::{self, Command};
use crate::playlist::{is_song, title};
use crate::song::{self, Details, Picture};
use crate::{App, VERSION, shell, update, with_app};
use std::path::PathBuf;
use std::sync::Mutex;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;
use windows::Win32::Graphics::Dwm::DwmExtendFrameIntoClientArea;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{MARGINS, WM_MOUSELEAVE};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

const WINDOW_CLASS: PCWSTR = w!("AnfinPlayer");
const WM_DETAILS: u32 = WM_APP;
const REDRAW_TIMER: usize = 1;

const WIDTH: f32 = 360.0;
const HEIGHT: f32 = 544.0;
const TOP_BAR: f32 = 40.0;
/// Between the name of a setting and its control.
const NAME_GAP: f32 = 12.0;
const MARGIN: f32 = 20.0;

const COVER: Rect = Rect { x: 68.0, y: 52.0, w: 224.0, h: 224.0 };
const SEEK: Rect = Rect { x: 32.0, y: 346.0, w: 296.0, h: 20.0 };
const FOLDER: Rect = Rect { x: 68.0, y: 444.0, w: 224.0, h: 28.0 };
const VOLUME: Rect = Rect { x: 116.0, y: 484.0, w: 128.0, h: 20.0 };
/// The part of the settings that scrolls.
const PANEL: Rect = Rect { x: 0.0, y: 84.0, w: WIDTH, h: HEIGHT - 84.0 };

const BACKGROUND: u32 = 0x171c36;
const RAISED: u32 = 0x262d52;
const LINE: u32 = 0x454f80;
const TEXT: u32 = 0xf1f3fc;
const MUTED: u32 = 0xa9b1d6;
const YELLOW: u32 = 0xffd479;

static LATEST_DETAILS: Mutex<Option<(Details, Option<Picture>)>> = Mutex::new(None);

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Player,
    Music,
    Pauses,
    General,
}

#[derive(Clone)]
enum Click {
    Run(Command),
    Show(Page),
    OpenList(List),
    CloseList,
    Seek,
    Volume,
    Minimize,
    Close,
}

struct Area {
    rect: Rect,
    click: Click,
    scrolls: bool,
}

/// The text of a choice, whether it is the current one, and what it does.
type Choice = (String, bool, Command);

#[derive(Clone)]
struct List {
    /// What opened the list, which goes below it, or above it if there is no room.
    control: Rect,
    choices: Vec<Choice>,
}

pub struct View {
    window: HWND,
    canvas: Canvas,
    page: Page,
    list: Option<List>,
    areas: Vec<Area>,
    pointer: Option<(f32, f32)>,
    hovered: Option<usize>,
    pressed: Option<usize>,
    /// Chosen with the keyboard.
    focused: Option<usize>,
    scroll: f32,
    scroll_end: f32,
    /// Where the next row of the settings goes.
    y: f32,
    song: Option<PathBuf>,
    details: Option<Details>,
    cover: Option<ID2D1Bitmap>,
}

/// Opens the window, or brings it to the front.
pub fn open() {
    let current = with_app(|app| (app.view.as_ref().map(|view| view.window), app.texts().code));
    let Some((current, language)) = current else {
        return;
    };
    unsafe {
        if let Some(window) = current {
            if IsIconic(window).as_bool() {
                let _ = ShowWindow(window, SW_RESTORE);
            }
            let _ = SetForegroundWindow(window);
            return;
        }
        match create(language) {
            Ok(view) => {
                let window = view.window;
                with_app(|app| app.view = Some(view));
                let _ = ShowWindow(window, SW_SHOWNORMAL);
                let _ = SetForegroundWindow(window);
            }
            Err(e) => {
                with_app(|app| app.log(&format!("could not open the window: {e}")));
            }
        }
    }
}

unsafe fn create(language: &str) -> Result<View> {
    unsafe {
        let canvas = Canvas::new(language)?;
        let instance = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            hIcon: LoadIconW(Some(instance.into()), PCWSTR(1 as _)).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: WINDOW_CLASS,
            ..Default::default()
        });

        let mut pointer = POINT::default();
        let _ = GetCursorPos(&mut pointer);
        let mut monitor =
            MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(MonitorFromPoint(pointer, MONITOR_DEFAULTTOPRIMARY), &mut monitor);
        let screen = monitor.rcWork;
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            WINDOW_CLASS,
            w!("Anfin"),
            WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            screen.left,
            screen.top,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        let scale = GetDpiForWindow(window) as f32 / 96.0;
        let (width, height) = ((WIDTH * scale) as i32, (HEIGHT * scale) as i32);
        let x = (screen.left + screen.right - width) / 2;
        let y = (screen.top + screen.bottom - height) / 2;
        SetWindowPos(window, None, x, y, width, height, SWP_NOZORDER | SWP_FRAMECHANGED)?;
        // Without the frame of Windows, this keeps its shadow.
        let _ =
            DwmExtendFrameIntoClientArea(window, &MARGINS { cyTopHeight: 1, ..Default::default() });
        SetTimer(Some(window), REDRAW_TIMER, 500, None);

        Ok(View {
            window,
            canvas,
            page: Page::Player,
            list: None,
            areas: Vec::new(),
            pointer: None,
            hovered: None,
            pressed: None,
            focused: None,
            scroll: 0.0,
            scroll_end: 0.0,
            y: 0.0,
            song: None,
            details: None,
            cover: None,
        })
    }
}

fn redraw(window: HWND) {
    let _ = unsafe { InvalidateRect(Some(window), None, false) };
}

fn with_view<T>(f: impl FnOnce(&mut View) -> T) -> Option<T> {
    with_app(|app| app.view.as_mut().map(f)).flatten()
}

unsafe extern "system" fn window_proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (x, y) = (lp.0 as i16 as i32, (lp.0 >> 16) as i16 as i32);
    let scale = unsafe { GetDpiForWindow(window) }.max(96) as f32 / 96.0;
    let pointer = (x as f32 / scale, y as f32 / scale);
    match msg {
        WM_NCCALCSIZE if wp.0 != 0 => {} // the whole window is ours to draw, title bar included
        WM_NCACTIVATE => return unsafe { DefWindowProcW(window, msg, wp, LPARAM(-1)) },
        WM_NCHITTEST => {
            let mut at = POINT { x, y };
            let _ = unsafe { ScreenToClient(window, &mut at) };
            let at = (at.x as f32 / scale, at.y as f32 / scale);
            let on_button = with_view(|view| view.area_at(at).is_some()).unwrap_or(false);
            let moves_window = at.1 < TOP_BAR && !on_button;
            return LRESULT(if moves_window { HTCAPTION } else { HTCLIENT } as isize);
        }
        WM_PAINT => {
            if with_app(|app| app.paint_window(scale)).is_none() {
                return unsafe { DefWindowProcW(window, msg, wp, lp) };
            }
        }
        WM_TIMER => redraw(window),
        WM_DETAILS => {
            let details = LATEST_DETAILS.lock().unwrap().take();
            if let Some((details, cover)) = details {
                with_view(|view| view.show_details(details, cover));
            }
        }
        WM_MOUSEMOVE => {
            with_app(|app| app.on_pointer(pointer));
        }
        WM_MOUSELEAVE => {
            with_view(|view| view.pointer = None);
            redraw(window);
        }
        WM_LBUTTONDOWN => {
            unsafe { SetCapture(window) };
            with_view(|view| {
                view.pressed = view.area_at(pointer);
                view.focused = None;
            });
            with_app(|app| app.on_pointer(pointer));
            redraw(window);
        }
        WM_LBUTTONUP => {
            let click = with_app(|app| app.release(pointer)).flatten();
            let _ = unsafe { ReleaseCapture() };
            if let Some(click) = click {
                carry_out(window, click);
            }
            redraw(window);
        }
        WM_CAPTURECHANGED => {
            with_view(|view| view.pressed = None);
        }
        WM_MOUSEWHEEL => {
            let notches = (wp.0 >> 16) as i16 as f32 / 120.0;
            with_view(|view| {
                if view.list.is_none() {
                    view.scroll -= notches * 60.0;
                }
            });
            redraw(window);
        }
        WM_KEYDOWN => {
            let click = with_view(|view| view.key(VIRTUAL_KEY(wp.0 as u16))).flatten();
            if let Some(click) = click {
                carry_out(window, click);
            }
            redraw(window);
        }
        WM_DPICHANGED => {
            let at = unsafe { *(lp.0 as *const RECT) };
            let (width, height) = (at.right - at.left, at.bottom - at.top);
            let flags = SWP_NOZORDER | SWP_NOACTIVATE;
            let _ = unsafe { SetWindowPos(window, None, at.left, at.top, width, height, flags) };
            redraw(window);
        }
        WM_DESTROY => {
            with_app(|app| app.view = None);
        }
        _ => return unsafe { DefWindowProcW(window, msg, wp, lp) },
    }
    LRESULT(0)
}

fn carry_out(window: HWND, click: Click) {
    match click {
        Click::Run(command) => {
            with_view(View::close_list);
            menu::carry_out(window, command);
        }
        Click::Show(page) => {
            with_view(|view| {
                view.page = page;
                view.scroll = 0.0;
                view.focused = None;
            });
        }
        Click::OpenList(list) => {
            with_view(|view| view.list = Some(list));
        }
        Click::CloseList => {
            with_view(View::close_list);
        }
        Click::Seek | Click::Volume => {}
        Click::Minimize => {
            let _ = unsafe { ShowWindow(window, SW_MINIMIZE) };
        }
        Click::Close => {
            let _ = unsafe { DestroyWindow(window) };
        }
    }
}

/// How far along a slider the pointer is, from 0 to 1.
fn along(slider: Rect, (x, _): (f32, f32)) -> f32 {
    ((x - slider.x) / slider.w).clamp(0.0, 1.0)
}

impl App {
    fn on_pointer(&mut self, pointer: (f32, f32)) {
        let Some(view) = &mut self.view else {
            return;
        };
        if view.pointer.is_none() {
            let mut leave = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: view.window,
                dwHoverTime: 0,
            };
            let _ = unsafe { TrackMouseEvent(&mut leave) };
        }
        view.pointer = Some(pointer);
        let hovered = view.area_at(pointer);
        if hovered != view.hovered || view.pressed.is_some() {
            view.hovered = hovered;
            redraw(view.window);
        }
        if let Some(Click::Volume) = view.pressed_click() {
            self.config.volume = (along(VOLUME, pointer) * 100.0).round() as u32;
            self.update_volume();
        }
    }

    /// Lets go of the mouse button. Returns what was clicked.
    fn release(&mut self, pointer: (f32, f32)) -> Option<Click> {
        let view = self.view.as_mut()?;
        let click = view.pressed_click();
        let pressed = view.pressed.take();
        match click {
            Some(Click::Seek) => {
                if let Some(details) = &view.details {
                    self.player.seek(details.seconds * along(SEEK, pointer) as f64);
                }
                None
            }
            Some(Click::Volume) => {
                self.save();
                None
            }
            click => click.filter(|_| view.area_at(pointer) == pressed),
        }
    }

    fn paint_window(&mut self, scale: f32) {
        // Taken out while drawing, so that the app can be read at the same time.
        let Some(mut view) = self.view.take() else {
            return;
        };
        let song = self.player.song();
        if view.song.as_ref() != song {
            view.song = song.cloned();
            view.load_details((COVER.w * scale) as u32);
        }
        unsafe {
            let mut paint = PAINTSTRUCT::default();
            let device = BeginPaint(view.window, &mut paint);
            let mut area = RECT::default();
            let _ = GetClientRect(view.window, &mut area);
            if view.canvas.begin(device, &area, scale * 96.0, BACKGROUND).is_ok() {
                self.draw(&mut view);
                if view.canvas.end().is_err()
                    && let Ok(canvas) = Canvas::new(self.texts().code)
                {
                    view.canvas = canvas;
                    view.song = None; // its cover belonged to the old canvas
                }
            }
            let _ = EndPaint(view.window, &paint);
        }
        self.view = Some(view);
    }

    fn draw(&self, view: &mut View) {
        view.areas.clear();
        let list = view.list.take();
        let pointer = view.pointer;
        if list.is_some() {
            view.pointer = None; // nothing behind the list reacts
        }
        match view.page {
            Page::Player => self.draw_player(view),
            _ => self.draw_settings(view),
        }
        view.pointer = pointer;
        if let Some(list) = &list {
            view.draw_list(list);
        }
        view.list = list;
        if let Some(area) = view.focused.and_then(|at| view.areas.get(at)) {
            view.canvas.outline(area.rect, 4.0, YELLOW);
        }
    }

    fn draw_player(&self, view: &mut View) {
        let t = self.texts();
        view.moon(22.0, TOP_BAR / 2.0, 8.0, BACKGROUND);
        view.draw_top_bar("Anfin", 38.0);
        view.icon(
            "\u{e713}",
            Font::Icon,
            WIDTH - 110.0,
            TOP_BAR / 2.0,
            false,
            Click::Show(Page::Music),
        );

        match &view.cover {
            Some(cover) => view.canvas.picture(cover, COVER, 8.0),
            None => {
                view.canvas.fill(COVER, 8.0, RAISED);
                let middle = (COVER.x + COVER.w / 2.0, COVER.y + COVER.h / 2.0);
                view.moon(middle.0, middle.1, 48.0, RAISED);
            }
        }

        let mut seconds = 0.0;
        if let Some(details) = &view.details {
            seconds = details.seconds as f32;
            let title = if details.title.is_empty() { t.untitled } else { &details.title };
            let title_area = Rect::new(MARGIN, 288.0, WIDTH - 2.0 * MARGIN, 28.0);
            view.canvas.line(title, title_area, Font::Title, Align::Center, TEXT);
            let about = [&details.artist, &details.album].map(String::as_str);
            let about = about.into_iter().filter(|text| !text.is_empty()).collect::<Vec<_>>();
            let about_area = Rect::new(MARGIN, 316.0, WIDTH - 2.0 * MARGIN, 20.0);
            view.canvas.line(&about.join(" · "), about_area, Font::Body, Align::Center, MUTED);
        }

        let mut position = self.player.position() as f32;
        if let (Some(Click::Seek), Some(pointer)) = (view.pressed_click(), view.pointer) {
            position = seconds * along(SEEK, pointer);
        }
        view.slider(SEEK, if seconds > 0.0 { position / seconds } else { 0.0 }, Click::Seek);
        if seconds > 0.0 {
            let times = Rect::new(SEEK.x, 364.0, SEEK.w, 16.0);
            let position = time(position.min(seconds));
            view.canvas.line(&position, times, Font::Small, Align::Left, MUTED);
            view.canvas.line(&time(seconds), times, Font::Small, Align::Right, MUTED);
        }

        let (x, y) = (WIDTH / 2.0, 408.0);
        let run = Click::Run;
        view.icon(
            "\u{e8b1}",
            Font::Icon,
            x - 118.0,
            y,
            self.config.shuffle,
            run(Command::ToggleShuffle),
        );
        view.icon("\u{e892}", Font::Icon, x - 62.0, y, false, run(Command::PreviousSong));
        view.icon("\u{e893}", Font::Icon, x + 62.0, y, false, run(Command::NextSong));
        view.icon(
            "\u{e8ed}",
            Font::Icon,
            x + 118.0,
            y,
            self.config.repeat,
            run(Command::ToggleRepeat),
        );
        let button = Rect::new(x - 27.0, y - 27.0, 54.0, 54.0);
        let color = if view.hot(button) { 0xffe3a8 } else { YELLOW };
        view.canvas.circle(x, y, 27.0, color);
        let glyph = if self.enabled { "\u{e769}" } else { "\u{e768}" };
        view.canvas.line(glyph, button, Font::BigIcon, Align::Center, BACKGROUND);
        view.click(button, run(Command::PauseOrResume));

        self.draw_folder(view);

        let speaker = Rect::new(VOLUME.x - 30.0, VOLUME.y, 20.0, VOLUME.h);
        view.canvas.line("\u{e767}", speaker, Font::Icon, Align::Center, MUTED);
        view.slider(VOLUME, self.config.volume as f32 / 100.0, Click::Volume);
        let percent = Rect::new(VOLUME.x + VOLUME.w + 12.0, VOLUME.y, 40.0, VOLUME.h);
        let text = format!("{}%", self.config.volume);
        view.canvas.line(&text, percent, Font::Small, Align::Left, MUTED);

        if !self.should_play() {
            let status = Rect::new(MARGIN, 510.0, WIDTH - 2.0 * MARGIN, 26.0);
            view.canvas.line(&self.status(), status, Font::Small, Align::Center, YELLOW);
        }
    }

    /// The folder or the song that plays, which opens a list to choose another.
    fn draw_folder(&self, view: &mut View) {
        let t = self.texts();
        let config = &self.config;
        let name = |folder: &PathBuf| {
            if !is_song(folder) {
                let name = folder.file_name().unwrap_or(folder.as_os_str());
                return name.to_string_lossy().into_owned();
            }
            let title = title(folder);
            if title.is_empty() { t.untitled.into() } else { title }
        };
        let mut choices = Vec::new();
        for folder in &config.folders {
            let checked = *folder == config.folder;
            choices.push((name(folder), checked, Command::SetFolder(folder.clone())));
        }
        choices.push((t.add_folder.into(), false, Command::AddFolder));
        choices.push((t.add_song.into(), false, Command::AddSong));
        choices.push((t.open_folder.into(), false, Command::OpenFolder));
        if config.folders.len() > 1 {
            choices.push((t.remove_folder.into(), false, Command::RemoveFolder));
        }

        let current = name(&config.folder);
        let color = view.color(FOLDER);
        let width = view.canvas.measure(&current, Font::Body, WIDTH).0.min(FOLDER.w - 52.0);
        let text = Rect { x: (WIDTH - width) / 2.0, w: width, ..FOLDER };
        let symbol = if is_song(&config.folder) { "\u{e8d6}" } else { "\u{ed25}" };
        let before = Rect { x: text.x - 26.0, w: 20.0, ..FOLDER };
        let after = Rect { x: text.x + width + 8.0, w: 16.0, ..FOLDER };
        view.canvas.line(symbol, before, Font::Icon, Align::Center, color);
        view.canvas.line(&current, text, Font::Body, Align::Left, color);
        view.canvas.line("\u{e70d}", after, Font::SmallIcon, Align::Center, color);
        view.click(FOLDER, Click::OpenList(List { control: FOLDER, choices }));
    }

    fn draw_settings(&self, view: &mut View) {
        let t = self.texts();
        view.draw_top_bar(t.settings, 46.0);
        view.icon("\u{e72b}", Font::Icon, 22.0, TOP_BAR / 2.0, false, Click::Show(Page::Player));

        let pages = [(Page::Music, t.music), (Page::Pauses, t.pauses), (Page::General, t.general)];
        let width = (WIDTH - 2.0 * MARGIN) / 3.0;
        for (i, (page, name)) in pages.into_iter().enumerate() {
            let tab = Rect::new(MARGIN + i as f32 * width, TOP_BAR, width, 36.0);
            let chosen = page == view.page;
            let color = if chosen { YELLOW } else { view.color(tab) };
            view.canvas.line(name, tab, Font::Body, Align::Center, color);
            let line = Rect::new(tab.x, tab.y + tab.h - 2.0, tab.w, 2.0);
            view.canvas.fill(line, 0.0, if chosen { YELLOW } else { RAISED });
            view.click(tab, Click::Show(page));
        }

        view.scroll = view.scroll.clamp(0.0, view.scroll_end);
        view.canvas.clip(PANEL);
        view.y = PANEL.y - view.scroll;
        match view.page {
            Page::Music => self.draw_music(view),
            Page::Pauses => self.draw_pauses(view),
            _ => self.draw_general(view),
        }
        let content = view.y + view.scroll + 12.0 - PANEL.y;
        view.scroll_end = (content - PANEL.h).max(0.0);
        if view.scroll_end > 0.0 {
            let height = PANEL.h * PANEL.h / content;
            let y = PANEL.y + (PANEL.h - height) * view.scroll / view.scroll_end;
            view.canvas.fill(Rect::new(WIDTH - 6.0, y, 3.0, height), 1.5, LINE);
        }
        view.canvas.unclip();
    }

    fn draw_music(&self, view: &mut View) {
        let t = self.texts();
        let config = &self.config;

        let automatic = config.output.is_empty();
        let mut output_name = t.automatic;
        let mut outputs = vec![(t.automatic.into(), automatic, Command::SetOutput(String::new()))];
        for output in &self.snapshot.outputs {
            let checked = output.id == config.output;
            if checked {
                output_name = &output.name;
            }
            outputs.push((output.name.clone(), checked, Command::SetOutput(output.id.clone())));
        }
        view.pick(t.output, output_name, outputs);
        if !automatic && self.output().is_empty() {
            view.note(t.output_away);
        }

        view.toggle(t.same_loudness, config.same_loudness, Command::ToggleSameLoudness);
        view.toggle(t.crossfade, config.crossfade, Command::ToggleCrossfade);
    }

    fn draw_pauses(&self, view: &mut View) {
        let t = self.texts();
        let config = &self.config;
        view.toggle(
            t.pause_for_full_screen,
            config.pause_for_full_screen,
            Command::TogglePauseForFullScreen,
        );
        view.toggle(
            t.pause_for_microphone,
            config.pause_for_microphone,
            Command::TogglePauseForMicrophone,
        );
        view.toggle(t.resume_after, config.resume, Command::ToggleResume);
        if config.resume {
            let choices = [2, 3, 5, 8, 10, 15, 30, 60].map(|seconds| {
                let checked = seconds == config.resume_after_seconds;
                (with(t.seconds, seconds), checked, Command::SetResumeAfter(seconds))
            });
            let current = with(t.seconds, config.resume_after_seconds);
            view.pick(t.silence_length, &current, choices.into());
        }

        view.heading(t.app_sounds);
        let mut names = [&config.ignored_apps[..], &config.ignored_notifications].concat();
        names.extend(self.snapshot.apps.iter().map(|app| app.name.clone()));
        for name in sort_names(names) {
            let current = config.rule(&name);
            let note = match current {
                Rule::Pause => t.note_pause,
                Rule::IgnoreNotifications => t.note_ignore_short,
                Rule::Ignore => t.note_ignore,
            };
            let rules = [
                (t.rule_pause, Rule::Pause),
                (t.rule_ignore_short, Rule::IgnoreNotifications),
                (t.rule_ignore, Rule::Ignore),
            ];
            let rules = rules.map(|(text, rule)| {
                (text.into(), rule == current, Command::SetRule(name.clone(), rule))
            });
            view.pick(&name, note, rules.into());
        }
        view.note(t.app_sounds_hint);

        view.heading(t.ignored_microphones);
        let names = [&config.ignored_microphones[..], &self.snapshot.microphone_users].concat();
        for name in sort_names(names) {
            let ignored = contains(&config.ignored_microphones, &name);
            view.toggle(&name, ignored, Command::ToggleMicrophone(name.clone()));
        }
        view.note(t.microphone_hint);
    }

    fn draw_general(&self, view: &mut View) {
        let t = self.texts();
        let config = &self.config;
        view.toggle(
            t.start_with_windows,
            shell::starts_with_windows(),
            Command::ToggleStartWithWindows,
        );

        let mut language = t.automatic;
        let mut languages = Vec::new();
        for (code, name) in
            [("auto", t.automatic)].into_iter().chain(LANGUAGES.iter().map(|l| (l.code, l.name)))
        {
            let checked = code == config.language;
            if checked {
                language = name;
            }
            languages.push((name.into(), checked, Command::SetLanguage(code.into())));
        }
        view.pick(t.language, language, languages);

        if update::can_install() {
            view.toggle(t.auto_update, config.auto_update, Command::ToggleAutoUpdate);
        }
        let version = with(t.version, VERSION);
        view.button(&version, t.check_for_updates, Click::Run(Command::CheckForUpdates));

        view.heading(t.shortcuts);
        let current = shell::shortcuts(&config.shortcuts);
        let mut sets = Vec::new();
        for s in &shell::SHORTCUTS {
            let checked = s.pause == config.shortcuts;
            sets.push((s.name.into(), checked, Command::SetShortcuts(s.pause)));
        }
        sets.push((t.shortcuts_off.into(), current.is_none(), Command::SetShortcuts("off")));
        view.pick(t.shortcuts_keys, current.map_or(t.shortcuts_off, |s| s.name), sets);
        if let Some(s) = current {
            view.pair(t.pause_or_resume, s.pause);
            view.pair(t.next, s.next);
            view.pair(t.volume_down, s.volume_down);
            view.pair(t.volume_up, s.volume_up);
        }
    }
}

impl View {
    fn area_at(&self, at: (f32, f32)) -> Option<usize> {
        self.areas
            .iter()
            .rposition(|area| area.rect.contains(at) && (!area.scrolls || PANEL.contains(at)))
    }

    fn click(&mut self, rect: Rect, click: Click) {
        self.areas.push(Area { rect, click, scrolls: false });
    }

    fn pressed_click(&self) -> Option<Click> {
        self.pressed.and_then(|at| self.areas.get(at)).map(|area| area.click.clone())
    }

    fn close_list(&mut self) {
        self.list = None;
        self.focused = None;
    }

    /// Handles a key. Returns what it activates.
    fn key(&mut self, key: VIRTUAL_KEY) -> Option<Click> {
        match key {
            VK_ESCAPE if self.list.is_some() => Some(Click::CloseList),
            VK_ESCAPE if self.page != Page::Player => Some(Click::Show(Page::Player)),
            VK_ESCAPE => Some(Click::Close),
            VK_RETURN | VK_SPACE => {
                self.focused.and_then(|at| self.areas.get(at)).map(|area| area.click.clone())
            }
            VK_TAB if unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0 => self.move_focus(false),
            VK_TAB | VK_DOWN => self.move_focus(true),
            VK_UP => self.move_focus(false),
            _ => None,
        }
    }

    fn move_focus(&mut self, forward: bool) -> Option<Click> {
        let count = self.areas.len();
        let mut at = self.focused.unwrap_or(if forward { count - 1 } else { 0 });
        loop {
            at = (at + if forward { 1 } else { count - 1 }) % count;
            if !matches!(self.areas[at].click, Click::Seek | Click::Volume | Click::CloseList) {
                break;
            }
        }
        let Area { rect, scrolls, .. } = self.areas[at];
        if scrolls {
            let below = rect.y + rect.h + 8.0 - (PANEL.y + PANEL.h);
            let above = PANEL.y + 8.0 - rect.y;
            self.scroll += below.max(0.0) - above.max(0.0);
        }
        self.focused = Some(at);
        None
    }

    fn load_details(&mut self, cover_size: u32) {
        let Some(song) = self.song.clone() else {
            self.details = None;
            self.cover = None;
            return;
        };
        let window = self.window.0 as isize;
        std::thread::spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let details = song::read(song);
            let cover = details.cover.as_ref();
            let cover = cover.and_then(|cover| song::picture(cover, cover_size).ok());
            *LATEST_DETAILS.lock().unwrap() = Some((details, cover));
            let window = HWND(window as *mut _);
            if PostMessageW(Some(window), WM_DETAILS, WPARAM(0), LPARAM(0)).is_err() {
                LATEST_DETAILS.lock().unwrap().take(); // the window was closed
            }
            CoUninitialize();
        });
    }

    fn show_details(&mut self, details: Details, cover: Option<Picture>) {
        if Some(&details.path) != self.song.as_ref() {
            return; // from an earlier song
        }
        self.cover = cover.and_then(|cover| self.canvas.bitmap(&cover).ok());
        self.details = Some(Details { cover: None, ..details });
        redraw(self.window);
    }

    fn hot(&self, area: Rect) -> bool {
        self.pointer.is_some_and(|pointer| area.contains(pointer))
    }

    fn color(&self, area: Rect) -> u32 {
        if self.hot(area) { TEXT } else { MUTED }
    }

    fn draw_top_bar(&mut self, title: &str, x: f32) {
        let area = Rect::new(x, 0.0, WIDTH - 130.0 - x, TOP_BAR);
        self.canvas.line(title, area, Font::Body, Align::Left, TEXT);
        self.icon("\u{e921}", Font::SmallIcon, WIDTH - 66.0, TOP_BAR / 2.0, false, Click::Minimize);
        self.icon("\u{e8bb}", Font::SmallIcon, WIDTH - 22.0, TOP_BAR / 2.0, false, Click::Close);
    }

    /// A button that is only a symbol of the Windows icon font.
    fn icon(&mut self, glyph: &str, font: Font, x: f32, y: f32, on: bool, click: Click) {
        let area = Rect::new(x - 20.0, y - 20.0, 40.0, 40.0);
        let color = if on { YELLOW } else { self.color(area) };
        self.canvas.line(glyph, area, font, Align::Center, color);
        self.click(area, click);
    }

    fn moon(&self, x: f32, y: f32, radius: f32, behind: u32) {
        self.canvas.circle(x, y, radius, YELLOW);
        self.canvas.circle(x + radius * 0.45, y - radius * 0.26, radius * 0.83, behind);
    }

    fn slider(&mut self, area: Rect, value: f32, click: Click) {
        let y = area.y + area.h / 2.0;
        let filled = area.w * value.clamp(0.0, 1.0);
        self.canvas.fill(Rect::new(area.x, y - 2.0, area.w, 4.0), 2.0, LINE);
        self.canvas.fill(Rect::new(area.x, y - 2.0, filled, 4.0), 2.0, YELLOW);
        if self.hot(area) || self.pressed == Some(self.areas.len()) {
            self.canvas.circle(area.x + filled, y, 6.0, YELLOW);
        }
        self.click(area, click);
    }

    /// Writes the name of a setting and returns its row, leaving `control_width` free at the end.
    fn row(&mut self, name: &str, control_width: f32) -> Rect {
        let width = WIDTH - 2.0 * MARGIN;
        let name_width = width - control_width - NAME_GAP;
        let height = (self.canvas.measure(name, Font::Body, name_width).1 + 20.0).max(46.0);
        let row = Rect::new(MARGIN, self.y, width, height);
        self.canvas.paragraph(name, Rect { w: name_width, ..row }, Font::Body, TEXT);
        self.y += height;
        row
    }

    fn setting(&mut self, rect: Rect, click: Click) {
        self.areas.push(Area { rect, click, scrolls: true });
    }

    fn toggle(&mut self, name: &str, on: bool, command: Command) {
        let row = self.row(name, 36.0);
        let switch = Rect::new(row.x + row.w - 36.0, row.y + row.h / 2.0 - 10.0, 36.0, 20.0);
        let (back, knob, x) = if on { (YELLOW, BACKGROUND, 26.0) } else { (LINE, TEXT, 10.0) };
        self.canvas.fill(switch, 10.0, back);
        self.canvas.circle(switch.x + x, switch.y + 10.0, 6.0, knob);
        self.setting(row, Click::Run(command));
    }

    /// A setting with several choices, which opens a list.
    fn pick(&mut self, name: &str, current: &str, choices: Vec<Choice>) {
        let name_width = self.canvas.measure(name, Font::Body, WIDTH).0;
        let room = (WIDTH - 2.0 * MARGIN - NAME_GAP - name_width).max(150.0);
        let width = (self.canvas.measure(current, Font::Body, WIDTH).0 + 22.0).min(room);
        let row = self.row(name, width);
        let area = Rect::new(row.x + row.w - width, row.y + row.h / 2.0 - 14.0, width, 28.0);
        let text = Rect { w: width - 20.0, ..area };
        self.canvas.line(current, text, Font::Body, Align::Left, self.color(area));
        let arrow = Rect::new(area.x + width - 16.0, area.y, 16.0, area.h);
        self.canvas.line("\u{e70d}", arrow, Font::SmallIcon, Align::Center, self.color(area));
        self.underline(area);
        self.setting(area, Click::OpenList(List { control: area, choices }));
    }

    fn button(&mut self, name: &str, text: &str, click: Click) {
        let width = self.canvas.measure(text, Font::Body, WIDTH).0.min(190.0);
        let row = self.row(name, width);
        let area = Rect::new(row.x + row.w - width, row.y + row.h / 2.0 - 14.0, width, 28.0);
        self.canvas.line(text, area, Font::Body, Align::Left, self.color(area));
        self.underline(area);
        self.setting(area, click);
    }

    fn underline(&self, area: Rect) {
        let color = if self.hot(area) { YELLOW } else { LINE };
        self.canvas.fill(Rect::new(area.x, area.y + area.h - 1.0, area.w, 1.0), 0.0, color);
    }

    fn heading(&mut self, text: &str) {
        let area = Rect::new(MARGIN, self.y + 14.0, WIDTH - 2.0 * MARGIN, 24.0);
        self.canvas.line(text, area, Font::Body, Align::Left, YELLOW);
        self.y += 40.0;
    }

    fn note(&mut self, text: &str) {
        let width = WIDTH - 2.0 * MARGIN;
        let height = self.canvas.measure(text, Font::Small, width).1;
        let area = Rect::new(MARGIN, self.y + 4.0, width, height);
        self.canvas.paragraph(text, area, Font::Small, MUTED);
        self.y += height + 12.0;
    }

    fn pair(&mut self, name: &str, value: &str) {
        let area = Rect::new(MARGIN, self.y, WIDTH - 2.0 * MARGIN, 26.0);
        self.canvas.line(name, area, Font::Small, Align::Left, MUTED);
        self.canvas.line(value, area, Font::Small, Align::Right, MUTED);
        self.y += 26.0;
    }

    fn draw_list(&mut self, list: &List) {
        self.areas.clear();
        self.click(Rect::new(0.0, 0.0, WIDTH, HEIGHT), Click::CloseList);

        let widths = list.choices.iter().map(|c| self.canvas.measure(&c.0, Font::Body, 1000.0).0);
        let width = (widths.fold(list.control.w, f32::max) + 48.0).min(WIDTH - 2.0 * MARGIN);
        let count = list.choices.len() as f32;
        let row_height = ((HEIGHT - 32.0) / count).min(34.0);
        let height = count * row_height + 8.0;
        let x = list.control.x + (list.control.w - width) / 2.0;
        let x = x.min(WIDTH - MARGIN - width);
        let mut y = list.control.y + list.control.h + 4.0;
        if y + height > HEIGHT - 12.0 {
            y = (list.control.y - 4.0 - height).max(12.0);
        }
        self.canvas.fill(Rect::new(x, y, width, height), 6.0, RAISED);
        for (i, (text, checked, command)) in list.choices.iter().enumerate() {
            let row = Rect::new(x + 4.0, y + 4.0 + i as f32 * row_height, width - 8.0, row_height);
            if self.hot(row) {
                self.canvas.fill(row, 4.0, 0x353e6c);
            }
            if *checked {
                let mark = Rect { w: 28.0, ..row };
                self.canvas.line("\u{e73e}", mark, Font::SmallIcon, Align::Center, YELLOW);
            }
            let text_area = Rect { x: row.x + 30.0, w: row.w - 38.0, ..row };
            self.canvas.line(text, text_area, Font::Body, Align::Left, TEXT);
            self.click(row, Click::Run(command.clone()));
        }
    }
}

fn time(seconds: f32) -> String {
    let seconds = seconds as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Sorts, and leaves out names that differ only in upper and lower case.
fn sort_names(mut names: Vec<String>) -> Vec<String> {
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup_by_key(|name| name.to_lowercase());
    names
}
