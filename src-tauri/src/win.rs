// Small Win32 / DXGI helpers, declared by hand to avoid pulling in the `windows` crate.
use std::ffi::c_void;

pub type Hwnd = isize;

#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumWindows(cb: unsafe extern "system" fn(Hwnd, isize) -> i32, lparam: isize) -> i32;
    fn IsWindowVisible(h: Hwnd) -> i32;
    fn IsIconic(h: Hwnd) -> i32;
    fn GetWindowTextW(h: Hwnd, buf: *mut u16, max: i32) -> i32;
    fn GetWindowLongPtrW(h: Hwnd, idx: i32) -> isize;
    fn GetWindow(h: Hwnd, cmd: u32) -> Hwnd;
    fn GetWindowThreadProcessId(h: Hwnd, pid: *mut u32) -> u32;
    fn ShowWindow(h: Hwnd, cmd: i32) -> i32;
    fn SetForegroundWindow(h: Hwnd) -> i32;
    fn IsWindow(h: Hwnd) -> i32;
    fn SetWindowDisplayAffinity(h: Hwnd, affinity: u32) -> i32;
}
#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmGetWindowAttribute(h: Hwnd, attr: u32, out: *mut c_void, size: u32) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn CloseHandle(h: isize) -> i32;
    fn QueryFullProcessImageNameW(h: isize, flags: u32, buf: *mut u16, size: *mut u32) -> i32;
}
#[link(name = "dxgi")]
unsafe extern "system" {
    fn CreateDXGIFactory1(riid: *const Guid, out: *mut *mut c_void) -> i32;
}

const GWL_EXSTYLE: i32 = -20;
const WS_EX_TOOLWINDOW: isize = 0x80;
const GW_OWNER: u32 = 4;
const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
const DWMWA_CLOAKED: u32 = 14;
const SW_RESTORE: i32 = 9;
const WDA_EXCLUDEFROMCAPTURE: u32 = 0x11;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

pub struct WindowEntry {
    pub hwnd: Hwnd,
    pub title: String,
    pub exe: String,
    pub minimized: bool,
}

fn exe_name(pid: u32) -> String {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h == 0 {
            return String::new();
        }
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 {
            return String::new();
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().unwrap_or_default().to_string()
    }
}

unsafe extern "system" fn collect(h: Hwnd, lparam: isize) -> i32 {
    let out = unsafe { &mut *(lparam as *mut Vec<WindowEntry>) };
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut c_void, 4);
        if IsWindowVisible(h) == 0
            || cloaked != 0
            || GetWindow(h, GW_OWNER) != 0
            || GetWindowLongPtrW(h, GWL_EXSTYLE) & WS_EX_TOOLWINDOW != 0
            || pid == std::process::id()
        {
            return 1;
        }
        let mut buf = [0u16; 512];
        let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
        if n > 0 {
            let title = String::from_utf16_lossy(&buf[..n as usize]);
            if title != "Program Manager" {
                out.push(WindowEntry { hwnd: h, title, exe: exe_name(pid), minimized: IsIconic(h) != 0 });
            }
        }
    }
    1
}

// Top-level app windows, roughly the Alt+Tab list.
pub fn list_windows() -> Vec<WindowEntry> {
    let mut out = Vec::new();
    unsafe { EnumWindows(collect, &mut out as *mut _ as isize) };
    out
}

// Restore if minimized and bring to the front, so it's visible for capture.
pub fn bring_to_front(h: Hwnd) -> Result<(), String> {
    unsafe {
        if IsWindow(h) == 0 {
            return Err("that window was closed — refresh the list".into());
        }
        if IsIconic(h) != 0 {
            ShowWindow(h, SW_RESTORE);
        }
        SetForegroundWindow(h);
    }
    Ok(())
}

// Visible bounds of a window in physical px (without the invisible resize border).
pub fn window_bounds(h: Hwnd) -> Option<Rect> {
    let mut r = Rect::default();
    let hr = unsafe {
        DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut Rect as *mut c_void, 16)
    };
    (hr == 0 && r.right > r.left && r.bottom > r.top).then_some(r)
}

// Hide a window from screen capture (Windows 10 2004+). Ignored on older systems.
pub fn exclude_from_capture(h: Hwnd) {
    unsafe { SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE) };
}

#[repr(C)]
pub struct Guid(u32, u16, u16, [u8; 8]);
const IID_IDXGI_FACTORY1: Guid = Guid(0x770aae78, 0xf26f, 0x4dba, [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87]);

#[repr(C)]
struct OutputDesc {
    device_name: [u16; 32],
    desktop: Rect,
    attached: i32,
    rotation: u32,
    monitor: isize,
}

// Nth entry of a COM object's vtable.
unsafe fn vfn(obj: *mut c_void, idx: usize) -> *const c_void {
    unsafe { *(*(obj as *const *const *const c_void)).add(idx) }
}
unsafe fn release(obj: *mut c_void) {
    unsafe {
        let f: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(vfn(obj, 2));
        f(obj);
    }
}

// Desktop rects of the default GPU's outputs, in the order ffmpeg's
// ddagrab `output_idx` uses (IDXGIAdapter::EnumOutputs on adapter 0).
pub fn dxgi_outputs() -> Vec<Rect> {
    let mut rects = Vec::new();
    unsafe {
        let mut factory: *mut c_void = std::ptr::null_mut();
        if CreateDXGIFactory1(&IID_IDXGI_FACTORY1, &mut factory) < 0 || factory.is_null() {
            return rects;
        }
        // IDXGIFactory1::EnumAdapters1 = vtable slot 12
        let enum_adapters: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
            std::mem::transmute(vfn(factory, 12));
        let mut adapter: *mut c_void = std::ptr::null_mut();
        if enum_adapters(factory, 0, &mut adapter) >= 0 && !adapter.is_null() {
            // IDXGIAdapter::EnumOutputs = slot 7
            let enum_outputs: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
                std::mem::transmute(vfn(adapter, 7));
            let mut i = 0;
            loop {
                let mut output: *mut c_void = std::ptr::null_mut();
                if enum_outputs(adapter, i, &mut output) < 0 || output.is_null() {
                    break;
                }
                // IDXGIOutput::GetDesc = slot 7
                let get_desc: unsafe extern "system" fn(*mut c_void, *mut OutputDesc) -> i32 =
                    std::mem::transmute(vfn(output, 7));
                let mut desc: OutputDesc = std::mem::zeroed();
                if get_desc(output, &mut desc) >= 0 {
                    rects.push(desc.desktop);
                }
                release(output);
                i += 1;
            }
            release(adapter);
        }
        release(factory);
    }
    rects
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHFileOperationW(op: *mut FileOp) -> i32;
}

#[repr(C)]
struct FileOp {
    hwnd: Hwnd,
    func: u32,
    from: *const u16,
    to: *const u16,
    flags: u16,
    aborted: i32,
    mappings: *mut c_void,
    title: *const u16,
}

// Move a file to the Recycle Bin instead of deleting it for good.
pub fn recycle(path: &std::path::Path) -> Result<(), String> {
    const FO_DELETE: u32 = 3;
    const FOF_SILENT: u16 = 0x4;
    const FOF_NOCONFIRMATION: u16 = 0x10;
    const FOF_ALLOWUNDO: u16 = 0x40;
    const FOF_NOERRORUI: u16 = 0x400;
    use std::os::windows::ffi::OsStrExt;
    // pFrom is a list of paths ending in a double NUL.
    let from: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut op = FileOp {
        hwnd: 0,
        func: FO_DELETE,
        from: from.as_ptr(),
        to: std::ptr::null(),
        flags: FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI,
        aborted: 0,
        mappings: std::ptr::null_mut(),
        title: std::ptr::null(),
    };
    match unsafe { SHFileOperationW(&mut op) } {
        0 if op.aborted == 0 => Ok(()),
        code => Err(format!("couldn't move {} to the Recycle Bin (error {code})", path.display())),
    }
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetWindowPos(h: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
}

// Re-assert topmost so the window sits above the (also topmost) taskbar.
pub fn raise_topmost(h: Hwnd) {
    const HWND_TOPMOST: Hwnd = -1;
    const SWP_NOSIZE: u32 = 0x1;
    const SWP_NOMOVE: u32 = 0x2;
    const SWP_SHOWWINDOW: u32 = 0x40;
    const SWP_NOACTIVATE: u32 = 0x10;
    unsafe { SetWindowPos(h, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOACTIVATE) };
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetPriorityClass(process: isize, class: u32) -> i32;
}

// Run a child process below normal priority, so the apps being recorded (a game, a
// video) keep their smoothness when the CPU is busy; dropping a capture frame is better
// than the source itself stuttering, which would end up in the recording anyway.
pub fn lower_priority(child: &std::process::Child) {
    use std::os::windows::io::AsRawHandle;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x4000;
    unsafe { SetPriorityClass(child.as_raw_handle() as isize, BELOW_NORMAL_PRIORITY_CLASS) };
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumDisplayMonitors(
        hdc: isize,
        clip: *const Rect,
        cb: unsafe extern "system" fn(isize, isize, *mut Rect, isize) -> i32,
        lparam: isize,
    ) -> i32;
}

// A display as Windows sees it: its HMONITOR and desktop rectangle in physical px.
#[derive(Clone, Copy, Debug)]
pub struct Monitor {
    pub handle: isize,
    pub rect: Rect,
}

unsafe extern "system" fn collect_monitor(h: isize, _dc: isize, r: *mut Rect, lparam: isize) -> i32 {
    // SAFETY: `lparam` is the `Vec<Monitor>` passed by `monitors` below, alive for the whole
    // enumeration, and `r` is a valid RECT supplied by EnumDisplayMonitors.
    unsafe {
        let out = &mut *(lparam as *mut Vec<Monitor>);
        out.push(Monitor { handle: h, rect: *r });
    }
    1
}

// Every display, independent of which GPU drives it (unlike DXGI outputs of one adapter).
pub fn monitors() -> Vec<Monitor> {
    let mut out: Vec<Monitor> = Vec::new();
    // SAFETY: the callback only writes into `out`, which outlives the call.
    unsafe { EnumDisplayMonitors(0, std::ptr::null(), collect_monitor, &mut out as *mut _ as isize) };
    out
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegSetKeyValueW(key: isize, subkey: *const u16, value: *const u16, kind: u32, data: *const c_void, len: u32) -> i32;
    fn RegGetValueW(key: isize, subkey: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut c_void, len: *mut u32) -> i32;
    fn RegDeleteKeyValueW(key: isize, subkey: *const u16, value: *const u16) -> i32;
}

const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as i32 as isize;
const GPU_PREFS: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

// The per-app GPU choice from Settings > System > Display > Graphics, if one is set for `exe`.
pub fn gpu_preference_set(exe: &std::path::Path) -> bool {
    let (key, name) = (wide(GPU_PREFS), wide(&exe.to_string_lossy()));
    const RRF_RT_REG_SZ: u32 = 0x2;
    let mut len = 0u32;
    // SAFETY: valid NUL-terminated strings; a null data pointer only queries the size.
    let rc = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), std::ptr::null_mut(), &mut len)
    };
    rc == 0
}

// Set `exe` to the power-saving GPU, as Settings > Graphics > "Power saving" does. On hybrid
// laptops that is the GPU driving the built-in display, the only one Desktop Duplication works from.
pub fn prefer_power_saving_gpu(exe: &std::path::Path) -> bool {
    const REG_SZ: u32 = 1;
    let (key, name, data) = (wide(GPU_PREFS), wide(&exe.to_string_lossy()), wide("GpuPreference=1;"));
    // SAFETY: valid NUL-terminated strings; `len` is the byte length of `data` including its NUL.
    let rc = unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, data.as_ptr() as *const c_void, (data.len() * 2) as u32)
    };
    rc == 0
}

pub fn clear_gpu_preference(exe: &std::path::Path) {
    let (key, name) = (wide(GPU_PREFS), wide(&exe.to_string_lossy()));
    // SAFETY: valid NUL-terminated strings.
    unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) };
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(attrs: *const c_void, name: *const u16) -> isize;
    fn SetInformationJobObject(job: isize, class: i32, info: *const c_void, len: u32) -> i32;
    fn AssignProcessToJobObject(job: isize, process: isize) -> i32;
}

// JOBOBJECT_BASIC_LIMIT_INFORMATION
#[repr(C)]
#[derive(Default)]
struct JobBasicLimits {
    per_process_user_time_limit: i64,
    per_job_user_time_limit: i64,
    limit_flags: u32,
    minimum_working_set_size: usize,
    maximum_working_set_size: usize,
    active_process_limit: u32,
    affinity: usize,
    priority_class: u32,
    scheduling_class: u32,
}

// JOBOBJECT_EXTENDED_LIMIT_INFORMATION (IO_COUNTERS is six u64s)
#[repr(C)]
#[derive(Default)]
struct JobExtendedLimits {
    basic: JobBasicLimits,
    io: [u64; 6],
    process_memory_limit: usize,
    job_memory_limit: usize,
    peak_process_memory_used: usize,
    peak_job_memory_used: usize,
}

// A job that kills its processes when its last handle closes. The handle is never closed
// by QClipz, so Windows closes it, and ends the processes, when QClipz exits for any reason.
fn kill_on_close_job() -> Option<isize> {
    static JOB: std::sync::OnceLock<Option<isize>> = std::sync::OnceLock::new();
    *JOB.get_or_init(|| {
        const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;
        const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x2000;
        // SAFETY: null attributes and name are allowed; `info` is a live, correctly sized
        // JOBOBJECT_EXTENDED_LIMIT_INFORMATION for the duration of the call.
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job == 0 {
                return None;
            }
            let mut info = JobExtendedLimits::default();
            info.basic.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = SetInformationJobObject(
                job,
                JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                &info as *const JobExtendedLimits as *const c_void,
                std::mem::size_of::<JobExtendedLimits>() as u32,
            );
            if ok == 0 {
                CloseHandle(job);
                return None;
            }
            Some(job)
        }
    })
}

// Tie a child process's lifetime to QClipz. Best effort: without it the child just outlives a crash.
pub fn kill_with_app(child: &std::process::Child) {
    use std::os::windows::io::AsRawHandle;
    if let Some(job) = kill_on_close_job() {
        // SAFETY: `job` is a valid job handle and the child's handle is open while `child` lives.
        unsafe { AssignProcessToJobObject(job, child.as_raw_handle() as isize) };
    }
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateRectRgn(l: i32, t: i32, r: i32, b: i32) -> isize;
    fn CombineRgn(dest: isize, a: isize, b: isize, mode: i32) -> i32;
    fn DeleteObject(obj: isize) -> i32;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn SetWindowRgn(h: Hwnd, rgn: isize, redraw: i32) -> i32;
}

// Clip a window to a hollow frame `thickness` px wide. Nothing of the window then sits
// over the area inside, so the desktop compositor doesn't have to blend it over the
// content being recorded (that cost smoothness with a transparent full-area window).
pub fn ring_region(h: Hwnd, width: i32, height: i32, thickness: i32) {
    const RGN_DIFF: i32 = 4;
    unsafe {
        let outer = CreateRectRgn(0, 0, width, height);
        let inner = CreateRectRgn(thickness, thickness, width - thickness, height - thickness);
        let ring = CreateRectRgn(0, 0, 0, 0);
        CombineRgn(ring, outer, inner, RGN_DIFF);
        DeleteObject(outer);
        DeleteObject(inner);
        // The system owns `ring` from here on.
        SetWindowRgn(h, ring, 1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn job_limits_match_win32_layout() {
        // sizeof(JOBOBJECT_BASIC_LIMIT_INFORMATION) / sizeof(JOBOBJECT_EXTENDED_LIMIT_INFORMATION) on x64.
        assert_eq!(std::mem::size_of::<super::JobBasicLimits>(), 64);
        assert_eq!(std::mem::size_of::<super::JobExtendedLimits>(), 144);
    }

    #[test]
    fn job_is_created() {
        assert!(super::kill_on_close_job().is_some());
    }
}
