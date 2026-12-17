# Builds Volt Browser for Windows with release LTO optimizations
$ErrorActionPreference = "Stop"

Write-Host "==> Checking Rust toolchain..." -ForegroundColor Cyan
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Cargo not found. Install Rust from https://rustup.rs/ first."
}

Write-Host "==> Building volt-browser (release)..." -ForegroundColor Cyan
cargo build --release

$exe = Join-Path $PSScriptRoot "..\target\release\volt-browser.exe"
if (Test-Path $exe) {
    $sizeMb = [math]::Round((Get-Item $exe).Length / 1MB, 2)
    Write-Host "==> Build complete: $exe ($sizeMb MB)" -ForegroundColor Green
} else {
    Write-Warning "Binary not found at expected path: $exe"
}
