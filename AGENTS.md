# Doleun_Zip

- 목적: ZIP/7z 열기·풀기·압축, 탐색기 우클릭, 이미지 뷰어.
- 실행: `cargo run -- "C:\path\to\file.zip"`
- 확인: `cargo test`
- 공개 저장소다. `.env`에 비밀값 금지. (업데이터가 public raw/releases를 읽음)
- OS 통합: HKCU 테스트 키는 prefix를 붙이고 끝나면 복구한다. 설치/제거 테스트는 사전 허용.
- 릴리스: `scripts/release.ps1`, 내가 "릴리스"라고 할 때만.
- 정리: `cargo clean` (크기 확인 후 허락).
- 이 프로젝트에서만: RAR·100개 초과·자동 업데이트·암호 걸린 ZIP 내부 편집(이름변경·삭제)·ARM64 네이티브 빌드 안 함.
