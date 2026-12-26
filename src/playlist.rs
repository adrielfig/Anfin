//! The songs of one folder, in order or shuffled. Every song plays once before any repeats.
//! The folder can also be a single song, which then plays again and again.

use std::path::{Path, PathBuf};

pub const EXTENSIONS: [&str; 6] = ["mp3", "m4a", "aac", "flac", "wav", "wma"];

pub struct Playlist {
    folder: PathBuf,
    shuffle: bool,
    /// The next song is at the end.
    pending: Vec<PathBuf>,
    pub last: Option<PathBuf>,
    /// The songs before `last`, the most recent at the end.
    history: Vec<PathBuf>,
    seed: u64,
}

impl Playlist {
    pub fn new(folder: PathBuf, shuffle: bool, seed: u64) -> Self {
        Playlist {
            folder,
            shuffle,
            pending: Vec::new(),
            last: None,
            history: Vec::new(),
            seed: seed | 1,
        }
    }

    pub fn set_folder(&mut self, folder: PathBuf) {
        self.folder = folder;
        self.pending.clear();
        self.last = None;
        self.history.clear();
    }

    pub fn set_shuffle(&mut self, shuffle: bool) {
        self.shuffle = shuffle;
        self.pending.clear();
    }

    /// The next song, reading the folder again once all have played. None if there are no songs.
    pub fn next(&mut self) -> Option<PathBuf> {
        if self.pending.is_empty() {
            self.refill();
        }
        let song = self.pending.pop()?;
        self.history.extend(self.last.replace(song.clone()));
        Some(song)
    }

    /// Goes back one song. The current one becomes the next again.
    pub fn previous(&mut self) -> Option<PathBuf> {
        let song = self.history.pop()?;
        self.pending.extend(self.last.replace(song.clone()));
        Some(song)
    }

    fn refill(&mut self) {
        let mut songs = Vec::new();
        if self.folder.is_file() {
            songs.push(self.folder.clone());
        } else {
            collect(&self.folder, &mut songs, 0);
        }
        songs.sort_by_key(|p| p.to_string_lossy().to_lowercase());
        if self.shuffle {
            for i in (1..songs.len()).rev() {
                let j = (self.random() % (i as u64 + 1)) as usize;
                songs.swap(i, j);
            }
            // Never the same song twice in a row across a reshuffle.
            if songs.len() > 1 && songs.last() == self.last.as_ref() {
                songs.rotate_right(1);
            }
        } else {
            // Go on after the last song played, wrapping at the end.
            if let Some(at) = self.last.as_ref().and_then(|l| songs.iter().position(|s| s == l)) {
                songs.rotate_left(at + 1);
            }
            songs.reverse();
        }
        self.pending = songs;
    }

    fn random(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }
}

fn collect(folder: &Path, out: &mut Vec<PathBuf>, depth: u32) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if depth < 16 {
                collect(&path, out, depth + 1);
            }
        } else if is_song(&path) {
            out.push(path);
        }
    }
}

pub fn is_song(path: &Path) -> bool {
    let extension = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    EXTENSIONS.contains(&extension.as_str())
}

/// File name for display, without the extension or what downloaders add to the end: a
/// "_<22-character track id>" or "_spotdown.org". Empty if nothing readable is left.
pub fn title(path: &Path) -> String {
    let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let clean = match name.rsplit_once('_') {
        Some((front, "spotdown.org")) => front,
        Some((front, id)) if id.len() == 22 && id.chars().all(|c| c.is_ascii_alphanumeric()) => {
            front
        }
        _ => &name,
    };
    // Some names hold only invisible direction marks.
    let visible: String = clean
        .chars()
        .filter(|c| !matches!(*c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'))
        .collect();
    visible.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn folder(tag: &str, files: &[&str]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("anfin-test-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for f in files {
            let path = dir.join(f);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"").unwrap();
        }
        dir
    }

    #[test]
    fn shuffle_plays_all_before_repeating() {
        let dir = folder("shuffle", &["a.mp3", "b.MP3", "sub/c.flac", "d.m4a", "cover.jpg"]);
        for seed in 1..50 {
            let mut list = Playlist::new(dir.clone(), true, seed);
            let mut previous = None;
            for _ in 0..5 {
                let mut round = HashSet::new();
                for _ in 0..4 {
                    let song = list.next();
                    assert_ne!(song, previous);
                    round.insert(song.clone().unwrap());
                    previous = song;
                }
                assert_eq!(round.len(), 4);
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn in_order_wraps_around() {
        let dir = folder("order", &["b.mp3", "a.mp3", "C.mp3"]);
        let mut list = Playlist::new(dir.clone(), false, 1);
        let names: Vec<String> = (0..5).map(|_| title(&list.next().unwrap())).collect();
        assert_eq!(names, ["a", "b", "C", "a", "b"]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_single_song_plays_again_and_again() {
        let dir = folder("single", &["a.mp3", "b.mp3"]);
        for shuffle in [false, true] {
            let mut list = Playlist::new(dir.join("b.mp3"), shuffle, 1);
            let songs: Vec<_> = (0..3).map(|_| list.next()).collect();
            assert_eq!(songs, vec![Some(dir.join("b.mp3")); 3]);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn goes_back_and_forward_again() {
        let dir = folder("back", &["a.mp3", "b.mp3", "c.mp3"]);
        let mut list = Playlist::new(dir.clone(), true, 7);
        assert_eq!(list.previous(), None);
        let songs: Vec<_> = (0..5).map(|_| list.next()).collect();
        assert_eq!(list.previous(), songs[3]);
        assert_eq!(list.previous(), songs[2]);
        assert_eq!(list.next(), songs[3]);
        assert_eq!(list.next(), songs[4]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn empty_or_missing_folder_gives_nothing() {
        assert_eq!(Playlist::new("Z:/does/not/exist".into(), true, 1).next(), None);
    }

    #[test]
    fn titles_lose_the_track_id() {
        let t = |s: &str| title(Path::new(s));
        assert_eq!(
            t("Bonnie's Lullaby (piano)_4ZlWZpYYAyweHjRvm499SS.mp3"),
            "Bonnie's Lullaby (piano)"
        );
        assert_eq!(t("Until Dawn - slowed_spotdown.org.mp3"), "Until Dawn - slowed");
        assert_eq!(t("my_song.mp3"), "my_song");
        assert_eq!(t("\u{200e}\u{200e}_3xR3PCLVKItTj3xs77jiqn.mp3"), "");
    }
}
