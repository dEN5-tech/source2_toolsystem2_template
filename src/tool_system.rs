//! Source 2 `ToolSystem2_001` FFI vtable, static singleton, and `CreateInterface` export.

use std::cell::UnsafeCell;
use std::ffi::CStr;
use std::os::raw::{c_char, c_void};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::server;
use crate::settings_ui;

/// Interface name requested by the Source 2 tools loader.
pub const TOOL_SYSTEM_INTERFACE_NAME: &str = "ToolSystem2_001";

/// `CreateInterface` return code indicating success (`IFACE_OK`).
pub const IFACE_OK: i32 = 0;

/// `CreateInterface` return code indicating failure (`IFACE_FAILED`).
pub const IFACE_FAILED: i32 = 1;

/// `IAppSystem::Init` return code indicating success (`INIT_OK`).
pub const INIT_OK: i32 = 1;

static TOOL_INITED: AtomicBool = AtomicBool::new(false);

/// 17-slot vtable matching Source 2 `ToolSystem2_001` (`+0x00`..`+0x80`).
#[repr(C)]
pub struct ToolSystem2VTable {
    /// `+0x00`: Connect this app-system to the engine interface factory.
    pub connect: extern "C" fn(*mut ToolSystem2Obj, *const c_void) -> bool,
    /// `+0x08`: Disconnect from the engine interface factory.
    pub disconnect: extern "C" fn(*mut ToolSystem2Obj),
    /// `+0x10`: Query a sub-interface by name.
    pub query_interface: extern "C" fn(*mut ToolSystem2Obj, *const c_char) -> *mut c_void,
    /// `+0x18`: Initialize the app-system (`INIT_OK = 1`).
    pub init: extern "C" fn(*mut ToolSystem2Obj) -> i32,
    /// `+0x20`: Tear down subsystems and unregister hooks.
    pub shutdown: extern "C" fn(*mut ToolSystem2Obj),
    /// `+0x28`: Reserved vtable slot.
    pub reserved_28: extern "C" fn(*mut ToolSystem2Obj) -> *mut c_void,
    /// `+0x30`: Reserved vtable slot.
    pub reserved_30: extern "C" fn(*mut ToolSystem2Obj) -> *mut c_void,
    /// `+0x38`: App-system initialization tier.
    pub get_app_system_tier: extern "C" fn(*mut ToolSystem2Obj) -> i32,
    /// `+0x40`: Reconnect to a new factory after hot-reload.
    pub reconnect: extern "C" fn(*mut ToolSystem2Obj, *const c_void, *const c_char),
    /// `+0x48`: Whether the engine should treat this as a strict singleton.
    pub is_singleton: extern "C" fn(*mut ToolSystem2Obj) -> bool,
    /// `+0x50`: Engine build-type identifier.
    pub get_build_type: extern "C" fn(*mut ToolSystem2Obj) -> i32,
    /// `+0x58`: Tool activation callback.
    pub init_tool: extern "C" fn(*mut ToolSystem2Obj, *const c_void, u8) -> bool,
    /// `+0x60`: Handle explicit tool requests from the host UI.
    pub process_tool_request: extern "C" fn(*mut ToolSystem2Obj, *const c_void),
    /// `+0x68`: Per-frame main-thread tick.
    pub run_frame: extern "C" fn(*mut ToolSystem2Obj),
    /// `+0x70`: Report whether the tool has unsaved document state.
    pub has_unsaved_changes: extern "C" fn(*mut ToolSystem2Obj) -> bool,
    /// `+0x78`: Reserved vtable slot.
    pub reserved_78: extern "C" fn(*mut ToolSystem2Obj) -> *mut c_void,
    /// `+0x80`: Reserved vtable slot.
    pub reserved_80: extern "C" fn(*mut ToolSystem2Obj) -> *mut c_void,
}

/// C++-compatible object layout whose first pointer-sized field is the vtable.
#[repr(C)]
pub struct ToolSystem2Obj {
    /// Pointer to the static [`ToolSystem2VTable`].
    pub vtable: *const ToolSystem2VTable,
}

/// Thread-safe static wrapper avoiding `static mut` UB in Rust 2024.
struct SyncToolSystemObj(UnsafeCell<ToolSystem2Obj>);

// SAFETY: `ToolSystem2Obj` only holds an immutable `*const ToolSystem2VTable`
// and lives for `'static`; the engine invokes vtable methods with `this`.
unsafe impl Sync for SyncToolSystemObj {}

extern "C" fn ts_connect(_this: *mut ToolSystem2Obj, _factory: *const c_void) -> bool {
    true
}

extern "C" fn ts_disconnect(_this: *mut ToolSystem2Obj) {}

extern "C" fn ts_query_interface(_this: *mut ToolSystem2Obj, _name: *const c_char) -> *mut c_void {
    null_mut()
}

extern "C" fn ts_init(_this: *mut ToolSystem2Obj) -> i32 {
    INIT_OK
}

extern "C" fn ts_shutdown(_this: *mut ToolSystem2Obj) {
    crate::panorama_hook::uninstall_hooks();
    crate::panorama_runtime::unregister_log_listener();
    crate::cdp_server::stop_cdp_server();
    server::stop_server();
    TOOL_INITED.store(false, Ordering::SeqCst);
}

extern "C" fn ts_reserved_null(_this: *mut ToolSystem2Obj) -> *mut c_void {
    null_mut()
}

extern "C" fn ts_get_app_system_tier(_this: *mut ToolSystem2Obj) -> i32 {
    3
}

extern "C" fn ts_reconnect(
    _this: *mut ToolSystem2Obj,
    _factory: *const c_void,
    _name: *const c_char,
) {
}

extern "C" fn ts_is_singleton(_this: *mut ToolSystem2Obj) -> bool {
    false
}

extern "C" fn ts_get_build_type(_this: *mut ToolSystem2Obj) -> i32 {
    2
}

extern "C" fn ts_init_tool(
    _this: *mut ToolSystem2Obj,
    _factory: *const c_void,
    _tool_index: u8,
) -> bool {
    if !TOOL_INITED.swap(true, Ordering::SeqCst) {
        server::start_server();
        crate::cdp_server::start_cdp_server();
        std::thread::spawn(|| {
            let _ = crate::panorama_hook::install_hooks();
        });
    } else {
        settings_ui::open_settings_window();
    }
    true
}

extern "C" fn ts_process_tool_request(_this: *mut ToolSystem2Obj, _req: *const c_void) {
    settings_ui::open_settings_window();
}

extern "C" fn ts_run_frame(_this: *mut ToolSystem2Obj) {
    server::FRAME_COUNT.fetch_add(1, Ordering::Relaxed);
    server::drain_jobs_on_main_thread();
}

extern "C" fn ts_has_unsaved_changes(_this: *mut ToolSystem2Obj) -> bool {
    false
}

static TOOL_SYSTEM_VTABLE: ToolSystem2VTable = ToolSystem2VTable {
    connect: ts_connect,
    disconnect: ts_disconnect,
    query_interface: ts_query_interface,
    init: ts_init,
    shutdown: ts_shutdown,
    reserved_28: ts_reserved_null,
    reserved_30: ts_reserved_null,
    get_app_system_tier: ts_get_app_system_tier,
    reconnect: ts_reconnect,
    is_singleton: ts_is_singleton,
    get_build_type: ts_get_build_type,
    init_tool: ts_init_tool,
    process_tool_request: ts_process_tool_request,
    run_frame: ts_run_frame,
    has_unsaved_changes: ts_has_unsaved_changes,
    reserved_78: ts_reserved_null,
    reserved_80: ts_reserved_null,
};

static TOOL_SYSTEM_OBJ: SyncToolSystemObj = SyncToolSystemObj(UnsafeCell::new(ToolSystem2Obj {
    vtable: &TOOL_SYSTEM_VTABLE,
}));

/// Source 2 `CreateInterface` export.
///
/// # Safety
///
/// - `p_name`, if non-null, must point to a valid NUL-terminated C string.
/// - `p_return_code`, if non-null, must be valid for writing a 4-byte `i32`.
#[allow(non_snake_case)]
#[cfg_attr(feature = "export-default", unsafe(no_mangle))]
pub unsafe extern "C" fn CreateInterface(
    p_name: *const c_char,
    p_return_code: *mut i32,
) -> *mut c_void {
    if !p_name.is_null() {
        // SAFETY: Caller guarantees `p_name` is a valid NUL-terminated C string.
        if let Ok(name) = unsafe { CStr::from_ptr(p_name) }.to_str()
            && name == TOOL_SYSTEM_INTERFACE_NAME
        {
            if !p_return_code.is_null() {
                // SAFETY: Caller guarantees `p_return_code` is writable when non-null.
                unsafe { *p_return_code = IFACE_OK };
            }
            return TOOL_SYSTEM_OBJ.0.get().cast::<c_void>();
        }
    }
    if !p_return_code.is_null() {
        // SAFETY: Caller guarantees `p_return_code` is writable when non-null.
        unsafe { *p_return_code = IFACE_FAILED };
    }
    null_mut()
}
