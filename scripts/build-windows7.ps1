param(
  [string]$Target = "x86_64-win7-windows-msvc",
  [switch]$StaticCrt
)

$ErrorActionPreference = "Stop"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  Write-Error "cargo was not found. Install Rust from https://rustup.rs first."
}

if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) {
  Write-Error "rustup was not found. Install Rust from https://rustup.rs first."
}

if ($StaticCrt) {
  $env:RUSTFLAGS = "$env:RUSTFLAGS -C target-feature=+crt-static".Trim()
}

Write-Host "Installing nightly with rust-src for $Target..."
rustup toolchain install nightly --component rust-src --profile minimal

Write-Host "Building EdenExplorer for Windows 7 ($Target)..."
cargo +nightly build --release --target $Target -Z build-std=std,panic_abort --bins

$outDir = Join-Path "target" (Join-Path $Target "release")
$packageDir = "release-windows7"

if (-not (Test-Path (Join-Path $outDir "EdenExplorer.exe"))) {
  Write-Error "No Windows 7 EdenExplorer binary found at $outDir/EdenExplorer.exe"
}

New-Item -ItemType Directory -Force -Path $packageDir | Out-Null
Copy-Item (Join-Path $outDir "EdenExplorer.exe") (Join-Path $packageDir "EdenExplorer.exe") -Force

$pluginHost = Join-Path $outDir "eden-plugin-host.exe"
if (Test-Path $pluginHost) {
  Copy-Item $pluginHost (Join-Path $packageDir "eden-plugin-host.exe") -Force
}

if (Test-Path "LICENSE") {
  Copy-Item "LICENSE" (Join-Path $packageDir "LICENSE") -Force
}

Write-Host "Windows 7 build ready in $packageDir"
