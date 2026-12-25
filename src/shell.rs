//! Tray icon, menus, folder picker and the "start with Windows" setting.

use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{ERROR_SUCCESS, HWND, POINT};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, Result, w};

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
            ..Default::default()
        };
        let mut tray = Tray { data, icons };
        fill(&mut tray.data.szTip, "Anfin");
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
        self.data.hIcon = self.icons[playing as usize];
        fill(&mut self.data.szTip, tip);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &self.data);
        }
    }

    pub fn balloon(&self, text: &str) {
        let mut data = self.data;
        data.uFlags |= NIF_INFO;
        data.dwInfoFlags = NIIF_INFO | NIIF_NOSOUND;
        fill(&mut data.szInfoTitle, "Anfin");
        fill(&mut data.szInfo, text);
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

/// Copies text into a fixed field, cut to fit without splitting a character.
fn fill<const N: usize>(field: &mut [u16; N], text: &str) {
    *field = [0; N];
    let mut at = 0;
    for c in text.chars() {
        if at + c.len_utf16() >= N {
            break;
        }
        at += c.encode_utf16(&mut field[at..]).len();
    }
}

/// A crescent moon in one color, smoothed at the edges.
fn moon(size: i32, [r, g, b]: [u8; 3]) -> Result<HICON> {
    const SUB: i32 = 4;
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let mut hits = 0;
            for s in 0..SUB * SUB {
                let at = |p: i32, sub: i32| (p as f32 + (sub as f32 + 0.5) / SUB as f32) / size as f32;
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

/// A popup menu under construction. Submenus are destroyed with the menu that holds them.
pub struct Menu(HMENU);

impl Menu {
    pub fn new() -> Result<Self> {
        Ok(Menu(unsafe { CreatePopupMenu()? }))
    }

    pub fn item(&self, id: usize, text: &str, checked: bool) {
        self.append(if checked { MF_CHECKED } else { MF_STRING }, id, text);
    }

    pub fn label(&self, text: &str) {
        self.append(MF_GRAYED, 0, text);
    }

    pub fn separator(&self) {
        let _ = unsafe { AppendMenuW(self.0, MF_SEPARATOR, 0, PCWSTR::null()) };
    }

    pub fn submenu(&self, text: &str, menu: Menu) {
        self.append(MF_POPUP, menu.0.0 as usize, text);
    }

    fn append(&self, flags: MENU_ITEM_FLAGS, id: usize, text: &str) {
        let text = HSTRING::from(text.replace('&', "&&"));
        let _ = unsafe { AppendMenuW(self.0, flags, id, &text) };
    }

    /// Shows the menu at the pointer and returns the chosen id, or 0. Runs its own message loop,
    /// so nothing the window procedure needs may be locked meanwhile.
    pub fn choose(self, window: HWND) -> usize {
        unsafe {
            let mut at = POINT::default();
            let _ = GetCursorPos(&mut at);
            // Without these two calls the menu does not close on a click elsewhere.
            let _ = SetForegroundWindow(window);
            let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
            let id = TrackPopupMenu(self.0, flags, at.x, at.y, None, window, None);
            let _ = PostMessageW(Some(window), WM_NULL, Default::default(), Default::default());
            let _ = DestroyMenu(self.0);
            id.0 as usize
        }
    }
}

/// Asks for a folder. Runs its own message loop, like [`Menu::choose`].
pub fn pick_folder(window: HWND, current: &Path, title: &str) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        dialog.SetOptions(dialog.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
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

pub fn open_folder(path: &Path) {
    let path = HSTRING::from(path.as_os_str());
    unsafe {
        ShellExecuteW(None, w!("open"), &path, None, None, SW_SHOWNORMAL);
    }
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
        let Ok(exe) = std::env::current_exe() else { return false };
        let value: Vec<u16> = format!("\"{}\"\0", exe.display()).encode_utf16().collect();
        let bytes = (value.len() * 2) as u32;
        let data = Some(value.as_ptr() as *const _);
        RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, REG_SZ.0, data, bytes)
            == ERROR_SUCCESS
    }
}
