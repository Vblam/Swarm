use crate::extensions;
use crate::settings::BrowserSettings;
use cef::{CefString, CommandLine, ImplCommandLine};

pub fn apply_optimized_flags(cmd: &mut CommandLine, settings: &BrowserSettings) {
    let angle = match settings.gpu_backend.as_str() {
        "d3d11on12" => "d3d11on12",
        "vulkan" => "vulkan",
        _ => "d3d11",
    };

    // Stutter-free V8 heap (no micro-GC freezes)
    let js_heap = settings.js_heap_limit_mb.clamp(512, 2048);

    // Full-speed native Windows D3D11 + DirectComposition hardware GPU pipeline
    cmd.append_switch(Some(&CefString::from("ignore-gpu-blocklist")));
    cmd.append_switch(Some(&CefString::from("enable-gpu-rasterization")));
    cmd.append_switch(Some(&CefString::from("enable-gpu-compositing")));
    cmd.append_switch(Some(&CefString::from("enable-oop-rasterization")));
    cmd.append_switch(Some(&CefString::from("enable-accelerated-2d-canvas")));
    cmd.append_switch(Some(&CefString::from("enable-smooth-scrolling")));
    cmd.append_switch_with_value(Some(&CefString::from("use-angle")), Some(&CefString::from(angle)));

    if settings.hardware_video_decode {
        cmd.append_switch(Some(&CefString::from("enable-accelerated-video-decode")));
        cmd.append_switch_with_value(
            Some(&CefString::from("enable-features")),
            Some(&CefString::from("D3D11VideoDecoder,PlatformHEVCDecoderSupport,DirectCompositionVideoOverlays,CanvasOopRasterization,HighEfficiencyModeAvailable")),
        );
    } else {
        cmd.append_switch_with_value(
            Some(&CefString::from("enable-features")),
            Some(&CefString::from("HighEfficiencyModeAvailable")),
        );
    }

    // Fast HTTP/3 QUIC networking
    cmd.append_switch(Some(&CefString::from("enable-quic")));

    // Default Chromium process isolation (separate main thread per heavy site so Twitch JS never stalls other tabs)
    // + silky V8 young-gen semi-space (16 MB) to prevent GC frame hitches
    cmd.append_switch_with_value(
        Some(&CefString::from("js-flags")),
        Some(&CefString::from(
            format!("--max-old-space-size={js_heap} --max-semi-space-size=16").as_str(),
        )),
    );

    // Generous SSD disk cache (512 MB) + media cache (128 MB) for instant page loads & zero re-buffering
    cmd.append_switch_with_value(Some(&CefString::from("disk-cache-size")), Some(&CefString::from("536870912")));
    cmd.append_switch_with_value(Some(&CefString::from("media-cache-size")), Some(&CefString::from("134217728")));

    // Kill noisy CEF disk log spam & debug stack-trace overhead
    cmd.append_switch_with_value(Some(&CefString::from("log-severity")), Some(&CefString::from("error")));
    cmd.append_switch(Some(&CefString::from("disable-in-process-stack-traces")));

    // Strip genuinely unused Chromium background telemetry & ML bloat (keeps SpareRendererForSitePerProcess, Prerender2 & BackForwardCache ON)
    cmd.append_switch(Some(&CefString::from("disable-background-networking")));
    cmd.append_switch(Some(&CefString::from("disable-component-update")));
    cmd.append_switch(Some(&CefString::from("disable-default-apps")));
    cmd.append_switch(Some(&CefString::from("disable-sync")));
    cmd.append_switch(Some(&CefString::from("disable-speech-api")));
    cmd.append_switch(Some(&CefString::from("disable-notifications")));
    cmd.append_switch(Some(&CefString::from("disable-breakpad")));
    cmd.append_switch(Some(&CefString::from("disable-crash-reporter")));
    cmd.append_switch(Some(&CefString::from("disable-domain-reliability")));
    cmd.append_switch(Some(&CefString::from("disable-metrics")));
    cmd.append_switch(Some(&CefString::from("disable-metrics-reporting")));
    cmd.append_switch(Some(&CefString::from("disable-client-side-phishing-detection")));
    cmd.append_switch(Some(&CefString::from("no-first-run")));

    // Prevent X/Twitter & Cloudflare from flagging CEF as an automated bot
    cmd.append_switch_with_value(Some(&CefString::from("disable-blink-features")), Some(&CefString::from("AutomationControlled")));
    cmd.append_switch_with_value(
        Some(&CefString::from("disable-features")),
        Some(&CefString::from(
            "OptimizationGuideOnDeviceModel,OptimizationTargetPrediction,SegmentationPlatform,HistoryEmbeddings,Translate,OptimizationGuideModelDownloading,OptimizationHints,MediaRouter,AutofillServerCommunication,InterestFeedContentSuggestions,PrivacySandboxSettings4,Spellcheck,LiveCaption,GlobalMediaControls,LensOverlay,TabSearch,ReadingList,ChromeWhatsNewUI,FedCm",
        )),
    );

    if settings.disable_background_throttling {
        cmd.append_switch(Some(&CefString::from("disable-background-timer-throttling")));
        cmd.append_switch(Some(&CefString::from("disable-backgrounding-occluded-windows")));
        cmd.append_switch(Some(&CefString::from("disable-renderer-backgrounding")));
    }

    // Only load Chromium's extension subsystem if unpacked extensions actually exist on disk
    let mut loaded_any_ext = false;
    if settings.enable_unpacked_extensions {
        let dirs = extensions::discover_unpacked_extensions();
        if !dirs.is_empty() {
            loaded_any_ext = true;
            let joined = dirs
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join(",");
            cmd.append_switch_with_value(
                Some(&CefString::from("load-extension")),
                Some(&CefString::from(joined.as_str())),
            );
            cmd.append_switch_with_value(
                Some(&CefString::from("disable-extensions-except")),
                Some(&CefString::from(joined.as_str())),
            );
        }
    }
    if !loaded_any_ext {
        cmd.append_switch(Some(&CefString::from("disable-extensions")));
    }
}
