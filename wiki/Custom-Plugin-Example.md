# Custom Plugin Example

This page walks through [`examples/custom_plugin.rs`](https://github.com/dEN5-tech/source2_toolsystem2_template/blob/main/examples/custom_plugin.rs) and shows how to build your own Source 2 `ToolSystem2_001` DLL using `source2_toolsystem2_template` from `crates.io`.

## 1. Standalone `Cargo.toml` (for your own DLL)

Create a new library crate that depends on `source2_toolsystem2_template`:

```toml
[package]
name = "my_source2_plugin"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
source2_toolsystem2_template = "0.2.0"
```

## 2. Implementing `ToolPlugin`

Your plugin struct must implement `Default` + `ToolPlugin` (which requires `Send + Sync + 'static`):

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use source2_toolsystem2_template::{ToolPlugin, export_tool_system};

#[derive(Default)]
pub struct MyCustomPlugin {
    active: AtomicBool,
    frame_ticks: AtomicU64,
    request_count: AtomicU64,
}

impl ToolPlugin for MyCustomPlugin {
    fn on_init_tool(&self, _tool_index: u8, already_inited: bool) -> bool {
        if !already_inited {
            self.active.store(true, Ordering::SeqCst);
        } else {
            self.request_count.fetch_add(1, Ordering::Relaxed);
        }
        true
    }

    fn on_process_request(&self) {
        self.request_count.fetch_add(1, Ordering::Relaxed);
    }

    fn on_run_frame(&self) {
        if self.active.load(Ordering::Relaxed) {
            self.frame_ticks.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn on_shutdown(&self) {
        self.active.store(false, Ordering::SeqCst);
    }
}

export_tool_system!(MyCustomPlugin);
```

### How It Works Under the Hood

1. **`ToolPlugin` methods take `&self` (not `&mut self`)**:
   - The Source 2 engine can invoke callbacks from different threads or re-entrantly. Using atomics (`AtomicBool`, `AtomicU64`) or `Mutex`/`OnceLock` keeps interior state thread-safe without `static mut`.
2. **`already_inited` gating in `on_init_tool`**:
   - `ToolSystemHost<P>` tracks an internal `AtomicBool` (`inited`).
   - On the first `init_tool` call, `already_inited` is `false` — start your servers/hooks here.
   - On subsequent calls (e.g., clicking the tool button again), `already_inited` is `true` — open your settings/control UI instead of re-initializing.
3. **`export_tool_system!(MyCustomPlugin)`**:
   - Creates a `static OnceLock<SyncHost<MyCustomPlugin>>` and exports `#[unsafe(no_mangle)] pub unsafe extern "C" fn CreateInterface(...)`.
   - When Source 2 calls `CreateInterface("ToolSystem2_001", &rc)`, it lazily constructs `MyCustomPlugin::default()`, wraps it in `ToolSystemHost<MyCustomPlugin>` (whose first `#[repr(C)]` field is the 17-slot vtable pointer), sets `*rc = 0`, and returns the interface pointer.

## 3. Running the Example Locally

You can run the bundled simulation directly from this repository:

```bash
cargo run --example custom_plugin
```

Expected output:

```text
[MyCustomPlugin] on_connect
[MyCustomPlugin] on_init
[MyCustomPlugin] first init_tool (index=0) -> activated
[MyCustomPlugin] on_run_frame -> tick=1
[MyCustomPlugin] on_run_frame -> tick=2
[MyCustomPlugin] on_run_frame -> tick=3
[MyCustomPlugin] re-activated -> request_count=1
[MyCustomPlugin] on_process_request -> request_count=2
[MyCustomPlugin] on_shutdown (total ticks=3, requests=2)
```
