//! What there is to show about a song: title, artist, album, length and cover, as Windows reads them.

use crate::{playlist, shell};
use std::path::PathBuf;
use std::ptr::null;
use windows::Win32::Foundation::{E_FAIL, PROPERTYKEY};
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Storage::EnhancedStorage::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::Variant::VT_STREAM;
use windows::Win32::UI::Shell::PropertiesSystem::*;
use windows::Win32::UI::Shell::*;
use windows::core::{HSTRING, Result};

pub struct Details {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub seconds: f64,
    /// The picture as the file has it, such as a JPEG.
    pub cover: Option<Vec<u8>>,
}

pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// Blue, green, red and an unused byte for each pixel, from the top row down.
    pub pixels: Vec<u8>,
}

/// Can take a while on a slow disk. What the file does not say stays empty.
pub fn read(path: PathBuf) -> Details {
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
        cover: item.and_then(|item| cover(item).ok()),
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

fn cover(item: &IShellItem2) -> Result<Vec<u8>> {
    unsafe {
        let store: IPropertyStore = item.GetPropertyStore(GPS_DEFAULT)?;
        let value = store.GetValue(&PKEY_ThumbnailStream)?;
        let value = &value.Anonymous.Anonymous;
        if value.vt != VT_STREAM {
            return Err(E_FAIL.into());
        }
        let mut bytes = shell::read_stream(value.Anonymous.pStream.as_ref().ok_or(E_FAIL)?)?;
        // In some songs, Windows leaves the description of the cover in front of the JPEG or PNG.
        let is_start = |bytes: &[u8]| matches!(bytes, [0xff, 0xd8, 0xff] | [0x89, b'P', b'N']);
        let start = bytes.windows(3).position(is_start).unwrap_or(0);
        bytes.drain(..start);
        Ok(bytes)
    }
}

/// Reduces a cover until its shorter side has this size.
pub fn picture(cover: &[u8], size: u32) -> Result<Picture> {
    unsafe {
        let stream = SHCreateMemStream(Some(cover)).ok_or(E_FAIL)?;
        let wic: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let decoder =
            wic.CreateDecoderFromStream(&stream, null(), WICDecodeMetadataCacheOnDemand)?;
        let image = decoder.GetFrame(0)?;
        let (mut width, mut height) = (0, 0);
        image.GetSize(&mut width, &mut height)?;
        let scale = (size as f32 / width.min(height) as f32).min(1.0);
        width = (width as f32 * scale).round() as u32;
        height = (height as f32 * scale).round() as u32;
        let scaler = wic.CreateBitmapScaler()?;
        scaler.Initialize(&image, width, height, WICBitmapInterpolationModeFant)?;
        let image = WICConvertBitmapSource(&GUID_WICPixelFormat32bppBGR, &scaler)?;
        let mut pixels = vec![0; (width * height * 4) as usize];
        image.CopyPixels(null(), width * 4, &mut pixels)?;
        Ok(Picture { width, height, pixels })
    }
}
