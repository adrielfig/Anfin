<div align="center">

<img src="../assets/anfin.png" width="96" alt="">

# Anfin

Hintergrundmusik, die spielt, wenn sonst nichts zu hören ist, und Platz macht, sobald etwas anderes läuft.

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/de.png" width="720" alt="Das Fenster von Anfin: der laufende Titel und die Einstellungen">

**[Herunterladen](https://github.com/adrielfig/Anfin/releases/latest)**

</div>

## Funktionen

- **Spielt nur bei Stille.** Startest du ein Video, ein Spiel oder einen Anruf, wird die Musik ausgeblendet. Nach einigen Sekunden Stille kommt sie an derselben Stelle zurück, auch nach einem Neustart.
- **Ein eigenes kleines Fenster.** Ein Klick auf den Mond zeigt Cover, Titel, Interpret und Album. Dort kannst du zurückgehen, überspringen, mischen, einen Titel wiederholen, an jede Stelle springen und alles einstellen. Nach dem Schließen läuft die Musik weiter.
- **Regeln für jede App.** Eine App darf die Musik pausieren, nur ihre Benachrichtigungen werden ignoriert oder sie wird ganz ignoriert. Sind die Benachrichtigungen von Discord ignoriert, stoppt ein Hinweiston die Musik nicht, ein Anruf schon.
- **Nimmt Rücksicht auf Anrufe und Vollbild.** Die Musik bleibt pausiert, solange eine App das Mikrofon verwendet, damit sie in einer Gesprächspause nicht zurückkommt, und solange ein Spiel oder Film den Bildschirm füllt. Beides lässt sich abschalten, und beim Mikrofon kann jede App ignoriert werden.
- **Funktioniert mit Apps, die Ton aufnehmen.** Replay-Rekorder und Equalizer geben den Ton des PCs wieder, sodass ähnliche Player ständig stoppen und starten. Anfin erkennt und ignoriert sie.
- **Deine eigene Musik.** Füge beliebig viele Ordner hinzu, auch mit Unterordnern, oder einen einzelnen Titel, der sich wiederholt, und wechsle im Fenster zwischen ihnen: MP3, M4A, AAC, FLAC, WAV und WMA. Die Zufallswiedergabe spielt jeden Titel einmal, bevor sich etwas wiederholt.
- **Ausgeglichen und fließend.** Laute und leise Titel klingen etwa gleich laut, und jeder Titel beginnt sanft über dem Ende des vorigen.
- **Wähle, wo sie spielt.** Folge der Audioausgabe von Windows oder wähle eine andere, etwa die Lautsprecher, während du Kopfhörer trägst. Wird sie getrennt, läuft die Musik über die Ausgabe von Windows, bis sie wieder da ist.
- **Tastenkürzel.** Pausiere mit Ctrl+Alt+F9, überspringe einen Titel mit Ctrl+Alt+F10 und verringere oder erhöhe die Lautstärke mit Ctrl+Alt+F11 und Ctrl+Alt+F12. Andere Tasten kannst du in den Einstellungen auswählen.
- **Von anderen Programmen erkannt.** Titel, Interpret, Album, Cover und Fortschritt des Songs erscheinen in der Mediensteuerung von Windows und in den Programmen, die sie auslesen. Diese können auch pausieren, überspringen und vorspulen. Die Medientasten der Tastatur funktionieren ebenfalls.
- **Sparsam.** Ein kleines Programm ohne Installation und ohne weitere Software. In der Pause ruht es.
- **Aktualisiert sich selbst.** Anfin sucht auf GitHub nach einer neuen Version, prüft den Download und installiert sie, während die Musik ruht. Nur dafür geht es ins Internet, und du kannst es in den Einstellungen ausschalten.
- **8 Sprachen.** Englisch, Deutsch, Spanisch, Französisch, Portugiesisch, Chinesisch, Japanisch und Koreanisch. Anfin folgt der Sprache von Windows oder deiner Auswahl.

## Erste Schritte

1. Lade `Anfin.exe` aus der [neuesten Version](https://github.com/adrielfig/Anfin/releases/latest) herunter und lege sie in einen eigenen Ordner.
2. Öffne sie. Im Infobereich neben der Uhr erscheint ein Mond: golden beim Spielen, grau in Ruhe.
3. Klicke auf den Mond, um das Fenster zu öffnen, und wähle über der Lautstärke deinen Ordner oder einen Titel, mit **Ordner hinzufügen…** oder **Titel hinzufügen…**. Hinter dem Zahnrad sind die Einstellungen. Ein Rechtsklick auf den Mond pausiert, überspringt oder beendet.

`Anfin.exe` ist für die meisten PCs mit 64-Bit-Windows. Für 32-Bit-Windows gibt es `Anfin-x86.exe` und für Windows auf ARM `Anfin-arm64.exe`. Getestet unter Windows 10. Das Programm ist nicht signiert, daher zeigt Windows beim ersten Start eventuell eine Warnung.

## Standardeinstellungen

| Einstellung | Standard |
| --- | --- |
| Ordner oder Titel | Dein Musikordner |
| Lautstärke | 50 % |
| Audioausgabe | Wie Windows |
| Gleiche Lautstärke für alle Titel | Ein |
| Sanfter Übergang zwischen Titeln | Ein |
| Zufallswiedergabe | Ein |
| Titel wiederholen | Aus |
| Ignorierte Apps | AutumnDeck, FxSound, HasteClip, OBS Studio |
| Pausieren, während eine App das Mikrofon verwendet | Ein, außer HasteClip und OBS Studio |
| Bei Vollbild pausieren | Ein |
| Nach Stille fortsetzen | Ein, nach 8 Sekunden |
| Tastenkürzel | Ctrl+Alt + F9, F10, F11, F12 |
| Mit Windows starten | Aus |
| Automatisch aktualisieren | Ein |
| Sprache | Wie Windows |

Die Einstellungen liegen in `anfin.ini` neben dem Programm. Zum Entfernen **Mit Windows starten** ausschalten und beide Dateien löschen.

## Benchmarks

| Zustand | CPU (ein Kern) | CPU (ganzer PC) | Privater Speicher | Arbeitssatz |
| --- | ---: | ---: | ---: | ---: |
| Wiedergabe | 1,16% | 0,29% | 11,7 MB | 26,8 MB |
| Leerlauf: eine andere App spielt | 0,33% | 0,08% | 5,4 MB | 21,6 MB |
| Leerlauf: von dir pausiert | 0,23% | 0,06% | 5,3 MB | 21,6 MB |
| Wiedergabe mit offenem Fenster | 1,99% | 0,50% | 22,6 MB | 52,8 MB |

Version 1.8.0, je Zustand 12 Sekunden gemessen auf einem Intel Core i5-2400 mit Windows 10. Der größte Teil der CPU-Last bei der Wiedergabe stammt von der Audio-Engine von Windows selbst. Die Werte hängen vom PC und von der Musik ab. Wurde das Fenster einmal geöffnet, bleiben etwa 6 MB belegt, bis Anfin neu startet. Die Suche nach Updates braucht etwa 1 MB mehr. Version 1.10.0 braucht für die Mediensteuerung etwa 1 MB mehr. So misst du selbst mit PowerShell 7:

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
