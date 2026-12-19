# 설치 파일

Inno Setup 7.1.1 기준 스크립트다. 관리자 권한 없이 **현재 사용자**에 설치한다.

## 준비

1. 릴리스 빌드

```powershell
cargo build --release
```

2. Inno Setup 7.1.1 설치 (없으면)
   - `winget install JRSoftware.InnoSetup.7`
   - 또는 <https://jrsoftware.org/isinfo.php>에서 내려받는다.

## 빌드

`winget` 설치는 PATH에 추가하지 않으므로 설치 경로를 직접 실행한다. (Inno Setup 7이 PATH에 있으면 `iscc installer\Doleun_Zip.iss`도 된다)

```powershell
& "$env:LOCALAPPDATA\Programs\Inno Setup 7\ISCC.exe" installer\Doleun_Zip.iss
```

- 결과물: `dist\Doleun_Zip-<VERSION>-setup.exe`
- 설치 위치: `%LOCALAPPDATA%\Programs\Doleun_Zip`
- 설정: `%APPDATA%\Doleun_Zip\settings.json` (제거 시 `%APPDATA%\Doleun_Zip`도 삭제)
- 제거 시 `--unregister`로 HKCU 우클릭 메뉴와 `.zip` 연결을 지운다.

## 확인

- 설치 후 시작 메뉴와 바탕 화면 바로가기(선택) 확인
- 설치 완료 화면에서 `파일 확장자 연결 설정` 체크를 확인하고 `마침`을 누르면 `Doleun_Zip 파일 확장자 연결` 창(`--associate`)이 열린다. 체크한 확장자를 연결 프로그램으로 등록하고 설정을 저장한다.
- 앱 안의 자동 업데이트처럼 무음 설치(`/SILENT`)일 때는 연결 창 대신 설치 후 새 버전 앱을 다시 실행한다. 이때 기본 앱이 Doleun_Zip이 아니면 메인 창 상단 배너로 안내한다.
- `.zip` 기본 앱은 Windows 10/11의 `UserChoiceLatest` 보호 때문에 설치·앱이 강제로 바꾸지 않는다. 앱 설정의 `기본 앱 설정 열기` 또는 메인 창 상단 배너로 Windows `이 .zip 파일을 열 앱 선택` 창을 열어 사용자가 직접 고른다.
- 우클릭 메뉴는 기본으로 켜지고 앱 설정에서 끄고 켤 수 있다.
- 제거 후 `HKCU\Software\Classes\Doleun_Zip.zip`,
  `HKCU\Software\Classes\Applications\doleun_zip.exe`,
  `.zip\OpenWithProgids\Doleun_Zip.zip`,
  `HKCU\Software\Classes\SystemFileAssociations\.zip\shell\Doleun_Zip.Extract`가 없어야 한다.

## 업데이트 릴리스

앱은 `https://raw.githubusercontent.com/DoleunDev/Doleun_Zip/main/latest.json`을 확인한다.
새 버전을 낼 때는:

1. `CHANGELOG.md` `[Unreleased]`에 변경을 적고 `VERSION`만 고친다. (`Cargo.toml`·`installer\Doleun_Zip.iss`은 수동으로 고치지 않는다)
2. `scripts\release.ps1`을 실행한다.
   - `Cargo.toml`·`installer\Doleun_Zip.iss` 버전을 `VERSION` 값으로 맞추고, 릴리스 빌드, 설치 파일, SHA-256, `latest.json`을 만든다.
3. `VERSION`·`CHANGELOG.md`·`Cargo.toml`·`installer\Doleun_Zip.iss`·`latest.json`을 커밋·push 한다.
4. annotated tag를 만들어 push 한다.
5. GitHub Release를 만든다.

```powershell
$version = (Get-Content VERSION -Raw -Encoding UTF8).Trim()
git tag -a "v$version" -m "Doleun_Zip $version"
git push origin "v$version"
gh release create "v$version" "dist\Doleun_Zip-$version-setup.exe" "dist\latest.json" `
  --title "Doleun_Zip $version"
```

- 공개 저장소여야 앱이 토큰 없이 확인할 수 있다.
- 앱은 SHA-256이 맞지 않으면 설치하지 않는다.
- 백그라운드 자동 설치는 하지 않는다. 사용자가 `지금 업데이트`를 눌러야 한다.
- 업데이트 설치가 끝나면 새 버전이 자동으로 다시 실행된다.
