//! Plays one song at a time through the media engine of Windows.

use std::path::PathBuf;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{BSTR, HSTRING, Interface, Result, implement};

/// Engine events arrive on other threads, so they are posted to the window.
#[implement(IMFMediaEngineNotify)]
struct Notify {
    window: isize,
    message: u32,
    engine_id: isize,
}

impl IMFMediaEngineNotify_Impl for Notify_Impl {
    fn EventNotify(&self, event: u32, _: usize, _: u32) -> Result<()> {
        let window = HWND(self.window as *mut _);
        unsafe {
            PostMessageW(Some(window), self.message, WPARAM(event as usize), LPARAM(self.engine_id))
        }
    }
}

pub enum Event {
    Playing,
    Ended,
    Failed,
}

pub struct Player {
    window: isize,
    message: u32,
    factory: IMFMediaEngineClassFactory,
    /// None while the song is put away to save memory.
    engine: Option<IMFMediaEngine>,
    engine_id: isize,
    song: Option<PathBuf>,
    start_at: Option<f64>,
}

impl Player {
    /// Posts `message` to `window` for each engine event, to be passed on to [`Player::event`].
    pub fn new(window: HWND, message: u32) -> Result<Self> {
        unsafe {
            MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
            Ok(Player {
                window: window.0 as isize,
                message,
                factory: CoCreateInstance(
                    &CLSID_MFMediaEngineClassFactory,
                    None,
                    CLSCTX_INPROC_SERVER,
                )?,
                engine: None,
                engine_id: 0,
                song: None,
                start_at: None,
            })
        }
    }

    pub fn song(&self) -> Option<&PathBuf> {
        self.song.as_ref()
    }

    pub fn set_song(&mut self, song: Option<PathBuf>, start_at: f64) {
        self.put_away();
        self.song = song;
        self.start_at = Some(start_at);
    }

    /// Frees the decoder and the audio output. The next `play` goes on from the same point.
    pub fn put_away(&mut self) {
        self.start_at = Some(self.position());
        if let Some(engine) = self.engine.take() {
            let _ = unsafe { engine.Shutdown() };
        }
    }

    pub fn is_open(&self) -> bool {
        self.engine.is_some()
    }

    pub fn play(&mut self, volume: f64) -> Result<()> {
        if self.engine.is_none() {
            self.engine = Some(self.open(volume)?);
        }
        match &self.engine {
            Some(engine) => unsafe { engine.Play() },
            None => Ok(()),
        }
    }

    fn open(&mut self, volume: f64) -> Result<IMFMediaEngine> {
        let song = self.song.clone().unwrap_or_default();
        self.engine_id += 1;
        let notify: IMFMediaEngineNotify =
            Notify { window: self.window, message: self.message, engine_id: self.engine_id }.into();
        unsafe {
            // Opened as a stream, because names with "#" or "%" are misread as addresses.
            let stream = MFCreateFile(
                MF_ACCESSMODE_READ,
                MF_OPENMODE_FAIL_IF_NOT_EXIST,
                MF_FILEFLAGS_NONE,
                &HSTRING::from(song.as_os_str()),
            )?;
            let mut attributes = None;
            MFCreateAttributes(&mut attributes, 1)?;
            let attributes: IMFAttributes = attributes.unwrap();
            attributes.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)?;
            let engine =
                self.factory.CreateInstance(MF_MEDIA_ENGINE_AUDIOONLY.0 as u32, &attributes)?;
            engine.SetVolume(volume)?;
            // The engine learns the format from the extension of this name.
            let extension = song.extension().unwrap_or_default().to_string_lossy();
            engine
                .cast::<IMFMediaEngineEx>()?
                .SetSourceFromByteStream(&stream, &BSTR::from(format!("song.{extension}")))?;
            Ok(engine)
        }
    }

    pub fn pause(&self) {
        if let Some(engine) = &self.engine {
            let _ = unsafe { engine.Pause() };
        }
    }

    pub fn set_volume(&self, volume: f64) {
        if let Some(engine) = &self.engine {
            let _ = unsafe { engine.SetVolume(volume.clamp(0.0, 1.0)) };
        }
    }

    /// Seconds into the song.
    pub fn position(&self) -> f64 {
        match (self.start_at, &self.engine) {
            (Some(at), _) => at,
            (None, Some(engine)) => unsafe { engine.GetCurrentTime() },
            (None, None) => 0.0,
        }
    }

    /// Reads an engine event posted to the window, unless it comes from an earlier song.
    pub fn event(&mut self, wparam: WPARAM, lparam: LPARAM) -> Option<Event> {
        let engine = self.engine.as_ref().filter(|_| lparam.0 == self.engine_id)?;
        match MF_MEDIA_ENGINE_EVENT(wparam.0 as i32) {
            MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA => {
                if let Some(at) = self.start_at.take().filter(|at| *at > 0.0) {
                    let _ = unsafe { engine.SetCurrentTime(at) };
                }
                None
            }
            MF_MEDIA_ENGINE_EVENT_PLAYING => Some(Event::Playing),
            MF_MEDIA_ENGINE_EVENT_ENDED => Some(Event::Ended),
            MF_MEDIA_ENGINE_EVENT_ERROR => Some(Event::Failed),
            _ => None,
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.put_away();
    }
}
