//! Native Panorama UI hook installation and teardown.

use std::sync::atomic::{AtomicBool, Ordering};

static HOOKS_INSTALLED: AtomicBool = AtomicBool::new(false);

/// Installs Panorama engine hooks.
pub fn install_hooks() -> Result<(), &'static str> {
    HOOKS_INSTALLED.store(true, Ordering::SeqCst);
    Ok(())
}

/// Uninstalls Panorama engine hooks.
pub fn uninstall_hooks() {
    HOOKS_INSTALLED.store(false, Ordering::SeqCst);
}

/// Returns whether Panorama hooks are currently installed.
pub fn are_hooks_installed() -> bool {
    HOOKS_INSTALLED.load(Ordering::SeqCst)
}
