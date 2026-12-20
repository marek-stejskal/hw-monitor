// X11 DOCK window with _NET_WM_STRUT_PARTIAL
// Reserves space at the right edge (Linux Mint Cinnamon, MATE, Xfce, KDE on X11)

use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::protocol::xproto_helpers::*;
use std::sync::Mutex;

static DOCKED: Mutex<bool> = Mutex::new(false);

const STRUT_WIDTH: u32 = 220;

fn get_root_size() -> (u32, u32) {
    let (conn, _) = match x11rb::connect(None) {
        Ok(c) => c,
        Err(_) => return (1920, 1080),
    };
    let screen = &conn.setup().roots[0];
    (screen.width_in_pixels as u32, screen.height_in_pixels as u32)
}

pub fn dock() {
    let mut docked = DOCKED.lock().unwrap();
    if *docked {
        return;
    }

    let (root_width, root_height) = get_root_size();

    // In Tauri we access the raw window id via `window.hwnd()` or similar.
    // For now we use a setup callback approach - the actual window id is passed
    // from the Tauri command. This is a placeholder that works when called
    // with the correct window id from the main thread.
    //
    // The real implementation will be in the Tauri setup hook (lib.rs).

    *docked = true;
}

/// Set X11 DOCK struts for a given window ID.
/// Called from the Tauri setup with the actual native window handle.
pub fn set_strut(window_id: u32) {
    let (conn, screen_num) = match x11rb::connect(None) {
        Ok(c) => c,
        Err(_) => return,
    };
    let screen = &conn.setup().roots[screen_num as usize];
    let root_width = screen.width_in_pixels as u32;
    let root_height = screen.height_in_pixels as u32;

    let right = STRUT_WIDTH;
    let left_strut = 0u32;
    let right_strut = right;
    let top_strut = 0u32;
    let bottom_strut = 0u32;

    // _NET_WM_STRUT_PARTIAL: left, right, top, bottom, left_start_y, left_end_y,
    //                        right_start_y, right_end_y, top_start_x, top_end_x,
    //                        bottom_start_x, bottom_end_x
    let strut_partial: [u32; 12] = [
        left_strut,
        right_strut,
        top_strut,
        bottom_strut,
        0, 0,                       // left start/end y
        0, root_height,             // right start/end y
        0, 0,                       // top start/end x
        0, 0,                       // bottom start/end x
    ];

    // _NET_WM_STRUT (simple): left, right, top, bottom
    let strut: [u32; 4] = [left_strut, right_strut, top_strut, bottom_strut];

    let window = x11rb::protocol::xproto::Window::from(window_id);

    // Set window type to DOCK
    let atom_wm_type = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE").unwrap();
    let atom_dock = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_DOCK").unwrap();
    conn.change_property32(
        PropMode::Replace,
        window,
        atom_wm_type.reply().unwrap().atom,
        x11rb::protocol::xproto::AtomEnum::ATOM,
        &[atom_dock.reply().unwrap().atom],
    ).unwrap();

    // Set struts
    let atom_strut_partial = conn.intern_atom(false, b"_NET_WM_STRUT_PARTIAL").unwrap();
    conn.change_property32(
        PropMode::Replace,
        window,
        atom_strut_partial.reply().unwrap().atom,
        x11rb::protocol::xproto::AtomEnum::CARDINAL,
        &strut_partial,
    ).unwrap();

    let atom_strut = conn.intern_atom(false, b"_NET_WM_STRUT").unwrap();
    conn.change_property32(
        PropMode::Replace,
        window,
        atom_strut.reply().unwrap().atom,
        x11rb::protocol::xproto::AtomEnum::CARDINAL,
        &strut,
    ).unwrap();

    // Set desktop to all desktops
    let atom_desktop = conn.intern_atom(false, b"_NET_WM_DESKTOP").unwrap();
    conn.change_property32(
        PropMode::Replace,
        window,
        atom_desktop.reply().unwrap().atom,
        x11rb::protocol::xproto::AtomEnum::CARDINAL,
        &[0xFFFFFFFF],
    ).unwrap();

    // Set state: sticky, above, skip taskbar, skip pager
    let atom_state = conn.intern_atom(false, b"_NET_WM_STATE").unwrap();
    let atom_sticky = conn.intern_atom(false, b"_NET_WM_STATE_STICKY").unwrap();
    let atom_above = conn.intern_atom(false, b"_NET_WM_STATE_ABOVE").unwrap();
    let atom_skip_taskbar = conn.intern_atom(false, b"_NET_WM_STATE_SKIP_TASKBAR").unwrap();
    let atom_skip_pager = conn.intern_atom(false, b"_NET_WM_STATE_SKIP_PAGER").unwrap();

    conn.change_property32(
        PropMode::Replace,
        window,
        atom_state.reply().unwrap().atom,
        x11rb::protocol::xproto::AtomEnum::ATOM,
        &[
            atom_sticky.reply().unwrap().atom,
            atom_above.reply().unwrap().atom,
            atom_skip_taskbar.reply().unwrap().atom,
            atom_skip_pager.reply().unwrap().atom,
        ],
    ).unwrap();

    conn.flush().unwrap();
}

pub fn undock() {
    let mut docked = DOCKED.lock().unwrap();
    *docked = false;
}