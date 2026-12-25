<div align="center">

<img src="../assets/anfin.png" width="96" alt="">

# Anfin

Hintergrundmusik, die spielt, wenn sonst nichts zu hören ist, und Platz macht, sobald etwas anderes läuft.

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/de.png" width="820" alt="Das Menü von Anfin im Infobereich">

**[Herunterladen](https://github.com/adrielfig/Anfin/releases/latest)**

</div>

## Funktionen

- **Spielt nur bei Stille.** Startest du ein Video, ein Spiel oder einen Anruf, wird die Musik ausgeblendet. Nach einigen Sekunden Stille kommt sie an derselben Stelle zurück, auch nach einem Neustart.
- **Regeln für jede App.** Eine App darf die Musik pausieren, nur ihre Benachrichtigungen werden ignoriert oder sie wird ganz ignoriert. Sind die Benachrichtigungen von Discord ignoriert, stoppt ein Hinweiston die Musik nicht, ein Anruf schon.
- **Nimmt Rücksicht auf Anrufe und Vollbild.** Die Musik bleibt pausiert, solange eine App das Mikrofon verwendet, damit sie in einer Gesprächspause nicht zurückkommt, und solange ein Spiel oder Film den Bildschirm füllt. Beides lässt sich abschalten, und beim Mikrofon kann jede App ignoriert werden.
- **Funktioniert mit Apps, die Ton aufnehmen.** Replay-Rekorder und Equalizer geben den Ton des PCs wieder, sodass ähnliche Player ständig stoppen und starten. Anfin erkennt und ignoriert sie.
- **Deine eigene Musik.** Wähle einen beliebigen Ordner, auch mit Unterordnern: MP3, M4A, AAC, FLAC, WAV und WMA. Die Zufallswiedergabe spielt jeden Titel einmal, bevor sich etwas wiederholt.
- **Sparsam.** Ein kleines Programm ohne Installation und ohne weitere Software. In der Pause ruht es.
- **8 Sprachen.** Englisch, Deutsch, Spanisch, Französisch, Portugiesisch, Chinesisch, Japanisch und Koreanisch. Anfin folgt der Sprache von Windows oder deiner Auswahl.

## Erste Schritte

1. Lade `Anfin.exe` aus der [neuesten Version](https://github.com/adrielfig/Anfin/releases/latest) herunter und lege sie in einen eigenen Ordner.
2. Öffne sie. Im Infobereich neben der Uhr erscheint ein Mond: golden beim Spielen, grau in Ruhe.
3. Klicke mit der rechten Maustaste auf den Mond und wähle **Ordner auswählen…**. Ein Doppelklick pausiert oder setzt fort.

Für 64-Bit-Windows, getestet unter Windows 10. Das Programm ist nicht signiert, daher zeigt Windows beim ersten Start eventuell eine Warnung.

## Standardeinstellungen

| Einstellung | Standard |
| --- | --- |
| Ordner | Dein Musikordner |
| Lautstärke | 50 % |
| Zufallswiedergabe | Ein |
| Fortsetzen nach Stille von | 8 Sekunden |
| Pausieren, während eine App das Mikrofon verwendet | Ein, außer HasteClip und OBS Studio |
| Bei Vollbild pausieren | Ein |
| Sprache | Wie Windows |
| Ignorierte Apps | AutumnDeck, FxSound, HasteClip, OBS Studio |
| Mit Windows starten | Aus |

Die Einstellungen liegen in `anfin.ini` neben dem Programm. Zum Entfernen **Mit Windows starten** ausschalten und beide Dateien löschen.

## Benchmarks

| Zustand | CPU (ein Kern) | CPU (ganzer PC) | Privater Speicher | Arbeitssatz |
| --- | ---: | ---: | ---: | ---: |
| Wiedergabe | 1,52% | 0,38% | 7,5 MB | 22,3 MB |
| Leerlauf: eine andere App spielt | 0,29% | 0,07% | 4,9 MB | 20,8 MB |
| Leerlauf: von dir pausiert | 0,23% | 0,06% | 4,9 MB | 20,8 MB |

Version 1.1.0, je Zustand 12 Sekunden gemessen auf einem Intel Core i5-2400 mit Windows 10. Der größte Teil der CPU-Last bei der Wiedergabe stammt von der Audio-Engine von Windows selbst. Die Werte hängen vom PC und von der Musik ab. So misst du selbst mit PowerShell 7:

```powershell
.\scripts\benchmark.ps1 -Music "$HOME\Music"
```

## Aus dem Quellcode erstellen

Du brauchst [Rust](https://rustup.rs) 1.95 oder neuer und die C++-Buildtools von Visual Studio.

```powershell
git clone https://github.com/adrielfig/Anfin.git
cd Anfin
cargo test
cargo build --release
```

Das Programm entsteht unter `target\release\anfin.exe`. Für eine neue Sprache bearbeite [`src/i18n.rs`](../src/i18n.rs); der Compiler zeigt, was noch fehlt.

## Lizenz

[MIT](../LICENSE): frei nutzen, ändern, weitergeben und verkaufen, solange der Copyright-Hinweis erhalten bleibt.
