//! AURA M0 probe.
//!
//! Commands:
//!   list             enumerate top-level windows of other processes
//!   watch <seconds>  track window create/show/foreground/destroy events
//!   touch            print touch, pen, and tablet-mode metrics
//!   devices [enum]   list present PnP devices (default enum: HID)
//!   all              all of the above except watch

use std::env;
use std::process::Command;
use std::time::{Duration, Instant};

use windows::core::{BOOL, PCWSTR, PWSTR};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_Device_ID_List_SizeW, CM_Get_Device_ID_ListW, CM_GETIDLIST_FILTER_ENUMERATOR,
    CM_GETIDLIST_FILTER_PRESENT, CR_SUCCESS,
};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::*;

fn utf16_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn boxed(hwnd: HWND) -> String {
    format!("{:#x}", hwnd.0 as usize)
}

fn process_name(pid: u32) -> String {
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return "?".into();
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let res = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        match res {
            Ok(()) => {
                let full = utf16_to_string(&buf[..len as usize]);
                full.rsplit('\\').next().unwrap_or(&full).to_string()
            }
            Err(_) => "?".into(),
        }
    }
}

#[derive(Clone)]
struct WinInfo {
    hwnd: HWND,
    title: String,
    class: String,
    pid: u32,
    exe: String,
}

/// Returns info for a window if it is a visible, titled, non-tool top-level window.
fn describe(hwnd: HWND) -> Option<WinInfo> {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() {
            return None;
        }
        if GetAncestor(hwnd, GA_ROOT) != hwnd {
            return None;
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        if (ex as u32 & WS_EX_TOOLWINDOW.0) != 0 {
            return None;
        }
        let mut tbuf = [0u16; 512];
        let tlen = GetWindowTextW(hwnd, &mut tbuf);
        if tlen <= 0 {
            return None;
        }
        let mut cbuf = [0u16; 256];
        let clen = GetClassNameW(hwnd, &mut cbuf);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        Some(WinInfo {
            hwnd,
            title: utf16_to_string(&tbuf[..tlen as usize]),
            class: utf16_to_string(&cbuf[..clen as usize]),
            pid,
            exe: process_name(pid),
        })
    }
}

unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let out = &mut *(lparam.0 as *mut Vec<WinInfo>);
    if let Some(info) = describe(hwnd) {
        out.push(info);
    }
    true.into()
}

fn list_windows() -> Vec<WinInfo> {
    let mut out: Vec<WinInfo> = Vec::new();
    unsafe {
        let _ = EnumWindows(
            Some(enum_proc),
            LPARAM(&mut out as *mut Vec<WinInfo> as isize),
        );
    }
    out
}

fn cmd_list() {
    let wins = list_windows();
    println!("{} top-level window(s)", wins.len());
    for w in wins {
        println!(
            "  {}  pid={:<6} {:<22} {:<28} {}",
            boxed(w.hwnd),
            w.pid,
            w.exe,
            w.class,
            w.title
        );
    }
}

fn event_name(event: u32) -> &'static str {
    match event {
        EVENT_OBJECT_CREATE => "CREATE",
        EVENT_OBJECT_DESTROY => "DESTROY",
        EVENT_OBJECT_SHOW => "SHOW",
        EVENT_OBJECT_HIDE => "HIDE",
        EVENT_SYSTEM_FOREGROUND => "FOREGROUND",
        _ => "OTHER",
    }
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    // OBJID_WINDOW == 0, and we only care about the window itself, not children.
    if id_object != 0 || id_child != 0 || hwnd.0.is_null() {
        return;
    }
    match describe(hwnd) {
        Some(info) => println!(
            "[{}] hwnd={} pid={} {} <{}> {}",
            event_name(event),
            boxed(hwnd),
            info.pid,
            info.exe,
            info.class,
            info.title
        ),
        None => {
            if event == EVENT_OBJECT_DESTROY || event == EVENT_OBJECT_HIDE {
                println!("[{}] hwnd={}", event_name(event), boxed(hwnd));
            }
        }
    }
}

fn cmd_watch(seconds: u64) {
    unsafe {
        let obj_hook = SetWinEventHook(
            EVENT_OBJECT_CREATE,
            EVENT_OBJECT_HIDE,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        let fg_hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        if obj_hook.is_invalid() || fg_hook.is_invalid() {
            println!("SetWinEventHook failed");
            return;
        }

        println!("watching window events for {} s ...", seconds);
        // A NULL-hwnd timer posts WM_TIMER to this thread and ends the loop.
        let timer = SetTimer(None, 0, (seconds * 1000) as u32, None);
        let start = Instant::now();
        let mut msg = MSG::default();
        loop {
            let r = GetMessageW(&mut msg, None, 0, 0);
            if !r.as_bool() || msg.message == WM_TIMER {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if timer != 0 {
            let _ = KillTimer(None, timer);
        }
        let _ = UnhookWinEvent(obj_hook);
        let _ = UnhookWinEvent(fg_hook);
        println!("watch ended after {:.1} s", start.elapsed().as_secs_f32());
    }
}

fn cmd_touch() {
    unsafe {
        let digitizer = GetSystemMetrics(SM_DIGITIZER);
        let max_touch = GetSystemMetrics(SM_MAXIMUMTOUCHES);
        let tablet_pc = GetSystemMetrics(SM_TABLETPC);
        // SM_CONVERTIBLESLATEMODE = 0x2003. 0 = slate, non-zero = laptop.
        let slate = GetSystemMetrics(SYSTEM_METRICS_INDEX(0x2003));
        let remote = GetSystemMetrics(SM_REMOTESESSION);
        println!("SM_DIGITIZER            = {:#x}", digitizer);
        println!("  integrated touch      = {}", digitizer & 0x01 != 0);
        println!("  external touch        = {}", digitizer & 0x02 != 0);
        println!("  integrated pen        = {}", digitizer & 0x04 != 0);
        println!("  external pen          = {}", digitizer & 0x08 != 0);
        println!("  multi input           = {}", digitizer & 0x40 != 0);
        println!("  ready                 = {}", digitizer & 0x80 != 0);
        println!("SM_MAXIMUMTOUCHES       = {}", max_touch);
        println!("SM_TABLETPC             = {}", tablet_pc);
        println!("SM_CONVERTIBLESLATEMODE = {} ({})", slate, if slate == 0 { "slate / tablet" } else { "laptop" });
        println!("SM_REMOTESESSION        = {}", remote);
    }
}

fn list_device_ids(filter: &str) -> Vec<String> {
    unsafe {
        let wf: Vec<u16> = filter.encode_utf16().chain(Some(0)).collect();
        let flags = CM_GETIDLIST_FILTER_PRESENT | CM_GETIDLIST_FILTER_ENUMERATOR;
        let mut len = 0u32;
        let filter_ptr = PCWSTR(wf.as_ptr());
        if CM_Get_Device_ID_List_SizeW(&mut len, filter_ptr, flags) != CR_SUCCESS || len == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u16; len as usize];
        if CM_Get_Device_ID_ListW(filter_ptr, &mut buf, flags) != CR_SUCCESS {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut start = 0usize;
        for i in 0..buf.len() {
            if buf[i] == 0 {
                if i > start {
                    out.push(String::from_utf16_lossy(&buf[start..i]));
                }
                start = i + 1;
            }
        }
        out
    }
}

fn cmd_devices(filter: &str) {
    let ids = list_device_ids(filter);
    println!("present {} devices: {}", filter, ids.len());
    for id in ids {
        println!("  {}", id);
    }
}

fn cmd_all() {
    cmd_touch();
    println!();
    cmd_devices("HID");
    println!();
    cmd_devices("USB");
    println!();
    cmd_list();
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("list") => cmd_list(),
        Some("watch") => {
            let secs = args
                .get(2)
                .and_then(|s| s.parse().ok())
                .unwrap_or(8);
            cmd_watch(secs);
        }
        Some("touch") => cmd_touch(),
        Some("devices") => cmd_devices(args.get(2).map(String::as_str).unwrap_or("HID")),
        Some("all") | None => cmd_all(),
        Some(other) => {
            println!("unknown command: {}", other);
            println!("usage: aura-probe [list|watch <sec>|touch|devices [enum]|all]");
        }
    }
}

// Keeps `Command` in scope for the watch demo helper used in the test plan.
#[allow(dead_code)]
fn open_notepad() {
    let _ = Command::new("notepad.exe").spawn();
    let _ = Duration::from_secs(1);
}
