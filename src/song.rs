//! What the window shows about a song: title, artist, album, length and cover, as Windows reads them.

use crate::playlist;
use std::path::PathBuf;
use windows::Win32::Foundation::{PROPERTYKEY, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::EnhancedStorage::*;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::*;
use windows::core::{HSTRING, Interface, Result};

pub struct Details {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub seconds: f64,
    pub cover: Option<Picture>,
}

pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// Blue, green, red and an unused byte for each pixel, from the top row down.
    pub pixels: Vec<u8>,
}

/// Can take a while on a slow disk. What the file does not say stays empty.
pub fn read(path: PathBuf, cover_size: i32) -> Details {
    let name = HSTRING::from(path.as_os_str());
    let item: Option<IShellItem2> = unsafe { SHCreateItemFromParsingName(&name, None) }.ok();
    let item = item.as_ref();
    let text = |key| item.and_then(|item| text(item, key).ok()).unwrap_or_default();
    let mut title = text(&PKEY_Title);
    if title.is_empty() {
        title = playlist::title(&path);
    }
    let length = item.and_then(|item| unsafe { item.GetUInt64(&PKEY_Media_Duration) }.ok());
    Details {
        title,
        artist: text(&PKEY_Music_Artist),
        album: text(&PKEY_Music_AlbumTitle),
        seconds: length.unwrap_or(0) as f64 / 1e7,
        cover: item.and_then(|item| cover(item, cover_size)),
        path,
    }
}

fn text(item: &IShellItem2, key: &PROPERTYKEY) -> Result<String> {
    unsafe {
        let value = item.GetString(key)?;
        let text = value.to_string().unwrap_or_default().trim().to_string();
        CoTaskMemFree(Some(value.0 as *const _));
        Ok(text)
    }
}

fn cover(item: &IShellItem2, size: i32) -> Option<Picture> {
    unsafe {
        let images: IShellItemImageFactory = item.cast().ok()?;
        let bitmap = images
            .GetImage(SIZE { cx: size, cy: size }, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK)
            .ok()?;
        let mut info = BITMAP::default();
        GetObjectW(bitmap.into(), size_of::<BITMAP>() as i32, Some(&mut info as *mut _ as *mut _));
        let mut header = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: info.bmWidth,
                biHeight: -info.bmHeight, // from the top row down
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0; (info.bmWidth * info.bmHeight * 4) as usize];
        let screen = GetDC(None);
        let rows = GetDIBits(
            screen,
            bitmap,
            0,
            info.bmHeight as u32,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut header,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, screen);
        let _ = DeleteObject(bitmap.into());
        (rows > 0).then_some(Picture {
            width: info.bmWidth as u32,
            height: info.bmHeight as u32,
            pixels,
        })
    }
}
