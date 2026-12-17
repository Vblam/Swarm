# Optional helper: prepares the VoltBrowser extensions folder for unpacked
# 7TV and uBlock Origin Lite extensions so WebView2 can load them natively.
# Note: Volt Browser already includes a built-in zero-overhead 7TV emote
# injector and native Rust adblock engine out of the box.

$ErrorActionPreference = "Stop"
$ExtDir = Join-Path $env:APPDATA "VoltBrowser\extensions"
New-Item -ItemType Directory -Force -Path $ExtDir | Out-Null

Write-Host "Volt Browser extensions folder: $ExtDir" -ForegroundColor Cyan
Write-Host ""
Write-Host "To use the full unpacked Chrome extensions alongside the built-in engines:" -ForegroundColor Yellow
Write-Host "  1. Download uBlock Origin Lite (MV3 Chromium build) from:"
Write-Host "     https://github.com/uBlockOrigin/uBOL-home/releases"
Write-Host "     Extract it to: $ExtDir\ublock-origin-lite"
Write-Host ""
Write-Host "  2. Download 7TV Web Extension (Chromium build) from:"
Write-Host "     https://github.com/SevenTV/Extension/releases"
Write-Host "     Extract it to: $ExtDir\seventv"
Write-Host ""
Write-Host "Restart Volt Browser after extracting so WebView2 picks them up automatically." -ForegroundColor Green
Start-Process explorer.exe $ExtDir
