# 심플재생기 (Simple Player)

영상과 두꺼운 재생바만 있는 윈도용 재생기입니다. 광고도, 재생 목록도, 본 영상의 기록도 없습니다.

- 재생바가 넓어 마우스로 누르고 끌기 쉽습니다. 끄는 동안 장면이 따라오고, 놓으면 그 자리의 장면을 정확히 보여 줍니다.
- 영상과 같은 폴더에 같은 이름의 자막(smi·srt·ass 등)이 있으면 함께 엽니다. 영상 안에 자막이 여럿이면 한국어를 먼저 보여 줍니다.
- 윈도 화면 언어가 한국어면 한국어로, 아니면 영어로 나옵니다. 오른쪽 클릭 메뉴에서 「English」나 「한국어」를 눌러 직접 고를 수도 있습니다.
- 그래픽카드가 풀 수 있는 영상은 그래픽카드로 재생합니다.
- 1990년대 AVI 형식(Cinepak, Indeo, Microsoft Video 1)과 H.266 영상은 화면이 나오지 않습니다.

쓰다가 마음에 드시면 [깃허브 저장소](https://github.com/chokr0078/simple-player)에서 스타(Star)를 눌러 주세요.

## 받기

[가장 새 버전 받기](https://github.com/chokr0078/simple-player/releases/latest) · [화면 사진과 자세한 설명](https://tools.chokyoungrae.com/tools/simpleplayer/)

**English** — Simple Player is a Windows video player with nothing but the video and a thick seek bar. No ads, no playlist, no history. The program is in English unless Windows is in Korean. [Download](https://github.com/chokr0078/simple-player/releases/latest) · [Details in English](https://tools.chokyoungrae.com/en/tools/simpleplayer/)

## 쓰는 법

설치는 없습니다. 폴더째 원하는 곳에 두고 `SimplePlayer.exe` 를 실행하세요. `libmpv-2.dll` 은 같은 폴더에 그대로 있어야 합니다.

| 하는 일 | 방법 |
|---|---|
| 열기 | 창에 끌어다 놓기, 왼쪽 아래 폴더 버튼 |
| 이동 | 재생바 누르기·끌기, ←→ 5초, Ctrl+←→ 30초 |
| 폴더째 보기 | 폴더를 창에 끌어다 놓기. 안의 영상을 이름순으로 차례로 재생합니다 |
| 연속 재생 | 오른쪽 클릭 메뉴에서 켜고 끕니다. `a1` 이 끝나면 `a2` 처럼 번호만 하나 큰 영상을 엽니다. 처음에는 꺼져 있습니다 |
| 다음·이전 영상 | PgDn·PgUp, 또는 열기 버튼 옆의 다음 버튼. 위의 두 경우에만 됩니다 |
| 재생 속도 | `]` 빠르게, `[` 느리게, Backspace 보통 속도. 오른쪽 클릭 메뉴에서 0.5배부터 2배까지 고를 수도 있습니다. 프로그램을 다시 켜면 보통 속도입니다 |
| 멈춤·재생 | 스페이스 |
| 소리 | 오른쪽 아래 막대, 바퀴, ↑↓. 스피커를 누르면 음소거 |
| 음성 고르기 | 더빙과 원음처럼 음성이 둘 이상이면 오른쪽 클릭 메뉴의 「음성」에서 고릅니다. A 는 다음 음성 |
| 장면 저장 | S. 「사진」 폴더의 「심플재생기」 폴더에 영상의 본래 크기로 저장합니다. 자막을 꺼 두면 자막 없이 저장됩니다 |
| 전체 화면 | 영상을 두 번 누르기, Enter. 끝낼 때는 Esc |
| 자막 켜고 끄기 | 스피커 왼쪽의 「자막」 버튼, 또는 오른쪽 클릭 메뉴. 자막이 있는 영상에서만 나옵니다 |
| 다음 자막 | 자막이 둘 이상이면 오른쪽 클릭 메뉴의 「다음 자막」 |
| 자막 싱크 | 자막이 늦으면 `,`, 빠르면 `.` 을 눌러 0.5초씩 맞춥니다. `/` 는 원래대로. 그 영상에만 적용됩니다 |
| 다른 이름의 자막 | 재생 중에 자막 파일을 창에 끌어다 놓기 |

전체 화면에서는 마우스를 움직이면 재생바가 나오고, 2초 뒤에 숨습니다.

**영상을 두 번 눌러 바로 열려면** 창을 오른쪽 클릭해 「영상 파일에 연결하기…」를 누르고, 열리는 윈도 설정에서 파일 형식(.mp4, .mkv 등)을 고르세요. 지금 사용자에게만 등록되며, 같은 메뉴에서 해제하면 등록한 것만 지웁니다. 폴더를 옮겼다면 다시 등록해야 합니다.

기억하는 것은 소리 크기와 음소거, 자막과 연속 재생을 켰는지, 마지막 영상의 폴더, 고른 언어, 새 버전 확인에 쓰는 것(확인할지, 확인한 날, 알려 준 버전)뿐입니다. 같은 폴더의 `설정.txt` 에 적히고, 지우면 처음 상태로 돌아갑니다.

## 정보와 새 버전

창을 오른쪽 클릭해 「정보…」를 누르면 버전과 라이선스가 나옵니다. 하루에 한 번 깃허브에 접속해 새 버전이 있는지 봅니다. 보내는 정보는 프로그램 이름뿐이고, 「정보」에서 끌 수 있습니다. 새 버전은 알리기만 하며, 「받아서 바꾸기」를 누를 때만 받습니다. 새 버전이 나오면 그날 한 번 제목 표시줄로 알리고, 그 뒤에는 「정보」에서 볼 수 있습니다.

## 백신이 경고할 때

1.1.0 판의 파일을 여러 백신으로 검사하는 [VirusTotal](https://www.virustotal.com)에 올린 결과입니다(2026년 12월 31일 확인).

`SimplePlayer.exe`는 백신 70곳 가운데 **69곳이 정상으로 판단했고, Microsoft 한 곳만 경고했습니다.**

나머지 파일은 검사한 백신이 모두 정상으로 판단했습니다.

**이런 경고는 잘못된 것(오탐)입니다.** 바이러스나 정보를 빼내는 기능은 없습니다.

- **Microsoft**의 경고 이름은 `Trojan:Win32/Wacatac.B!ml`입니다. `ml`은 기계 학습(machine learning)을 뜻합니다. 파일의 특징만 보고 짐작한 결과라는 표시입니다.
- 윈도 11에 든 Microsoft Defender로 직접 검사했을 때는 걸리지 않았습니다. 그래도 컴퓨터에 따라 윈도가 받는 것을 막을 수 있습니다.
- 개인이 만든 새 프로그램이라 받은 사람이 적고, 만든 곳을 증명하는 유료 전자 서명이 없습니다. 짐작으로 검사하는 백신은 이런 파일을 의심하곤 합니다.
- 소스 코드를 모두 공개하니 무엇을 하는 프로그램인지 누구나 확인할 수 있습니다.
- 이 저장소의 [Releases](https://github.com/chokr0078/simple-player/releases) 와 [연장통(= 툴박스)](https://tools.chokyoungrae.com/)에서 받은 파일에만 해당하는 말입니다. 다른 곳에서 받았다면 지우고 다시 받으세요. 백신은 끄지 마세요.

**Antivirus warnings** — Results for version 1.1.0 on [VirusTotal](https://www.virustotal.com), checked on December 31, 2026. `SimplePlayer.exe`: **69 of 70 engines found nothing. Only Microsoft gave a warning.** No engine gave a warning about the other files. **Such a warning is a false alarm.** The program contains no virus and nothing that steals your information. **Microsoft** reported `Trojan:Win32/Wacatac.B!ml`. The `ml` stands for machine learning. It means the result is a guess based on what the file looks like. Microsoft Defender in Windows 11 found nothing when I scanned the file with it. Even so, Windows may block the download on some computers. It is a new program by one person, so few people have downloaded it, and it has no paid digital signature to prove who made it. Engines that rely on guesses often suspect such files. All of the source code is public, so anyone can check what the program does. This applies only to files from this repository's Releases page or the Toolbox (= Yeonjangtong) site. Please keep your antivirus on.

## 직접 만들기

Rust(MSVC)와 윈도 SDK 가 있으면 됩니다. 재생 엔진은 `engine/README.md` 를 보고 따로 받습니다.

```
python -X utf8 tools/build.py
python -X utf8 tools/make_dist.py
python -X utf8 tests/window_check.py <빈 폴더>
```

## 라이선스

심플재생기는 MIT 라이선스입니다. 실행 파일에 들어간 공개 부품의 라이선스는 `THIRD-PARTY.txt` 에 있습니다. 재생은 함께 든 [mpv](https://mpv.io) 의 libmpv(LGPL 3 이상, FFmpeg 등 포함)가 합니다. 라이선스 전문과 부품마다의 소스 주소는 `libmpv-LICENSE.txt` 에 있습니다. `libmpv-2.dll` 은 같은 규격의 다른 파일로 바꿔 쓸 수 있습니다.
