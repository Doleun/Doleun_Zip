# Doleun_Zip

- 목적: ZIP/7z 열기·풀기·압축, 탐색기 우클릭, 이미지 뷰어.
- 실행: `cargo run -- "C:\path\to\file.zip"`
- 확인: `cargo test`
- 공개 저장소다. `.env`·비밀값을 Git에 올리지 않는다. (업데이터가 public raw/releases를 읽음)
- QA: 사용자 확인 항목은 `QA_CHECKLIST.md`에 누적한다. (`[x]`는 사용자 실제 화면 확인만)
- 보고: HQ AGENTS의 쉬운 보고 형식을 따른다. (첫 줄 판정, 화면 변화·직접 확인만 쉬운 말로, 내부 정리는 한 줄)
- OS 통합: HKCU 테스트 키는 prefix를 붙이고 끝나면 복구한다. 설치/제거 테스트는 사전 허용.
- 릴리스: `scripts/release.ps1`, 내가 "릴리스"라고 할 때만.
- 버전: HQ `AGENTS.md` 공통 규칙을 따른다. (`VERSION` 원본, "릴리스해" 때 계산·반영)
- 정리: `cargo clean` (크기 확인 후 허락).
