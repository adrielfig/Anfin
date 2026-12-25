<div align="center">

<img src="../assets/anfin.png" width="96" alt="">

# Anfin

다른 소리가 없을 때 재생되고, 다른 소리가 나면 자리를 비켜 주는 배경 음악 플레이어입니다.

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b>

<img src="../assets/preview/ko.png" width="820" alt="시스템 트레이의 Anfin 메뉴">

**[다운로드](https://github.com/adrielfig/Anfin/releases/latest)**

</div>

## 기능

- **조용할 때만 재생**: 동영상, 게임, 통화를 시작하면 음악이 서서히 사라집니다. 몇 초간 조용하면 같은 지점부터 서서히 돌아옵니다. 다시 시작한 뒤에도 이어서 재생합니다.
- **앱별 규칙**: 앱마다 음악 일시정지, 알림만 무시, 완전히 무시 중에서 고를 수 있습니다. 예를 들어 Discord 알림을 무시하면 알림음은 음악을 멈추지 않지만 통화는 멈춥니다.
- **통화와 전체 화면을 방해하지 않음**: 앱이 마이크를 사용하는 동안 계속 일시정지하므로 통화 중 조용한 순간에도 음악이 돌아오지 않습니다. 게임이나 영화가 전체 화면일 때도 마찬가지입니다. 둘 다 끌 수 있고, 마이크 사용을 무시할 앱도 고를 수 있습니다.
- **소리를 캡처하는 앱과 함께 사용 가능**: 리플레이 녹화 앱과 이퀄라이저는 PC 소리를 되풀이하기 때문에 비슷한 플레이어는 멈춤과 재생을 끝없이 반복합니다. Anfin은 이런 앱을 알아보고 무시합니다.
- **내 음악 재생**: 폴더를 원하는 만큼 추가하고(하위 폴더 포함) 메뉴에서 바꿀 수 있습니다. MP3, M4A, AAC, FLAC, WAV, WMA를 지원합니다. 셔플은 모든 곡을 한 번씩 재생한 뒤에 반복합니다.
- **고른 음량과 부드러운 전환**: 소리가 큰 곡과 작은 곡이 비슷한 음량으로 재생되고, 다음 곡은 앞 곡의 끝부분에 겹쳐 부드럽게 시작합니다.
- **재생할 곳 선택**: Windows의 오디오 출력을 따르거나 다른 출력을 고를 수 있습니다. 예를 들어 헤드폰을 쓰는 동안 스피커로 재생할 수 있습니다. 연결이 끊어지면 다시 연결될 때까지 Windows의 출력으로 재생합니다.
- **키보드 단축키**: Ctrl+Alt+F9로 일시정지하고, Ctrl+Alt+F10으로 다음 곡으로 넘어가고, Ctrl+Alt+F11과 Ctrl+Alt+F12로 볼륨을 낮추거나 높입니다. 메뉴에서 다른 키를 고를 수도 있습니다.
- **가벼움**: 작은 프로그램 하나뿐이며 설치도, 다른 소프트웨어도 필요 없습니다. 일시정지 중에는 쉽니다.
- **8개 언어**: 영어, 독일어, 스페인어, 프랑스어, 포르투갈어, 중국어, 일본어, 한국어. Windows 언어를 따르거나 직접 고를 수 있습니다.

## 시작하기

1. [최신 릴리스](https://github.com/adrielfig/Anfin/releases/latest)에서 `Anfin.exe`를 내려받아 별도의 폴더에 넣으세요.
2. 실행하면 시계 옆 시스템 트레이에 달이 나타납니다. 재생 중에는 금색, 쉬는 중에는 회색입니다.
3. 달을 마우스 오른쪽 버튼으로 클릭하고 **폴더 → 폴더 추가…** 를 고르세요. 두 번 클릭하면 일시정지하거나 계속 재생합니다.

`Anfin.exe`는 64비트 Windows를 쓰는 대부분의 PC용입니다. 32비트 Windows에서는 `Anfin-x86.exe`, ARM용 Windows에서는 `Anfin-arm64.exe`를 사용하세요. Windows 10에서 테스트했습니다. 서명되지 않은 프로그램이라 처음 실행할 때 Windows 경고가 나타날 수 있습니다.

## 기본 설정

| 설정 | 기본값 |
| --- | --- |
| 폴더 | 내 음악 폴더 |
| 볼륨 | 50% |
| 오디오 출력 | Windows와 동일 |
| 모든 곡의 음량 맞추기 | 켜짐 |
| 곡 사이를 부드럽게 전환 | 켜짐 |
| 셔플 | 켜짐 |
| 무시하는 앱 | AutumnDeck, FxSound, HasteClip, OBS Studio |
| 앱이 마이크를 사용하는 동안 일시정지 | 켜짐 (HasteClip, OBS Studio 제외) |
| 전체 화면일 때 일시정지 | 켜짐 |
| 다시 재생하기까지의 무음 시간 | 8초 |
| 키보드 단축키 | Ctrl+Alt + F9, F10, F11, F12 |
| Windows 시작 시 실행 | 꺼짐 |
| 언어 | Windows와 동일 |

설정은 프로그램 옆의 `anfin.ini`에 저장됩니다. Anfin을 제거하려면 **Windows 시작 시 실행**을 끄고 두 파일을 삭제하세요.

## 벤치마크

| 상태 | CPU(코어 1개) | CPU(PC 전체) | 전용 메모리 | 작업 집합 |
| --- | ---: | ---: | ---: | ---: |
| 재생 중 | 1.44% | 0.36% | 9.0 MB | 23.2 MB |
| 유휴: 다른 앱이 재생 중 | 0.36% | 0.09% | 5.1 MB | 20.4 MB |
| 유휴: 직접 일시정지 | 0.23% | 0.06% | 5.1 MB | 20.4 MB |

버전 1.6.0을 Intel Core i5-2400, Windows 10에서 상태마다 12초 동안 측정했습니다. 재생 중 CPU 사용량의 대부분은 Windows 자체 오디오 엔진의 몫입니다. 결과는 PC와 음악에 따라 다릅니다. 직접 측정하려면 PowerShell 7을 사용하세요.

```powershell
.\scripts\benchmark.ps1 -Music "$HOME\Music"
```

## 소스에서 빌드

[Rust](https://rustup.rs) 1.95 이상과 Visual Studio C++ 빌드 도구가 필요합니다.

```powershell
git clone https://github.com/adrielfig/Anfin.git
cd Anfin
cargo test
cargo build --release
```

프로그램은 `target\release\anfin.exe`에 만들어집니다. 언어를 추가하려면 [`src/i18n.rs`](../src/i18n.rs)를 편집하세요. 빠진 부분은 컴파일러가 알려 줍니다.

## 라이선스

[MIT](../LICENSE): 저작권 고지를 유지하면 자유롭게 사용, 수정, 공유, 판매할 수 있습니다.
