<div align="center">

<img src="assets/banner.svg" alt="Swarm Browser Banner" width="100%" />

<br />

<p>
  <a href="https://github.com/Vblam/Swarm/releases/latest">
    <img src="https://img.shields.io/github/v/release/Vblam/Swarm?style=for-the-badge&color=9146ff&label=RELEASE" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/PLATFORM-Windows%2010%2F11-0078d4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/RUST-2021-f97316?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/CEF-158.1%20ALLOY-53fc18?style=for-the-badge&labelColor=0f172a" alt="CEF 158.1" />
  <a href="https://github.com/Vblam/Swarm/actions">
    <img src="https://img.shields.io/github/actions/workflow/status/Vblam/Swarm/release.yml?style=for-the-badge&label=BUILD" alt="Build Status" />
  </a>
</p>

<p>
  <strong>A fast, GPU-first, low-RAM Windows browser</strong> built for streamers, viewers, and power users — powered by <strong>Rust</strong>, <strong>CEF 158.1</strong> (Alloy runtime), and Brave's native Rust <code>adblock</code> engine.
</p>

</div>

## ✨ Features

| Feature | What It Does |
| :--- | :--- |
| ⚡ **GPU-First Rendering** | Direct3D 11 (`d3d11`, with `d3d11on12` and `vulkan` in Settings), DirectComposition video overlays, zero-copy GPU rasterization, hardware video decode, OOP & Canvas OOP rasterization, native Windows occlusion, smooth scrolling, and HTTP/3 QUIC. |
| 🛡️ **Native Rust Adblock & Privacy** | Built-in Brave `adblock` engine, upgraded Twitch VAFT adblock (parallel backup probing, codec-matched fallback, stall recovery), YouTube ad skipper + SponsorBlock, Cookie Banner Dismisser, tracking-parameter stripping, and per-site Force Dark Mode. |
| 📺 **Built-in Multistream & 7TV** | Native Twitch Multistream (`swarm://multi`), zero-extension 7TV emote injector (`2x.webp`) for Twitch & Kick, Twitch Channel Points auto-claim, and Picture-in-Picture (`Alt+P`). |
| 💤 **Low-RAM Engine & Ultra-Low RAM Mode** | `--process-per-site` consolidation, capped renderer processes (`3` default), tuned V8 young-gen (`8 MB`) & old-space (`512 MB`), `BackForwardCache` & `SpareRenderer` disabled, real **0 MB Tab Sleep**, lazy session restore, click-to-trim **`RAM` pill**, **`Game Mode`**, and opt-in **Ultra-Low RAM Mode** (`--disable-site-isolation-trials`). |
| 🔗 **Default Browser & App Handoff** | Full Windows Default Browser registration, instant single-instance link forwarding, custom app protocol handoff (`discord://`, `spotify:`, `steam://`, `vscode://`, OAuth callbacks), and automatic redirect into running desktop apps (Discord, Spotify, Steam, Telegram). |
| 📚 **One-Click Bookmark Import** | Import bookmarks directly from **Chrome**, **Brave**, and **Edge** in one click from `swarm://bookmarks`, plus searchable History, Downloads, and customizable Speed Dial tiles. |
| 🛟 **Clean Tab Crash Recovery** | Renderer crashes or OOMs render a clean Swarm recovery page with one-click **Reload Tab** and direct **Performance Settings** access. |
| 🎨 **Custom Theme Studio** | Presets (`Juicer`, `Indigo`, `Crimson`, `Emerald`, `Amber`, `OLED`) or full Custom themes with 5 color pickers, wallpaper or **animated GIF** upload (up to 12 MB), dim/blur sliders, and live preview. |
| 🔄 **Auto-Updater & SHA-256 Verified Releases** | Built-in GitHub Releases update checker (`swarm://updates`) with published SHA-256 checksums on every release. |

## 🚀 Install & Verify (Windows 10/11)

Download `Swarm-Setup-1.0.0.exe` from [GitHub Releases](https://github.com/Vblam/Swarm/releases/latest) and run the installer.

### Verify SHA-256 Checksum
Every release includes `SHA256SUMS.txt` and `Swarm-Setup-<version>.exe.sha256`. Verify your download in PowerShell:

```powershell
(Get-FileHash "$env:USERPROFILE\Downloads\Swarm-Setup-1.0.0.exe" -Algorithm SHA256).Hash.ToLower()
```

### Windows SmartScreen Note
Because Swarm is an independent open-source Windows build without a commercial EV certificate yet, Windows SmartScreen may show *"Windows protected your PC"* on first run. Verify the SHA-256 checksum above against the GitHub Release (built directly by GitHub Actions from this repository), then click **More info → Run anyway**. Free open-source code signing (via [SignPath.io](https://signpath.io/)) can be connected to `.github/workflows/release.yml` for zero-warning installs.

## 🛠️ Building Locally (Windows 10/11)

1. Install [Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`) and Visual Studio Build Tools (C++ Desktop workload).
2. Build the release binary (`target/release/swarm-browser.exe`):

```powershell
cargo build --release
```

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+T` / `Ctrl+W` | New tab / Close active tab |
| `Ctrl+Shift+T` | Reopen closed tab |
| `Ctrl+Tab` / `Ctrl+1`–`9` | Cycle or jump to tab |
| `Ctrl+L` / `Ctrl+K` | Focus address bar / Command Palette |
| `Ctrl+D` / `Ctrl+Shift+B` | Bookmark tab / Toggle bookmarks bar |
| `Ctrl+Shift+D` / `Ctrl+Shift+M` | Force Dark Mode / Mute tab |
| `Ctrl+H` / `Ctrl+J` | History / Downloads |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Zoom in / out / reset |
| `Alt+P` / `F11` | Picture-in-Picture / Fullscreen |
