# Build & package Research Studio for Windows 10/11 (unsigned ZIP)
# Run on a Windows 10/11 machine with Rust, Node.js, and WebView2/MSVC Build Tools installed.
$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $RootDir

$Version = (Get-Content "package.json" | ConvertFrom-Json).version
$DistDir = Join-Path $RootDir "release-dist"
$StageDir = Join-Path $DistDir "ResearchStudio-Windows-x64-v$Version"
$ZipPath = "$StageDir.zip"

Write-Host "==> Building Research Studio v$Version for Windows x64..."
npm install
npm run build
npm run tauri build

$BundleDir = Join-Path $RootDir "src-tauri\target\release\bundle"
$ExePath = Join-Path $RootDir "src-tauri\target\release\research-studio.exe"

if (-not (Test-Path $ExePath)) {
  throw "Expected executable not found at $ExePath"
}

Write-Host "==> Staging release package..."
if (Test-Path $StageDir) { Remove-Item -Recurse -Force $StageDir }
if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
New-Item -ItemType Directory -Path $StageDir | Out-Null

Copy-Item $ExePath (Join-Path $StageDir "Research Studio.exe")

# Include installer bundles if present
Get-ChildItem -Path $BundleDir -Recurse -Include "*.msi","*-setup.exe" -ErrorAction SilentlyContinue | ForEach-Object {
  Copy-Item $_.FullName $StageDir
}

Copy-Item (Join-Path $RootDir "INSTALL_IT.md") $StageDir
Copy-Item (Join-Path $RootDir "INSTALL_EN.md") $StageDir
Copy-Item (Join-Path $RootDir "README.md") $StageDir

Write-Host "==> Creating ZIP archive..."
Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -Force

$Hash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLower()
"$Hash  $(Split-Path -Leaf $ZipPath)" | Set-Content -Path "$ZipPath.sha256" -Encoding ASCII

Write-Host "==> Done:"
Write-Host "    ZIP: $ZipPath"
Write-Host "    SHA: $ZipPath.sha256"
