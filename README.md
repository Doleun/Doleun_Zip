# Doleun_Zip

ZIP/7z를 열고 풀며, 탐색기 우클릭으로 바로 푸는 개인용 경량 압축 프로그램.
앱 이름·폴더·저장소 모두 **Doleun_Zip**이다.

## 준비 (새 PC)

- Git, Rust(`cargo`), Node(`node`) 설치
- 설치 파일 빌드: `winget install --id JRSoftware.InnoSetup.7 -e`
- GitHub 릴리스: `winget install --id GitHub.cli -e` 후 `gh auth login`

## 실행

```powershell
cargo run -- "C:\path\to\file.zip"
cargo run -- --compress "C:\path\to\file"
cargo test
```

## 확인

- 문서 검사: `node ../../Doleun_Rules/scripts/check-docs.mjs .`

## 설치 파일

```powershell
cargo build --release
& "$env:LOCALAPPDATA\Programs\Inno Setup 7\ISCC.exe" installer\Doleun_Zip.iss
# 결과: dist\
```

## 업데이트

- 확인: `https://raw.githubusercontent.com/DoleunDev/Doleun_Zip/main/latest.json`
- 릴리스:
  1. `CHANGELOG.md` `[Unreleased]`에 변경을 적고 `VERSION`만 고친다. (`Cargo.toml`·`installer\Doleun_Zip.iss`은 수동으로 고치지 않는다)
  2. "릴리스해"라고 요청하면 `scripts\release.ps1`이 `Cargo.toml`·`installer\Doleun_Zip.iss`·`latest.json`을 `VERSION` 값으로 채운다.
  3. `VERSION`·`CHANGELOG.md`·`Cargo.toml`·`installer\Doleun_Zip.iss`·`latest.json`을 커밋·push하고 annotated tag `v<버전>`을 만들어 push한다.
  4. `gh release create`로 설치 파일과 `latest.json`을 GitHub Release에 올린다.

## 메모

- 정책은 `AGENTS.md`, 진행은 `TODO.md`, 결정은 `DECISIONS.md`.
- 화면 확인 항목은 `QA_CHECKLIST.md`, 디자인 기준은 `../../Doleun_Rules/DESIGN.md`.
- 공개 저장소다. `.env`·비밀값을 Git에 올리지 않는다. (키 이름 예시만 `.env.example`에 둔다)
