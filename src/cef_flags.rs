use crate::extensions;
use crate::settings::BrowserSettings;
use cef::{CefString, CommandLine, ImplCommandLine};

pub fn apply_optimized_flags(cmd: &mut CommandLine, settings: &BrowserSettings) {
    let angle = match settings.gpu_backend.as_str() {
        "d3d11on12" => "d3d11on12",
        "vulkan" => "vulkan",
        _ => "d3d11",
    };

    // Tighter renderer cap & V8 heap to slash RAM while keeping GPU 100% fast
    let proc_limit = settings.renderer_process_limit.clamp(2, 4);
    let js_heap = settings.js_heap_limit_mb.clamp(256, 384);

    // Clean Windows D3D11 hardware GPU acceleration & video decode
    cmd.append_switch(Some(&CefString::from("ignore-gpu-blocklist")));
    cmd.append_switch(Some(&CefString::from("enable-gpu-rasterization")));
    cmd.append_switch(Some(&CefString::from("enable-accelerated-2d-canvas")));
    cmd.append_switch_with_value(Some(&CefString::from("use-angle")), Some(&CefString::from(angle)));

    if settings.hardware_video_decode {
        cmd.append_switch(Some(&CefString::from("enable-accelerated-video-decode")));
        cmd.append_switch_with_value(
            Some(&CefString::from("enable-features")),
            Some(&CefString::from("D3D11VideoDecoder,PlatformHEVCDecoderSupport,HighEfficiencyModeAvailable,MemoryPurgeInBackground,TrimOnMemoryPressure")),
        );
    } else {
        cmd.append_switch_with_value(
            Some(&CefString::from("enable-features")),
            Some(&CefString::from("HighEfficiencyModeAvailable,MemoryPurgeInBackground,TrimOnMemoryPressure")),
        );
    }

    // Aggressive RAM / process / cache limits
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
    cmd.append_switch_with_value(Some(&CefString::from("disk-cache-size")), Some(&CefString::from("67108864")));
    cmd.append_switch_with_value(Some(&CefString::from("media-cache-size")), Some(&CefString::from("16777216")));

    // Strip unused Chromium background services & RAM-hoarding caches (BFCache, Prerender2)
    cmd.append_switch(Some(&CefString::from("disable-background-networking")));
    cmd.append_switch(Some(&CefString::from("disable-component-update")));
    cmd.append_switch(Some(&CefString::from("disable-default-apps")));
    cmd.append_switch(Some(&CefString::from("disable-sync")));
    cmd.append_switch(Some(&CefString::from("disable-speech-api")));
    cmd.append_switch(Some(&CefString::from("disable-notifications")));
    cmd.append_switch(Some(&CefString::from("no-first-run")));
    // Prevent X/Twitter & Cloudflare from flagging CEF as an automated bot
    cmd.append_switch_with_value(Some(&CefString::from("disable-blink-features")), Some(&CefString::from("AutomationControlled")));
    cmd.append_switch_with_value(
        Some(&CefString::from("disable-features")),
        Some(&CefString::from(
            "Translate,OptimizationGuideModelDownloading,OptimizationHints,MediaRouter,AutofillServerCommunication,InterestFeedContentSuggestions,PrivacySandboxSettings4,BackForwardCache,Prerender2,Spellcheck",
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
