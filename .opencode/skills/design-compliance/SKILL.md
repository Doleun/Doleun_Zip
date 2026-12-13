---
name: Design Compliance
description: UI·화면·폰트·간격·색·컴포넌트를 만들거나 고칠 때 허브 디자인 규칙을 먼저 확인하고 벗어나지 않게 한다. 디자인 작업이면 사용한다.
---

# 디자인 규칙 준수

## 0. 이게 디자인 문제인가
UI·화면·폰트·간격·색·컴포넌트·아이콘·레이아웃이면 이 스킬을 쓴다.
아니면 쓰지 않는다.

## 1. 읽는다
- `design/IDENTITY.md` — 고정 토큰
- `design/PATTERNS.md` — 타입 역할·메뉴·분할·상태바
- `design/LAYOUTS.md` — 셸·하위 패턴
- `design/DESKTOP.md` — 데스크톱 창 크롬·타이틀바·사이드바 (데스크톱만)
- `docs/specs/design-system.md` — 이 프로젝트의 선택

## 2. 분류
| 공통 (허브) | 프로젝트 |
|---|---|
| 색·서체·타입·간격·모서리·컨트롤 높이 | 셸 선택 |
| 메뉴·분할·상태바 값 | 화면 구성·기능 배치 |
| 아이콘·About | 창 크롬·햄버거·분할 사용 여부 |

- 공통 값을 바꾸려면 `DECISIONS.md`에 이유를 남긴다.

## 3. 확인
- 색: 토큰/테마 상수만. 헥스 직접 입력 금지.
- 폰트: menu 13 / body 15 / caption 12 / h3 18 / h2 22 / h1 28만.
  - 임의 size float 금지.
  - 새 컨트롤이 기본 TextStyle(Button 15 등)로 커지지 않는지 확인.
  - DPI는 폰트 크기가 아니라 `pixels_per_point`/zoom으로.
- 선택 항목: `--color-selection`/`--color-selection-text`.
- muted 60%, faint 40%.
- 데스크톱: `DESKTOP.md`. **Integrated 기본.** 햄버거는 앱 아이콘 자리·3줄 직접, 경로 중앙, 툴바 없음.
- Native면 캡션 색 = `bg`. 못 맞추면 Integrated.
- 타이틀·툴바·본문 배경이 같은가.
- 간격: 4px 배수.
- 컨트롤: 40/44. 메뉴 32~36. 분할 최소 320.
- 상태: default / hover / active / focus / disabled / loading.

## 4. 수정
- 픽셀·정렬 수정이면 `ui-layout-fix` 스킬로 넘긴다.
- 측정 → 한 변수 → 2~3회 확인 → 사용자 1회 육안.

## 5. 규칙에 없으면
- 프로젝트에서 새 공통 규칙을 만들지 않는다.
- `ISSUES.md` "허브에 제안"에 적는다.
- 프로젝트 고유 선택은 `docs/specs/design-system.md`에 기록한다.

## 보고
적용한 공통 규칙 / 프로젝트 선택 / 벗어난 값(있다면 이유).
