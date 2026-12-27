<div align="center">

<img src="../assets/anfin.png" width="96" alt="">

# Anfin

다른 소리가 없을 때 재생되고, 다른 소리가 나면 자리를 비켜 주는 배경 음악 플레이어입니다.

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b>

<img src="../assets/preview/ko.png" width="720" alt="Anfin 창: 재생 중인 곡과 설정">

**[다운로드](https://github.com/adrielfig/Anfin/releases/latest)**

</div>

## 기능

- **조용할 때만 재생**: 동영상, 게임, 통화를 시작하면 음악이 서서히 사라집니다. 몇 초간 조용하면 같은 지점부터 서서히 돌아옵니다. 다시 시작한 뒤에도 이어서 재생합니다.
- **작은 전용 창**: 달을 클릭하면 커버, 제목, 아티스트, 앨범이 보입니다. 이전 곡과 다음 곡, 셔플, 한 곡 반복, 원하는 위치로 이동, 모든 설정 변경을 할 수 있습니다. 창을 닫아도 음악은 계속됩니다.
- **앱별 규칙**: 앱마다 음악 일시정지, 알림만 무시, 완전히 무시 중에서 고를 수 있습니다. 예를 들어 Discord 알림을 무시하면 알림음은 음악을 멈추지 않지만 통화는 멈춥니다.
- **통화와 전체 화면을 방해하지 않음**: 앱이 마이크를 사용하는 동안 계속 일시정지하므로 통화 중 조용한 순간에도 음악이 돌아오지 않습니다. 게임이나 영화가 전체 화면일 때도 마찬가지입니다. 둘 다 끌 수 있고, 마이크 사용을 무시할 앱도 고를 수 있습니다.
- **소리를 캡처하는 앱과 함께 사용 가능**: 리플레이 녹화 앱과 이퀄라이저는 PC 소리를 되풀이하기 때문에 비슷한 플레이어는 멈춤과 재생을 끝없이 반복합니다. Anfin은 이런 앱을 알아보고 무시합니다.
- **내 음악 재생**: 폴더를 원하는 만큼 추가하고(하위 폴더 포함) 한 곡만 골라 반복할 수도 있으며, 창에서 바꿀 수 있습니다. MP3, M4A, AAC, FLAC, WAV, WMA를 지원합니다. 셔플은 모든 곡을 한 번씩 재생한 뒤에 반복합니다.
- **고른 음량과 부드러운 전환**: 소리가 큰 곡과 작은 곡이 비슷한 음량으로 재생되고, 다음 곡은 앞 곡의 끝부분에 겹쳐 부드럽게 시작합니다.
- **재생할 곳 선택**: Windows의 오디오 출력을 따르거나 다른 출력을 고를 수 있습니다. 예를 들어 헤드폰을 쓰는 동안 스피커로 재생할 수 있습니다. 연결이 끊어지면 다시 연결될 때까지 Windows의 출력으로 재생합니다.
- **키보드 단축키**: Ctrl+Alt+F9로 일시정지하고, Ctrl+Alt+F10으로 다음 곡으로 넘어가고, Ctrl+Alt+F11과 Ctrl+Alt+F12로 볼륨을 낮추거나 높입니다. 설정에서 다른 키를 고를 수도 있습니다.
- **다른 프로그램에서도 인식**: 노래의 제목, 아티스트, 앨범, 표지, 재생 위치가 Windows 미디어 컨트롤과 이를 읽는 프로그램에 표시되며, 그곳에서 일시 정지, 건너뛰기, 위치 이동도 할 수 있습니다. 키보드의 미디어 키도 작동합니다.
- **가벼움**: 작은 프로그램 하나뿐이며 설치도, 다른 소프트웨어도 필요 없습니다. 일시정지 중에는 쉽니다.
- **자동 업데이트**: Anfin은 GitHub에서 새 버전을 찾아 다운로드한 파일을 검증하고, 음악이 쉬는 동안 설치합니다. 인터넷에는 이때만 접속하며, 설정에서 끌 수 있습니다.
- **8개 언어**: 영어, 독일어, 스페인어, 프랑스어, 포르투갈어, 중국어, 일본어, 한국어. Windows 언어를 따르거나 직접 고를 수 있습니다.

## 시작하기

1. [최신 릴리스](https://github.com/adrielfig/Anfin/releases/latest)에서 `Anfin.exe`를 내려받아 별도의 폴더에 넣으세요.
2. 실행하면 시계 옆 시스템 트레이에 달이 나타납니다. 재생 중에는 금색, 쉬는 중에는 회색입니다.
3. 달을 클릭해 창을 열고 볼륨 위에서 **폴더 추가…** 또는 **노래 추가…** 로 폴더나 노래를 고르세요. 설정은 톱니바퀴에 있습니다. 달을 마우스 오른쪽 버튼으로 클릭하면 일시정지, 다음 곡, 종료를 할 수 있습니다.

`Anfin.exe`는 64비트 Windows를 쓰는 대부분의 PC용입니다. 32비트 Windows에서는 `Anfin-x86.exe`, ARM용 Windows에서는 `Anfin-arm64.exe`를 사용하세요. Windows 10에서 테스트했습니다. 서명되지 않은 프로그램이라 처음 실행할 때 Windows 경고가 나타날 수 있습니다.

## 기본 설정

| 설정 | 기본값 |
| --- | --- |
| 폴더 또는 노래 | 내 음악 폴더 |
| 볼륨 | 50% |
| 오디오 출력 | Windows와 동일 |
| 모든 곡의 음량 맞추기 | 켜짐 |
| 곡 사이를 부드럽게 전환 | 켜짐 |
| 셔플 | 켜짐 |
| 한 곡 반복 | 꺼짐 |
| 무시하는 앱 | AutumnDeck, FxSound, HasteClip, OBS Studio |
| 앱이 마이크를 사용하는 동안 일시정지 | 켜짐 (HasteClip, OBS Studio 제외) |
| 전체 화면일 때 일시정지 | 켜짐 |
| 조용해지면 다시 재생 | 켜짐, 8초 후 |
| 키보드 단축키 | Ctrl+Alt + F9, F10, F11, F12 |
| Windows 시작 시 실행 | 꺼짐 |
| 자동 업데이트 | 켜짐 |
| 언어 | Windows와 동일 |

설정은 프로그램 옆의 `anfin.ini`에 저장됩니다. Anfin을 제거하려면 **Windows 시작 시 실행**을 끄고 두 파일을 삭제하세요.

## 벤치마크

| 상태 | CPU(코어 1개) | CPU(PC 전체) | 전용 메모리 | 작업 집합 |
| --- | ---: | ---: | ---: | ---: |
| 재생 중 | 1.16% | 0.29% | 11.7 MB | 26.8 MB |
| 유휴: 다른 앱이 재생 중 | 0.33% | 0.08% | 5.4 MB | 21.6 MB |
| 유휴: 직접 일시정지 | 0.23% | 0.06% | 5.3 MB | 21.6 MB |
| 재생 중, 창 열림 | 1.99% | 0.50% | 22.6 MB | 52.8 MB |

버전 1.8.0을 Intel Core i5-2400, Windows 10에서 상태마다 12초 동안 측정했습니다. 재생 중 CPU 사용량의 대부분은 Windows 자체 오디오 엔진의 몫입니다. 결과는 PC와 음악에 따라 다릅니다. 창을 한 번 열면 Anfin을 다시 시작할 때까지 약 6 MB가 계속 사용됩니다. 업데이트를 확인하면 약 1 MB가 늘어납니다. 버전 1.10.0은 미디어 컨트롤을 위해 약 1 MB를 더 사용합니다. 직접 측정하려면 PowerShell 7을 사용하세요.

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
