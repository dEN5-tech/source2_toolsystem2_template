# Source 2 `ToolSystem2_001` Rust Plugin Template

A minimal, zero-dependency Rust (`cdylib`) template demonstrating how to implement and export the Source 2 `ToolSystem2_001` interface via `CreateInterface` for Workshop Tools.

## Disclaimer

> **IMPORTANT:** This repository is an independent, community-created interoperability template provided strictly for **educational and research purposes**.
>
> - It is **not** affiliated with, sponsored by, or endorsed by Valve Corporation.
> - It contains **no** proprietary Valve source code, binaries, or game assets.
> - The `ToolSystem2_001` vtable layout is documented purely for interoperability with Workshop Tools on Windows x64 (`win64`).
> - **Use at your own risk.** Game updates may alter internal engine interfaces, ABI layouts, or loading behavior without notice. Do not use this template to violate any game's Terms of Service or EULA.

---

## How It Works

When Source 2 Workshop Tools (`-tools`) starts on Windows x64, the engine scans `game/bin/win64/tools/` for tool DLLs and queries their exported `CreateInterface` symbol for `"ToolSystem2_001"`.

This template provides:
1. **`ToolSystem2VTable`** ([`src/tool_system.rs`](src/tool_system.rs)) — the 17-slot C ABI vtable (`+0x00`..`+0x80`).
2. **`ToolPlugin` trait** — safe Rust lifecycle hooks (`on_connect`, `on_init`, `on_init_tool`, `on_tool_request`, `on_frame`, `has_unsaved_changes`, `on_shutdown`).
3. **`export_tool_system!(YourPlugin)` macro** — generates the static vtable, singleton object, and `CreateInterface` DLL export automatically.

## Prerequisites

- Windows x64 (`x86_64-pc-windows-msvc`)
- [Rust toolchain](https://rustup.rs/) (stable)
- Source 2 Workshop Tools installed (e.g., Dota 2 Workshop Tools)

## Quick Start

1. Build the release DLL:
   ```powershell
   cargo build --release
   ```
2. Copy the compiled DLL into your game's `tools/` directory:
   ```text
   <GameRoot>/game/bin/win64/tools/source2_toolsystem2_template.dll
   ```
3. Launch the game in Workshop Tools mode (`-tools`).
   The engine will automatically load the DLL via `CreateInterface("ToolSystem2_001")` without any external injector.

## Extending the Template

Open [`src/lib.rs`](src/lib.rs) and extend `ExamplePlugin` (or create your own struct implementing `ToolPlugin`):

- **`on_init_tool`**: Initialize background threads, local HTTP/IPC servers, or file loggers on first activation.
- **`on_tool_request`**: Respond when the user clicks or focuses the tool in the editor UI.
- **`on_frame`**: Runs once per editor frame on the main thread — ideal for draining cross-thread job queues safely.
- **`on_shutdown`**: Stop background threads and release resources cleanly before the editor exits.

## Limitations

- **Windows x64 (`win64`) + `-tools` only:** Standard game clients (without `-tools`) and Dedicated Servers do not load Workshop Tools plugins from `game/bin/win64/tools/`.
- **No built-in UI/engine bindings:** This template intentionally ships only the `ToolSystem2_001` interface so you can add your own dependencies (e.g., logging, RPC/MCP, or UI integrations) as needed.

## License

Dual-licensed under [MIT](LICENSE) or Apache-2.0.
