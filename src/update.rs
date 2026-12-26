//! Finds new versions on GitHub and puts them in the place of this program.

use std::path::Path;
use std::sync::Mutex;
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows::Win32::System::Com::Urlmon::URLOpenBlockingStreamW;
use windows::core::{HSTRING, Result};

use crate::{VERSION, shell};

const DOWNLOADS: &str = "https://github.com/adrielfig/Anfin/releases/latest/download";

/// The program of a release that is made for this kind of PC.
const FILE: &str = if cfg!(target_arch = "x86") {
    "Anfin-x86.exe"
} else if cfg!(target_arch = "aarch64") {
    "Anfin-arm64.exe"
} else {
    "Anfin.exe"
};

#[derive(Debug)]
pub enum Update {
    UpToDate,
    /// Not installed: the user has to download it.
    Found(String),
    /// Works from the next start.
    Installed,
}

/// Waits for GitHub, and for the download when there is something to install.
pub fn look(install: bool) -> Result<Update> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _turn = ONE_AT_A_TIME.lock();

    // Not the API of GitHub, which refuses to answer when many people share an address.
    let latest = download("latest.txt")?;
    let Some((version, hash)) = read_latest(&String::from_utf8_lossy(&latest), FILE) else {
        return Err(E_FAIL.into());
    };
    if !is_newer(&version, VERSION) {
        return Ok(Update::UpToDate);
    }
    if install {
        let program = shell::program();
        // Already installed, and waiting for the next start.
        if sha256(&std::fs::read(&program)?)? == hash {
            return Ok(Update::UpToDate);
        }
        if replace(&program, &hash).is_ok() {
            return Ok(Update::Installed);
        }
    }
    Ok(Update::Found(version))
}

/// winget keeps track of the programs it installs, and updates them itself.
pub fn can_install() -> bool {
    !shell::program().to_string_lossy().contains(r"\WinGet\Packages\")
}

pub fn remove_old_program() {
    let _ = std::fs::remove_file(shell::program().with_extension("old"));
}

fn download(file: &str) -> Result<Vec<u8>> {
    let address = HSTRING::from(format!("{DOWNLOADS}/{file}"));
    let mut content = Vec::new();
    let mut part = [0u8; 16 * 1024];
    unsafe {
        let mut stream = None;
        URLOpenBlockingStreamW(None, &address, &mut stream, 0, None)?;
        let stream = stream.ok_or(E_FAIL)?;
        loop {
            let mut read = 0;
            stream.Read(part.as_mut_ptr() as *mut _, part.len() as u32, Some(&mut read)).ok()?;
            if read == 0 {
                return Ok(content);
            }
            content.extend_from_slice(&part[..read as usize]);
        }
    }
}

/// Windows lets a running program be renamed, but not overwritten.
fn replace(program: &Path, hash: &str) -> Result<()> {
    let content = download(FILE)?;
    if sha256(&content)? != hash {
        return Err(E_FAIL.into());
    }
    let new = program.with_extension("new");
    let old = program.with_extension("old");
    std::fs::write(&new, content)?;
    std::fs::rename(program, &old)?;
    if let Err(e) = std::fs::rename(&new, program) {
        let _ = std::fs::rename(&old, program);
        return Err(e.into());
    }
    Ok(())
}

fn sha256(bytes: &[u8]) -> Result<String> {
    let mut hash = [0; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut hash).ok()? };
    Ok(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Finds the version, in the first line, and the hash of the file, in a line of its own.
fn read_latest(text: &str, file: &str) -> Option<(String, String)> {
    let mut lines = text.lines();
    let version = lines.next()?.trim();
    let hash = lines.find_map(|line| line.strip_suffix(file)?.strip_suffix(' '))?.trim();
    Some((version.into(), hash.into()))
}

/// `latest` is never a beta, so with the same numbers it is newer than a beta.
fn is_newer(latest: &str, current: &str) -> bool {
    let numbers = |version: &str| -> Vec<u32> {
        let version = version.split('-').next().unwrap_or_default();
        version.split('.').filter_map(|n| n.parse().ok()).collect()
    };
    latest != current && numbers(latest) >= numbers(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_version_and_the_hash_of_the_right_file() {
        let text = "1.8.0\r\naa11  Anfin.exe\r\nbb22  Anfin-x86.exe\r\n";
        let found = |version: &str, hash: &str| Some((version.into(), hash.into()));
        assert_eq!(read_latest(text, "Anfin.exe"), found("1.8.0", "aa11"));
        assert_eq!(read_latest(&text.replace('\r', ""), "Anfin-x86.exe"), found("1.8.0", "bb22"));
        assert_eq!(read_latest(text, "Anfin-arm64.exe"), None);
        assert_eq!(read_latest("<html>Not found</html>", "Anfin.exe"), None);
    }

    #[test]
    fn hashes_like_github() {
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(sha256(b"abc").unwrap(), abc);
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
