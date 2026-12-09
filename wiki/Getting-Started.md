# Getting Started

## Prerequisites

- **Rust 1.85+** (Edition 2024)
- **Windows** (`x86_64-pc-windows-msvc` target for Source 2 64-bit tools)

## Build & Test

```bash
# Check formatting and lints
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings

# Run integration tests
cargo test

# Build release DLL (target/release/source2_toolsystem2_template.dll)
cargo build --release

# Generate rustdoc
cargo doc --no-deps --open
```

## Installing into Source 2 Workshop Tools

1. Build the release DLL:
   ```bash
   cargo build --release
   ```
2. Copy `target/release/source2_toolsystem2_template.dll` into your Source 2 tools directory:
   ```text
   game/bin/win64/tools/source2_toolsystem2_template.dll
   ```
3. Register the tool and its Asset Browser button icon in `game/bin/sdkenginetools.txt` inside the `m_EngineTools` array:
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
   *(Place the icon file under `game/tools/images/my_tool/appicon.png` or `.ico`.)*
4. Launch the game with `-tools`.
5. The engine loads `m_Library` (relative to `game/bin/win64/`) and calls `CreateInterface("ToolSystem2_001", &rc)` (or `m_InterfaceName` if specified).
