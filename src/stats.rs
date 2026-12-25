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
        let mut ticks: u32 = 0;
        loop {
            let mb = sample_swarm_ram_mb();
            if mb > 0 {
                RAM_MB.store(mb, Ordering::Relaxed);
            }
            ticks = ticks.wrapping_add(1);
            // Gently reclaim cold pages every 60s if working set climbs above 520 MB
            if ticks % 6 == 0 && mb >= 520 {
                trim_swarm_working_sets();
                std::thread::sleep(std::time::Duration::from_millis(250));
                let after = sample_swarm_ram_mb();
                if after > 0 {
                    RAM_MB.store(after, Ordering::Relaxed);
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(10));
        }
    });
}

#[cfg(windows)]
pub fn trim_swarm_working_sets() {
    const TH32CS_SNAPPROCESS: u32 = 0x00000002;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const PROCESS_SET_QUOTA: u32 = 0x0100;
    const INVALID_HANDLE_VALUE: isize = -1;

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

    extern "system" {
        fn CreateToolhelp32Snapshot(dwFlags: u32, th32ProcessID: u32) -> isize;
        fn Process32FirstW(hSnapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(hSnapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> isize;
        fn K32EmptyWorkingSet(hProcess: isize) -> i32;
        fn CloseHandle(hObject: isize) -> i32;
    }

    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap == 0 {
            return;
        }
        let mut entry: ProcessEntry32W = std::mem::zeroed();
        entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .sz_exe_file
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.sz_exe_file.len());
                let name = String::from_utf16_lossy(&entry.sz_exe_file[..len]).to_lowercase();
                if name == "swarm.exe" {
                    let hproc = OpenProcess(
                        PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                        0,
                        entry.th32_process_id,
                    );
                    if hproc != 0 {
                        let _ = K32EmptyWorkingSet(hproc);
                        let _ = CloseHandle(hproc);
                    }
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
}

#[cfg(not(windows))]
pub fn trim_swarm_working_sets() {}

#[cfg(windows)]
fn sample_swarm_ram_mb() -> u64 {
    use std::ffi::c_void;

    const TH32CS_SNAPPROCESS: u32 = 0x00000002;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const PROCESS_VM_READ: u32 = 0x0010;
    const INVALID_HANDLE_VALUE: isize = -1;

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
        fn K32GetProcessMemoryInfo(
            process: isize,
            ppsmem_counters: *mut ProcessMemoryCountersEx2,
            cb: u32,
        ) -> i32;
        fn CloseHandle(hObject: isize) -> i32;
    }

    let mut total_bytes: u64 = 0;
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap == 0 {
            return 0;
        }
        let mut entry: ProcessEntry32W = std::mem::zeroed();
        entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .sz_exe_file
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.sz_exe_file.len());
                let name = String::from_utf16_lossy(&entry.sz_exe_file[..len]).to_lowercase();
                if name == "swarm.exe" {
                    let hproc = OpenProcess(
                        PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ,
                        0,
                        entry.th32_process_id,
                    );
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
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
        let _ = std::ptr::null::<c_void>();
    }
    total_bytes / (1024 * 1024)
}

#[cfg(not(windows))]
fn sample_swarm_ram_mb() -> u64 {
    0
}
