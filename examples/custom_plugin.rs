//! Runnable example showing how to implement [`ToolPlugin`] and export
//! `CreateInterface` via [`export_tool_system!`].
//!
//! Run with:
//! ```bash
//! cargo run --example custom_plugin
//! ```

use std::ffi::CString;
use std::ptr::null;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use source2_toolsystem2_template::tool_system::IFACE_OK;
use source2_toolsystem2_template::{ToolPlugin, ToolSystem2Obj, export_tool_system};

/// Example plugin tracking active state, rendered frames, and UI requests.
#[derive(Default)]
pub struct MyCustomPlugin {
    active: AtomicBool,
    frame_ticks: AtomicU64,
    request_count: AtomicU64,
}

impl ToolPlugin for MyCustomPlugin {
    fn on_connect(&self) -> bool {
        println!("[MyCustomPlugin] on_connect");
        true
    }

    fn on_init(&self) -> i32 {
        println!("[MyCustomPlugin] on_init");
        1 // INIT_OK
    }

    fn on_init_tool(&self, tool_index: u8, already_inited: bool) -> bool {
        if !already_inited {
            self.active.store(true, Ordering::SeqCst);
            println!("[MyCustomPlugin] first init_tool (index={tool_index}) -> activated");
        } else {
            let count = self.request_count.fetch_add(1, Ordering::Relaxed) + 1;
            println!("[MyCustomPlugin] re-activated -> request_count={count}");
        }
        true
    }

    fn on_process_request(&self) {
        let count = self.request_count.fetch_add(1, Ordering::Relaxed) + 1;
        println!("[MyCustomPlugin] on_process_request -> request_count={count}");
    }

    fn on_run_frame(&self) {
        if self.active.load(Ordering::Relaxed) {
            let tick = self.frame_ticks.fetch_add(1, Ordering::Relaxed) + 1;
            println!("[MyCustomPlugin] on_run_frame -> tick={tick}");
        }
    }

    fn on_shutdown(&self) {
        self.active.store(false, Ordering::SeqCst);
        println!(
            "[MyCustomPlugin] on_shutdown (total ticks={}, requests={})",
            self.frame_ticks.load(Ordering::Relaxed),
            self.request_count.load(Ordering::Relaxed)
        );
    }
}

// Generates `#[unsafe(no_mangle)] pub unsafe extern "C" fn CreateInterface(...)`.
export_tool_system!(MyCustomPlugin);

fn main() {
    let iface_name = CString::new("ToolSystem2_001").expect("valid CString");
    let mut rc = -1;

    // Simulate Source 2 calling `CreateInterface("ToolSystem2_001", &rc)`.
    let raw = unsafe { CreateInterface(iface_name.as_ptr(), &mut rc) };
    assert_eq!(rc, IFACE_OK);
    assert!(!raw.is_null());

    let obj = raw.cast::<ToolSystem2Obj>();
    let vtable = unsafe { &*(*obj).vtable };

    assert!((vtable.connect)(obj, null()));
    assert_eq!((vtable.init)(obj), 1);

    // First activation starts the plugin; second activation acts as a UI trigger.
    assert!((vtable.init_tool)(obj, null(), 0));
    (vtable.run_frame)(obj);
    (vtable.run_frame)(obj);
    (vtable.run_frame)(obj);
    assert!((vtable.init_tool)(obj, null(), 0));
    (vtable.process_tool_request)(obj, null());
    (vtable.shutdown)(obj);
}
