use crate::extensions;
use crate::settings::BrowserSettings;
use cef::{CefString, CommandLine, ImplCommandLine};

pub fn apply_optimized_flags(cmd: &mut CommandLine, settings: &BrowserSettings) {
    let angle = match settings.gpu_backend.as_str() {
        "d3d11on12" => "d3d11on12",
        "vulkan" => "vulkan",
        _ => "d3d11",
    };

    let proc_limit = settings.renderer_process_limit.clamp(2, 8);
    let js_heap = settings.js_heap_limit_mb.clamp(256, 2048);

    // True GPU-first compositing, D3D11 hardware video decode & zero CPU SwiftShader fallback
    cmd.append_switch(Some(&CefString::from("enable-gpu")));
    cmd.append_switch(Some(&CefString::from("enable-gpu-compositing")));
    cmd.append_switch(Some(&CefString::from("enable-gpu-rasterization")));
    cmd.append_switch(Some(&CefString::from("enable-oop-rasterization")));
    cmd.append_switch(Some(&CefString::from("enable-zero-copy")));
    cmd.append_switch(Some(&CefString::from("ignore-gpu-blocklist")));
    cmd.append_switch(Some(&CefString::from("enable-accelerated-2d-canvas")));
    cmd.append_switch(Some(&CefString::from("disable-software-rasterizer")));
    cmd.append_switch(Some(&CefString::from("force_high_performance_gpu")));
    cmd.append_switch_with_value(Some(&CefString::from("use-gl")), Some(&CefString::from("angle")));
    cmd.append_switch_with_value(Some(&CefString::from("use-angle")), Some(&CefString::from(angle)));

    if settings.hardware_video_decode {
        cmd.append_switch(Some(&CefString::from("enable-accelerated-video-decode")));
        cmd.append_switch(Some(&CefString::from("enable-hardware-overlays")));
        cmd.append_switch_with_value(
            Some(&CefString::from("enable-features")),
            Some(&CefString::from("D3D11VideoDecoder,MediaFoundationD3D11VideoCapture,PlatformHEVCDecoderSupport,CanvasOopRasterization,DirectCompositionUseNV12DecodeSwapChain,HighEfficiencyModeAvailable")),
        );
    } else {
        cmd.append_switch_with_value(
            Some(&CefString::from("enable-features")),
            Some(&CefString::from("CanvasOopRasterization,HighEfficiencyModeAvailable")),
        );
    }

    // Aggressive RAM / cache limits
    cmd.append_switch(Some(&CefString::from("process-per-site")));
    cmd.append_switch_with_value(
        Some(&CefString::from("renderer-process-limit")),
        Some(&CefString::from(proc_limit.to_string().as_str())),
    );
    cmd.append_switch_with_value(
        Some(&CefString::from("js-flags")),
        Some(&CefString::from(format!("--max-old-space-size={js_heap} --optimize-for-size").as_str())),
    );
    cmd.append_switch_with_value(Some(&CefString::from("disk-cache-size")), Some(&CefString::from("134217728")));
    cmd.append_switch_with_value(Some(&CefString::from("media-cache-size")), Some(&CefString::from("134217728")));
    cmd.append_switch(Some(&CefString::from("aggressive-cache-discard")));

    // Strip unused Chromium background services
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
        Some(&CefString::from("Translate,OptimizationGuideModelDownloading,MediaRouter,AutofillServerCommunication,InterestFeedContentSuggestions,PrivacySandboxSettings4")),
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
