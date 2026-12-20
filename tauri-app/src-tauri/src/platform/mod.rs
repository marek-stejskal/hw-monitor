// Platform-specific docking (AppBar / DOCK)
// Each platform module exposes the same trait.

#[cfg(target_os = "windows")]
mod windows_impl;
#[cfg(target_os = "linux")]
mod x11_impl;

pub struct DockHandle;

impl DockHandle {
    /// Create a new dock handle for the given window.
    /// On unsupported platforms this is a no-op.
    pub fn new() -> Self {
        Self
    }

    /// Register the window as a dock/strut (reserve space at the right edge).
    /// Call after the window is created and shown.
    pub fn dock(&self) {
        #[cfg(target_os = "windows")]
        windows_impl::dock();
        #[cfg(target_os = "linux")]
        x11_impl::dock();
    }

    /// Remove the dock/strut reservation.
    pub fn undock(&self) {
        #[cfg(target_os = "windows")]
        windows_impl::undock();
        #[cfg(target_os = "linux")]
        x11_impl::undock();
    }
}

impl Default for DockHandle {
    fn default() -> Self {
        Self::new()
    }
}