use crate::extensions;
use crate::settings::BrowserSettings;

/// Modern desktop Chrome User-Agent so Twitch/YouTube serve full 1080p60/1440p60/4K60 streams
/// and desktop features instead of throttling WebView2.
#[allow(dead_code)]
pub const DESKTOP_CHROME_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

/// Builds Windows WebView2 Chromium arguments tuned for:
/// 1. Lowest practical RAM footprint (process-per-site, tight process limit, V8 optimize-for-size)
/// 2. GPU-first compositing & hardware video decode (Direct3D 11 / zero-copy / HEVC)
/// 3. Optional anti-throttling for background stream tabs
/// 4. Optional unpacked extension loading (uBlock Origin Lite + 7TV)
pub fn build_webview2_args(settings: &BrowserSettings) -> String {
    let angle = match settings.gpu_backend.as_str() {
        "d3d11on12" => "d3d11on12",
        "vulkan" => "vulkan",
        _ => "d3d11",
    };

    let proc_limit = settings.renderer_process_limit.clamp(2, 8);
    let js_heap = settings.js_heap_limit_mb.clamp(256, 2048);

    let mut args = vec![
        // GPU-first compositing & rasterization
        "--enable-gpu-rasterization".to_string(),
        "--enable-zero-copy".to_string(),
        "--ignore-gpu-blocklist".to_string(),
        "--enable-accelerated-2d-canvas".to_string(),
        format!("--use-angle={angle}"),
        // High-res streaming codec support + memory saver
        "--enable-features=PlatformHEVCDecoderSupport,HighEfficiencyModeAvailable".to_string(),
        // Aggressive RAM optimization (lowest Chromium footprint)
        "--process-per-site".to_string(),
        format!("--renderer-process-limit={proc_limit}"),
        format!("--js-flags=--max-old-space-size={js_heap} --optimize-for-size"),
        "--disk-cache-size=33554432".to_string(),
        "--media-cache-size=16777216".to_string(),
        // Disable unused Chromium background services & bloat
        "--aggressive-cache-discard".to_string(),
        "--disable-background-networking".to_string(),
        "--disable-component-update".to_string(),
        "--disable-default-apps".to_string(),
        "--disable-sync".to_string(),
        "--disable-speech-api".to_string(),
        "--disable-notifications".to_string(),
        "--no-first-run".to_string(),
        "--disable-features=Translate,OptimizationGuideModelDownloading,MediaRouter,AutofillServerCommunication,InterestFeedContentSuggestions,PrivacySandboxSettings4".to_string(),
    ];

    if settings.hardware_video_decode {
        args.push("--enable-accelerated-video-decode".to_string());
    }

    if settings.disable_background_throttling {
        args.push("--disable-background-timer-throttling".to_string());
        args.push("--disable-backgrounding-occluded-windows".to_string());
        args.push("--disable-renderer-backgrounding".to_string());
    }

    if settings.enable_unpacked_extensions {
        let dirs = extensions::discover_unpacked_extensions();
        if !dirs.is_empty() {
            let joined = dirs
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join(",");
            args.push(format!("--load-extension={joined}"));
            args.push(format!("--disable-extensions-except={joined}"));
        }
    }

    args.join(" ")
}
