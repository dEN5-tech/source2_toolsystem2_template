use std::ffi::CString;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::atomic::Ordering;

use source2_toolsystem2_template::tool_system::{IFACE_FAILED, IFACE_OK, INIT_OK};
use source2_toolsystem2_template::{
    CreateInterface, ToolSystem2Obj, ToolSystem2VTable, server, settings_ui,
};

#[test]
fn vtable_has_17_slots() {
    assert_eq!(size_of::<ToolSystem2VTable>(), 17 * size_of::<usize>());
}

#[test]
fn create_interface_rejects_null_and_unknown() {
    let mut rc = -1;
    let ptr = unsafe { CreateInterface(null(), &mut rc) };
    assert!(ptr.is_null());
    assert_eq!(rc, IFACE_FAILED);

    let unknown = CString::new("UnknownInterface_001").unwrap();
    let ptr = unsafe { CreateInterface(unknown.as_ptr(), &mut rc) };
    assert!(ptr.is_null());
    assert_eq!(rc, IFACE_FAILED);
}

#[test]
fn create_interface_returns_tool_system_and_runs_lifecycle() {
    let name = CString::new("ToolSystem2_001").unwrap();
    let mut rc = -1;
    let raw = unsafe { CreateInterface(name.as_ptr(), &mut rc) };

    assert_eq!(rc, IFACE_OK);
    assert!(!raw.is_null());

    let obj = raw.cast::<ToolSystem2Obj>();
    let vtable = unsafe { &*(*obj).vtable };

    assert!((vtable.connect)(obj, null()));
    assert_eq!((vtable.init)(obj), INIT_OK);
    assert_eq!((vtable.get_app_system_tier)(obj), 3);
    assert!(!(vtable.is_singleton)(obj));
    assert_eq!((vtable.get_build_type)(obj), 2);
    assert!(!(vtable.has_unsaved_changes)(obj));
    assert_eq!((vtable.query_interface)(obj, null()), null_mut());

    // First init_tool starts subsystems without opening settings UI.
    let before_open = settings_ui::open_count();
    assert!((vtable.init_tool)(obj, null(), 0));
    assert!(server::is_running());
    assert_eq!(settings_ui::open_count(), before_open);

    // Second init_tool opens settings UI.
    assert!((vtable.init_tool)(obj, null(), 0));
    assert_eq!(settings_ui::open_count(), before_open + 1);

    // Enqueue a main-thread job and run a frame.
    let before_frames = server::FRAME_COUNT.load(Ordering::Relaxed);
    server::enqueue_main_thread_job(|| {
        settings_ui::open_settings_window();
    });
    (vtable.run_frame)(obj);
    assert_eq!(
        server::FRAME_COUNT.load(Ordering::Relaxed),
        before_frames + 1
    );
    assert_eq!(settings_ui::open_count(), before_open + 2);

    // Shutdown cleans up.
    (vtable.shutdown)(obj);
    assert!(!server::is_running());
}
