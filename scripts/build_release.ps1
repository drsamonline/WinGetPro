param(
  [string]$OutDir = 'dist',
  [string]$Target = ''
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$cliDir = Join-Path $repoRoot 'cli'
$guiDir = Join-Path $repoRoot 'gui'

Write-Host '[1/3] Running Rust tests & clippy...' -ForegroundColor Cyan
Push-Location $cliDir
try {
  cargo test
  cargo clippy --all-targets -- -D warnings
  if ($Target) {
    cargo build --release --target $Target --bin wgpro --bin WinGetPro_GUI
    $binDir = Join-Path $cliDir "target\$Target\release"
  } else {
    cargo build --release --bin wgpro --bin WinGetPro_GUI
    $binDir = Join-Path $cliDir 'target\release'
  }
} finally {
  Pop-Location
}

Write-Host '[2/3] Staging portable WinGetPro_Suite output...' -ForegroundColor Cyan
$stageRoot = Join-Path (Join-Path $repoRoot $OutDir) 'WinGetPro_Suite'
$stageCli  = Join-Path $stageRoot 'CLI'
$stageGui  = Join-Path $stageRoot 'GUI'
New-Item -ItemType Directory -Path $stageCli, $stageGui, "$stageGui\templates", "$stageGui\static" -Force | Out-Null

Copy-Item "$binDir\wgpro.exe" "$stageCli\wgpro.exe" -Force
Copy-Item "$binDir\WinGetPro_GUI.exe" "$stageGui\WinGetPro_GUI.exe" -Force
Copy-Item "$cliDir\README.md" "$stageCli\README.md" -Force
Copy-Item "$guiDir\app.py", "$guiDir\winget_service.py", "$guiDir\launch_gui.py", "$guiDir\Launch_WinGetPro_GUI.bat", "$guiDir\requirements.txt", "$guiDir\README.md" "$stageGui\" -Force
Copy-Item "$guiDir\templates\*" "$stageGui\templates\" -Force
Copy-Item "$guiDir\static\*" "$stageGui\static\" -Force
Copy-Item "$repoRoot\README.md", "$repoRoot\LICENSE" "$stageRoot\" -Force

Write-Host "[3/3] Release staged cleanly in $stageRoot" -ForegroundColor Green
Get-Item "$stageCli\wgpro.exe", "$stageGui\WinGetPro_GUI.exe" | Select-Object FullName, Length | Format-Table -AutoSize
