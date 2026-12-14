param(
    [string]$Notes = "업데이트 확인·알림·원클릭 설치"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$version = (Get-Content "VERSION" -Raw -Encoding UTF8).Trim()
Write-Host "Doleun_Zip $version 릴리스 준비"

cargo build --release
$iscc = Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 7\ISCC.exe"
if (-not (Test-Path $iscc)) {
    $iscc = "C:\Program Files\Inno Setup 7\ISCC.exe"
}
if (-not (Test-Path $iscc)) {
    throw "ISCC.exe를 찾지 못했습니다. Inno Setup 7을 설치해 주세요."
}
& $iscc "installer\Doleun_Zip.iss"
if ($LASTEXITCODE -ne 0) {
    throw "설치 파일 빌드에 실패했습니다."
}

$setup = "dist\Doleun_Zip-$version-setup.exe"
if (-not (Test-Path $setup)) {
    throw "설치 파일이 없습니다: $setup"
}
$newSetupName = Split-Path -Leaf $setup
Get-ChildItem "dist\Doleun_Zip-*-setup.exe" -ErrorAction SilentlyContinue |
    Where-Object { $_.Name -ne $newSetupName } |
    Remove-Item -Force
$hash = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
$url = "https://github.com/Doleun/Doleun_Zip/releases/download/v$version/Doleun_Zip-$version-setup.exe?v=$($hash.Substring(0, 8))"

$manifest = [ordered]@{
    version = $version
    url = $url
    sha256 = $hash
    notes = $Notes
}
$json = $manifest | ConvertTo-Json -Depth 3
[IO.File]::WriteAllText((Join-Path $root "latest.json"), $json, [Text.UTF8Encoding]::new($false))
Copy-Item "latest.json" "dist\latest.json" -Force

Write-Host ""
Write-Host "latest.json 갱신 완료"
Write-Host "  version: $version"
Write-Host "  sha256 : $hash"
Write-Host ""
Write-Host "다음 순서:"
Write-Host "  1. latest.json을 커밋·push"
Write-Host ('  2. gh release create v{0} "{1}" "dist\latest.json" --title "Doleun_Zip {0}"' -f $version, $setup)
