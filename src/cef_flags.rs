use crate::extensions;
use crate::settings::BrowserSettings;
use cef::{CefString, CommandLine, ImplCommandLine};

pub fn apply_optimized_flags(cmd: &mut CommandLine, settings: &BrowserSettings) {
    let angle = match settings.gpu_backend.as_str() {
        "d3d11on12" => "d3d11on12",
        "vulkan" => "vulkan",
        _ => "d3d11",
    };

    // Respect user limits cleanly with 16 GB RAM sweet-spot bounds
    let proc_limit = settings.renderer_process_limit.clamp(2, 8);
    let js_heap = settings.js_heap_limit_mb.clamp(256, 1024);

    // Zero-copy D3D11 GPU rasterization & hardware video pipeline
    cmd.append_switch(Some(&CefString::from("ignore-gpu-blocklist")));
    cmd.append_switch(Some(&CefString::from("enable-gpu-rasterization")));
    cmd.append_switch(Some(&CefString::from("enable-oop-rasterization")));
    cmd.append_switch(Some(&CefString::from("enable-zero-copy")));
    cmd.append_switch(Some(&CefString::from("enable-accelerated-2d-canvas")));
    cmd.append_switch_with_value(Some(&CefString::from("use-angle")), Some(&CefString::from(angle)));

    if settings.hardware_video_decode {
        cmd.append_switch(Some(&CefString::from("enable-accelerated-video-decode")));
        cmd.append_switch_with_value(
            Some(&CefString::from("enable-features")),
            Some(&CefString::from("D3D11VideoDecoder,PlatformHEVCDecoderSupport,HighEfficiencyModeAvailable")),
        );
    } else {
        cmd.append_switch_with_value(
            Some(&CefString::from("enable-features")),
            Some(&CefString::from("HighEfficiencyModeAvailable")),
        );
    }

    // Fast HTTP/3 QUIC networking
    cmd.append_switch(Some(&CefString::from("enable-quic")));

    // Process sharing, V8 heap & balanced SSD/media caches for 16 GB RAM PCs
    cmd.append_switch(Some(&CefString::from("process-per-site")));
    cmd.append_switch(Some(&CefString::from("disable-site-isolation-trials")));
    cmd.append_switch_with_value(
        Some(&CefString::from("renderer-process-limit")),
        Some(&CefString::from(proc_limit.to_string().as_str())),
    );
    cmd.append_switch_with_value(
        Some(&CefString::from("js-flags")),
        Some(&CefString::from(
            format!("--max-old-space-size={js_heap} --max-semi-space-size=8").as_str(),
        )),
    );
    // 128 MB SSD disk cache (keeps Twitch emotes/JS cached) + 32 MB smooth media seek buffer
    cmd.append_switch_with_value(Some(&CefString::from("disk-cache-size")), Some(&CefString::from("134217728")));
    cmd.append_switch_with_value(Some(&CefString::from("media-cache-size")), Some(&CefString::from("33554432")));

    // Kill noisy CEF disk log spam
    cmd.append_switch_with_value(Some(&CefString::from("log-severity")), Some(&CefString::from("error")));

    // Strip all unused Chromium telemetry, ML models & background bloat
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
            "Translate,OptimizationGuideModelDownloading,OptimizationHints,MediaRouter,AutofillServerCommunication,InterestFeedContentSuggestions,PrivacySandboxSettings4,BackForwardCache,Prerender2,Spellcheck,LiveCaption,GlobalMediaControls,LensOverlay,TabSearch,ReadingList,ChromeWhatsNewUI,FedCm",
        )),
    );

    if settings.disable_background_throttling {
        cmd.append_switch(Some(&CefString::from("disable-background-timer-throttling")));
        cmd.append_switch(Some(&CefString::from("disable-backgrounding-occluded-windows")));
        cmd.append_switch(Some(&CefString::from("disable-renderer-backgrounding")));
    }

    if settings.enable_unpacked_extensions {
        let dirs = extensions::discover_unpacked_extensions();
        if !dirs.is_empty() {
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
}
