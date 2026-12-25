<div align="center">

<img src="../assets/anfin.png" width="96" alt="">

# Anfin

Música de fondo que suena cuando nada más está sonando y se aparta cuando algo empieza.

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64-3b6ea8)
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
- **Tu propia música.** Elige cualquier carpeta, con sus subcarpetas: MP3, M4A, AAC, FLAC, WAV y WMA. El orden aleatorio reproduce todas las canciones una vez antes de repetir.
- **Ligero.** Un programa pequeño, sin instalador y sin necesidad de otro software. Descansa mientras está en pausa.
- **8 idiomas.** Inglés, alemán, español, francés, portugués, chino, japonés y coreano. Sigue el idioma de Windows o el que elijas.

## Primeros pasos

1. Descarga `Anfin.exe` de la [última versión](https://github.com/adrielfig/Anfin/releases/latest) y ponlo en una carpeta propia.
2. Ábrelo. Aparece una luna en la bandeja del sistema, junto al reloj: dorada mientras suena, gris mientras descansa.
3. Haz clic derecho en la luna y elige **Elegir carpeta…**. Con doble clic pausas o reanudas.

Hecho para Windows de 64 bits y probado en Windows 10. El programa no está firmado, así que Windows puede mostrar una advertencia la primera vez.

## Configuración predeterminada

| Opción | Valor |
| --- | --- |
| Carpeta | Tu carpeta Música |
| Volumen | 50 % |
| Orden aleatorio | Activado |
| Volver tras un silencio de | 8 segundos |
| Pausar mientras una aplicación usa el micrófono | Activado, excepto HasteClip y OBS Studio |
| Pausar en pantalla completa | Activado |
| Idioma | Igual que Windows |
| Aplicaciones ignoradas | AutumnDeck, FxSound, HasteClip, OBS Studio |
| Iniciar con Windows | Desactivado |

La configuración se guarda en `anfin.ini`, junto al programa. Para quitar Anfin, desactiva **Iniciar con Windows** y borra los dos archivos.

## Rendimiento

| Estado | CPU (un núcleo) | CPU (todo el PC) | Memoria privada | Espacio de trabajo |
| --- | ---: | ---: | ---: | ---: |
| Reproduciendo | 1,52% | 0,38% | 7,5 MB | 22,3 MB |
| En reposo: suena otra aplicación | 0,29% | 0,07% | 4,9 MB | 20,8 MB |
| En reposo: en pausa por ti | 0,23% | 0,06% | 4,9 MB | 20,8 MB |

Versión 1.1.0, medida durante 12 segundos en cada estado en un Intel Core i5-2400 con Windows 10. La mayor parte del uso de CPU al reproducir es del propio motor de audio de Windows. Los resultados varían según el PC y la música. Para medir el tuyo, usa PowerShell 7:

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
