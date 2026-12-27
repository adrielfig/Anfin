//! The media controls of Windows. Other programs read there what plays, and the media keys of the
//! keyboard come from there.

use crate::song::{self, Details};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Media::*;
use windows::Storage::Streams::{IRandomAccessStream, RandomAccessStreamReference};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::WinRT::*;
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{HSTRING, Ref, Result, factory};

/// Other programs move the progress on by themselves, so Windows recommends to correct it this often.
const PROGRESS_EVERY_SECONDS: f64 = 5.0;

static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());

pub enum Event {
    Play,
    Pause,
    Next,
    Previous,
    /// To this second of the song.
    Seek(f64),
    Read(Details),
}

/// What happened since the last call.
pub fn events() -> Vec<Event> {
    std::mem::take(&mut EVENTS.lock().unwrap())
}

/// Events come from other threads, so they wait in a list and the window is told about them.
fn post(window: isize, message: u32, event: Event) {
    EVENTS.lock().unwrap().push(event);
    let window = HWND(window as *mut _);
    let _ = unsafe { PostMessageW(Some(window), message, WPARAM(0), LPARAM(0)) };
}

pub struct Media {
    window: isize,
    message: u32,
    controls: SystemMediaTransportControls,
    song: Option<PathBuf>,
    /// The length of the song, or 0 until it is read.
    seconds: f64,
    playing: bool,
    /// The last progress that was sent, and when.
    position: f64,
    sent_at: Instant,
}

impl Media {
    /// Posts `message` to `window` when there are [`events`].
    pub fn new(window: HWND, message: u32) -> Result<Self> {
        let controls: SystemMediaTransportControls = unsafe {
            factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?
                .GetForWindow(window)?
        };
        let window = window.0 as isize;
        controls.SetIsPlayEnabled(true)?;
        controls.SetIsPauseEnabled(true)?;
        controls.SetIsNextEnabled(true)?;
        controls.SetIsPreviousEnabled(true)?;
        controls.ButtonPressed(&TypedEventHandler::new(
            move |_, pressed: Ref<SystemMediaTransportControlsButtonPressedEventArgs>| {
                let event = match pressed.ok()?.Button()? {
                    SystemMediaTransportControlsButton::Play => Event::Play,
                    SystemMediaTransportControlsButton::Pause => Event::Pause,
                    SystemMediaTransportControlsButton::Next => Event::Next,
                    SystemMediaTransportControlsButton::Previous => Event::Previous,
                    _ => return Ok(()),
                };
                post(window, message, event);
                Ok(())
            },
        ))?;
        controls.PlaybackPositionChangeRequested(&TypedEventHandler::new(
            move |_, asked: Ref<PlaybackPositionChangeRequestedEventArgs>| {
                let position = asked.ok()?.RequestedPlaybackPosition()?;
                post(window, message, Event::Seek(position.ticks() as f64 / 1e7));
                Ok(())
            },
        ))?;
        Ok(Media {
            window,
            message,
            controls,
            song: None,
            seconds: 0.0,
            playing: false,
            position: 0.0,
            sent_at: Instant::now(),
        })
    }

    /// Can be called often: Windows only hears about what changed.
    pub fn show(&mut self, song: &Path, playing: bool, position: f64) {
        let is_new = self.song.as_deref() != Some(song);
        if is_new {
            self.song = Some(song.into());
            self.seconds = 0.0;
            self.read_details(song.into());
        }
        if is_new || playing != self.playing {
            let status =
                if playing { MediaPlaybackStatus::Playing } else { MediaPlaybackStatus::Paused };
            let _ = self.controls.SetPlaybackStatus(status);
        }
        let since = self.sent_at.elapsed().as_secs_f64();
        let expected = self.position + if self.playing { since } else { 0.0 };
        let jumped = (position - expected).abs() > 1.0;
        if playing != self.playing || jumped || (playing && since > PROGRESS_EVERY_SECONDS) {
            self.playing = playing;
            let _ = self.send_progress(position);
        }
    }

    fn read_details(&self, song: PathBuf) {
        let (window, message) = (self.window, self.message);
        std::thread::spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            post(window, message, Event::Read(song::read(song)));
            CoUninitialize();
        });
    }

    pub fn show_details(&mut self, details: &Details, position: f64) -> Result<()> {
        if self.song.as_ref() != Some(&details.path) {
            return Ok(()); // from an earlier song
        }
        let display = self.controls.DisplayUpdater()?;
        display.ClearAll()?;
        display.SetType(MediaPlaybackType::Music)?;
        let music = display.MusicProperties()?;
        music.SetTitle(&HSTRING::from(&details.title))?;
        music.SetArtist(&HSTRING::from(&details.artist))?;
        music.SetAlbumTitle(&HSTRING::from(&details.album))?;
        if let Some(cover) = &details.cover {
            let stream = unsafe { SHCreateMemStream(Some(cover)) };
            let stream: IRandomAccessStream =
                unsafe { CreateRandomAccessStreamOverStream(stream.as_ref(), BSOS_DEFAULT)? };
            display.SetThumbnail(&RandomAccessStreamReference::CreateFromStream(&stream)?)?;
        }
        display.Update()?;
        self.seconds = details.seconds;
        self.send_progress(position)
    }

    fn send_progress(&mut self, position: f64) -> Result<()> {
        self.position = position;
        self.sent_at = Instant::now();
        if self.seconds == 0.0 {
            return Ok(());
        }
        let time = |seconds: f64| TimeSpan::from_ticks((seconds * 1e7) as i64);
        let progress = SystemMediaTransportControlsTimelineProperties::new()?;
        progress.SetEndTime(time(self.seconds))?;
        progress.SetMaxSeekTime(time(self.seconds))?;
        progress.SetPosition(time(position.min(self.seconds)))?;
        self.controls.UpdateTimelineProperties(&progress)
    }
}
