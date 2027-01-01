# Builds swarm-browser.exe (with embedded Windows icon) and compiles dist\Swarm-Setup-0.1.0.exe
$ErrorActionPreference = "Stop"

$Root = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $Root

Write-Host "==> Building Swarm (release) with embedded icon..." -ForegroundColor Cyan
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit code $LASTEXITCODE). Aborting installer build." }

$ExePath = Join-Path $Root "target\release\swarm-browser.exe"
if (-not (Test-Path $ExePath)) {
    Write-Error "Build failed: $ExePath not found."
}

# Locate Inno Setup compiler (ISCC.exe)
$IsccCandidates = @(
    "ISCC.exe",
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles}\Inno Setup 6\ISCC.exe",
    "${env:LOCALAPPDATA}\Programs\Inno Setup 6\ISCC.exe"
)

$Iscc = $null
foreach ($c in $IsccCandidates) {
    $cmd = Get-Command $c -ErrorAction SilentlyContinue
    if ($cmd) { $Iscc = $cmd.Source; break }
    if (Test-Path $c) { $Iscc = $c; break }
}

if (-not $Iscc) {
    Write-Host ""
    Write-Host "Inno Setup 6 is not installed yet." -ForegroundColor Yellow
    Write-Host "Install it with one command:" -ForegroundColor Yellow
    Write-Host "  winget install -e --id JRSoftware.InnoSetup" -ForegroundColor Green
    Write-Host ""
    Write-Host "Then re-run: .\scripts\build_installer.ps1" -ForegroundColor Cyan
    exit 1
}

Write-Host "==> Compiling Swarm installer with Inno Setup..." -ForegroundColor Cyan
& $Iscc (Join-Path $Root "installer\swarm.iss")

$Installer = Join-Path $Root "dist\Swarm-Setup-0.1.0.exe"
if (Test-Path $Installer) {
    $mb = [math]::Round((Get-Item $Installer).Length / 1MB, 2)
    Write-Host "==> Installer ready: $Installer ($mb MB)" -ForegroundColor Green
    Start-Process explorer.exe (Join-Path $Root "dist")
} else {
    Write-Warning "Installer output not found at $Installer"
}
