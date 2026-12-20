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
  <strong>A fast, GPU-first, low-RAM Windows browser</strong> powered by <strong>Rust</strong>, <strong>CEF 158.1</strong> (Alloy runtime), and Brave's native Rust <code>adblock</code> engine.
</p>

</div>

## ✨ Features

| Feature | What It Does |
| :--- | :--- |
| ⚡ **GPU-First Rendering** | Direct3D 11 (`d3d11`, with `d3d11on12` and `vulkan` selectable in Settings), DirectComposition video overlays, zero-copy GPU rasterization, GPU memory buffer video frames, hardware video decode, OOP & Canvas OOP rasterization, native Windows occlusion, smooth scrolling, and QUIC. |
| 🛡️ **Native Rust Adblock & Privacy** | Built-in `adblock` engine (`assets/default_filters.txt`) with instant startup and background disk-rule loading, per-site Shields whitelist, Twitch ad blocking, YouTube SponsorBlock, Cookie Banner Dismisser, tracking-parameter stripping, and per-site Force Dark Mode. |
| 🎵 **Swarm Music Mode** | Opt-in audio-first YouTube Music shell (`♪` toolbar button or `swarm://music`) inside the existing CEF engine with **zero extra browser RAM**. Includes a Spotify-style sidebar, cover-art stage with instant Audio/Video toggle, live seek & volume slider, personalized **DJ X** (no TTS), 6 themes, and **Spotify link redirect** (`open.spotify.com` / `spotify:` via public oEmbed — no Premium needed). Normal YouTube tabs stay untouched. |
| 🐸 **Built-in 7TV & Streamer Tools** | Zero-extension 7TV emote injector (`assets/seventv_inject.js`) for Twitch and Kick with crisp `2x.webp` emotes and `requestAnimationFrame`-batched DOM observation, Twitch Channel Points auto-claim, fast-pathed Twitch chat WebSockets/CDNs, optional YouTube auto-max-quality (off by default), and Picture-in-Picture (`Alt+P`). |
| 💤 **Low-RAM Engine & Instant Tabs** | Enforced `--renderer-process-limit`, lean 8 MB V8 young-gen semi-space, `BackForwardCache` off to free old YouTube/Twitch heaps immediately, `SpareRendererForSitePerProcess` + instant push-synced tab strip updates, async session saves, real **0 MB Tab Sleep**, lazy session restore, manual click-to-trim **`RAM` pill**, **`Game Mode`**, and a `Ctrl+K` **Command Palette**. |
| 🎨 **Custom Theme Studio** | Presets (`Juicer`, `Indigo`, `Crimson`, `Emerald`, `Amber`, `OLED`) or full **Custom** themes with 5 color pickers, wallpaper or **animated GIF** upload (local file up to 12 MB or URL), dim & blur sliders, and a **CS2-style live side-by-side preview** synced to both the top Chrome bar and Swarm Home. |
| ⬇️ **Persistent Downloads** | `swarm://downloads` tracks downloads in real time with **Pause**, **Resume**, **Cancel**, **Retry**, live speed (`MB/s`), stalled detection, restart persistence, click-to-open completed files, and **Clear**. |
| 🔗 **Clean URL Copy & Zoom Badge** | One-click address bar copy button that strips `utm_*`, `fbclid`, `gclid`, `si`, and other trackers, plus a live zoom reset badge that updates with `Ctrl + Mouse Wheel` and resets on click or `Ctrl+0`. |
| 📚 **History, Bookmarks & Speed Dial** | Searchable `swarm://history`, `swarm://bookmarks`, toggleable bookmarks bar (`Ctrl+Shift+B`), editable Speed Dial tiles on `swarm://newtab`, and full tab right-click menu (Reload, Copy Clean URL, Mute Other Tabs, Sleep Tab, Reopen Closed Tab). |
| 🔄 **GitHub Releases Auto-Updater** | Checks `Vblam/Swarm` releases automatically from `swarm://updates`. |

## 🏗️ Architecture

```mermaid
flowchart LR
  UI["Top Chrome Bar & swarm:// Pages"] <-->|"Local HTTP API (TCP_NODELAY)"| API["src/local_api.rs"]
  HOST["Win32 Host Window (src/win_host.rs)"] -->|"Non-blocking resize & hotkeys"| CEF["CEF 158.1 Alloy Runtime"]
  API --> STATE["App State & Stores"]
  STATE --> ADBLOCK["Rust adblock Engine"]
  STATE --> STORES["Settings / Theme / History / Downloads / Session"]
  CEF -->|"Request & WS fast-paths"| ADBLOCK
  CEF -->|"D3D11 + DirectComposition"| GPU["GPU Pipeline (NVDEC / OOP Raster)"]
  CEF -->|"7TV 2x.webp / SponsorBlock / Dark Mode"| INJECT["JS Content Injectors"]
```

## 🎨 Custom Theme Studio

Open **`swarm://settings` → Custom Theme Studio** to customize the entire browser:

- Pick from built-in presets or customize **Accent**, **Secondary Accent**, **Top Bar**, **Background**, and **Text** colors independently.
- Set any image or **animated GIF** as the browser background via direct URL or local upload (up to **12 MB**).
- Tune **Dim Overlay** and **Blur** sliders with a **live side-by-side preview window** before applying.
- Theme colors and backgrounds sync automatically across both the top Chrome bar and the Swarm Home page.

## 🚀 Releases & Building

Pre-built Windows installers and binaries are built automatically via **GitHub Actions** (`.github/workflows/release.yml`) and published to [GitHub Releases](https://github.com/Vblam/Swarm/releases/latest).

### Prerequisites (Local Build on Windows 10/11)

1. [Rust](https://rustup.rs/) toolchain (`x86_64-pc-windows-msvc`)
2. Visual Studio Build Tools (C++ Desktop workload)
3. CEF `158.1` runtime libraries (fetched automatically by `.github/workflows/release.yml`)

```powershell
cargo build --release
```

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+T` | New tab |
| `Ctrl+Shift+T` | Reopen closed tab |
| `Ctrl+W` | Close active tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Cycle tabs |
| `Ctrl+1` – `Ctrl+9` | Switch to tab by index |
| `Ctrl+L` / `Alt+D` | Focus address bar |
| `Ctrl+K` | Open Command Palette |
| `Ctrl+R` / `F5` | Reload current tab |
| `Alt+Left` / `Alt+Right` | Back / Forward |
| `Ctrl+F` | Find in page |
| `Ctrl+D` | Bookmark current tab |
| `Ctrl+Shift+D` | Toggle Force Dark Mode for current site |
| `Ctrl+Shift+M` | Mute / unmute active tab |
| `Ctrl+Shift+B` | Toggle bookmarks bar |
| `Ctrl+H` | Open History (`swarm://history`) |
| `Ctrl+J` | Open Downloads (`swarm://downloads`) |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Zoom in / out / reset to 100% |
| `Alt+P` | Toggle Picture-in-Picture |
| `F11` | Toggle fullscreen |

## 📁 Project Structure

```text
src/
├── main.rs            # CEF lifecycle, request interception, adblock/CDN fast-paths, download callbacks
├── win_host.rs        # Win32 host window, non-blocking resize, global keyboard shortcuts
├── cef_flags.rs       # GPU-first Chromium/CEF launch flags
├── local_api.rs       # Local HTTP API bridge (tabs, zoom, downloads, theme uploads, RAM trim)
├── chrome_ui.rs       # Tab strip, address bar, bookmarks bar, Command Palette, custom theme layer
├── swarm_home.rs      # swarm:// pages (Home, Shields, Bookmarks, History, Downloads, Settings, Updates)
├── adblock_engine.rs  # Native Rust adblock engine (instant startup + background disk-rule load)
├── privacy.rs         # SponsorBlock, Twitch adblock, auto-claim, cookie dismisser, force dark scripts (hidden-tab gated)
├── spotify.rs         # Public oEmbed Spotify link -> Swarm Music Mode redirect
├── downloads.rs       # Persistent download history and status tracking
├── history.rs         # Persistent browsing history store
├── bookmarks.rs       # Persistent bookmarks store
├── newtab_tiles.rs    # Editable Speed Dial tiles store
├── session.rs         # Lazy session restore store
├── settings.rs        # Persistent settings and CustomTheme config
├── stats.rs           # Non-blocking RAM monitor and manual working-set trim
├── updater.rs         # GitHub Releases update checker
└── extensions.rs      # Unpacked extension loader helpers
assets/
├── banner.svg         # README hero banner
├── default_filters.txt
├── seventv_inject.js
└── swarm_logo.png / swarm.ico
installer/
└── swarm.iss          # Inno Setup Windows installer script
```
