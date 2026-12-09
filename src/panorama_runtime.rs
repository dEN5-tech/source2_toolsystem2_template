//! Panorama runtime helpers and console log listener management.

use std::sync::atomic::{AtomicBool, Ordering};

static LOG_LISTENER_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Registers the Panorama log listener.
pub fn register_log_listener() {
    LOG_LISTENER_ACTIVE.store(true, Ordering::SeqCst);
}

/// Unregisters the Panorama log listener.
pub fn unregister_log_listener() {
    LOG_LISTENER_ACTIVE.store(false, Ordering::SeqCst);
}

/// Returns whether the log listener is currently registered.
pub fn is_log_listener_active() -> bool {
    LOG_LISTENER_ACTIVE.load(Ordering::SeqCst)
}
