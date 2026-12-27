<div align="center">

<img src="assets/anfin.png" width="96" alt="">

# Anfin

Background music that plays when nothing else is making sound, and steps aside when something does.

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](LICENSE)

<b>English</b> · <a href="docs/README.de.md">Deutsch</a> · <a href="docs/README.es.md">Español</a> · <a href="docs/README.fr.md">Français</a> · <a href="docs/README.pt-BR.md">Português (Brasil)</a> · <a href="docs/README.zh-CN.md">简体中文</a> · <a href="docs/README.ja.md">日本語</a> · <a href="docs/README.ko.md">한국어</a>

<img src="assets/preview/en.png" width="720" alt="The Anfin window: the song that plays, and the settings">

**[Download](https://github.com/adrielfig/Anfin/releases/latest)**

</div>

## Features

- **Plays only in silence.** Start a video, a game or a call and the music fades out. After a few seconds of silence it fades back in, from the same point, even after a restart.
- **A small window of its own.** Click the moon to see the cover, title, artist and album, go back, skip, shuffle, repeat a song, jump to any point and change every setting. Close it and the music goes on.
- **Rules for each app.** Let an app pause the music, ignore only its notifications, or ignore it completely. With its notifications ignored, a Discord ping does not stop the music, but a call does.
- **Respects calls and full screen.** It stays paused while an app uses the microphone, so a silent moment in a call does not bring the music back, and while a game or a film fills the screen. Both can be turned off, and any app can be ignored for the microphone.
- **Works with apps that capture audio.** Replay recorders and equalizers repeat the sound of the PC, which makes similar players stop and start over and over. Anfin recognizes them and ignores them.
- **Your own music.** Add as many folders as you like, subfolders included, or a single song to play again and again, and switch between them in the window: MP3, M4A, AAC, FLAC, WAV and WMA. Shuffle plays every song once before repeating.
- **Even and smooth.** Loud and quiet songs play at about the same loudness, and each song begins softly over the end of the last one.
- **Choose where it plays.** Follow the audio output of Windows or pick another one, such as the speakers while you wear headphones. If it is disconnected, the music goes to the output of Windows until it comes back.
- **Keyboard shortcuts.** Pause with Ctrl+Alt+F9, skip a song with Ctrl+Alt+F10, and lower or raise the volume with Ctrl+Alt+F11 and Ctrl+Alt+F12. You can pick other keys in the settings.
- **Known to other programs.** The title, artist, album, cover and progress of the song appear in the media controls of Windows and in the programs that read them, which can also pause, skip and jump. The media keys of the keyboard work too.
- **Light.** One small program, with no installer and no other software needed. It rests while paused.
- **Updates itself.** Anfin looks for a new version on GitHub, checks the download and installs it while the music is resting. It goes online only for this, and you can turn it off in the settings.
- **8 languages.** English, German, Spanish, French, Portuguese, Chinese, Japanese and Korean. It follows the language of Windows, or the one you choose.

## Getting started

1. Download `Anfin.exe` from the [latest release](https://github.com/adrielfig/Anfin/releases/latest) and put it in a folder of its own.
2. Open it. A moon appears in the system tray, next to the clock: golden while playing, gray while resting.
3. Click the moon to open the window, and pick your folder or a song above the volume, with **Add folder…** or **Add song…**. The gear has the settings. Right-click the moon to pause, skip or exit.

`Anfin.exe` is for most PCs, with 64-bit Windows. For 32-bit Windows, use `Anfin-x86.exe`, and for Windows on ARM, `Anfin-arm64.exe`. Tested on Windows 10. The program is not signed, so Windows may show a warning the first time.

## Default settings

| Setting | Default |
| --- | --- |
| Folder or song | Your Music folder |
| Volume | 50% |
| Audio output | Same as Windows |
| Same loudness for every song | On |
| Smooth transition between songs | On |
| Shuffle | On |
| Repeat the song | Off |
| Ignored apps | AutumnDeck, FxSound, HasteClip, OBS Studio |
| Pause while an app uses the microphone | On, ignoring HasteClip and OBS Studio |
| Pause in full screen | On |
| Resume after silence | On, after 8 seconds |
| Keyboard shortcuts | Ctrl+Alt + F9, F10, F11, F12 |
| Start with Windows | Off |
| Update automatically | On |
| Language | Same as Windows |

Settings are kept in `anfin.ini`, beside the program. To remove Anfin, turn off **Start with Windows** and delete both files.

## Benchmarks

| State | CPU (one core) | CPU (whole PC) | Private memory | Working set |
| --- | ---: | ---: | ---: | ---: |
| Playing | 1.16% | 0.29% | 11.7 MB | 26.8 MB |
| Idle: another app is playing | 0.33% | 0.08% | 5.4 MB | 21.6 MB |
| Idle: paused by you | 0.23% | 0.06% | 5.3 MB | 21.6 MB |
| Playing, with the window open | 1.99% | 0.50% | 22.6 MB | 52.8 MB |

Version 1.8.0, measured over 12 seconds in each state on an Intel Core i5-2400 with Windows 10. Most of the CPU use while playing is the audio engine of Windows itself. Results vary with the PC and the music. Once the window has been opened, about 6 MB stay in use until Anfin restarts, and looking for updates adds about 1 MB. Version 1.10.0 uses about 1 MB more, for the media controls. To measure yours, use PowerShell 7:

```powershell
.\scripts\benchmark.ps1 -Music "$HOME\Music"
```

## Build from source

You need [Rust](https://rustup.rs) 1.95 or newer and the Visual Studio C++ build tools.

```powershell
git clone https://github.com/adrielfig/Anfin.git
cd Anfin
cargo test
cargo build --release
```

The program is created at `target\release\anfin.exe`. To add a language, edit [`src/i18n.rs`](src/i18n.rs); the compiler points out whatever is missing.

## License

[MIT](LICENSE): use, change, share and sell it freely, keeping the copyright notice.
