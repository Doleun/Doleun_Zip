# Doleun_Zip

## 지금
- 없음.

## 다음
- 없음. 파일 형식 추가는 내가 요청할 때 하나씩.

## 확인 대기
- 없음.

## 정한 것 / 미정
- 1.0.0 완료: 다중 선택, 선택 풀기/삭제, 우클릭 메뉴, 단축키 표시.
- 1.0.1: 옛 이름 마이그레이션 코드 제거.
- 1.0.1 릴리스 완료: `Doleun_Zip-1.0.1-setup.exe` (ac2b35e3). 2026-12-14 설치/업데이트 확인 완료.
- 이름·폴더·저장소 Doleun_Zip, 공개 저장소.
- 이후 파일 형식 추가는 요청 시 하나씩.
- RAR·100개 초과·자동 업데이트 안 함.
- 2026-12-14 옛 저장소 정리: 로컬 옛 클론(Development\Project)·temp `doleunzip*`·`DoleunZip.backup-verify`, GitHub 옛 저장소 2개(DoleunZip·하이픈 변형) 삭제. Groupware 등 다른 프로젝트는 유지.
- 2026-12-14 `scripts/release.ps1`: 새 설치파일 확인 후 `dist`의 다른 버전 설치파일 삭제(구버전은 GitHub Releases에 보관). 이유: 산출물 누적 방지.
- 2026-12-15 DESIGN 정리: 이미지 뷰어 자연 정렬 확정, 창 크기·위치 저장(구현됨) 문서 반영, 암호 걸린 ZIP 내부 편집·ARM64 네이티브는 안 함(AGENTS), DESIGN 열린 질문 섹션 삭제.
- 2026-12-15 문서 감사 반영: 제거 시 설정 삭제로 installer README 통일, DESIGN 의존성 표 제거(`Cargo.toml` 기준)와 RAR·About·구조·우클릭 메뉴 보완, `latest.json` notes 한국어.
- 미정: 없음

## 막힌 것 / 발견
- [발견] 암호 걸린 ZIP에서 이름변경·삭제 시 라이브러리 영문 오류(`PASSWORD_REQUIRED`)가 그대로 노출됨 — 한국어 안내는 별도 작업.
