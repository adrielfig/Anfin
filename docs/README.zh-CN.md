<div align="center">

<img src="../assets/anfin.png" width="96" alt="">

# Anfin

没有其他声音时自动播放的背景音乐；一有别的声音，它就让位。

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/zh-CN.png" width="720" alt="Anfin 窗口：正在播放的歌曲和设置">

**[下载](https://github.com/adrielfig/Anfin/releases/latest)**

</div>

## 功能

- **只在安静时播放**: 打开视频、游戏或通话时，音乐会淡出。安静几秒后，它会从同一位置淡入继续播放，重启后也是如此。
- **自带小窗口**: 点击月亮即可查看封面、标题、艺人和专辑，切换上一首或下一首、随机播放、单曲循环、跳到任意位置，并更改所有设置。关闭窗口后音乐继续播放。
- **为每个应用设置规则**: 可以让某个应用暂停音乐、只忽略它的通知，或完全忽略它。例如，忽略 Discord 的通知后，提示音不会打断音乐，而通话会。
- **不打扰通话和全屏**: 应用使用麦克风时，音乐会保持暂停，不会在通话的安静间隙响起；游戏或电影全屏时也是如此。两项都可以关闭，也可以忽略任意应用的麦克风。
- **兼容会捕获声音的应用**: 回放录制软件和均衡器会重复电脑的声音，使同类播放器不停地暂停又继续。Anfin 能识别并忽略它们。
- **播放你自己的音乐**: 可添加任意多个文件夹（包括子文件夹），也可以只添加一首歌循环播放，并在窗口中切换：MP3、M4A、AAC、FLAC、WAV 和 WMA。随机播放会先把每首歌播放一遍，再开始重复。
- **音量均衡，过渡平滑**: 响亮和轻柔的歌曲会以相近的音量播放，每首歌都会在上一首结尾时轻轻响起。
- **选择播放位置**: 跟随 Windows 的音频输出，或选择其他输出，例如戴着耳机时用音箱播放。如果该设备断开连接，音乐会改用 Windows 的输出，直到它恢复连接。
- **键盘快捷键**: 按 Ctrl+Alt+F9 暂停，按 Ctrl+Alt+F10 跳到下一首，按 Ctrl+Alt+F11 和 Ctrl+Alt+F12 调低或调高音量。也可以在设置中选择其他按键。
- **能被其他程序识别**: 歌曲的标题、艺术家、专辑、封面和进度会显示在 Windows 的媒体控件以及读取这些信息的程序中，这些程序也可以暂停、切歌和跳转。键盘上的媒体键同样可用。
- **轻量**: 只有一个小程序，无需安装，也不需要其他软件。暂停时它会休息。
- **自动更新**: Anfin 会在 GitHub 上查找新版本，校验下载的文件，并在音乐休息时安装。它只为此联网，你可以在设置中关闭。
- **8 种语言**: 英语、德语、西班牙语、法语、葡萄牙语、中文、日语和韩语。默认跟随 Windows 的语言，也可以自行选择。

## 开始使用

1. 从[最新版本](https://github.com/adrielfig/Anfin/releases/latest)下载 `Anfin.exe`，放进一个单独的文件夹。
2. 打开它。时钟旁的系统托盘中会出现一个月亮：播放时为金色，休息时为灰色。
3. 点击月亮打开窗口，在音量上方通过**添加文件夹…** 或**添加歌曲…** 选择你的文件夹或一首歌。点击齿轮可打开设置。右键点击月亮可暂停、切歌或退出。

`Anfin.exe` 适用于大多数使用 64 位 Windows 的电脑。32 位 Windows 请使用 `Anfin-x86.exe`，ARM 版 Windows 请使用 `Anfin-arm64.exe`。已在 Windows 10 上测试。程序没有数字签名，首次打开时 Windows 可能会显示警告。

## 默认设置

| 设置 | 默认值 |
| --- | --- |
| 文件夹或歌曲 | 你的“音乐”文件夹 |
| 音量 | 50% |
| 音频输出 | 与 Windows 相同 |
| 统一各首歌曲的音量 | 开 |
| 歌曲之间平滑过渡 | 开 |
| 随机播放 | 开 |
| 单曲循环 | 关 |
| 忽略的应用 | AutumnDeck、FxSound、HasteClip、OBS Studio |
| 应用使用麦克风时暂停 | 开（HasteClip 和 OBS Studio 除外） |
| 全屏时暂停 | 开 |
| 安静后继续播放 | 开，8 秒后 |
| 键盘快捷键 | Ctrl+Alt + F9, F10, F11, F12 |
| 随 Windows 启动 | 关 |
| 自动更新 | 开 |
| 语言 | 与 Windows 相同 |

设置保存在程序旁边的 `anfin.ini` 中。要移除 Anfin，请关闭**随 Windows 启动**，然后删除这两个文件。

## 性能测试

| 状态 | CPU（单核） | CPU（整机） | 专用内存 | 工作集 |
| --- | ---: | ---: | ---: | ---: |
| 播放中 | 1.16% | 0.29% | 11.7 MB | 26.8 MB |
| 空闲：其他应用正在播放 | 0.33% | 0.08% | 5.4 MB | 21.6 MB |
| 空闲：由你暂停 | 0.23% | 0.06% | 5.3 MB | 21.6 MB |
| 播放中，窗口打开 | 1.99% | 0.50% | 22.6 MB | 52.8 MB |

版本 1.8.0，在 Intel Core i5-2400、Windows 10 上每种状态测量 12 秒。播放时的 CPU 占用大部分来自 Windows 自身的音频引擎。结果因电脑和音乐而异。窗口打开过一次后，约有 6 MB 内存会一直占用到 Anfin 重新启动。检查更新会再增加约 1 MB。1.10.0 版因媒体控件多占用约 1 MB。要在你的电脑上测量，请使用 PowerShell 7：

```powershell
.\scripts\benchmark.ps1 -Music "$HOME\Music"
```

## 从源代码构建

需要 [Rust](https://rustup.rs) 1.95 或更新版本，以及 Visual Studio 的 C++ 生成工具。

```powershell
git clone https://github.com/adrielfig/Anfin.git
cd Anfin
cargo test
cargo build --release
```

程序会生成在 `target\release\anfin.exe`。要添加语言，请编辑 [`src/i18n.rs`](../src/i18n.rs)；编译器会指出缺少的内容。

## 许可证

[MIT](../LICENSE)：可自由使用、修改、分享和销售，只需保留版权声明。
