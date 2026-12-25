//! Watches what other apps are doing: making sound, using the microphone or filling the screen.
//! It only reads the levels and states that Windows shows, and never records audio.

use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, RECT, S_OK};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Interface, PWSTR, Result};

// Finding devices and sessions costs far more than reading levels, so it is done less often.
const FIND_DEVICES_EVERY: Duration = Duration::from_secs(3);
const FIND_SESSIONS_EVERY: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Snapshot {
    pub apps: Vec<AppLevel>,
    pub own_peak: f32,
    pub microphone_users: Vec<String>,
    pub full_screen_app: Option<String>,
    pub default_output: String,
    pub hour: u32,
}

pub struct AppLevel {
    pub name: String,
    pub peak: f32,
}

pub struct Monitor {
    devices: IMMDeviceEnumerator,
    outputs: Vec<IAudioSessionManager2>,
    inputs: Vec<IAudioSessionManager2>,
    default_output: String,
    devices_found_at: Option<Instant>,

    meters: Vec<(u32, IAudioMeterInformation)>,
    microphone_users: Vec<String>,
    names: HashMap<u32, String>,
    sessions_found_at: Option<Instant>,
}

impl Monitor {
    /// COM must be initialized on the calling thread.
    pub fn new() -> Result<Self> {
        Ok(Monitor {
            devices: unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? },
            outputs: Vec::new(),
            inputs: Vec::new(),
            default_output: String::new(),
            devices_found_at: None,
            meters: Vec::new(),
            microphone_users: Vec::new(),
            names: HashMap::new(),
            sessions_found_at: None,
        })
    }

    pub fn read(&mut self) -> Result<Snapshot> {
        if self.devices_found_at.is_none_or(|at| at.elapsed() >= FIND_DEVICES_EVERY) {
            self.find_devices()?;
            self.devices_found_at = Some(Instant::now());
            self.sessions_found_at = None;
        }
        if self.sessions_found_at.is_none_or(|at| at.elapsed() >= FIND_SESSIONS_EVERY) {
            self.find_sessions();
            self.sessions_found_at = Some(Instant::now());
        }

        let mut snapshot = Snapshot {
            microphone_users: self.microphone_users.clone(),
            full_screen_app: full_screen_app(),
            default_output: self.default_output.clone(),
            hour: unsafe { GetLocalTime() }.wHour as u32,
            ..Default::default()
        };
        for (pid, meter) in &self.meters {
            let Ok(peak) = (unsafe { meter.GetPeakValue() }) else {
                self.sessions_found_at = None;
                continue;
            };
            if *pid == std::process::id() {
                snapshot.own_peak = snapshot.own_peak.max(peak);
            } else {
                snapshot.apps.push(AppLevel { name: self.names[pid].clone(), peak });
            }
        }
        Ok(snapshot)
    }

    fn find_devices(&mut self) -> Result<()> {
        unsafe {
            if let Ok(device) = self.devices.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                let id = device.GetId()?;
                self.default_output = id.to_string().unwrap_or_default();
                CoTaskMemFree(Some(id.0 as *const _));
            }
            for (kind, found) in [(eRender, &mut self.outputs), (eCapture, &mut self.inputs)] {
                let list = self.devices.EnumAudioEndpoints(kind, DEVICE_STATE_ACTIVE)?;
                *found = (0..list.GetCount()?)
                    .filter_map(|i| list.Item(i).ok()?.Activate(CLSCTX_ALL, None).ok())
                    .collect();
            }
        }
        Ok(())
    }

    fn find_sessions(&mut self) {
        let known_names = std::mem::take(&mut self.names);
        self.meters.clear();
        self.microphone_users.clear();

        // A device can vanish at any time; the others still count.
        for (pid, session) in self.outputs.iter().flat_map(|o| sessions(o).unwrap_or_default()) {
            if let Ok(meter) = session.cast() {
                self.meters.push((pid, meter));
                self.names.entry(pid).or_insert_with(|| {
                    known_names.get(&pid).cloned().unwrap_or_else(|| process_name(pid))
                });
            }
        }
        for (pid, session) in self.inputs.iter().flat_map(|i| sessions(i).unwrap_or_default()) {
            if unsafe { session.GetState() } == Ok(AudioSessionStateActive) {
                let name = self.names.entry(pid).or_insert_with(|| {
                    known_names.get(&pid).cloned().unwrap_or_else(|| process_name(pid))
                });
                if !self.microphone_users.contains(name) {
                    self.microphone_users.push(name.clone());
                }
            }
        }
    }
}

/// The sessions of one device, with the process each belongs to.
fn sessions(device: &IAudioSessionManager2) -> Result<Vec<(u32, IAudioSessionControl2)>> {
    let mut found = Vec::new();
    unsafe {
        let list = device.GetSessionEnumerator()?;
        for i in 0..list.GetCount()? {
            let session: IAudioSessionControl2 = list.GetSession(i)?.cast()?;
            if session.IsSystemSoundsSession() != S_OK
                && let Ok(pid) = session.GetProcessId()
            {
                found.push((pid, session));
            }
        }
    }
    Ok(found)
}

/// The app in front, if it covers the whole screen.
fn full_screen_app() -> Option<String> {
    unsafe {
        let window = GetForegroundWindow();
        let mut area = RECT::default();
        GetWindowRect(window, &mut area).ok()?;
        let mut monitor =
            MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut monitor);
        let screen = monitor.rcMonitor;
        let covers_screen = area.left <= screen.left
            && area.top <= screen.top
            && area.right >= screen.right
            && area.bottom >= screen.bottom;

        // Maximized windows keep their caption, and the desktop is a tool window.
        let has_caption = GetWindowLongW(window, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0;
        let is_tool = GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
        if !covers_screen || has_caption || is_tool {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&mut pid));
        Some(process_name(pid))
    }
}

/// The program's file name, without ".exe".
fn process_name(pid: u32) -> String {
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    unsafe {
        if let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let buffer = PWSTR(path.as_mut_ptr());
            let done = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buffer, &mut length);
            let _ = CloseHandle(process);
            if done.is_ok() {
                let path = String::from_utf16_lossy(&path[..length as usize]);
                if let Some(name) = Path::new(&path).file_stem() {
                    return name.to_string_lossy().into_owned();
                }
            }
        }
    }
    format!("pid {pid}")
}
