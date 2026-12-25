<div align="center">

<img src="../assets/anfin.png" width="96" alt="">

# Anfin

Música de fondo que suena cuando nada más está sonando y se aparta cuando algo empieza.

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/es.png" width="820" alt="El menú de Anfin en la bandeja del sistema">

**[Descargar](https://github.com/adrielfig/Anfin/releases/latest)**

</div>

## Funciones

- **Solo suena en silencio.** Abre un video, un juego o una llamada y la música se desvanece. Tras unos segundos de silencio vuelve poco a poco, desde el mismo punto, incluso después de reiniciar.
- **Reglas para cada aplicación.** Deja que una aplicación pause la música, ignora solo sus notificaciones o ignórala por completo. Con las notificaciones de Discord ignoradas, un aviso no detiene la música, pero una llamada sí.
- **Respeta las llamadas y la pantalla completa.** Sigue en pausa mientras una aplicación usa el micrófono, para que un silencio en la llamada no traiga la música de vuelta, y mientras un juego o una película ocupa la pantalla. Ambas opciones se pueden desactivar, y puedes ignorar el micrófono de cualquier aplicación.
- **Funciona con aplicaciones que capturan audio.** Los grabadores de repeticiones y los ecualizadores repiten el sonido del PC, y eso hace que reproductores parecidos paren y vuelvan una y otra vez. Anfin los reconoce y los ignora.
- **Tu propia música.** Añade todas las carpetas que quieras, con sus subcarpetas, y cambia entre ellas en el menú: MP3, M4A, AAC, FLAC, WAV y WMA. El orden aleatorio reproduce todas las canciones una vez antes de repetir.
- **Volumen parejo y transiciones suaves.** Las canciones fuertes y las bajas suenan a un volumen parecido, y cada una empieza suavemente sobre el final de la anterior.
- **Elige dónde suena.** Sigue la salida de audio de Windows o elige otra, como los altavoces mientras usas auriculares. Si se desconecta, la música pasa a la salida de Windows hasta que vuelva.
- **Atajos de teclado.** Pausa con Ctrl+Alt+F9, salta de canción con Ctrl+Alt+F10 y baja o sube el volumen con Ctrl+Alt+F11 y Ctrl+Alt+F12. Puedes elegir otras teclas en el menú.
- **Ligero.** Un programa pequeño, sin instalador y sin necesidad de otro software. Descansa mientras está en pausa.
- **8 idiomas.** Inglés, alemán, español, francés, portugués, chino, japonés y coreano. Sigue el idioma de Windows o el que elijas.

## Primeros pasos

1. Descarga `Anfin.exe` de la [última versión](https://github.com/adrielfig/Anfin/releases/latest) y ponlo en una carpeta propia.
2. Ábrelo. Aparece una luna en la bandeja del sistema, junto al reloj: dorada mientras suena, gris mientras descansa.
3. Haz clic derecho en la luna y elige **Carpetas → Añadir carpeta…**. Con doble clic pausas o reanudas.

`Anfin.exe` es para la mayoría de los PC, con Windows de 64 bits. Para Windows de 32 bits usa `Anfin-x86.exe` y para Windows en ARM, `Anfin-arm64.exe`. Probado en Windows 10. El programa no está firmado, así que Windows puede mostrar una advertencia la primera vez.

## Configuración predeterminada

| Opción | Valor |
| --- | --- |
| Carpeta | Tu carpeta Música |
| Volumen | 50 % |
| Salida de audio | Igual que Windows |
| Igualar el volumen de las canciones | Activado |
| Transición suave entre canciones | Activado |
| Orden aleatorio | Activado |
| Aplicaciones ignoradas | AutumnDeck, FxSound, HasteClip, OBS Studio |
| Pausar mientras una aplicación usa el micrófono | Activado, excepto HasteClip y OBS Studio |
| Pausar en pantalla completa | Activado |
| Volver tras un silencio de | 8 segundos |
| Atajos de teclado | Ctrl+Alt + F9, F10, F11, F12 |
| Iniciar con Windows | Desactivado |
| Idioma | Igual que Windows |

La configuración se guarda en `anfin.ini`, junto al programa. Para quitar Anfin, desactiva **Iniciar con Windows** y borra los dos archivos.

## Rendimiento

| Estado | CPU (un núcleo) | CPU (todo el PC) | Memoria privada | Espacio de trabajo |
| --- | ---: | ---: | ---: | ---: |
| Reproduciendo | 1,44% | 0,36% | 9,0 MB | 23,2 MB |
| En reposo: suena otra aplicación | 0,36% | 0,09% | 5,1 MB | 20,4 MB |
| En reposo: en pausa por ti | 0,23% | 0,06% | 5,1 MB | 20,4 MB |

Versión 1.6.0, medida durante 12 segundos en cada estado en un Intel Core i5-2400 con Windows 10. La mayor parte del uso de CPU al reproducir es del propio motor de audio de Windows. Los resultados varían según el PC y la música. Para medir el tuyo, usa PowerShell 7:

```powershell
.\scripts\benchmark.ps1 -Music "$HOME\Music"
```

## Compilar desde el código

Necesitas [Rust](https://rustup.rs) 1.95 o posterior y las herramientas de compilación de C++ de Visual Studio.

```powershell
git clone https://github.com/adrielfig/Anfin.git
cd Anfin
cargo test
cargo build --release
```

El programa se crea en `target\release\anfin.exe`. Para añadir un idioma, edita [`src/i18n.rs`](../src/i18n.rs); el compilador indica lo que falta.

## Licencia

[MIT](../LICENSE): úsalo, modifícalo, compártelo y véndelo libremente, conservando el aviso de copyright.
