use std::sync::atomic::{AtomicIsize, Ordering};

pub const CHROME_HEIGHT: i32 = 82;

static PARENT_HWND: AtomicIsize = AtomicIsize::new(0);
static CHROME_HWND: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_TAB_HWND: AtomicIsize = AtomicIsize::new(0);

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::CreateSolidBrush;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, LoadCursorW, MoveWindow, RegisterClassW,
        ShowWindow, CW_USEDEFAULT, IDC_ARROW, SW_HIDE, SW_SHOW, WM_DESTROY, WM_SIZE, WNDCLASSW,
        WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
    };


    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: HWND,
            dw_attribute: u32,
            pv_attribute: *const core::ffi::c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    fn apply_dark_titlebar(hwnd: HWND) {
        unsafe {
            // DWMWA_USE_IMMERSIVE_DARK_MODE = 20
            let dark: i32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                20,
                &dark as *const i32 as *const core::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
            // DWMWA_CAPTION_COLOR = 35 (#0b0e14 -> COLORREF 0x00140E0B)
            let caption_color: u32 = 0x00140E0B;
            let _ = DwmSetWindowAttribute(
                hwnd,
                35,
                &caption_color as *const u32 as *const core::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
            // DWMWA_TEXT_COLOR = 36 (#f3f4f6 -> COLORREF 0x00F6F4F3)
            let text_color: u32 = 0x00F6F4F3;
            let _ = DwmSetWindowAttribute(
                hwnd,
                36,
                &text_color as *const u32 as *const core::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
            // DWMWA_BORDER_COLOR = 34 (#0b0e14)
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

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_SIZE => {
                layout_children(hwnd as isize);
                0
            }
            WM_DESTROY => {
                cef::quit_message_loop();
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    pub fn create_main_window() -> isize {
        unsafe {
            let hinstance = GetModuleHandleW(std::ptr::null());
            let class_name = wide("SwarmBrowserMainWindow");
            let title = wide("Swarm");
            // Dark #0d1017 background brush (COLORREF = 0x00BBGGRR)
            let bg_brush = CreateSolidBrush(0x00140E0B);

            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: std::ptr::null_mut(),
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
        let chrome = CHROME_HWND.load(Ordering::SeqCst);
        if chrome != 0 {
            unsafe {
                MoveWindow(chrome as HWND, 0, 0, w, CHROME_HEIGHT, 1);
            }
        }
        let active = ACTIVE_TAB_HWND.load(Ordering::SeqCst);
        if active != 0 {
            unsafe {
                MoveWindow(active as HWND, 0, CHROME_HEIGHT, w, (h - CHROME_HEIGHT).max(1), 1);
            }
        }
    }

    pub fn set_chrome_hwnd(hwnd: isize) {
        CHROME_HWND.store(hwnd, Ordering::SeqCst);
        let parent = PARENT_HWND.load(Ordering::SeqCst);
        layout_children(parent);
    }


    pub fn destroy_child_hwnd(hwnd: isize) {
        if hwnd != 0 {
            let _ = ACTIVE_TAB_HWND.compare_exchange(hwnd, 0, Ordering::SeqCst, Ordering::SeqCst);
            unsafe {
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
            unsafe {
                MoveWindow(hwnd as HWND, 0, CHROME_HEIGHT, w, (h - CHROME_HEIGHT).max(1), 1);
                ShowWindow(hwnd as HWND, SW_SHOW);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn create_main_window() -> isize { 0 }
    pub fn client_size(_parent_hwnd: isize) -> (i32, i32) { (1340, 840) }
    pub fn set_chrome_hwnd(_hwnd: isize) {}
    pub fn destroy_child_hwnd(_hwnd: isize) {}
    pub fn hide_hwnd(_hwnd: isize) {}
    pub fn show_active_tab(_hwnd: isize) {}
}

pub use imp::*;
