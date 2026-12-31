use std::sync::atomic::{AtomicU64, Ordering};

static ADS_BLOCKED: AtomicU64 = AtomicU64::new(0);
static RAM_MB: AtomicU64 = AtomicU64::new(0);

#[inline]
pub fn inc_ads_blocked() {
    ADS_BLOCKED.fetch_add(1, Ordering::Relaxed);
}

#[inline]
pub fn ads_blocked() -> u64 {
    ADS_BLOCKED.load(Ordering::Relaxed)
}

#[inline]
pub fn ram_mb() -> u64 {
    RAM_MB.load(Ordering::Relaxed)
}

pub fn start_ram_monitor() {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(4));
        loop {
            let mb = sample_swarm_ram_mb();
            if mb > 0 {
                RAM_MB.store(mb, Ordering::Relaxed);
            }
            std::thread::sleep(std::time::Duration::from_secs(10));
        }
    });
}

#[cfg(windows)]
mod win_stats {
    const TH32CS_SNAPPROCESS: u32 = 0x00000002;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const PROCESS_SET_QUOTA: u32 = 0x0100;
    const PROCESS_VM_READ: u32 = 0x0010;
    const INVALID_HANDLE_VALUE: isize = -1;

    // UTF-16 lowercase "swarm.exe"
    const SWARM_EXE_W: [u16; 9] = [
        b's' as u16, b'w' as u16, b'a' as u16, b'r' as u16, b'm' as u16,
        b'.' as u16, b'e' as u16, b'x' as u16, b'e' as u16,
    ];

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[repr(C)]
    struct ProcessMemoryCountersEx2 {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
        private_usage: usize,
        private_working_set_size: usize,
        shared_commit_usage: u64,
    }

    extern "system" {
        fn CreateToolhelp32Snapshot(dwFlags: u32, th32ProcessID: u32) -> isize;
        fn Process32FirstW(hSnapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(hSnapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> isize;
        fn K32EmptyWorkingSet(hProcess: isize) -> i32;
        fn K32GetProcessMemoryInfo(
            process: isize,
            ppsmem_counters: *mut ProcessMemoryCountersEx2,
            cb: u32,
        ) -> i32;
        fn CloseHandle(hObject: isize) -> i32;
    }

    #[inline]
    fn is_swarm_exe(buf: &[u16; 260]) -> bool {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        if len != SWARM_EXE_W.len() {
            return false;
        }
        buf[..len]
            .iter()
            .zip(SWARM_EXE_W.iter())
            .all(|(&a, &b)| {
                let lower = if (b'A' as u16..=b'Z' as u16).contains(&a) {
                    a + 32
                } else {
                    a
                };
                lower == b
            })
    }

    fn for_each_swarm_pid(mut f: impl FnMut(u32)) {
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE || snap == 0 {
                return;
            }
            let mut entry: ProcessEntry32W = std::mem::zeroed();
            entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    if is_swarm_exe(&entry.sz_exe_file) {
                        f(entry.th32_process_id);
                    }
                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
    }

    #[inline]
    fn exe_matches_ascii_ci(buf: &[u16; 260], target_lower: &str) -> bool {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let tb = target_lower.as_bytes();
        if len != tb.len() {
            return false;
        }
        buf[..len].iter().zip(tb.iter()).all(|(&a, &b)| {
            let lower = if (b'A' as u16..=b'Z' as u16).contains(&a) {
                a + 32
            } else {
                a
            };
            lower == (b as u16)
        })
    }

    pub fn is_any_process_running(names_lower: &[&str]) -> bool {
        if names_lower.is_empty() {
            return false;
        }
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE || snap == 0 {
                return false;
            }
            let mut found = false;
            let mut entry: ProcessEntry32W = std::mem::zeroed();
            entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    if names_lower.iter().any(|n| exe_matches_ascii_ci(&entry.sz_exe_file, n)) {
                        found = true;
                        break;
                    }
                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
            found
        }
    }

    pub fn trim_swarm_working_sets() {
        for_each_swarm_pid(|pid| unsafe {
            let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA, 0, pid);
            if hproc != 0 {
                let _ = K32EmptyWorkingSet(hproc);
                let _ = CloseHandle(hproc);
            }
        });
    }

    pub fn sample_swarm_ram_mb() -> u64 {
        let mut total_bytes: u64 = 0;
        for_each_swarm_pid(|pid| unsafe {
            let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid);
            if hproc != 0 {
                let mut pmc: ProcessMemoryCountersEx2 = std::mem::zeroed();
                pmc.cb = std::mem::size_of::<ProcessMemoryCountersEx2>() as u32;
                if K32GetProcessMemoryInfo(hproc, &mut pmc, pmc.cb) != 0
                    && pmc.private_working_set_size > 0
                {
                    total_bytes = total_bytes.saturating_add(pmc.private_working_set_size as u64);
                } else {
                    let ex_cb = (std::mem::size_of::<ProcessMemoryCountersEx2>() - 16) as u32;
                    pmc.cb = ex_cb;
                    if K32GetProcessMemoryInfo(hproc, &mut pmc, ex_cb) != 0 {
                        let bytes = if pmc.private_usage > 0 {
                            pmc.private_usage
                        } else {
                            pmc.working_set_size
                        };
                        total_bytes = total_bytes.saturating_add(bytes as u64);
                    }
                }
                let _ = CloseHandle(hproc);
            }
        });
        total_bytes / (1024 * 1024)
    }
}

#[cfg(windows)]
pub use win_stats::{is_any_process_running, trim_swarm_working_sets};
#[cfg(windows)]
use win_stats::sample_swarm_ram_mb;

#[cfg(not(windows))]
pub fn is_any_process_running(_names_lower: &[&str]) -> bool {
    false
}

#[cfg(not(windows))]
pub fn trim_swarm_working_sets() {}

#[cfg(not(windows))]
fn sample_swarm_ram_mb() -> u64 {
    0
}
