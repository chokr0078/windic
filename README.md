# 윈딕 (WinDic)

가지고 있는 MDict 사전(`mdx`·`mdd`)을 그대로 여는 윈도용 사전 프로그램입니다. 꼭 필요한 것만 넣었습니다.

- 여러 사전에서 한꺼번에 찾아 한 화면에 보입니다.
- 사전에 든 그림·소리·꾸밈·링크가 그대로 나옵니다. 오래된 발음 파일(`spx`)도 틉니다.
- 낱말의 앞부분뿐 아니라 가운데로도 찾고, 띄어쓰기·대소문자·악센트가 달라도 찾습니다.
- 큰 사전도 빠릅니다. 낱말 163만 개짜리 사전을 처음에만 몇 초 준비하고, 그다음부터는 바로 엽니다.
- 긴 글은 목차에서 골라 바로 갑니다.
- 자주 보는 낱말은 즐겨찾기에 넣고, 본 낱말은 기록에서 다시 엽니다.
- 복사하면 글자만 담깁니다. 한글이나 워드에 붙여도 사전의 글꼴·색·표가 따라오지 않습니다.
- 어두운 화면이 있고, 높은 해상도에서도 글자가 선명합니다.
- 설치가 없습니다. 폴더째 USB 에 옮겨도 됩니다.
- 사전에 든 스크립트가 인터넷에 접속하지 못하게 막습니다. 사전에 든 인터넷 주소는 물어본 뒤에만 브라우저로 엽니다.

쓰다가 마음에 드시면 [깃허브 저장소](https://github.com/chokr0078/windic)에서 스타(Star)를 눌러 주세요.

## 받기

[가장 새 버전 받기](https://github.com/chokr0078/windic/releases/latest) · [화면 사진과 자세한 설명](https://tools.chokyoungrae.com/tools/windic/)

**English** — WinDic opens MDict dictionaries (mdx, mdd) and searches many of them at once. [Download](https://github.com/chokr0078/windic/releases/latest) · [Details in English](https://tools.chokyoungrae.com/en/tools/windic/)

## 쓰는 법

`WinDic.exe` 를 실행하고 사전 파일이나 폴더를 창에 끌어다 놓으세요. 그림·소리가 든 `mdd` 파일은 `mdx` 와 같은 폴더에 같은 이름으로 있으면 함께 열립니다(`이름.mdd`·`이름.1.mdd`). 사전은 들어 있지 않습니다.

| 글쇠 | 하는 일 |
|---|---|
| Enter · ↑ ↓ | 찾기 · 목록에서 고르기 |
| Alt+← · Alt+→ | 뒤로 · 앞으로(마우스 옆 단추도 됨) |
| Ctrl+D | 보고 있는 낱말을 즐겨찾기에 넣기 · 빼기 |
| Ctrl+C | 고른 글을 글자만 복사 |
| Ctrl+F | 보고 있는 글에서 찾기 |
| Ctrl+L · Esc | 찾기 칸으로 |
| Ctrl++ · Ctrl+− · Ctrl+0 | 크게 · 작게 · 처음 크기(Ctrl 을 누르고 바퀴를 돌려도 됨) |

위의 별을 누르면 보고 있는 낱말이 즐겨찾기에 들어갑니다. 왼쪽 목록 위에서 「찾기」·「즐겨찾기」·「기록」을 골라 봅니다. 기록에는 최근 500개가 남고, 하나씩 또는 한꺼번에 지울 수 있습니다. 목차 단추는 글에 제목이 둘 이상 있을 때만 나옵니다.

오른쪽 위 톱니바퀴에서 켜 둔 채로 사전을 넣고 빼고, 차례를 바꾸고, 끌 수 있습니다. 빼도 사전 파일은 지우지 않습니다. 같은 이름의 새 파일로 덮어쓸 때는 먼저 목록에서 ✕로 빼세요. `WinDic.exe 낱말` 로 실행하면 그 낱말을 바로 찾습니다.

설정·즐겨찾기(`favorites.json`)·기록(`history.json`)·색인은 실행 파일 옆 `data` 폴더에 있습니다. 그곳에 쓸 수 없으면 `%LOCALAPPDATA%\WinDic` 에 둡니다.

## 정보와 새 버전

설정(톱니바퀴)의 「정보」에 버전과 라이선스가 있습니다. 하루에 한 번 깃허브에 접속해 새 버전이 있는지 봅니다. 보내는 정보는 프로그램 이름뿐이고, 「정보」에서 끌 수 있습니다. 새 버전은 알리기만 하며, 「받아서 바꾸기」를 누를 때만 받습니다. 새 버전이 있으면 톱니바퀴에 점이 찍힙니다.

## 알아 둘 것

- 윈도 10·11 용입니다. (실제로 써 본 것은 윈도 11 뿐입니다.) 윈도에 들어 있는 WebView2 를 씁니다.
- MDict 1.x·2.x 형식을 읽습니다. 3.x 형식과, 등록 번호가 있어야 열리는 사전은 아직 읽지 못합니다.
- 인터넷에서 그림이나 소리를 받아 오는 사전은 그 부분이 나오지 않습니다.
- 표를 복사하면 셀 사이가 탭으로 나뉩니다. 비어 있는 셀은 빠집니다.
- MDict 와는 관계없는 프로그램입니다.

## 백신이 경고할 때

0.1.0 판의 파일을 여러 백신으로 검사하는 [VirusTotal](https://www.virustotal.com)에 올린 결과입니다(2026년 12월 29일 확인).

`WinDic.exe`는 백신 70곳 가운데 **69곳이 정상으로 판단했고, Trapmine 한 곳만 경고했습니다.**

**이런 경고는 잘못된 것(오탐)입니다.** 바이러스나 정보를 빼내는 기능은 없습니다.

- **Trapmine**의 경고 이름은 `Malicious.high.ml.score`입니다. `ml`은 기계 학습(machine learning)을 뜻합니다. 파일의 특징만 보고 짐작한 결과라는 표시입니다.
- 개인이 만든 새 프로그램이라 받은 사람이 적고, 만든 곳을 증명하는 유료 전자 서명이 없습니다. 짐작으로 검사하는 백신은 이런 파일을 의심하곤 합니다.
- 소스 코드를 모두 공개하니 무엇을 하는 프로그램인지 누구나 확인할 수 있습니다.
- 이 저장소의 [Releases](https://github.com/chokr0078/windic/releases) 와 [연장통(= 툴박스)](https://tools.chokyoungrae.com/)에서 받은 파일에만 해당하는 말입니다. 다른 곳에서 받았다면 지우고 다시 받으세요. 백신은 끄지 마세요.

**Antivirus warnings** — Results for version 0.1.0 on [VirusTotal](https://www.virustotal.com), checked on December 29, 2026. `WinDic.exe`: **69 of 70 engines found nothing. Only Trapmine gave a warning.** **Such a warning is a false alarm.** The program contains no virus and nothing that steals your information. **Trapmine** reported `Malicious.high.ml.score`. The `ml` stands for machine learning. It means the result is a guess based on what the file looks like. It is a new program by one person, so few people have downloaded it, and it has no paid digital signature to prove who made it. Engines that rely on guesses often suspect such files. All of the source code is public, so anyone can check what the program does. This applies only to files from this repository's Releases page or the Toolbox (= Yeonjangtong) site. Please keep your antivirus on.

## 직접 만들기

Rust 1.93 이상(MSVC)이 있으면 됩니다.

```
python -X utf8 tools/build.py
python -X utf8 tools/make_dist.py
```

## 라이선스

MIT. 함께 들어 있는 공개 부품의 라이선스는 `THIRD-PARTY.txt` 에 있습니다.

---

**WinDic** is a small, portable MDict (`.mdx`/`.mdd`) dictionary reader for Windows 10 and 11. Drop your dictionaries on the window and search them all at once. Images, sounds (including Speex `.spx`), styles and links work. It has a table of contents for long entries, favorites, history and plain-text copy. It has a dark theme, stays sharp on high-DPI screens, opens dictionaries with over a million entries quickly, keeps dictionary scripts off the network, and asks before opening a web link in your browser. MDict 1.x and 2.x files are supported; 3.x files and dictionaries that need a registration code are not. No dictionaries are included. MIT licensed. Not affiliated with MDict.

If you like it, please give [the GitHub repository](https://github.com/chokr0078/windic) a star.
