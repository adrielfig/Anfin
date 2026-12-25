//! Measures how loud a song is, so that every song can play at about the same loudness.

use crate::player::open_file;
use std::path::Path;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::core::{GUID, Result};

/// The average level that songs are brought to, where 1 is the loudest possible. It is typical of
/// music, so that most songs change little.
const TARGET: f64 = 0.15;

/// Short pieces from all over the song are enough, and take far less time than all of it.
const PIECES: i64 = 12;
const PIECE_LENGTH: i64 = 10_000_000; // one second, in the units of Media Foundation

/// What to multiply the volume by. Songs that cannot be measured are left as they are.
pub fn correction(song: &Path) -> f64 {
    match average_level(song) {
        Ok(level) if level > 0.0 => (TARGET / level).clamp(0.25, 4.0),
        _ => 1.0,
    }
}

fn average_level(song: &Path) -> Result<f64> {
    let stream = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
    let mut sum = 0.0;
    let mut count = 0;
    unsafe {
        let format = MFCreateMediaType()?;
        format.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        format.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)?;
        for piece in 0..PIECES {
            // A reader for each piece, because one that reached the end of a song can hang when moved.
            let reader = MFCreateSourceReaderFromByteStream(&open_file(song)?, None)?;
            reader.SetCurrentMediaType(stream, None, &format)?;
            let source = MF_SOURCE_READER_MEDIASOURCE.0 as u32;
            let duration = reader.GetPresentationAttribute(source, &MF_PD_DURATION)?;
            let start = u64::try_from(&duration)? as i64 * piece / PIECES;
            reader.SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from(start))?;
            let mut length = 0;
            while length < PIECE_LENGTH {
                let mut sample = None;
                let mut flags = 0;
                reader.ReadSample(stream, 0, None, Some(&mut flags), None, Some(&mut sample))?;
                let Some(sample) = sample else {
                    break; // the end of the song
                };
                length += sample.GetSampleDuration()?;

                let buffer = sample.ConvertToContiguousBuffer()?;
                let mut data = std::ptr::null_mut();
                let mut bytes = 0;
                buffer.Lock(&mut data, None, Some(&mut bytes))?;
                let values = std::slice::from_raw_parts(data as *const f32, bytes as usize / 4);
                sum += values.iter().map(|v| (*v as f64).powi(2)).sum::<f64>();
                count += values.len();
                buffer.Unlock()?;
            }
        }
    }
    Ok((sum / count.max(1) as f64).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes one second of a square wave, whose average level is its height.
    fn correction_for(height: f32) -> f64 {
        let samples: Vec<u8> = (0..8000)
            .flat_map(|i| {
                let value = if i % 40 < 20 { height } else { -height };
                ((value * 32767.0) as i16).to_le_bytes()
            })
            .collect();
        let mut wav = b"RIFF\xa4\x3e\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        wav.extend(8000u32.to_le_bytes());
        wav.extend(16000u32.to_le_bytes());
        wav.extend(b"\x02\0\x10\0data\x80\x3e\0\0");
        wav.extend(samples);
        let name = format!("anfin-test-{}-{height}#.wav", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, wav).unwrap();
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL).unwrap() };
        let correction = correction(&path);
        std::fs::remove_file(path).unwrap();
        correction
    }

    #[test]
    fn loud_songs_are_lowered_and_quiet_ones_raised_within_limits() {
        let is_near = |a: f64, b: f64| (a - b).abs() < 0.02;
        assert!(is_near(correction_for(0.3), 0.5));
        assert!(is_near(correction_for(0.1), 1.5));
        assert_eq!(correction_for(0.01), 4.0);
        assert_eq!(correction_for(0.9), 0.25);
        assert_eq!(correction_for(0.0), 1.0);
        assert_eq!(correction(Path::new("Z:/missing.mp3")), 1.0);
    }
}
