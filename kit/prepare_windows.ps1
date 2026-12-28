# 마크다움 키트 사전 준비 (Windows): Node.js, Rust, C++ 빌드 도구를 winget으로 확인·설치한다.
$ErrorActionPreference = 'Continue'
$ok = $true
Write-Host '== 마크다움 키트 사전 준비 (Windows)'
if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
  Write-Host '- winget이 없습니다. Microsoft Store에서 "앱 설치 관리자"를 업데이트한 뒤 다시 실행하세요.'
  Write-Host 'CHECK_FAIL P0'; exit 1
}
function Refresh-Path { $env:Path = [Environment]::GetEnvironmentVariable('Path','Machine') + ';' + [Environment]::GetEnvironmentVariable('Path','User') }
$arm = $env:PROCESSOR_ARCHITECTURE -eq 'ARM64'

$nodeMajor = 0
try { $nodeMajor = [int]((node -v) -replace '^v(\d+).*','$1') } catch {}
if ($nodeMajor -lt 22) {
  Write-Host '- Node.js LTS를 설치합니다.'
  winget install --id OpenJS.NodeJS.LTS -e --accept-source-agreements --accept-package-agreements
  Refresh-Path
}
Write-Host ('- Node.js: ' + (node -v))

$vs = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
if (-not $vs) {
  Write-Host '- C++ 빌드 도구를 설치합니다. 10~20분 걸립니다. 관리자 권한 창이 뜨면 "예"를 누르세요.'
  $add = '--add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.Windows11SDK.22621 --includeRecommended'
  if ($arm) { $add += ' --add Microsoft.VisualStudio.Component.VC.Tools.ARM64' }
  winget install --id Microsoft.VisualStudio.2022.BuildTools -e --accept-source-agreements --accept-package-agreements --override "--wait --passive $add"
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  Write-Host '- Rust를 설치합니다.'
  winget install --id Rustlang.Rustup -e --accept-source-agreements --accept-package-agreements
  Refresh-Path
  $env:Path += ";$env:USERPROFILE\.cargo\bin"
}
rustup default stable 2>$null | Out-Null
rustup update stable 2>$null | Out-Null
Write-Host ('- Rust: ' + (rustc --version))

if ((Get-Command npm -ErrorAction SilentlyContinue) -and (Get-Command cargo -ErrorAction SilentlyContinue)) {
  Write-Host '사전 준비가 끝났습니다. Codex 앱을 껐다가 다시 켜세요.'
  Write-Host 'CHECK_OK P0'
} else {
  Write-Host '설치하지 못한 도구가 있습니다. 위 메시지를 확인하세요.'
  Write-Host 'CHECK_FAIL P0'
}
