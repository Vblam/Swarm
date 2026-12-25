use crate::local_api::UiCommand;
use std::sync::atomic::{AtomicI32, AtomicIsize, Ordering};
use std::sync::{Arc, OnceLock};

pub const CHROME_HEIGHT_BASE: i32 = 82;
pub const CHROME_HEIGHT_WITH_BM: i32 = 112;

static CHROME_HEIGHT: AtomicI32 = AtomicI32::new(CHROME_HEIGHT_BASE);
static CHROME_OVERLAY_EXTRA: AtomicI32 = AtomicI32::new(0);
static PARENT_HWND: AtomicIsize = AtomicIsize::new(0);
static CHROME_HWND: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_TAB_HWND: AtomicIsize = AtomicIsize::new(0);
static KEY_CALLBACK: OnceLock<Arc<dyn Fn(UiCommand) + Send + Sync>> = OnceLock::new();

pub fn current_chrome_height() -> i32 {
    CHROME_HEIGHT.load(Ordering::SeqCst)
}

pub fn register_shortcut_handler(cb: Arc<dyn Fn(UiCommand) + Send + Sync>) {
    let _ = KEY_CALLBACK.set(cb);
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        CreateSolidBrush, GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, SetFocus, VK_CONTROL, VK_ESCAPE, VK_F11, VK_F5, VK_LEFT, VK_MENU, VK_OEM_MINUS,
        VK_OEM_PLUS, VK_RIGHT, VK_SHIFT, VK_TAB,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow,
        GetClientRect, GetWindowLongW, GetWindowRect, IsIconic, IsZoomed, LoadCursorW, LoadImageW,
        RegisterClassW, SendMessageW, SetForegroundWindow, SetWindowLongW,
        SetWindowPos, SetWindowsHookExW, ShowWindow, CW_USEDEFAULT, GWL_STYLE, HHOOK,
        HWND_NOTOPMOST, HWND_TOPMOST, ICON_BIG, ICON_SMALL, IDC_ARROW, IMAGE_ICON, LR_DEFAULTSIZE,
        LR_LOADFROMFILE, SWP_ASYNCWINDOWPOS, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER,
        SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_MAXIMIZE, SW_RESTORE, SW_SHOW, WH_KEYBOARD,
        WM_DESTROY, WM_ERASEBKGND, WM_SETICON, WM_SIZE, WNDCLASSW, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW,
        WS_VISIBLE,
    };

    static KEY_HOOK: AtomicIsize = AtomicIsize::new(0);

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: HWND,
            dw_attribute: u32,
            pv_attribute: *const core::ffi::c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn SetLayeredWindowAttributes(hwnd: HWND, cr_key: u32, b_alpha: u8, dw_flags: u32) -> i32;
        fn ShowWindowAsync(hwnd: HWND, n_cmd_show: i32) -> i32;
    }

    const DWMWA_TRANSITIONS_FORCEDISABLED: u32 = 3;
    const SWP_NOCOPYBITS: u32 = 0x0100;
    const WS_POPUP_U32: u32 = 0x8000_0000;
    const WS_EX_LAYERED_U32: u32 = 0x0008_0000;
    const WS_EX_TRANSPARENT_U32: u32 = 0x0000_0020;
    const WS_EX_TOOLWINDOW_U32: u32 = 0x0000_0080;
    const WS_EX_NOACTIVATE_U32: u32 = 0x0800_0000;
    const WS_EX_TOPMOST_U32: u32 = 0x0000_0008;
    const LWA_ALPHA_U32: u32 = 0x0000_0002;
    const SW_SHOWNOACTIVATE_I32: i32 = 4;

    static CURTAIN_HWND: AtomicIsize = AtomicIsize::new(0);
    static FADE_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static IN_FS_TRANSITION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    fn set_dwm_transitions_disabled(hwnd: HWND, disabled: bool) {
        unsafe {
            let val: i32 = if disabled { 1 } else { 0 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_TRANSITIONS_FORCEDISABLED,
                &val as *const i32 as *const core::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }
    }

    unsafe extern "system" fn curtain_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    fn ensure_curtain_hwnd() -> isize {
        let existing = CURTAIN_HWND.load(Ordering::SeqCst);
        if existing != 0 {
            return existing;
        }
        unsafe {
            let hinstance = GetModuleHandleW(std::ptr::null());
            let class_name = wide("SwarmFadeCurtain");
            let bg_brush = CreateSolidBrush(0x000D0607);
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(curtain_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: bg_brush,
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);
            let ex_style = WS_EX_LAYERED_U32
                | WS_EX_TRANSPARENT_U32
                | WS_EX_TOOLWINDOW_U32
                | WS_EX_NOACTIVATE_U32
                | WS_EX_TOPMOST_U32;
            let hwnd = CreateWindowExW(
                ex_style,
                class_name.as_ptr(),
                wide("").as_ptr(),
                WS_POPUP_U32,
                0,
                0,
                16,
                16,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            );
            let h = hwnd as isize;
            if h != 0 {
                let _ = SetLayeredWindowAttributes(hwnd, 0, 0, LWA_ALPHA_U32);
                CURTAIN_HWND.store(h, Ordering::SeqCst);
            }
            h
        }
    }

    fn trigger_curtain_fade(mr: RECT, start_alpha: u8, duration_ms: u64) {
        let curtain = ensure_curtain_hwnd();
        if curtain == 0 {
            return;
        }
        let gen = FADE_GEN.fetch_add(1, Ordering::SeqCst) + 1;
        unsafe {
            let chwnd = curtain as HWND;
            let _ = SetLayeredWindowAttributes(chwnd, 0, start_alpha, LWA_ALPHA_U32);
            let _ = SetWindowPos(
                chwnd,
                HWND_TOPMOST,
                mr.left,
                mr.top,
                (mr.right - mr.left).max(1),
                (mr.bottom - mr.top).max(1),
                SWP_NOACTIVATE | SWP_NOCOPYBITS,
            );
            let _ = ShowWindow(chwnd, SW_SHOWNOACTIVATE_I32);
        }
        std::thread::spawn(move || {
            let start = std::time::Instant::now();
            let total = duration_ms.max(40) as f32;
            loop {
                std::thread::sleep(std::time::Duration::from_millis(8));
                if FADE_GEN.load(Ordering::SeqCst) != gen {
                    return;
                }
                let elapsed = start.elapsed().as_secs_f32() * 1000.0;
                let t = (elapsed / total).clamp(0.0, 1.0);
                // Ease-out cubic: instant initial reveal, smooth tail
                let ease = 1.0 - (1.0 - t).powi(3);
                let alpha = ((start_alpha as f32) * (1.0 - ease)).round().clamp(0.0, 255.0) as u8;
                unsafe {
                    let _ = SetLayeredWindowAttributes(curtain as HWND, 0, alpha, LWA_ALPHA_U32);
                }
                if t >= 1.0 {
                    break;
                }
            }
            if FADE_GEN.load(Ordering::SeqCst) == gen {
                unsafe {
                    let _ = SetLayeredWindowAttributes(curtain as HWND, 0, 0, LWA_ALPHA_U32);
                    let _ = ShowWindowAsync(curtain as HWND, SW_HIDE);
                }
            }
        });
    }

    fn apply_dark_titlebar(hwnd: HWND) {
        unsafe {
            let dark: i32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                20,
                &dark as *const i32 as *const core::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
            // #0b0e14 -> COLORREF 0x00140E0B
            let caption_color: u32 = 0x00140E0B;
            let _ = DwmSetWindowAttribute(
                hwnd,
                35,
                &caption_color as *const u32 as *const core::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
            let text_color: u32 = 0x00F6F4F3;
            let _ = DwmSetWindowAttribute(
                hwnd,
                36,
                &text_color as *const u32 as *const core::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                34,
                &caption_color as *const u32 as *const core::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    fn is_down(vk: u16) -> bool {
        unsafe { (GetKeyState(vk as i32) as u16 & 0x8000) != 0 }
    }

    unsafe extern "system" fn keyboard_hook_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let hook = KEY_HOOK.load(Ordering::SeqCst) as HHOOK;
        // Only handle key-down events (bit 31 of lparam == 0)
        if code >= 0 && (lparam & (1isize << 31)) == 0 {
            let vk = wparam as u16;
            let ctrl = is_down(VK_CONTROL);
            let shift = is_down(VK_SHIFT);
            let alt = is_down(VK_MENU);

            let cmd = if ctrl && !alt {
                match vk {
                    0x54 if shift => Some(UiCommand::ReopenClosedTab), // Ctrl+Shift+T
                    0x54 => Some(UiCommand::NewTab { url: None, activate: true }), // Ctrl+T
                    0x57 => Some(UiCommand::CloseActiveTab),           // Ctrl+W
                    0x4C => Some(UiCommand::FocusAddressBar),          // Ctrl+L
                    0x4B => Some(UiCommand::OpenCommandPalette),       // Ctrl+K
                    0x52 => Some(UiCommand::Reload),                   // Ctrl+R
                    0x46 => Some(UiCommand::FindInPage),               // Ctrl+F
                    0x43 if shift => Some(UiCommand::CopyCleanUrl),    // Ctrl+Shift+C
                    0x48 => Some(UiCommand::OpenHistory),              // Ctrl+H
                    0x4A => Some(UiCommand::OpenDownloads),            // Ctrl+J
                    0x44 if shift => Some(UiCommand::ToggleForceDark), // Ctrl+Shift+D
                    0x44 => Some(UiCommand::BookmarkActive),           // Ctrl+D
                    0x4D if shift => Some(UiCommand::ToggleMuteActive),// Ctrl+Shift+M
                    0x42 if shift => Some(UiCommand::ToggleBookmarksBar), // Ctrl+Shift+B
                    x if x == VK_TAB => Some(UiCommand::CycleTab { reverse: shift }),
                    0x31..=0x39 => Some(UiCommand::SwitchTabIndex { index: (vk - 0x31) as usize }),
                    x if x == VK_OEM_PLUS => Some(UiCommand::ZoomDelta { delta: 0.5 }),
                    x if x == VK_OEM_MINUS => Some(UiCommand::ZoomDelta { delta: -0.5 }),
                    0x30 => Some(UiCommand::ZoomReset),                // Ctrl+0
                    _ => None,
                }
            } else if alt && !ctrl && vk == VK_TAB {
                return CallNextHookEx(hook, code, wparam, lparam);
            } else if alt && !ctrl {
                match vk {
                    x if x == VK_LEFT => Some(UiCommand::GoBack),
                    x if x == VK_RIGHT => Some(UiCommand::GoForward),
                    0x44 => Some(UiCommand::FocusAddressBar), // Alt+D
                    0x50 => Some(UiCommand::TogglePiP),       // Alt+P
                    0x43 => Some(UiCommand::ToggleCalc),      // Alt+C
                    0x4E => Some(UiCommand::ToggleScratchpad), // Alt+N
                    0x4D => Some(UiCommand::ToggleMuteMedia),  // Alt+M
                    0x53 => Some(UiCommand::CycleSpeed),       // Alt+S
                    _ => None,
                }
            } else if !ctrl && !alt && vk == VK_F5 {
                Some(UiCommand::Reload)
            } else if !ctrl && !alt && vk == VK_F11 {
                Some(UiCommand::ToggleFullscreen)
            } else if !ctrl && !alt && !shift && vk == VK_ESCAPE && IS_FULLSCREEN.load(Ordering::SeqCst) {
                Some(UiCommand::ExitFullscreen)
            } else {
                None
            };

            if let Some(c) = cmd {
                if let Some(cb) = KEY_CALLBACK.get() {
                    cb(c);
                    return 1;
                }
            }
        }
        CallNextHookEx(hook, code, wparam, lparam)
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_ERASEBKGND => 1,
            WM_SIZE => {
                if !IN_FS_TRANSITION.load(Ordering::SeqCst) {
                    layout_children(hwnd as isize);
                }
                0
            }
            WM_DESTROY => {
                cef::quit_message_loop();
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    pub fn create_main_window(show_bookmarks_bar: bool) -> isize {
        CHROME_HEIGHT.store(
            if show_bookmarks_bar {
                CHROME_HEIGHT_WITH_BM
            } else {
                CHROME_HEIGHT_BASE
            },
            Ordering::SeqCst,
        );
        unsafe {
            let hinstance = GetModuleHandleW(std::ptr::null());
            let class_name = wide("SwarmBrowserMainWindow");
            let title = wide("Swarm");
            let bg_brush = CreateSolidBrush(0x000D0607);

            // Load Swarm's custom .ico next to swarm.exe
            let icon_handle = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join("swarm.ico")))
                .filter(|p| p.exists())
                .map(|p| {
                    let wp = wide(&p.to_string_lossy());
                    LoadImageW(
                        std::ptr::null_mut(),
                        wp.as_ptr(),
                        IMAGE_ICON,
                        0,
                        0,
                        LR_LOADFROMFILE | LR_DEFAULTSIZE,
                    )
                })
                .unwrap_or(std::ptr::null_mut());

            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: icon_handle,
                hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
                hbrBackground: bg_brush,
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_VISIBLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                1340,
                840,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            );
            apply_dark_titlebar(hwnd);
            set_dwm_transitions_disabled(hwnd, true);
            let _ = ensure_curtain_hwnd();
            if !icon_handle.is_null() {
                SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, icon_handle as isize);
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, icon_handle as isize);
            }

            // Install thread-local WH_KEYBOARD hook for global Swarm shortcuts
            let tid = GetCurrentThreadId();
            let hook = SetWindowsHookExW(WH_KEYBOARD, Some(keyboard_hook_proc), std::ptr::null_mut(), tid);
            KEY_HOOK.store(hook as isize, Ordering::SeqCst);

            let h = hwnd as isize;
            PARENT_HWND.store(h, Ordering::SeqCst);
            h
        }
    }

    pub fn client_size(parent_hwnd: isize) -> (i32, i32) {
        if parent_hwnd == 0 {
            return (1340, 840);
        }
        unsafe {
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: 1340,
                bottom: 840,
            };
            let _ = GetClientRect(parent_hwnd as HWND, &mut rc);
            ((rc.right - rc.left).max(200), (rc.bottom - rc.top).max(200))
        }
    }

    pub fn layout_children(parent_hwnd: isize) {
        let (w, h) = client_size(parent_hwnd);
        let hide_chrome = HIDE_CHROME_FS.load(Ordering::SeqCst);
        let ch = if hide_chrome { 0 } else { current_chrome_height() };
        let extra = if hide_chrome { 0 } else { CHROME_OVERLAY_EXTRA.load(Ordering::SeqCst).clamp(0, 360) };
        let active = ACTIVE_TAB_HWND.load(Ordering::SeqCst);
        if active != 0 {
            unsafe {
                SetWindowPos(
                    active as HWND,
                    std::ptr::null_mut(),
                    0,
                    ch,
                    w,
                    (h - ch).max(1),
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
        let chrome = CHROME_HWND.load(Ordering::SeqCst);
        if chrome != 0 {
            unsafe {
                if hide_chrome {
                    ShowWindow(chrome as HWND, SW_HIDE);
                } else {
                    ShowWindow(chrome as HWND, SW_SHOW);
                    SetWindowPos(
                        chrome as HWND,
                        std::ptr::null_mut(),
                        0,
                        0,
                        w,
                        (ch + extra).min(h.max(ch)),
                        SWP_NOACTIVATE,
                    );
                }
            }
        }
    }

    static CHROME_OVERLAY_RECT: std::sync::Mutex<Option<(i32, i32, i32, i32)>> =
        std::sync::Mutex::new(None);

    unsafe fn apply_chrome_region(chrome: HWND, w: i32, ch: i32, extra: i32) {
        const RGN_OR: i32 = 2;
        extern "system" {
            fn CreateRectRgn(x1: i32, y1: i32, x2: i32, y2: i32) -> isize;
            fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, cx: i32, cy: i32) -> isize;
            fn CombineRgn(hrgn_dst: isize, hrgn_src1: isize, hrgn_src2: isize, mode: i32) -> i32;
            fn DeleteObject(ho: isize) -> i32;
            fn SetWindowRgn(hwnd: HWND, hrgn: isize, redraw: i32) -> i32;
        }

        if extra <= 0 {
            let _ = SetWindowRgn(chrome, 0, 1);
            return;
        }
        let rect_opt = CHROME_OVERLAY_RECT.lock().ok().and_then(|g| *g);
        if let Some((rx, ry, rw, rh)) = rect_opt {
            if rw > 10 && rh > 10 {
                let rgn_bar = CreateRectRgn(0, 0, w.max(1), ch.max(1));
                let rgn_pop = CreateRoundRectRgn(
                    (rx - 2).max(0),
                    (ry - 2).max(0),
                    rx + rw + 2,
                    ry + rh + 2,
                    16,
                    16,
                );
                let rgn_out = CreateRectRgn(0, 0, 0, 0);
                if rgn_bar != 0 && rgn_pop != 0 && rgn_out != 0 {
                    CombineRgn(rgn_out, rgn_bar, rgn_pop, RGN_OR);
                    let _ = DeleteObject(rgn_bar);
                    let _ = DeleteObject(rgn_pop);
                    if SetWindowRgn(chrome, rgn_out, 1) == 0 {
                        let _ = DeleteObject(rgn_out);
                    }
                    return;
                }
                if rgn_bar != 0 { let _ = DeleteObject(rgn_bar); }
                if rgn_pop != 0 { let _ = DeleteObject(rgn_pop); }
                if rgn_out != 0 { let _ = DeleteObject(rgn_out); }
            }
        }
        let _ = SetWindowRgn(chrome, 0, 1);
    }

    #[allow(dead_code)]
    pub fn set_chrome_overlay_extra(extra: i32) {
        set_chrome_overlay_rect(extra, None);
    }

    pub fn set_chrome_overlay_rect(extra: i32, rect: Option<(i32, i32, i32, i32)>) {
        let clamped = extra.clamp(0, 360);
        CHROME_OVERLAY_EXTRA.store(clamped, Ordering::SeqCst);
        if let Ok(mut g) = CHROME_OVERLAY_RECT.lock() {
            *g = if clamped > 0 { rect } else { None };
        }
        let parent = PARENT_HWND.load(Ordering::SeqCst);
        let (w, h) = client_size(parent);
        let ch = current_chrome_height();
        let chrome = CHROME_HWND.load(Ordering::SeqCst);
        if chrome != 0 {
            unsafe {
                SetWindowPos(
                    chrome as HWND,
                    std::ptr::null_mut(),
                    0,
                    0,
                    w,
                    (ch + clamped).min(h.max(ch)),
                    SWP_NOACTIVATE,
                );
                apply_chrome_region(chrome as HWND, w, ch, clamped);
            }
        }
    }

    pub fn set_chrome_height(height: i32) {
        CHROME_HEIGHT.store(height, Ordering::SeqCst);
        let parent = PARENT_HWND.load(Ordering::SeqCst);
        layout_children(parent);
    }

    pub fn set_chrome_hwnd(hwnd: isize) {
        CHROME_HWND.store(hwnd, Ordering::SeqCst);
        let parent = PARENT_HWND.load(Ordering::SeqCst);
        layout_children(parent);
    }

    static IS_FULLSCREEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static HIDE_CHROME_FS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static WAS_MAXIMIZED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static PREV_RECT: std::sync::Mutex<Option<RECT>> = std::sync::Mutex::new(None);

    pub fn set_fullscreen(entering: bool, hide_chrome: bool) {
        let parent = PARENT_HWND.load(Ordering::SeqCst);
        if parent == 0 {
            return;
        }
        let hwnd = parent as HWND;
        let was_fs = IS_FULLSCREEN.load(Ordering::SeqCst);
        if entering == was_fs && HIDE_CHROME_FS.load(Ordering::SeqCst) == (entering && hide_chrome) {
            return;
        }
        HIDE_CHROME_FS.store(entering && hide_chrome, Ordering::SeqCst);
        CHROME_OVERLAY_EXTRA.store(0, Ordering::SeqCst);

        // Keep Windows DWM animations off so border/size snaps happen in 0ms
        set_dwm_transitions_disabled(hwnd, true);
        IN_FS_TRANSITION.store(true, Ordering::SeqCst);

        let mut fade_rect: Option<RECT> = None;
        unsafe {
            let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            let has_mon = GetMonitorInfoW(mon, &mut mi) != 0;
            if has_mon {
                fade_rect = Some(mi.rcMonitor);
            }

            // Cover the instant style/chrome swap behind a lightweight pass-through curtain
            if let Some(mr) = fade_rect {
                let start_alpha = if entering { 190 } else { 150 };
                let duration_ms = if entering { 125 } else { 110 };
                trigger_curtain_fade(mr, start_alpha, duration_ms);
            }

            let style = GetWindowLongW(hwnd, GWL_STYLE);
            if entering {
                if hide_chrome {
                    let chrome = CHROME_HWND.load(Ordering::SeqCst);
                    if chrome != 0 {
                        ShowWindow(chrome as HWND, SW_HIDE);
                    }
                }
                if !was_fs {
                    WAS_MAXIMIZED.store(IsZoomed(hwnd) != 0, Ordering::SeqCst);
                    let mut rc = RECT { left: 80, top: 60, right: 1420, bottom: 900 };
                    let _ = GetWindowRect(hwnd, &mut rc);
                    if let Ok(mut g) = PREV_RECT.lock() {
                        *g = Some(rc);
                    }
                }
                if has_mon {
                    SetWindowLongW(hwnd, GWL_STYLE, style & !(WS_OVERLAPPEDWINDOW as i32));
                    let mr = mi.rcMonitor;
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        mr.left,
                        mr.top,
                        mr.right - mr.left,
                        mr.bottom - mr.top,
                        SWP_NOOWNERZORDER | SWP_FRAMECHANGED | SWP_NOZORDER | SWP_NOCOPYBITS,
                    );
                    IS_FULLSCREEN.store(true, Ordering::SeqCst);
                }
            } else if was_fs {
                SetWindowLongW(hwnd, GWL_STYLE, style | (WS_OVERLAPPEDWINDOW as i32));
                if WAS_MAXIMIZED.load(Ordering::SeqCst) {
                    ShowWindow(hwnd, SW_MAXIMIZE);
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE
                            | SWP_NOSIZE
                            | SWP_NOOWNERZORDER
                            | SWP_FRAMECHANGED
                            | SWP_NOZORDER
                            | SWP_NOCOPYBITS,
                    );
                } else {
                    let rc = PREV_RECT.lock().ok().and_then(|g| *g).unwrap_or(RECT {
                        left: 80,
                        top: 60,
                        right: 1420,
                        bottom: 900,
                    });
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        rc.left,
                        rc.top,
                        (rc.right - rc.left).max(400),
                        (rc.bottom - rc.top).max(300),
                        SWP_NOOWNERZORDER | SWP_FRAMECHANGED | SWP_NOZORDER | SWP_NOCOPYBITS,
                    );
                }
                IS_FULLSCREEN.store(false, Ordering::SeqCst);
            }
        }
        IN_FS_TRANSITION.store(false, Ordering::SeqCst);
        // Layout chrome + active tab exactly once after the parent geometry has snapped
        layout_children(parent);
    }

    pub fn toggle_fullscreen() {
        let entering = !IS_FULLSCREEN.load(Ordering::SeqCst);
        set_fullscreen(entering, entering);
    }

    pub fn bring_to_front() {
        let parent = PARENT_HWND.load(Ordering::SeqCst);
        if parent != 0 {
            let hwnd = parent as HWND;
            unsafe {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
                );
                SetWindowPos(
                    hwnd,
                    HWND_NOTOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
                );
                BringWindowToTop(hwnd);
                SetForegroundWindow(hwnd);
            }
        }
    }

    pub fn focus_chrome() {
        let chrome = CHROME_HWND.load(Ordering::SeqCst);
        if chrome != 0 {
            unsafe {
                SetFocus(chrome as HWND);
            }
        }
    }

    pub fn focus_active_tab() {
        let active = ACTIVE_TAB_HWND.load(Ordering::SeqCst);
        if active != 0 {
            unsafe {
                SetFocus(active as HWND);
            }
        }
    }

    pub fn destroy_child_hwnd(hwnd: isize) {
        let parent = PARENT_HWND.load(Ordering::SeqCst);
        let chrome = CHROME_HWND.load(Ordering::SeqCst);
        if hwnd != 0 && hwnd != parent && hwnd != chrome {
            let _ = ACTIVE_TAB_HWND.compare_exchange(hwnd, 0, Ordering::SeqCst, Ordering::SeqCst);
            unsafe {
                ShowWindow(hwnd as HWND, SW_HIDE);
                let _ = DestroyWindow(hwnd as HWND);
            }
        }
    }

    pub fn hide_hwnd(hwnd: isize) {
        if hwnd != 0 {
            unsafe {
                ShowWindow(hwnd as HWND, SW_HIDE);
            }
        }
    }

    pub fn show_active_tab(hwnd: isize) {
        let prev = ACTIVE_TAB_HWND.swap(hwnd, Ordering::SeqCst);
        if prev != 0 && prev != hwnd {
            hide_hwnd(prev);
        }
        if hwnd != 0 {
            let parent = PARENT_HWND.load(Ordering::SeqCst);
            let (w, h) = client_size(parent);
            let ch = if HIDE_CHROME_FS.load(Ordering::SeqCst) { 0 } else { current_chrome_height() };
            unsafe {
                let _ = SetWindowPos(
                    hwnd as HWND,
                    std::ptr::null_mut(),
                    0,
                    ch,
                    w,
                    (h - ch).max(1),
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
                );
                ShowWindow(hwnd as HWND, SW_SHOW);
                SetFocus(hwnd as HWND);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn create_main_window(_show_bookmarks_bar: bool) -> isize { 0 }
    pub fn client_size(_parent_hwnd: isize) -> (i32, i32) { (1340, 840) }
    pub fn set_chrome_overlay_extra(_extra: i32) {}
    pub fn set_chrome_overlay_rect(_extra: i32, _rect: Option<(i32, i32, i32, i32)>) {}
    pub fn set_chrome_height(_height: i32) {}
    pub fn set_chrome_hwnd(_hwnd: isize) {}
    pub fn set_fullscreen(_entering: bool, _hide_chrome: bool) {}
    pub fn toggle_fullscreen() {}
    pub fn bring_to_front() {}
    pub fn focus_chrome() {}
    pub fn focus_active_tab() {}
    pub fn destroy_child_hwnd(_hwnd: isize) {}
    pub fn hide_hwnd(_hwnd: isize) {}
    pub fn show_active_tab(_hwnd: isize) {}
}

pub use imp::*;
