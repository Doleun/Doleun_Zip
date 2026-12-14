# DoleunZip

ZIP/7z를 열고 풀며, 탐색기 우클릭으로 바로 푸는 개인용 경량 압축 프로그램.
앱 이름은 **DoleunZip**, 폴더/저장소는 **Doleun_Zip**이다.

## 실행

```powershell
cargo run -- "C:\path\to\file.zip"
cargo run -- --compress "C:\path\to\file"
cargo test
```

## 설치 파일

```powershell
cargo build --release
iscc installer\DoleunZip.iss
# 결과: dist\
```

## 업데이트

- 확인: `https://raw.githubusercontent.com/Doleun/Doleun_Zip/main/latest.json`
- 릴리스: `scripts\release.ps1` → `latest.json` 커밋·push → `gh release create`

## 메모

- 정책은 `AGENTS.md`, 진행은 `TODO.md`.
- 디자인 기준은 `../../Doleun_Rules/DESIGN.md`.
- 공개 저장소다. `.env`에 비밀값을 넣지 않는다.
