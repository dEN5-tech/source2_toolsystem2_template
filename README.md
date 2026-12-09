<p align="center">
  <img src="assets/icon.svg" alt="source2_toolsystem2_template icon" width="96" height="96" />
</p>

# source2_toolsystem2_template

Native **Source 2 Workshop Tool** plugin shim written in Rust, exposing Valve's `ToolSystem2_001` interface via the canonical `CreateInterface` DLL export.

This allows a Rust `cdylib` (`.dll`) to be discovered and loaded by Source 2 (`-tools`) as a first-class Workshop Tool alongside Hammer and VRAD—without external DLL injection.

## Project Structure

```text
source2_toolsystem2_template/
├── .github/
│   └── workflows/
│       └── ci.yml              # GitHub Actions CI (fmt, clippy, test, release build, doc)
├── assets/
│   └── icon.svg              # Minimalist SVG icon (S2 in window frame)
├── docs/
│   └── ARCHITECTURE.md         # ABI layout, lifecycle, and threading model
├── examples/
│   └── custom_plugin.rs      # Runnable ToolPlugin + export_tool_system! example
├── src/
│   ├── lib.rs                  # Crate root & public FFI re-exports
│   ├── tool_system.rs          # 17-slot ToolSystem2_001 vtable & CreateInterface export
│   ├── server.rs               # Control / RPC server & main-thread job queue
│   ├── cdp_server.rs           # Chrome DevTools Protocol (CDP) server for Panorama
│   ├── panorama_hook.rs        # Native Panorama hook lifecycle
│   ├── panorama_runtime.rs     # Panorama console log listener
│   └── settings_ui.rs          # Tool settings window trigger
├── tests/
│   └── create_interface.rs     # Integration tests for CreateInterface & vtable ABI
├── wiki/                     # Ready-to-publish GitHub Wiki pages
│   ├── Home.md
│   ├── _Sidebar.md
│   ├── Getting-Started.md
│   └── VTable-ABI.md
├── .gitignore
├── Cargo.toml
├── LICENSE
└── README.md
```

## Building

Requires Rust 1.85+ (Edition 2024).

```bash
# Debug build
cargo build

# Release DLL (target/release/source2_toolsystem2_template.dll)
cargo build --release

# Run tests
cargo test

# Run the custom plugin example
cargo run --example custom_plugin

# Generate API documentation
cargo doc --no-deps --open
```

## Installing into Source 2 Workshop Tools

1. Build the release DLL:
   ```bash
   cargo build --release
   ```
2. Copy `target/release/source2_toolsystem2_template.dll` to your Source 2 tools directory, for example:
   ```text
   game/bin/win64/tools/source2_toolsystem2_template.dll
   ```
3. Register the DLL (and optional button icon) in `game/bin/sdkenginetools.txt` under `m_EngineTools`:
   ```text
   {
       m_Name = "my_tool"
       m_FriendlyName = "My Source 2 Tool"
       m_Library = "tools/source2_toolsystem2_template.dll"
       m_ToolIcon = "game:tools/images/my_tool/appicon.png"
       m_bIsSecondaryTool = true
       m_bIsWorkshopItemTool = false
       m_LimitToMods = [  ]
       m_AssetTypes = [  ]
   }
   ```
4. Launch the game with `-tools`. The engine will load `m_Library` and call `CreateInterface("ToolSystem2_001", &rc)` (or `m_InterfaceName` if overridden).

## Documentation

- [GitHub Wiki](https://github.com/dEN5-tech/source2_toolsystem2_template/wiki) (source pages in [`wiki/`](wiki/))
- [Architecture & ABI Reference](docs/ARCHITECTURE.md)
- Rustdoc: run `cargo doc --no-deps --open`

## License

[MIT](LICENSE)
