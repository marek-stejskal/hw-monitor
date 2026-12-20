// Windows AppBar docking
// Uses SHAppBarMessage to reserve space at the right edge of the screen.

use windows::Win32::UI::Shell::{
    SHAppBarMessage, APPBARDATA, ABM_NEW, ABM_REMOVE, ABM_SETPOS, ABM_QUERYPOS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_TOPMOST, SWP_NOACTIVATE, SetWindowPos,
};
use windows::Win32::Graphics::Gdi::MonitorFromWindow;
use windows::Win32::Foundation::HWND;
use std::sync::Mutex;
use std::ptr::null_mut;

const ABE_RIGHT: u32 = 2;

static DOCKED: Mutex<bool> = Mutex::new(false);

const STRIP_WIDTH: i32 = 220;

fn get_monitor_rect(hwnd: HWND) -> (i32, i32, i32, i32) {
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY) };
    if monitor.is_invalid() {
        return (0, 0, 1920, 1080); // fallback
    }
    let mut mi = MONITORINFO::default();
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    unsafe {
        let _ = GetMonitorInfoW(monitor, &mut mi);
    }
    let r = mi.rcMonitor;
    (r.left, r.top, r.right, r.bottom)
}

pub fn dock() {
    let mut docked = DOCKED.lock().unwrap();
    if *docked {
        return;
    }

    // Get the main window handle via a Tauri WebviewWindow
    // For simplicity we use a placeholder - in practice we need the actual hwnd
    let hwnd = HWND(null_mut());

    // Register as appbar
    let mut abd = APPBARDATA::default();
    abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
    abd.hWnd = hwnd;
    abd.uEdge = ABE_RIGHT;

    unsafe {
        SHAppBarMessage(ABM_NEW, &mut abd as *mut APPBARDATA);
    }

    // Query and set position
    let (left, top, right, bottom) = get_monitor_rect(hwnd);
    abd.rc.left = right - STRIP_WIDTH;
    abd.rc.top = top;
    abd.rc.right = right;
    abd.rc.bottom = bottom;

    unsafe {
        SHAppBarMessage(ABM_QUERYPOS, &mut abd as *mut APPBARDATA);
        abd.rc.left = abd.rc.right - STRIP_WIDTH;
        SHAppBarMessage(ABM_SETPOS, &mut abd as *mut APPBARDATA);
    }

    // Position the window
    unsafe {
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            abd.rc.left,
            abd.rc.top,
            abd.rc.right - abd.rc.left,
            abd.rc.bottom - abd.rc.top,
            SWP_NOACTIVATE,
        );
    }

    *docked = true;
}

pub fn undock() {
    let mut docked = DOCKED.lock().unwrap();
    if !*docked {
        return;
    }

    let hwnd = HWND(null_mut());
    let mut abd = APPBARDATA::default();
    abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
    abd.hWnd = hwnd;

    unsafe {
        SHAppBarMessage(ABM_REMOVE, &mut abd as *mut APPBARDATA);
    }

    *docked = false;
}