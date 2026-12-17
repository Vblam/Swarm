# Swarm Browser

A fast, minimalist, GPU-accelerated Windows browser written in **Rust** using `tao` + `wry` (Windows Edge WebView2) and Brave's native Rust `adblock` engine.

## Features

- **GPU-First Rendering**: Launches WebView2 with Direct3D 11 (`--use-angle=d3d11`), GPU rasterization, zero-copy compositing, out-of-process rasterization, and hardware video decode enabled by default.
- **Low RAM Footprint**: Shares the OS WebView2 runtime, caps renderer processes (configurable in Settings), limits JS heap overhead, hides inactive tabs instead of tearing them down, and supports automatic inactive tab suspension.
- **Built-in Ad Blocking (uBlock-Compatible)**: Native Rust `adblock` engine preloaded with a curated filter list (`assets/default_filters.txt`) plus optional full **uBlock Origin Lite** extension loading via WebView2.
- **Built-in 7TV Support**: Zero-overhead native 7TV emote injector (`assets/seventv_inject.js`) for Twitch and Kick chats, plus optional full unpacked **7TV extension** loading.
- **Working Downloads Page (`volt://downloads`)**: Tracks WebView2 downloads and direct URL downloads in real time with speed/progress bars, Open file, Show in folder, Retry, Cancel, and persistence across restarts.
- **History Page (`volt://history`)**: Instant search, grouped by Today / Yesterday / Earlier, individual removal, and Clear All.
- **Minimal Settings Page (`volt://settings`)**: GPU backend selection, process limit, JS heap cap, tab sleep timer, built-in extension toggles, search engine, and download directory.

## Prerequisites (Windows 10/11)

1. [Rust](https://rustup.rs/) toolchain (`x86_64-pc-windows-msvc`)
2. Microsoft Edge WebView2 Runtime (pre-installed on Windows 11 and most Windows 10 systems)
3. Visual Studio Build Tools (C++ Desktop workload)

## Quick Build on Windows

```powershell
# Optional: download unpacked 7TV & uBlock extension folders into %APPDATA%\VoltBrowser\extensions
.\scripts\fetch_extensions.ps1

# Build optimized release binary (~4 MB stripped)
.\scripts\build_windows.ps1
```

Or directly with Cargo:

```powershell
cargo build --release
.\target\release\volt-browser.exe
```

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+T` | New tab |
| `Ctrl+W` | Close current tab |
| `Ctrl+L` | Focus address bar |
| `Ctrl+R` / `F5` | Reload current tab |
| `Alt+Left` / `Alt+Right` | Back / Forward |
| `Ctrl+J` | Open Downloads (`volt://downloads`) |
| `Ctrl+H` | Open History (`volt://history`) |
| `Ctrl+,` | Open Settings (`volt://settings`) |

## Project Structure

- `src/main.rs` — Window lifecycle, dual-webview chrome, custom `volt://` protocol, shortcuts
- `src/gpu_config.rs` — GPU-first, low-RAM WebView2 Chromium launch flags
- `src/adblock_engine.rs` — Native Rust `adblock` engine & filter list updater
- `src/extensions.rs` — Built-in 7TV injector + unpacked extension loader
- `src/downloads.rs` — Real-time download tracker & streaming downloader
- `src/history.rs` — Persistent browsing history store
- `src/settings.rs` — Persistent minimal settings store
- `src/ipc.rs` — Lightweight JSON IPC bridge between chrome/internal pages and Rust
- `ui/` — Minimalist dark obsidian UI (`shell.html`, `newtab.html`, `downloads.html`, `history.html`, `settings.html`, `styles.css`)
- `assets/` — Curated offline filter list and built-in 7TV chat emote script
