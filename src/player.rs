//! Plays one file at a time through the Windows media engine.

use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{BSTR, HSTRING, Interface, Result, implement};

/// Engine events arrive on other threads; this hands them to the window.
#[implement(IMFMediaEngineNotify)]
struct Forward {
    window: isize,
    message: u32,
    generation: isize,
}

impl IMFMediaEngineNotify_Impl for Forward_Impl {
    fn EventNotify(&self, event: u32, _: usize, _: u32) -> Result<()> {
        let window = HWND(self.window as *mut _);
        unsafe {
            PostMessageW(Some(window), self.message, WPARAM(event as usize), LPARAM(self.generation))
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
    engine: Option<IMFMediaEngine>,
    generation: isize,
    seek: Option<f64>,
    /// Where to go on from, while the song is put away to free memory.
    asleep: Option<f64>,
    pub song: Option<PathBuf>,
}

impl Player {
    /// `message` is posted to `window` for each engine event; pass it on to [`Player::event`].
    pub fn new(window: HWND, message: u32) -> Result<Self> {
        unsafe {
            MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
            let factory =
                CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
            Ok(Player {
                window: window.0 as isize,
                message,
                factory,
                engine: None,
                generation: 0,
                seek: None,
                asleep: None,
                song: None,
            })
        }
    }

    /// Opens a song, paused, `at` seconds in.
    pub fn load(&mut self, song: &Path, volume: f64, at: f64) -> Result<()> {
        self.unload();
        self.generation += 1;
        let notify: IMFMediaEngineNotify = Forward {
            window: self.window,
            message: self.message,
            generation: self.generation,
        }
        .into();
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
            // Only the extension matters here: it tells the format.
            let extension = song.extension().unwrap_or_default().to_string_lossy();
            engine
                .cast::<IMFMediaEngineEx>()?
                .SetSourceFromByteStream(&stream, &BSTR::from(format!("song.{extension}")))?;
            self.engine = Some(engine);
        }
        self.seek = (at > 0.0).then_some(at);
        self.song = Some(song.to_path_buf());
        Ok(())
    }

    pub fn unload(&mut self) {
        if let Some(engine) = self.engine.take() {
            let _ = unsafe { engine.Shutdown() };
        }
        self.song = None;
        self.asleep = None;
    }

    /// Frees the decoder and the audio output, keeping the place in the song.
    pub fn sleep(&mut self) {
        if let Some(engine) = self.engine.take() {
            self.asleep = Some(unsafe { engine.GetCurrentTime() });
            let _ = unsafe { engine.Shutdown() };
        }
    }

    /// Makes the song ready again after [`Player::sleep`]. Does nothing if it is awake.
    pub fn wake(&mut self, volume: f64) -> Result<()> {
        match (self.asleep, self.song.clone()) {
            (Some(at), Some(song)) => self.load(&song, volume, at),
            _ => Ok(()),
        }
    }

    pub fn awake(&self) -> bool {
        self.engine.is_some()
    }

    pub fn play(&self) {
        if let Some(e) = &self.engine {
            let _ = unsafe { e.Play() };
        }
    }

    pub fn pause(&self) {
        if let Some(e) = &self.engine {
            let _ = unsafe { e.Pause() };
        }
    }

    pub fn set_volume(&self, volume: f64) {
        if let Some(e) = &self.engine {
            let _ = unsafe { e.SetVolume(volume.clamp(0.0, 1.0)) };
        }
    }

    pub fn position(&self) -> f64 {
        self.engine.as_ref().map_or(0.0, |e| unsafe { e.GetCurrentTime() })
    }

    /// Reads a posted event. None if it needs nothing or comes from a song already gone.
    pub fn event(&mut self, wparam: WPARAM, lparam: LPARAM) -> Option<Event> {
        if lparam.0 != self.generation || self.engine.is_none() {
            return None;
        }
        match MF_MEDIA_ENGINE_EVENT(wparam.0 as i32) {
            MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA => {
                if let (Some(at), Some(e)) = (self.seek.take(), &self.engine) {
                    let _ = unsafe { e.SetCurrentTime(at) };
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
        self.unload();
    }
}
