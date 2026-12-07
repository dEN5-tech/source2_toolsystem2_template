use std::ffi::CStr;
use std::os::raw::{c_char, c_void};
use std::ptr::null_mut;

/// Source 2 `CreateInterface` return codes.
pub const IFACE_OK: i32 = 0;
pub const IFACE_FAILED: i32 = 1;

/// Source 2 `IAppSystem::Init` status codes.
pub const INIT_FAILED: i32 = 0;
pub const INIT_OK: i32 = 1;

/// Source 2 `CreateInterfaceFn` pointer passed to `Connect` and `InitTool`.
pub type CreateInterfaceFn = *const c_void;

/// High-level trait for implementing a Source 2 Workshop Tools plugin.
///
/// Implement this trait on your own struct and pass it to [`export_tool_system!`].
pub trait ToolPlugin: Send + Sync + Default + 'static {
    /// Called when the app system connects to the engine's interface factory.
    fn on_connect(&mut self, _factory: CreateInterfaceFn) -> bool {
        true
    }

    /// Called during `IAppSystem::Init`. Return `true` for `INIT_OK`.
    fn on_init(&mut self) -> bool {
        true
    }

    /// Called when Workshop Tools activates this tool (`InitTool`).
    /// Note: may be invoked more than once (e.g. when the user clicks the tool icon).
    fn on_init_tool(&mut self, _factory: CreateInterfaceFn, _tool_index: u8) -> bool {
        true
    }

    /// Called when the host dispatches a tool request (e.g. re-opening or focusing the tool).
    fn on_tool_request(&mut self, _request: *const c_void) {}

    /// Called once per editor frame on the main thread.
    fn on_frame(&mut self) {}

    /// Return `true` if the tool has unsaved state before editor shutdown.
    fn has_unsaved_changes(&self) -> bool {
        false
    }

    /// Called during `IAppSystem::Shutdown`.
    fn on_shutdown(&mut self) {}
}

/// 17-slot C++ vtable layout for `ToolSystem2_001` (`+0x00` .. `+0x80`).
#[repr(C)]
pub struct ToolSystem2VTable {
    pub connect: extern "C" fn(*mut ToolSystem2Obj, CreateInterfaceFn) -> bool, // +0x00
    pub disconnect: extern "C" fn(*mut ToolSystem2Obj),                          // +0x08
    pub query_interface: extern "C" fn(*mut ToolSystem2Obj, *const c_char) -> *mut c_void, // +0x10
    pub init: extern "C" fn(*mut ToolSystem2Obj) -> i32,                         // +0x18
    pub shutdown: extern "C" fn(*mut ToolSystem2Obj),                            // +0x20
    pub reserved_28: extern "C" fn(*mut ToolSystem2Obj) -> *mut c_void,          // +0x28
    pub reserved_30: extern "C" fn(*mut ToolSystem2Obj) -> *mut c_void,          // +0x30
    pub get_app_system_tier: extern "C" fn(*mut ToolSystem2Obj) -> i32,          // +0x38
    pub reconnect: extern "C" fn(*mut ToolSystem2Obj, CreateInterfaceFn, *const c_char), // +0x40
    pub is_singleton: extern "C" fn(*mut ToolSystem2Obj) -> bool,                // +0x48
    pub get_build_type: extern "C" fn(*mut ToolSystem2Obj) -> i32,               // +0x50
    pub init_tool: extern "C" fn(*mut ToolSystem2Obj, CreateInterfaceFn, u8) -> bool, // +0x58
    pub process_tool_request: extern "C" fn(*mut ToolSystem2Obj, *const c_void), // +0x60
    pub run_frame: extern "C" fn(*mut ToolSystem2Obj),                           // +0x68
    pub has_unsaved_changes: extern "C" fn(*mut ToolSystem2Obj) -> bool,         // +0x70
    pub reserved_78: extern "C" fn(*mut ToolSystem2Obj) -> *mut c_void,          // +0x78
    pub reserved_80: extern "C" fn(*mut ToolSystem2Obj) -> *mut c_void,          // +0x80
}

#[repr(C)]
pub struct ToolSystem2Obj {
    pub vtable: *const ToolSystem2VTable,
}

unsafe impl Sync for ToolSystem2Obj {}

/// Helper used by [`export_tool_system!`] to match `"ToolSystem2_001"` in `CreateInterface`.
///
/// # Safety
/// `p_name` and `p_return_code` must follow the Source 2 `CreateInterface` C ABI contract.
pub unsafe fn dispatch_create_interface(
    p_name: *const c_char,
    p_return_code: *mut i32,
    obj_ptr: *mut ToolSystem2Obj,
) -> *mut c_void {
    if !p_name.is_null() {
        if let Ok(name) = CStr::from_ptr(p_name).to_str() {
            if name == "ToolSystem2_001" {
                if !p_return_code.is_null() {
                    *p_return_code = IFACE_OK;
                }
                return obj_ptr as *mut c_void;
            }
        }
    }
    if !p_return_code.is_null() {
        *p_return_code = IFACE_FAILED;
    }
    null_mut()
}

/// Generates the `ToolSystem2_001` vtable, singleton instance, and `CreateInterface` DLL export
/// for a type implementing [`ToolPlugin`].
#[macro_export]
macro_rules! export_tool_system {
    ($plugin_ty:ty) => {
        mod __tool_system_export {
            use super::*;
            use std::os::raw::{c_char, c_void};
            use std::ptr::null_mut;
            use std::sync::{Mutex, OnceLock};

            static PLUGIN: OnceLock<Mutex<$plugin_ty>> = OnceLock::new();

            fn with_plugin<R>(f: impl FnOnce(&mut $plugin_ty) -> R) -> R {
                let lock = PLUGIN.get_or_init(|| Mutex::new(<$plugin_ty>::default()));
                let mut guard = lock.lock().expect("plugin mutex poisoned");
                f(&mut guard)
            }

            extern "C" fn ts_connect(
                _this: *mut $crate::tool_system::ToolSystem2Obj,
                factory: $crate::tool_system::CreateInterfaceFn,
            ) -> bool {
                with_plugin(|p| p.on_connect(factory))
            }

            extern "C" fn ts_disconnect(_this: *mut $crate::tool_system::ToolSystem2Obj) {}

            extern "C" fn ts_query_interface(
                _this: *mut $crate::tool_system::ToolSystem2Obj,
                _name: *const c_char,
            ) -> *mut c_void {
                null_mut()
            }

            extern "C" fn ts_init(_this: *mut $crate::tool_system::ToolSystem2Obj) -> i32 {
                if with_plugin(|p| p.on_init()) {
                    $crate::tool_system::INIT_OK
                } else {
                    $crate::tool_system::INIT_FAILED
                }
            }

            extern "C" fn ts_shutdown(_this: *mut $crate::tool_system::ToolSystem2Obj) {
                with_plugin(|p| p.on_shutdown());
            }

            extern "C" fn ts_reserved_null(
                _this: *mut $crate::tool_system::ToolSystem2Obj,
            ) -> *mut c_void {
                null_mut()
            }

            extern "C" fn ts_get_app_system_tier(
                _this: *mut $crate::tool_system::ToolSystem2Obj,
            ) -> i32 {
                3 // APP_SYSTEM_TIER3_TOOLS
            }

            extern "C" fn ts_reconnect(
                _this: *mut $crate::tool_system::ToolSystem2Obj,
                _factory: $crate::tool_system::CreateInterfaceFn,
                _name: *const c_char,
            ) {
            }

            extern "C" fn ts_is_singleton(_this: *mut $crate::tool_system::ToolSystem2Obj) -> bool {
                false
            }

            extern "C" fn ts_get_build_type(_this: *mut $crate::tool_system::ToolSystem2Obj) -> i32 {
                2
            }

            extern "C" fn ts_init_tool(
                _this: *mut $crate::tool_system::ToolSystem2Obj,
                factory: $crate::tool_system::CreateInterfaceFn,
                tool_index: u8,
            ) -> bool {
                with_plugin(|p| p.on_init_tool(factory, tool_index))
            }

            extern "C" fn ts_process_tool_request(
                _this: *mut $crate::tool_system::ToolSystem2Obj,
                req: *const c_void,
            ) {
                with_plugin(|p| p.on_tool_request(req));
            }

            extern "C" fn ts_run_frame(_this: *mut $crate::tool_system::ToolSystem2Obj) {
                with_plugin(|p| p.on_frame());
            }

            extern "C" fn ts_has_unsaved_changes(
                _this: *mut $crate::tool_system::ToolSystem2Obj,
            ) -> bool {
                with_plugin(|p| p.has_unsaved_changes())
            }

            static TOOL_SYSTEM_VTABLE: $crate::tool_system::ToolSystem2VTable =
                $crate::tool_system::ToolSystem2VTable {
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

            static mut TOOL_SYSTEM_OBJ: $crate::tool_system::ToolSystem2Obj =
                $crate::tool_system::ToolSystem2Obj {
                    vtable: &TOOL_SYSTEM_VTABLE,
                };

            #[no_mangle]
            pub unsafe extern "C" fn CreateInterface(
                p_name: *const c_char,
                p_return_code: *mut i32,
            ) -> *mut c_void {
                $crate::tool_system::dispatch_create_interface(
                    p_name,
                    p_return_code,
                    &raw mut TOOL_SYSTEM_OBJ,
                )
            }
        }
    };
}
