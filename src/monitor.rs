//! Watches what other apps are doing: making sound, using the microphone or filling the screen.
//! It only reads the levels and states that Windows shows, and never records audio.

use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{CloseHandle, RECT, S_OK};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, PWSTR, Result};

// Finding devices and sessions costs far more than reading levels, so it is done less often.
const FIND_DEVICES_EVERY: Duration = Duration::from_secs(3);
const FIND_SESSIONS_EVERY: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Snapshot {
    pub apps: Vec<AppLevel>,
    pub own_peak: f32,
    pub microphone_users: Vec<String>,
    pub full_screen_app: Option<String>,
    pub outputs: Vec<Output>,
    pub default_output: String,
}

#[derive(Clone)]
pub struct Output {
    pub id: String,
    pub name: String,
}

pub struct AppLevel {
    pub name: String,
    pub peak: f32,
}

pub struct Monitor {
    devices: IMMDeviceEnumerator,
    output_sessions: Vec<IAudioSessionManager2>,
    input_sessions: Vec<IAudioSessionManager2>,
    outputs: Vec<Output>,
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
            output_sessions: Vec::new(),
            input_sessions: Vec::new(),
            outputs: Vec::new(),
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
            outputs: self.outputs.clone(),
            default_output: self.default_output.clone(),
            ..Default::default()
        };
        for (pid, meter) in &self.meters {
            let Ok(peak) = (unsafe { meter.GetPeakValue() }) else {
                self.devices_found_at = None; // its device may be gone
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
                self.default_output = device_id(&device)?;
            }
            let known = std::mem::take(&mut self.outputs);
            self.output_sessions.clear();
            for device in self.active_devices(eRender)? {
                self.output_sessions.extend(device.Activate(CLSCTX_ALL, None));
                let id = device_id(&device)?;
                let name = match known.iter().find(|output| output.id == id) {
                    Some(output) => output.name.clone(),
                    None => device
                        .OpenPropertyStore(STGM_READ)
                        .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName))
                        .map_or_else(|_| id.clone(), |name| name.to_string()),
                };
                self.outputs.push(Output { id, name });
            }
            self.input_sessions.clear();
            for device in self.active_devices(eCapture)? {
                self.input_sessions.extend(device.Activate(CLSCTX_ALL, None));
            }
        }
        Ok(())
    }

    fn active_devices(&self, kind: EDataFlow) -> Result<Vec<IMMDevice>> {
        unsafe {
            let list = self.devices.EnumAudioEndpoints(kind, DEVICE_STATE_ACTIVE)?;
            Ok((0..list.GetCount()?).filter_map(|i| list.Item(i).ok()).collect())
        }
    }

    fn find_sessions(&mut self) {
        let known_names = std::mem::take(&mut self.names);
        self.meters.clear();
        self.microphone_users.clear();

        // A device can vanish at any time; the others still count.
        for (pid, session) in
            self.output_sessions.iter().flat_map(|o| sessions(o).unwrap_or_default())
        {
            if let Ok(meter) = session.cast() {
                self.meters.push((pid, meter));
                self.names.entry(pid).or_insert_with(|| {
                    known_names.get(&pid).cloned().unwrap_or_else(|| process_name(pid))
                });
            }
        }
        for (pid, session) in
            self.input_sessions.iter().flat_map(|i| sessions(i).unwrap_or_default())
        {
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

fn device_id(device: &IMMDevice) -> Result<String> {
    unsafe {
        let id = device.GetId()?;
        let text = id.to_string().unwrap_or_default();
        CoTaskMemFree(Some(id.0 as *const _));
        Ok(text)
    }
}

pub fn is_connected(output: &str) -> bool {
    unsafe {
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .and_then(|devices: IMMDeviceEnumerator| devices.GetDevice(&HSTRING::from(output)))
            .and_then(|device| device.GetState())
            == Ok(DEVICE_STATE_ACTIVE)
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
