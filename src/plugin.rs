//! Trait-based Source 2 `ToolSystem2_001` plugin SDK.
//!
//! Implement [`ToolPlugin`] for your own struct and invoke
//! [`export_tool_system!`] in your `cdylib` crate to expose `CreateInterface`
//! without writing any raw FFI boilerplate.

use std::cell::UnsafeCell;
use std::ffi::CStr;
use std::os::raw::{c_char, c_void};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::tool_system::{
    IFACE_FAILED, IFACE_OK, INIT_OK, TOOL_SYSTEM_INTERFACE_NAME, ToolSystem2Obj, ToolSystem2VTable,
};

/// High-level trait for implementing a custom Source 2 `ToolSystem2_001` plugin.
pub trait ToolPlugin: Send + Sync + 'static {
    /// Called during `IAppSystem::Connect`. Return `true` to accept connection.
    fn on_connect(&self) -> bool {
        true
    }

    /// Called during `IAppSystem::Disconnect`.
    fn on_disconnect(&self) {}

    /// Called during `IAppSystem::Init`. Return [`INIT_OK`] (`1`) on success.
    fn on_init(&self) -> i32 {
        INIT_OK
    }

    /// Called when the tool is activated (`ToolSystem2::InitTool`).
    ///
    /// `already_inited` is `false` on the first activation and `true` on subsequent calls.
    fn on_init_tool(&self, _tool_index: u8, _already_inited: bool) -> bool {
        true
    }

    /// Called when the host UI sends a tool request (`ToolSystem2::ProcessToolRequest`).
    fn on_process_request(&self) {}

    /// Called once per engine frame on the main thread (`ToolSystem2::RunFrame`).
    fn on_run_frame(&self) {}

    /// Called when the tool or engine shuts down (`ToolSystem2::Shutdown`).
    fn on_shutdown(&self) {}

    /// Report whether the tool has unsaved changes.
    fn has_unsaved_changes(&self) -> bool {
        false
    }

    /// Optional SVG icon markup for the Workshop Tools button
    /// (for example `Some(include_str!("../assets/icon.svg"))`).
    fn tool_icon_svg(&self) -> Option<&'static str> {
        None
    }
}

/// C++-ABI-compatible host object wrapping a [`ToolPlugin`] implementation.
#[repr(C)]
pub struct ToolSystemHost<P: ToolPlugin> {
    /// Must remain the first field so `*mut ToolSystemHost<P>` is ABI-compatible
    /// with `*mut ToolSystem2Obj`.
    pub obj: ToolSystem2Obj,
    plugin: P,
    inited: AtomicBool,
}

impl<P: ToolPlugin> ToolSystemHost<P> {
    /// Compile-time vtable specialized for `P`.
    pub const VTABLE: ToolSystem2VTable = ToolSystem2VTable {
        connect: host_connect::<P>,
        disconnect: host_disconnect::<P>,
        query_interface: host_query_interface,
        init: host_init::<P>,
        shutdown: host_shutdown::<P>,
        reserved_28: host_reserved_null,
        reserved_30: host_reserved_null,
        get_app_system_tier: host_get_app_system_tier,
        reconnect: host_reconnect,
        is_singleton: host_is_singleton,
        get_build_type: host_get_build_type,
        init_tool: host_init_tool::<P>,
        process_tool_request: host_process_request::<P>,
        run_frame: host_run_frame::<P>,
        has_unsaved_changes: host_has_unsaved_changes::<P>,
        reserved_78: host_reserved_null,
        reserved_80: host_reserved_null,
    };

    /// Creates a new host wrapping `plugin`.
    pub fn new(plugin: P) -> Self {
        Self {
            obj: ToolSystem2Obj {
                vtable: &Self::VTABLE,
            },
            plugin,
            inited: AtomicBool::new(false),
        }
    }

    /// Returns a reference to the inner plugin instance.
    pub fn plugin(&self) -> &P {
        &self.plugin
    }

    /// Returns the optional SVG icon markup provided by [`ToolPlugin::tool_icon_svg`].
    pub fn icon_svg(&self) -> Option<&'static str> {
        self.plugin.tool_icon_svg()
    }
}

/// Thread-safe interior-mutable wrapper for storing [`ToolSystemHost<P>`] in a `OnceLock`.
pub struct SyncHost<P: ToolPlugin>(UnsafeCell<ToolSystemHost<P>>);

// SAFETY: `ToolPlugin: Send + Sync`, and `ToolSystem2Obj::vtable` is immutable `'static`.
unsafe impl<P: ToolPlugin> Sync for SyncHost<P> {}
// SAFETY: `ToolPlugin: Send + Sync`.
unsafe impl<P: ToolPlugin> Send for SyncHost<P> {}

impl<P: ToolPlugin> SyncHost<P> {
    /// Wraps a [`ToolSystemHost<P>`] for static storage.
    pub fn new(host: ToolSystemHost<P>) -> Self {
        Self(UnsafeCell::new(host))
    }

    /// Returns the raw `*mut c_void` pointer to the embedded [`ToolSystem2Obj`].
    pub fn as_interface_ptr(&self) -> *mut c_void {
        self.0.get().cast::<c_void>()
    }
}

/// Helper called by [`export_tool_system!`] to implement `CreateInterface`.
///
/// # Safety
///
/// - `p_name`, if non-null, must point to a valid NUL-terminated C string.
/// - `p_return_code`, if non-null, must be valid for writing an `i32`.
pub unsafe fn dispatch_create_interface<P: ToolPlugin + Default>(
    slot: &std::sync::OnceLock<SyncHost<P>>,
    p_name: *const c_char,
    p_return_code: *mut i32,
) -> *mut c_void {
    if !p_name.is_null() {
        // SAFETY: Caller guarantees `p_name` is a valid NUL-terminated C string.
        if let Ok(name) = unsafe { CStr::from_ptr(p_name) }.to_str()
            && name == TOOL_SYSTEM_INTERFACE_NAME
        {
            if !p_return_code.is_null() {
                // SAFETY: Caller guarantees `p_return_code` is writable.
                unsafe { *p_return_code = IFACE_OK };
            }
            let host = slot.get_or_init(|| SyncHost::new(ToolSystemHost::new(P::default())));
            return host.as_interface_ptr();
        }
    }
    if !p_return_code.is_null() {
        // SAFETY: Caller guarantees `p_return_code` is writable.
        unsafe { *p_return_code = IFACE_FAILED };
    }
    null_mut()
}

/// Exports `CreateInterface` for a [`ToolPlugin`] + [`Default`] implementation.
///
/// # Example
///
/// ```rust
/// use source2_toolsystem2_template::{ToolPlugin, export_tool_system};
///
/// #[derive(Default)]
/// pub struct MyPlugin;
///
/// impl ToolPlugin for MyPlugin {
///     fn on_init_tool(&self, _tool_index: u8, _already_inited: bool) -> bool {
///         true
///     }
/// }
///
/// export_tool_system!(MyPlugin);
/// ```
#[macro_export]
macro_rules! export_tool_system {
    ($plugin_ty:ty) => {
        static __SOURCE2_TOOL_HOST: std::sync::OnceLock<$crate::plugin::SyncHost<$plugin_ty>> =
            std::sync::OnceLock::new();

        /// Source 2 `CreateInterface` export generated by `export_tool_system!`.
        ///
        /// # Safety
        ///
        /// Caller must pass valid C pointers according to the Source 2 `CreateInterface` ABI.
        #[allow(non_snake_case)]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn CreateInterface(
            p_name: *const std::os::raw::c_char,
            p_return_code: *mut i32,
        ) -> *mut std::os::raw::c_void {
            unsafe {
                $crate::plugin::dispatch_create_interface::<$plugin_ty>(
                    &__SOURCE2_TOOL_HOST,
                    p_name,
                    p_return_code,
                )
            }
        }
    };
}

/// # Safety
/// `this` must be a valid pointer to `ToolSystemHost<P>`.
unsafe fn host_ref<'a, P: ToolPlugin>(this: *mut ToolSystem2Obj) -> &'a ToolSystemHost<P> {
    // SAFETY: `ToolSystemHost<P>` is `#[repr(C)]` with `ToolSystem2Obj` at offset 0.
    unsafe { &*this.cast::<ToolSystemHost<P>>() }
}

extern "C" fn host_connect<P: ToolPlugin>(
    this: *mut ToolSystem2Obj,
    _factory: *const c_void,
) -> bool {
    unsafe { host_ref::<P>(this) }.plugin.on_connect()
}

extern "C" fn host_disconnect<P: ToolPlugin>(this: *mut ToolSystem2Obj) {
    unsafe { host_ref::<P>(this) }.plugin.on_disconnect();
}

extern "C" fn host_query_interface(
    _this: *mut ToolSystem2Obj,
    _name: *const c_char,
) -> *mut c_void {
    null_mut()
}

extern "C" fn host_init<P: ToolPlugin>(this: *mut ToolSystem2Obj) -> i32 {
    unsafe { host_ref::<P>(this) }.plugin.on_init()
}

extern "C" fn host_shutdown<P: ToolPlugin>(this: *mut ToolSystem2Obj) {
    let host = unsafe { host_ref::<P>(this) };
    host.plugin.on_shutdown();
    host.inited.store(false, Ordering::SeqCst);
}

extern "C" fn host_reserved_null(_this: *mut ToolSystem2Obj) -> *mut c_void {
    null_mut()
}

extern "C" fn host_get_app_system_tier(_this: *mut ToolSystem2Obj) -> i32 {
    3
}

extern "C" fn host_reconnect(
    _this: *mut ToolSystem2Obj,
    _factory: *const c_void,
    _name: *const c_char,
) {
}

extern "C" fn host_is_singleton(_this: *mut ToolSystem2Obj) -> bool {
    false
}

extern "C" fn host_get_build_type(_this: *mut ToolSystem2Obj) -> i32 {
    2
}

extern "C" fn host_init_tool<P: ToolPlugin>(
    this: *mut ToolSystem2Obj,
    _factory: *const c_void,
    tool_index: u8,
) -> bool {
    let host = unsafe { host_ref::<P>(this) };
    let already_inited = host.inited.swap(true, Ordering::SeqCst);
    host.plugin.on_init_tool(tool_index, already_inited)
}

extern "C" fn host_process_request<P: ToolPlugin>(this: *mut ToolSystem2Obj, _req: *const c_void) {
    unsafe { host_ref::<P>(this) }.plugin.on_process_request();
}

extern "C" fn host_run_frame<P: ToolPlugin>(this: *mut ToolSystem2Obj) {
    unsafe { host_ref::<P>(this) }.plugin.on_run_frame();
}

extern "C" fn host_has_unsaved_changes<P: ToolPlugin>(this: *mut ToolSystem2Obj) -> bool {
    unsafe { host_ref::<P>(this) }.plugin.has_unsaved_changes()
}
