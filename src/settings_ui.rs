//! Tool settings window management.

use std::sync::atomic::{AtomicUsize, Ordering};

static OPEN_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Opens or focuses the tool's settings window.
pub fn open_settings_window() {
    OPEN_COUNT.fetch_add(1, Ordering::Relaxed);
}

/// Returns the number of times [`open_settings_window`] has been invoked.
pub fn open_count() -> usize {
    OPEN_COUNT.load(Ordering::Relaxed)
}
