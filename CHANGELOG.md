# Changelog

## 1.10.0

- **Known to other programs:** the title, artist, album, cover and progress of the song now appear in the media controls of Windows and in the programs that read them. They can also pause, skip and jump, and the media keys of the keyboard work.

## 1.9.0

- **A single song:** choose one song instead of a whole folder, with **Add song…**. It plays again and again, and stays in the list beside your folders.
- **The folder is easier to change:** the choice moved from the settings to the main window, above the volume.
- **Missing covers:** some MP3 files have a cover that Windows cannot show. Anfin now reads it from the file.

## 1.8.0

- **Automatic updates:** Anfin now looks for a new version on GitHub one minute after it starts, and then every 6 hours. It checks the download, installs it and restarts while the music is resting and the window is closed. On by default: to turn it off, use **Settings → General → Update automatically**.
- With automatic updates on, **Check for updates** also installs the new version, instead of opening its page.

## 1.7.0

- **A window:** click the moon, or open Anfin again, to see the cover, title, artist and album of the song, jump to any point and change every setting. The menu of the moon is now short, and a double-click no longer pauses.
- **Previous song and repeat:** go back to the songs that played before, or keep playing the same one.
- **Version and updates:** the settings show the version, and one click looks for a newer one on GitHub. Anfin never goes online by itself.
- **Resume after silence:** can now be turned off, so that the music only comes back when you press play.
- Started with Windows, Anfin stays in the tray, without the window.

## 1.6.0

- **32-bit Windows and Windows on ARM:** each now has a program of its own, `Anfin-x86.exe` and `Anfin-arm64.exe`. `Anfin.exe` is still the one for most PCs.

## 1.5.0

- **Audio output:** choose where the music plays. By default it follows Windows, as before. If the chosen output is disconnected, the music goes to the output of Windows until it comes back.

## 1.4.1

- The settings stay beside the program also when it is opened through a link, as winget does.

## 1.4.0

- Removed the **Hours** option, to keep the menu simple.

## 1.3.0

- Keyboard shortcuts for the volume: Ctrl+Alt+F11 lowers it and Ctrl+Alt+F12 raises it, 10% at a time. The other sets of shortcuts have them too.
- The **Keyboard shortcuts** menu says what each key does.

## 1.2.0

- Keyboard shortcuts to pause and to skip a song: Ctrl+Alt+F9 and Ctrl+Alt+F10, or others from the menu.
- Every song plays at about the same loudness.
- Smooth transition: the next song begins over the end of the last one.
- Hours: at night, the music can play more quietly or not at all.
- Several folders, to switch between them in the menu.

## 1.1.0

- Stays paused while an app uses the microphone, so that silence in a call does not bring the music back. Apps can be ignored in the **Microphone** menu.
- Pauses while an app is in full screen. This can be turned off in the menu.
- After a restart, goes on with the same song from the same point.
- Simpler code, with the whole menu described in one place.

## 1.0.0

First release.

- Plays the songs of a folder while nothing else is making sound, with smooth fades.
- Rules for each app: pause the music, ignore only notifications, or always ignore.
- Finds and ignores apps that capture the PC's audio.
- Menu in 8 languages.
- Rests while paused, and goes on from the same point.
