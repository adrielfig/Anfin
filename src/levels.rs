//! Reads the level each app shows in the Windows volume mixer. It never records audio.

use crate::gate::AppLevel;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, S_OK};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, IAudioSessionControl2, IAudioSessionManager2, IMMDevice,
    IMMDeviceEnumerator, MMDeviceEnumerator, eMultimedia, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{Interface, PWSTR, Result};

#[derive(Default, Clone)]
pub struct Snapshot {
    pub others: Vec<AppLevel>,
    pub own: f32,
    /// Id of the default output, to notice when it changes.
    pub output: String,
}

/// Finding the outputs and the sessions costs far more than reading the meters, so what was found
/// is kept and only looked for again this often.
const OUTPUTS_EVERY: Duration = Duration::from_secs(3);
const SESSIONS_EVERY: Duration = Duration::from_secs(1);

struct Session {
    pid: u32,
    name: String,
    meter: IAudioMeterInformation,
}

pub struct Reader {
    devices: IMMDeviceEnumerator,
    outputs: Vec<IAudioSessionManager2>,
    outputs_at: Option<Instant>,
    default_output: String,
    sessions: Vec<Session>,
    sessions_at: Option<Instant>,
}

impl Reader {
    /// COM must be initialized on the calling thread.
    pub fn new() -> Result<Self> {
        let devices = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
        Ok(Reader {
            devices,
            outputs: Vec::new(),
            outputs_at: None,
            default_output: String::new(),
            sessions: Vec::new(),
            sessions_at: None,
        })
    }

    pub fn read(&mut self) -> Result<Snapshot> {
        let due = |at: Option<Instant>, every| at.is_none_or(|t| t.elapsed() >= every);
        if due(self.outputs_at, OUTPUTS_EVERY) {
            unsafe { self.find_outputs()? };
            self.outputs_at = Some(Instant::now());
            self.sessions_at = None;
        }
        if due(self.sessions_at, SESSIONS_EVERY) {
            unsafe { self.find_sessions() };
            self.sessions_at = Some(Instant::now());
        }
        let mut snap = Snapshot { output: self.default_output.clone(), ..Default::default() };
        for session in &self.sessions {
            let Ok(peak) = (unsafe { session.meter.GetPeakValue() }) else {
                self.sessions_at = None; // gone: look again next time
                continue;
            };
            if session.pid == std::process::id() {
                snap.own = snap.own.max(peak);
            } else {
                snap.others.push(AppLevel { name: session.name.clone(), peak });
            }
        }
        Ok(snap)
    }

    unsafe fn find_outputs(&mut self) -> Result<()> {
        unsafe {
            self.default_output = match self.devices.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                Ok(device) => device_id(&device),
                Err(_) => String::new(),
            };
            let list = self.devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            self.outputs = (0..list.GetCount()?)
                .filter_map(|i| list.Item(i).ok()?.Activate(CLSCTX_ALL, None).ok())
                .collect();
        }
        Ok(())
    }

    unsafe fn find_sessions(&mut self) {
        let old = std::mem::take(&mut self.sessions);
        for output in &self.outputs {
            // An output can vanish at any time; the others still count.
            let _ = unsafe { sessions_of(output, &old, &mut self.sessions) };
        }
    }
}

/// Adds the sessions of one output to `found`, taking known names from `old`.
unsafe fn sessions_of(
    output: &IAudioSessionManager2,
    old: &[Session],
    found: &mut Vec<Session>,
) -> Result<()> {
    unsafe {
        let list = output.GetSessionEnumerator()?;
        for i in 0..list.GetCount()? {
            let Ok(session) = list.GetSession(i) else { continue };
            let control: IAudioSessionControl2 = session.cast()?;
            if control.IsSystemSoundsSession() == S_OK {
                continue;
            }
            let Ok(pid) = control.GetProcessId() else { continue };
            let known = old.iter().chain(found.iter()).find(|s| s.pid == pid);
            let name = known.map_or_else(|| process_name(pid), |s| s.name.clone());
            found.push(Session { pid, name, meter: session.cast()? });
        }
    }
    Ok(())
}

unsafe fn device_id(device: &IMMDevice) -> String {
    unsafe {
        let Ok(id) = device.GetId() else { return String::new() };
        let text = id.to_string().unwrap_or_default();
        CoTaskMemFree(Some(id.0 as *const _));
        text
    }
}

/// Executable name without the folder or ".exe".
fn process_name(pid: u32) -> String {
    let path = unsafe {
        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok().and_then(|process| {
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let done = QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut len,
            );
            let _ = CloseHandle(process);
            done.ok().map(|_| String::from_utf16_lossy(&buf[..len as usize]))
        })
    };
    path.as_deref()
        .and_then(|p| std::path::Path::new(p).file_stem())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("pid {pid}"))
}
