# source2_toolsystem2_template

Welcome to the **source2_toolsystem2_template** wiki!

This project is a native **Source 2 Workshop Tool** plugin template written in Rust, exposing Valve's `ToolSystem2_001` interface via the canonical `CreateInterface` DLL export.

## Pages

- [[Getting Started|Getting-Started]] — Building the DLL, installing into Source 2 (`-tools`), and running tests
- [[Custom Plugin Example|Custom-Plugin-Example]] — Step-by-step walkthrough of `ToolPlugin` and `export_tool_system!`
- [[VTable & ABI Reference|VTable-ABI]] — 17-slot `ToolSystem2_001` vtable layout, `CreateInterface` contract, and threading model

## Quick Links

- [Repository](https://github.com/dEN5-tech/source2_toolsystem2_template)
- [Cargo.toml](https://github.com/dEN5-tech/source2_toolsystem2_template/blob/main/Cargo.toml)
- [src/tool_system.rs](https://github.com/dEN5-tech/source2_toolsystem2_template/blob/main/src/tool_system.rs)
