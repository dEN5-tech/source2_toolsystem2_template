//! Minimal Rust `cdylib` template for the Source 2 `ToolSystem2_001` interface.
//!
//! # Disclaimer
//! This project is an independent, community-created interoperability template for
//! educational and research purposes. It is not affiliated with, endorsed by, or
//! derived from Valve Corporation source code. Use at your own risk.

pub mod tool_system;

use std::os::raw::c_void;
use tool_system::{CreateInterfaceFn, ToolPlugin};

/// Example plugin implementation. Replace or extend the methods below with your own logic
/// (such as a local RPC/IPC server, Qt window integration, or custom asset tooling).
#[derive(Default)]
pub struct ExamplePlugin {
    initialized: bool,
    frame_count: u64,
}

impl ToolPlugin for ExamplePlugin {
    fn on_connect(&mut self, _factory: CreateInterfaceFn) -> bool {
        true
    }

    fn on_init(&mut self) -> bool {
        true
    }

    fn on_init_tool(&mut self, _factory: CreateInterfaceFn, _tool_index: u8) -> bool {
        if !self.initialized {
            self.initialized = true;
            // Start background services here (e.g., HTTP/IPC server, logger, config loader).
        } else {
            // Subsequent calls occur when the user activates the tool in the editor UI.
        }
        true
    }

    fn on_tool_request(&mut self, _request: *const c_void) {
        // Handle tool activation / UI focus requests here.
    }

    fn on_frame(&mut self) {
        self.frame_count = self.frame_count.wrapping_add(1);
        // Drain main-thread job queues or tick editor integrations here.
    }

    fn on_shutdown(&mut self) {
        // Clean up background threads, sockets, or open windows here.
        self.initialized = false;
    }
}

export_tool_system!(ExamplePlugin);
