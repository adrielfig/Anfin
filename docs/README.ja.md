<div align="center">

<img src="../assets/anfin.png" width="96" alt="">

# Anfin

ほかに音が鳴っていないときに流れ、何かが鳴り始めると静かに退く BGM プレーヤーです。

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/ja.png" width="720" alt="Anfin のウィンドウ: 再生中の曲と設定">

**[ダウンロード](https://github.com/adrielfig/Anfin/releases/latest)**

</div>

## 特長

- **静かなときだけ再生**: 動画、ゲーム、通話が始まると音楽はフェードアウトします。数秒間静かになると、同じ位置からフェードインして戻ります。再起動した後も続きから再生します。
- **小さな専用ウィンドウ**: 月をクリックすると、ジャケット、タイトル、アーティスト、アルバムが表示されます。前の曲、次の曲、シャッフル、1 曲リピート、好きな位置への移動、すべての設定の変更ができます。閉じても音楽は続きます。
- **アプリごとのルール**: アプリごとに、音楽を一時停止する、通知だけを無視する、完全に無視する、から選べます。たとえば Discord の通知を無視すると、通知音では止まらず、通話では止まります。
- **通話と全画面表示を邪魔しない**: アプリがマイクを使っている間は一時停止を続けるので、通話中に静かになっても音楽は戻りません。ゲームや映画が全画面のときも同じです。どちらもオフにでき、マイクについては無視するアプリを選べます。
- **音声を取り込むアプリと併用可能**: リプレイ録画ソフトやイコライザーは PC の音を繰り返すため、似たプレーヤーでは停止と再生が延々と続きます。Anfin はそれらを見分けて無視します。
- **自分の音楽を再生**: フォルダーはいくつでも追加でき（サブフォルダーも対象）、設定で切り替えられます。MP3、M4A、AAC、FLAC、WAV、WMA に対応。シャッフルでは全曲を一度ずつ再生してから繰り返します。
- **音量をそろえ、なめらかにつなぐ**: 音の大きい曲も小さい曲もほぼ同じ音量で流れ、次の曲は前の曲の終わりに重なって静かに始まります。
- **再生先を選べる**: Windows の出力先に合わせるか、別の出力先を選べます。たとえば、ヘッドホンの使用中にスピーカーで流せます。接続が切れた場合は、再び接続されるまで Windows の出力先で再生します。
- **キーボードショートカット**: Ctrl+Alt+F9 で一時停止、Ctrl+Alt+F10 で次の曲へ、Ctrl+Alt+F11 と Ctrl+Alt+F12 で音量を下げたり上げたりできます。設定で別のキーも選べます。
- **軽量**: 小さなプログラム 1 つだけで、インストールもほかのソフトも不要です。一時停止中は休みます。
- **自動で更新**: Anfin は GitHub で新しいバージョンを探し、ダウンロードを検証して、音楽が休んでいる間にインストールします。インターネットに接続するのはこのときだけで、設定でオフにできます。
- **8 言語**: 英語、ドイツ語、スペイン語、フランス語、ポルトガル語、中国語、日本語、韓国語。Windows の言語に合わせるか、自分で選べます。

## はじめに

1. [最新リリース](https://github.com/adrielfig/Anfin/releases/latest)から `Anfin.exe` をダウンロードし、専用のフォルダーに置きます。
2. 開くと、時計の横の通知領域に月が表示されます。再生中は金色、休止中は灰色です。
3. 月をクリックしてウィンドウを開き、歯車を押して、**音楽 → フォルダー → フォルダーを追加…** でフォルダーを選びます。月を右クリックすると、一時停止、次の曲、終了ができます。

`Anfin.exe` は 64 ビット版 Windows を使う大半の PC 用です。32 ビット版 Windows では `Anfin-x86.exe`、ARM 版 Windows では `Anfin-arm64.exe` を使ってください。Windows 10 で動作を確認しています。署名のないプログラムのため、初回に Windows の警告が出ることがあります。

## 初期設定

| 設定 | 初期値 |
| --- | --- |
| フォルダー | 「ミュージック」フォルダー |
| 音量 | 50% |
| 音声の出力先 | Windows と同じ |
| 曲の音量をそろえる | オン |
| 曲の切り替えをなめらかにする | オン |
| シャッフル | オン |
| 1 曲リピート | オフ |
| 無視するアプリ | AutumnDeck、FxSound、HasteClip、OBS Studio |
| アプリがマイクを使用している間は一時停止 | オン（HasteClip と OBS Studio を除く） |
| 全画面表示のときは一時停止 | オン |
| 静かになったら再開 | オン、8 秒後 |
| キーボードショートカット | Ctrl+Alt + F9, F10, F11, F12 |
| Windows の起動時に開始 | オフ |
| 自動で更新 | オン |
| 言語 | Windows と同じ |

設定はプログラムと同じ場所の `anfin.ini` に保存されます。Anfin を削除するには、**Windows の起動時に開始**をオフにして、2 つのファイルを削除してください。

## ベンチマーク

| 状態 | CPU（1 コア） | CPU（PC 全体） | プライベートメモリ | ワーキングセット |
| --- | ---: | ---: | ---: | ---: |
| 再生中 | 1.16% | 0.29% | 11.7 MB | 26.8 MB |
| 待機中: ほかのアプリが再生中 | 0.33% | 0.08% | 5.4 MB | 21.6 MB |
| 待機中: 手動で一時停止 | 0.23% | 0.06% | 5.3 MB | 21.6 MB |
| 再生中、ウィンドウ表示 | 1.99% | 0.50% | 22.6 MB | 52.8 MB |

バージョン 1.8.0 を Intel Core i5-2400、Windows 10 の環境で、各状態 12 秒間測定しました。再生中の CPU 使用の大部分は Windows 自体のオーディオエンジンによるものです。結果は PC や音楽によって変わります。ウィンドウを一度開くと、Anfin を再起動するまで約 6 MB が使われたままになります。更新の確認で約 1 MB 増えます。自分の PC で測るには PowerShell 7 を使います。

```powershell
.\scripts\benchmark.ps1 -Music "$HOME\Music"
```

## ソースからビルド

[Rust](https://rustup.rs) 1.95 以降と、Visual Studio の C++ ビルドツールが必要です。

```powershell
git clone https://github.com/adrielfig/Anfin.git
cd Anfin
cargo test
cargo build --release
```

プログラムは `target\release\anfin.exe` に作成されます。言語を追加するには [`src/i18n.rs`](../src/i18n.rs) を編集してください。足りない部分はコンパイラーが教えてくれます。

## ライセンス

[MIT](../LICENSE): 著作権表示を残せば、自由に使用、変更、共有、販売できます。
