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
        SetWindowPos, SetWindowsHookExW, ShowWindow, UnhookWindowsHookEx, CW_USEDEFAULT, GWL_STYLE,
        HHOOK, HWND_NOTOPMOST, HWND_TOPMOST, ICON_BIG, ICON_SMALL, IDC_ARROW, IMAGE_ICON,
        LR_DEFAULTSIZE, LR_LOADFROMFILE, SWP_ASYNCWINDOWPOS, SWP_FRAMECHANGED, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_RESTORE, SW_SHOW,
        WH_KEYBOARD, WM_DESTROY, WM_ERASEBKGND, WM_SETICON, WM_SIZE, WNDCLASSW, WS_CLIPCHILDREN,
        WS_OVERLAPPEDWINDOW, WS_VISIBLE,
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
        fn BeginDeferWindowPos(n_num_windows: i32) -> isize;
        fn DeferWindowPos(
            hwin_pos_info: isize,
            hwnd: HWND,
            hwnd_insert_after: HWND,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: u32,
        ) -> isize;
        fn EndDeferWindowPos(hwin_pos_info: isize) -> i32;
    }

    const GWL_EXSTYLE_I32: i32 = -20;
    const WS_MAXIMIZE_I32: i32 = 0x0100_0000;
    const WS_CAPTION_I32: i32 = 0x00C0_0000;
    const WS_THICKFRAME_I32: i32 = 0x0004_0000;
    const WS_EX_DLGMODALFRAME_I32: i32 = 0x0000_0001;
    const WS_EX_WINDOWEDGE_I32: i32 = 0x0000_0100;
    const WS_EX_CLIENTEDGE_I32: i32 = 0x0000_0200;
    const WS_EX_STATICEDGE_I32: i32 = 0x0002_0000;
    const SWP_HIDEWINDOW_U32: u32 = 0x0080;
    static IN_FS_TRANSITION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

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
        let hook = KEY_HOOK.load(Ordering::Relaxed) as HHOOK;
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
            } else if !ctrl && !alt && !shift && vk == VK_ESCAPE && IS_FULLSCREEN.load(Ordering::Acquire) {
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
                // Skip SIZE_MINIMIZED (wparam == 1) so CEF isn't forced to resize to 200x200 when minimized
                if wparam != 1 && !IN_FS_TRANSITION.load(Ordering::Acquire) {
                    layout_children(hwnd as isize);
                }
                0
            }
            WM_DESTROY => {
                let hook = KEY_HOOK.swap(0, Ordering::AcqRel) as HHOOK;
                if !hook.is_null() {
                    let _ = UnhookWindowsHookEx(hook);
                }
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

    static LAST_GOOD_W: AtomicI32 = AtomicI32::new(1340);
    static LAST_GOOD_H: AtomicI32 = AtomicI32::new(840);

    pub fn client_size(parent_hwnd: isize) -> (i32, i32) {
        if parent_hwnd == 0 {
            return (
                LAST_GOOD_W.load(Ordering::Relaxed).max(200),
                LAST_GOOD_H.load(Ordering::Relaxed).max(200),
            );
        }
        unsafe {
            let hwnd = parent_hwnd as HWND;
            if IsIconic(hwnd) != 0 {
                return (
                    LAST_GOOD_W.load(Ordering::Relaxed).max(200),
                    LAST_GOOD_H.load(Ordering::Relaxed).max(200),
                );
            }
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if GetClientRect(hwnd, &mut rc) != 0 {
                let w = rc.right - rc.left;
                let h = rc.bottom - rc.top;
                if w >= 200 && h >= 200 {
                    LAST_GOOD_W.store(w, Ordering::Relaxed);
                    LAST_GOOD_H.store(h, Ordering::Relaxed);
                    return (w, h);
                }
            }
            (
                LAST_GOOD_W.load(Ordering::Relaxed).max(200),
                LAST_GOOD_H.load(Ordering::Relaxed).max(200),
            )
        }
    }

    pub fn layout_children(parent_hwnd: isize) {
        if parent_hwnd != 0 && unsafe { IsIconic(parent_hwnd as HWND) != 0 } {
            return;
        }
        let (w, h) = client_size(parent_hwnd);
        let hide_chrome = HIDE_CHROME_FS.load(Ordering::SeqCst);
        let ch = if hide_chrome { 0 } else { current_chrome_height() };
        let extra = if hide_chrome { 0 } else { CHROME_OVERLAY_EXTRA.load(Ordering::SeqCst).clamp(0, 360) };
        let active = ACTIVE_TAB_HWND.load(Ordering::SeqCst);
        let chrome = CHROME_HWND.load(Ordering::SeqCst);
        let count = (active != 0) as i32 + (chrome != 0) as i32;
        if count == 0 {
            return;
        }
        unsafe {
            let mut hdwp = BeginDeferWindowPos(count);
            if hdwp != 0 {
                if active != 0 {
                    hdwp = DeferWindowPos(
                        hdwp,
                        active as HWND,
                        std::ptr::null_mut(),
                        0,
                        ch,
                        w,
                        (h - ch).max(1),
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                if chrome != 0 && hdwp != 0 {
                    if hide_chrome {
                        hdwp = DeferWindowPos(
                            hdwp,
                            chrome as HWND,
                            std::ptr::null_mut(),
                            0,
                            0,
                            0,
                            0,
                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_HIDEWINDOW_U32,
                        );
                    } else {
                        hdwp = DeferWindowPos(
                            hdwp,
                            chrome as HWND,
                            std::ptr::null_mut(),
                            0,
                            0,
                            w,
                            (ch + extra).min(h.max(ch)),
                            SWP_NOACTIVATE | SWP_SHOWWINDOW,
                        );
                    }
                }
                if hdwp != 0 {
                    let _ = EndDeferWindowPos(hdwp);
                    return;
                }
            }
            // Fallback if DeferWindowPos fails
            if active != 0 {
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
            if chrome != 0 {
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
                let max_x = w.max(1);
                let max_y = (ch + extra).max(ch.max(1));
                let x1 = (rx - 2).clamp(0, max_x);
                let y1 = (ry - 2).clamp(0, max_y);
                let x2 = (rx + rw + 2).clamp(0, max_x);
                let y2 = (ry + rh + 2).clamp(0, max_y);
                if (x2 - x1) > 10 && (y2 - y1) > 10 {
                    let rgn_bar = CreateRectRgn(0, 0, max_x, ch.max(1));
                    let rgn_pop = CreateRoundRectRgn(x1, y1, x2, y2, 16, 16);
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
        }
        let _ = SetWindowRgn(chrome, 0, 1);
    }

    pub fn set_chrome_overlay_rect(extra: i32, rect: Option<(i32, i32, i32, i32)>) {
        let clamped = extra.clamp(0, 360);
        CHROME_OVERLAY_EXTRA.store(clamped, Ordering::SeqCst);
        if let Ok(mut g) = CHROME_OVERLAY_RECT.lock() {
            *g = if clamped > 0 { rect } else { None };
        }
        let parent = PARENT_HWND.load(Ordering::SeqCst);
        if parent != 0 && unsafe { IsIconic(parent as HWND) != 0 } {
            return;
        }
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

    #[derive(Clone, Copy)]
    struct SavedWindowInfo {
        maximized: bool,
        style: i32,
        ex_style: i32,
        window_rect: RECT,
    }

    static IS_FULLSCREEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static HIDE_CHROME_FS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static SAVED_WINDOW_INFO: std::sync::Mutex<Option<SavedWindowInfo>> = std::sync::Mutex::new(None);

    // Single-pass borderless fullscreen (Chromium/Edge style & ex_style masks without SC_RESTORE shrink bounce)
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
        IN_FS_TRANSITION.store(true, Ordering::SeqCst);

        unsafe {
            let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            let has_mon = GetMonitorInfoW(mon, &mut mi) != 0;

            if entering {
                let saved = if !was_fs {
                    let maximized = IsZoomed(hwnd) != 0;
                    let style = GetWindowLongW(hwnd, GWL_STYLE);
                    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE_I32);
                    let mut window_rect = RECT { left: 80, top: 60, right: 1420, bottom: 900 };
                    let _ = GetWindowRect(hwnd, &mut window_rect);
                    let info = SavedWindowInfo {
                        maximized,
                        style,
                        ex_style,
                        window_rect,
                    };
                    if let Ok(mut g) = SAVED_WINDOW_INFO.lock() {
                        *g = Some(info);
                    }
                    info
                } else {
                    SAVED_WINDOW_INFO.lock().ok().and_then(|g| *g).unwrap_or(SavedWindowInfo {
                        maximized: false,
                        style: GetWindowLongW(hwnd, GWL_STYLE),
                        ex_style: GetWindowLongW(hwnd, GWL_EXSTYLE_I32),
                        window_rect: RECT { left: 80, top: 60, right: 1420, bottom: 900 },
                    })
                };

                // Clear caption, thickframe, maximize flag, and extended frame edges in one pass (zero shrink bounce)
                SetWindowLongW(
                    hwnd,
                    GWL_STYLE,
                    saved.style & !(WS_CAPTION_I32 | WS_THICKFRAME_I32 | WS_MAXIMIZE_I32),
                );
                SetWindowLongW(
                    hwnd,
                    GWL_EXSTYLE_I32,
                    saved.ex_style
                        & !(WS_EX_DLGMODALFRAME_I32
                            | WS_EX_WINDOWEDGE_I32
                            | WS_EX_CLIENTEDGE_I32
                            | WS_EX_STATICEDGE_I32),
                );

                if has_mon {
                    let mr = mi.rcMonitor;
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        mr.left,
                        mr.top,
                        mr.right - mr.left,
                        mr.bottom - mr.top,
                        SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                    );
                }
                IS_FULLSCREEN.store(true, Ordering::SeqCst);
            } else if was_fs {
                let saved = SAVED_WINDOW_INFO.lock().ok().and_then(|g| *g).unwrap_or(SavedWindowInfo {
                    maximized: false,
                    style: (WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_VISIBLE) as i32,
                    ex_style: 0,
                    window_rect: RECT { left: 80, top: 60, right: 1420, bottom: 900 },
                });

                SetWindowLongW(hwnd, GWL_STYLE, saved.style);
                SetWindowLongW(hwnd, GWL_EXSTYLE_I32, saved.ex_style);

                if saved.maximized && has_mon {
                    let wr = mi.rcWork;
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        wr.left,
                        wr.top,
                        wr.right - wr.left,
                        wr.bottom - wr.top,
                        SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                    );
                } else {
                    let rc = saved.window_rect;
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        rc.left,
                        rc.top,
                        (rc.right - rc.left).max(400),
                        (rc.bottom - rc.top).max(300),
                        SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                    );
                }
                IS_FULLSCREEN.store(false, Ordering::SeqCst);
            }
        }
        IN_FS_TRANSITION.store(false, Ordering::SeqCst);
        layout_children(parent);
    }

    pub fn toggle_fullscreen() -> bool {
        let entering = !IS_FULLSCREEN.load(Ordering::SeqCst);
        set_fullscreen(entering, entering);
        entering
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
        if hwnd != 0 {
            let parent = PARENT_HWND.load(Ordering::SeqCst);
            let (w, h) = client_size(parent);
            let ch = if HIDE_CHROME_FS.load(Ordering::SeqCst) { 0 } else { current_chrome_height() };
            let target_h = (h - ch).max(1);
            unsafe {
                let mut needs_pos = true;
                if parent != 0 {
                    extern "system" {
                        fn ScreenToClient(
                            hwnd: HWND,
                            lp_point: *mut windows_sys::Win32::Foundation::POINT,
                        ) -> i32;
                    }
                    let mut wr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    if GetWindowRect(hwnd as HWND, &mut wr) != 0 {
                        let mut tl = windows_sys::Win32::Foundation::POINT {
                            x: wr.left,
                            y: wr.top,
                        };
                        if ScreenToClient(parent as HWND, &mut tl) != 0
                            && tl.x == 0
                            && tl.y == ch
                            && (wr.right - wr.left) == w
                            && (wr.bottom - wr.top) == target_h
                        {
                            needs_pos = false;
                        }
                    }
                }
                if needs_pos {
                    let _ = SetWindowPos(
                        hwnd as HWND,
                        std::ptr::null_mut(),
                        0,
                        ch,
                        w,
                        target_h,
                        SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
                    );
                }
                ShowWindow(hwnd as HWND, SW_SHOW);
                SetFocus(hwnd as HWND);
            }
        }
        if prev != 0 && prev != hwnd {
            hide_hwnd(prev);
        }
    }

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: isize,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> isize;
    }

    pub fn open_external_url(url: &str) {
        use std::sync::{Mutex, OnceLock};
        use std::time::{Duration, Instant};

        let trimmed = url.trim();
        if trimmed.is_empty() {
            return;
        }
        static LAST_LAUNCH: OnceLock<Mutex<Option<(String, Instant)>>> = OnceLock::new();
        let lock = LAST_LAUNCH.get_or_init(|| Mutex::new(None));
        if let Ok(mut guard) = lock.lock() {
            let now = Instant::now();
            if let Some((ref prev_url, prev_time)) = *guard {
                if prev_url == trimmed && now.duration_since(prev_time) < Duration::from_millis(1500) {
                    return;
                }
            }
            *guard = Some((trimmed.to_string(), now));
        }

        let target = trimmed.to_string();
        std::thread::spawn(move || {
            let op: Vec<u16> = "open\0".encode_utf16().collect();
            let file: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe {
                let _ = ShellExecuteW(
                    0,
                    op.as_ptr(),
                    file.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    1, // SW_SHOWNORMAL
                );
            }
        });
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn create_main_window(_show_bookmarks_bar: bool) -> isize { 0 }
    pub fn client_size(_parent_hwnd: isize) -> (i32, i32) { (1340, 840) }
    pub fn set_chrome_overlay_rect(_extra: i32, _rect: Option<(i32, i32, i32, i32)>) {}
    pub fn set_chrome_height(_height: i32) {}
    pub fn set_chrome_hwnd(_hwnd: isize) {}
    pub fn set_fullscreen(_entering: bool, _hide_chrome: bool) {}
    pub fn toggle_fullscreen() -> bool { false }
    pub fn bring_to_front() {}
    pub fn focus_chrome() {}
    pub fn focus_active_tab() {}
    pub fn destroy_child_hwnd(_hwnd: isize) {}
    pub fn hide_hwnd(_hwnd: isize) {}
    pub fn show_active_tab(_hwnd: isize) {}
    pub fn open_external_url(_url: &str) {}
}

pub use imp::*;
