//! Chrome DevTools Protocol (CDP) server for inspecting Panorama UI.

use std::sync::atomic::{AtomicBool, Ordering};

static CDP_RUNNING: AtomicBool = AtomicBool::new(false);

/// Starts the CDP server.
pub fn start_cdp_server() {
    CDP_RUNNING.store(true, Ordering::SeqCst);
}

/// Stops the CDP server.
pub fn stop_cdp_server() {
    CDP_RUNNING.store(false, Ordering::SeqCst);
}

/// Returns whether the CDP server is currently active.
pub fn is_cdp_running() -> bool {
    CDP_RUNNING.load(Ordering::SeqCst)
}
