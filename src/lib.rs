//! Native Source 2 Workshop Tool plugin shim in Rust.
//!
//! This crate builds a `cdylib` (`.dll` on Windows) that implements Valve's
//! `ToolSystem2_001` app-system interface and exports [`CreateInterface`] so
//! Source 2 (`-tools`) can discover and load it as a first-class Workshop Tool.

pub mod cdp_server;
pub mod panorama_hook;
pub mod panorama_runtime;
pub mod plugin;
pub mod server;
pub mod settings_ui;
pub mod tool_system;

pub use plugin::{ToolPlugin, ToolSystemHost};
pub use tool_system::{CreateInterface, ToolSystem2Obj, ToolSystem2VTable};
