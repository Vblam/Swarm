use crate::extensions;
use crate::settings::BrowserSettings;
use cef::{CefString, CommandLine, ImplCommandLine};

pub fn apply_optimized_flags(cmd: &mut CommandLine, settings: &BrowserSettings) {
    let angle = match settings.gpu_backend.as_str() {
        "d3d11on12" => "d3d11on12",
        "vulkan" => "vulkan",
        _ => "d3d11",
    };

    // Tight process cap + lean V8 heap for ~450-550 MB solo Twitch RAM
    let proc_limit = settings.renderer_process_limit.clamp(2, 8);
    let js_heap = settings.js_heap_limit_mb.clamp(256, 2048);

    // Smooth native Windows D3D11 + zero-copy GPU compositing without gaming bloat
    cmd.append_switch(Some(&CefString::from("ignore-gpu-blocklist")));
    cmd.append_switch(Some(&CefString::from("enable-gpu-rasterization")));
    cmd.append_switch(Some(&CefString::from("enable-gpu-compositing")));
    cmd.append_switch(Some(&CefString::from("enable-oop-rasterization")));
    cmd.append_switch(Some(&CefString::from("enable-zero-copy")));
    cmd.append_switch(Some(&CefString::from("enable-accelerated-2d-canvas")));
    cmd.append_switch(Some(&CefString::from("enable-smooth-scrolling")));
    cmd.append_switch_with_value(Some(&CefString::from("use-angle")), Some(&CefString::from(angle)));

    if settings.hardware_video_decode {
        cmd.append_switch(Some(&CefString::from("enable-accelerated-video-decode")));
        cmd.append_switch_with_value(
            Some(&CefString::from("enable-features")),
            Some(&CefString::from(
                "D3D11VideoDecoder,PlatformHEVCDecoderSupport,DirectCompositionVideoOverlays,CanvasOopRasterization,ScrollPredictor,HighEfficiencyModeAvailable,CalculateNativeWinOcclusion",
            )),
        );
    } else {
        cmd.append_switch_with_value(
            Some(&CefString::from("enable-features")),
            Some(&CefString::from(
                "ScrollPredictor,HighEfficiencyModeAvailable,CalculateNativeWinOcclusion",
            )),
        );
    }

    // Balanced raster threads (2 keeps GPU OOP rasterization smooth without 4x tile buffer bloat)
    cmd.append_switch_with_value(Some(&CefString::from("num-raster-threads")), Some(&CefString::from("2")));

    // Fast HTTP/3 QUIC networking & disable tracking ping beacons
    cmd.append_switch(Some(&CefString::from("enable-quic")));
    cmd.append_switch(Some(&CefString::from("no-pings")));

    // Enforce renderer process cap & consolidate same-site tabs into shared renderers
    cmd.append_switch_with_value(
        Some(&CefString::from("renderer-process-limit")),
        Some(&CefString::from(proc_limit.to_string().as_str())),
    );
    cmd.append_switch(Some(&CefString::from("process-per-site")));

    // Balanced V8 memory profile (8 MB young-gen semi-space keeps Twitch/YouTube smooth while halving nursery RAM)
    cmd.append_switch_with_value(
        Some(&CefString::from("js-flags")),
        Some(&CefString::from(
            format!("--max-old-space-size={js_heap} --max-semi-space-size=8").as_str(),
        )),
    );

    // Balanced SSD HTTP disk cache (128 MB) + media cache (24 MB) to curb in-memory cache/buffer growth
    cmd.append_switch_with_value(Some(&CefString::from("disk-cache-size")), Some(&CefString::from("134217728")));
    cmd.append_switch_with_value(Some(&CefString::from("media-cache-size")), Some(&CefString::from("25165824")));

    // Kill noisy CEF disk log spam & debug stack-trace overhead
    cmd.append_switch_with_value(Some(&CefString::from("log-severity")), Some(&CefString::from("error")));
    cmd.append_switch(Some(&CefString::from("disable-in-process-stack-traces")));

    // Strip Chromium background telemetry, ML bloat & idle subsystems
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
    // Disable SpareRendererForSitePerProcess (saves ~90 MB idle process) & BackForwardCache
    let mut disable_features = String::from(
        "SpareRendererForSitePerProcess,BackForwardCache,AudioServiceOutOfProcess,Prerender2,PreloadingHeuristics,OptimizationGuideOnDeviceModel,OptimizationTargetPrediction,SegmentationPlatform,HistoryEmbeddings,Translate,OptimizationGuideModelDownloading,OptimizationHints,MediaRouter,AutofillServerCommunication,InterestFeedContentSuggestions,PrivacySandboxSettings4,Spellcheck,LiveCaption,GlobalMediaControls,LensOverlay,TabSearch,ReadingList,ChromeWhatsNewUI,FedCm,InterestFeedV2,AutofillPayments,CommerceHint",
    );
    if settings.ultra_low_ram_mode {
        // Explicit opt-in: disables Chromium Site Isolation to save ~10-13%+ RAM on iframe-heavy sessions
        cmd.append_switch(Some(&CefString::from("disable-site-isolation-trials")));
        disable_features.push_str(",IsolateOrigins,site-per-process");
    }
    cmd.append_switch_with_value(
        Some(&CefString::from("disable-features")),
        Some(&CefString::from(disable_features.as_str())),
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
