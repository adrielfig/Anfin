//! The tray icon, the folder window, keyboard shortcuts, new versions and starting with Windows.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use windows::Win32::Data::Xml::MsXml::{IXMLHTTPRequest, XMLHTTP60};
use windows::Win32::Foundation::{E_FAIL, ERROR_SUCCESS, HWND};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::Registry::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BSTR, HSTRING, PCWSTR, Result, w};

pub struct Tray {
    data: NOTIFYICONDATAW,
    icons: [HICON; 2], // resting, playing
}

impl Tray {
    pub fn new(window: HWND, message: u32) -> Result<Self> {
        let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64);
        let icons = [moon(size, [0x9a, 0x9a, 0x9a])?, moon(size, [0xff, 0xd5, 0x7a])?];
        let data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: message,
            hIcon: icons[0],
            szTip: fixed("Anfin"),
            ..Default::default()
        };
        let tray = Tray { data, icons };
        tray.add();
        Ok(tray)
    }

    /// Also called again when the taskbar restarts, which forgets every icon.
    pub fn add(&self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &self.data);
        }
    }

    pub fn show(&mut self, playing: bool, tip: &str) {
        let icon = self.icons[playing as usize];
        let tip = fixed(tip);
        // The braces copy the fields, which cannot be borrowed in 32-bit builds.
        if { self.data.hIcon } != icon || { self.data.szTip } != tip {
            self.data.hIcon = icon;
            self.data.szTip = tip;
            unsafe {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &self.data);
            }
        }
    }

    pub fn balloon(&self, text: &str) {
        let mut data = self.data;
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_INFO | NIIF_NOSOUND;
        data.szInfoTitle = fixed("Anfin");
        data.szInfo = fixed(text);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    pub fn remove(&self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.data);
        }
    }
}

/// Text for a field of fixed size, cut to fit without splitting a character.
fn fixed<const N: usize>(text: &str) -> [u16; N] {
    let mut field = [0; N];
    let mut at = 0;
    for c in text.chars() {
        if at + c.len_utf16() >= N {
            break;
        }
        at += c.encode_utf16(&mut field[at..]).len();
    }
    field
}

/// A crescent moon in one color, smoothed at the edges.
fn moon(size: i32, [r, g, b]: [u8; 3]) -> Result<HICON> {
    const SUB: i32 = 4;
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let mut hits = 0;
            for s in 0..SUB * SUB {
                let at =
                    |p: i32, sub: i32| (p as f32 + (sub as f32 + 0.5) / SUB as f32) / size as f32;
                let (u, v) = (at(x, s % SUB), at(y, s / SUB));
                let inside = |cx: f32, cy: f32, r: f32| (u - cx).hypot(v - cy) < r;
                hits += (inside(0.47, 0.5, 0.46) && !inside(0.68, 0.38, 0.38)) as i32;
            }
            pixels.extend([b, g, r, (hits * 255 / (SUB * SUB)) as u8]);
        }
    }
    let mask = vec![0u8; ((size + 15) / 16 * 2 * size) as usize];
    unsafe { CreateIcon(None, size, size, 1, 32, mask.as_ptr(), pixels.as_ptr()) }
}

pub fn pick_folder(window: HWND, current: &Path, title: &str) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        dialog
            .SetOptions(dialog.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)
            .ok()?;
        let _ = dialog.SetTitle(&HSTRING::from(title));
        if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(
            &HSTRING::from(current.as_os_str()),
            None,
        ) {
            let _ = dialog.SetFolder(&item);
        }
        dialog.Show(Some(window)).ok()?;
        let name = dialog.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = name.to_string().ok();
        CoTaskMemFree(Some(name.0 as *const _));
        path.map(PathBuf::from)
    }
}

/// Opens a folder, or a page in the browser.
pub fn open(target: impl AsRef<OsStr>) {
    let target = HSTRING::from(target.as_ref());
    unsafe {
        ShellExecuteW(None, w!("open"), &target, None, None, SW_SHOWNORMAL);
    }
}

/// Asks GitHub for the latest version, such as "1.7.0". Waits for the answer.
pub fn latest_version() -> Result<String> {
    let address = "https://api.github.com/repos/adrielfig/Anfin/releases/latest";
    let none = VARIANT::default();
    let answer = unsafe {
        let request: IXMLHTTPRequest = CoCreateInstance(&XMLHTTP60, None, CLSCTX_INPROC_SERVER)?;
        request.open(
            &BSTR::from("GET"),
            &BSTR::from(address),
            &VARIANT::from(false),
            &none,
            &none,
        )?;
        request.send(&none)?;
        String::from_utf16_lossy(&request.responseText()?)
    };
    version_in(&answer).ok_or_else(|| E_FAIL.into())
}

/// Finds the version in `"tag_name": "v1.7.0"`.
fn version_in(answer: &str) -> Option<String> {
    let tag = answer.split("\"tag_name\"").nth(1)?.split('"').nth(1)?;
    tag.strip_prefix('v').map(String::from)
}

/// `latest` is never a beta, so with the same numbers it is newer than a beta.
pub fn is_newer(latest: &str, current: &str) -> bool {
    let numbers = |version: &str| -> Vec<u32> {
        let version = version.split('-').next().unwrap_or_default();
        version.split('.').filter_map(|n| n.parse().ok()).collect()
    };
    latest != current && numbers(latest) >= numbers(current)
}

pub struct Shortcuts {
    pub name: &'static str,
    pub pause: &'static str,
    pub next: &'static str,
    pub volume_down: &'static str,
    pub volume_up: &'static str,
    modifiers: HOT_KEY_MODIFIERS,
    /// The keys for the actions above, in the same order.
    keys: [VIRTUAL_KEY; 4],
}

pub static SHORTCUTS: [Shortcuts; 3] = [
    Shortcuts {
        name: "Ctrl+Alt + F9 / F10 / F11 / F12",
        pause: "Ctrl+Alt+F9",
        next: "Ctrl+Alt+F10",
        volume_down: "Ctrl+Alt+F11",
        volume_up: "Ctrl+Alt+F12",
        modifiers: HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0),
        keys: [VK_F9, VK_F10, VK_F11, VK_F12],
    },
    Shortcuts {
        name: "Ctrl+Shift + F9 / F10 / F11 / F12",
        pause: "Ctrl+Shift+F9",
        next: "Ctrl+Shift+F10",
        volume_down: "Ctrl+Shift+F11",
        volume_up: "Ctrl+Shift+F12",
        modifiers: HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_SHIFT.0),
        keys: [VK_F9, VK_F10, VK_F11, VK_F12],
    },
    Shortcuts {
        name: "Ctrl+Alt + PageUp / PageDown / End / Home",
        pause: "Ctrl+Alt+PageUp",
        next: "Ctrl+Alt+PageDown",
        volume_down: "Ctrl+Alt+End",
        volume_up: "Ctrl+Alt+Home",
        modifiers: HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0),
        keys: [VK_PRIOR, VK_NEXT, VK_END, VK_HOME],
    },
];

pub fn shortcuts(pause: &str) -> Option<&'static Shortcuts> {
    SHORTCUTS.iter().find(|s| s.pause == pause)
}

/// Replaces the current shortcuts. False if another app already uses some of the new ones.
/// The window gets `WM_HOTKEY` with the place of the key in `keys`.
pub fn register_shortcuts(window: HWND, pause: &str) -> bool {
    let mut all_free = true;
    unsafe {
        for id in 0..4 {
            let _ = UnregisterHotKey(Some(window), id);
        }
        if let Some(s) = shortcuts(pause) {
            for (id, key) in s.keys.iter().enumerate() {
                let modifiers = s.modifiers | MOD_NOREPEAT;
                all_free &=
                    RegisterHotKey(Some(window), id as i32, modifiers, key.0 as u32).is_ok();
            }
        }
    }
    all_free
}

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const RUN_NAME: PCWSTR = w!("Anfin");

pub fn starts_with_windows() -> bool {
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, RRF_RT_REG_SZ, None, None, None)
            == ERROR_SUCCESS
    }
}

/// Registers this program where it is now, or removes it from the startup list.
pub fn set_start_with_windows(on: bool) -> bool {
    unsafe {
        if !on {
            return RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME) == ERROR_SUCCESS;
        }
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let value: Vec<u16> =
            format!("\"{}\" --background\0", exe.display()).encode_utf16().collect();
        let bytes = (value.len() * 2) as u32;
        let data = Some(value.as_ptr() as *const _);
        RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, REG_SZ.0, data, bytes)
            == ERROR_SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_version_in_the_answer() {
        let answer = r#"{"id": 1, "tag_name": "v1.7.0", "name": "Anfin 1.7.0"}"#;
        assert_eq!(version_in(answer).as_deref(), Some("1.7.0"));
        assert_eq!(version_in(&answer.replace(": ", ":")).as_deref(), Some("1.7.0"));
        assert_eq!(version_in(r#"{"message": "API rate limit exceeded"}"#), None);
    }

    #[test]
    fn only_a_newer_version_is_an_update() {
        assert!(is_newer("1.10.0", "1.9.0"));
        assert!(is_newer("1.7.0", "1.7.0-beta.1"));
        assert!(!is_newer("1.7.0", "1.7.0"));
        assert!(!is_newer("1.6.0", "1.7.0"));
        assert!(!is_newer("1.6.0", "1.7.0-beta.1"));
    }
}
