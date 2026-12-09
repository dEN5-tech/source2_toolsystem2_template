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
   *(or `game/dota2_addons/<addon>/bin/win64/tools/` depending on your title/addon).*
3. Launch the game with `-tools`.
4. The engine enumerates DLLs in `tools/` and calls `CreateInterface("ToolSystem2_001", &rc)` to load the plugin.
