# Architecture & ABI Reference

## Overview

When a Source 2 title is launched with `-tools`, the tools host enumerates DLLs under `tools/*.dll` and probes each module via:

```c
void* CreateInterface(const char* pName, int* pReturnCode);
```

When `pName == "ToolSystem2_001"`, `source2-tool-rs` sets `*pReturnCode = 0` (`IFACE_OK`) and returns a pointer to a static `ToolSystem2Obj` whose first field is a pointer to the 17-slot `ToolSystem2VTable`.

## `ToolSystem2_001` VTable Layout

| Offset  | Slot | Method                  | Behavior in `source2-tool-rs` |
|---------|------|-------------------------|-------------------------------|
| `+0x00` | 0    | `connect`               | Returns `true` |
| `+0x08` | 1    | `disconnect`            | No-op |
| `+0x10` | 2    | `query_interface`       | Returns `null` |
| `+0x18` | 3    | `init`                  | Returns `1` (`INIT_OK`) |
| `+0x20` | 4    | `shutdown`              | Uninstalls hooks, stops CDP & server |
| `+0x28` | 5    | `reserved_28`           | Returns `null` |
| `+0x30` | 6    | `reserved_30`           | Returns `null` |
| `+0x38` | 7    | `get_app_system_tier`   | Returns `3` |
| `+0x40` | 8    | `reconnect`             | No-op |
| `+0x48` | 9    | `is_singleton`          | Returns `false` |
| `+0x50` | 10   | `get_build_type`        | Returns `2` |
| `+0x58` | 11   | `init_tool`             | Starts server/CDP/hooks once; opens settings on re-activation |
| `+0x60` | 12   | `process_tool_request`  | Opens settings UI |
| `+0x68` | 13   | `run_frame`             | Increments `FRAME_COUNT` & drains main-thread job queue |
| `+0x70` | 14   | `has_unsaved_changes`   | Returns `false` |
| `+0x78` | 15   | `reserved_78`           | Returns `null` |
| `+0x80` | 16   | `reserved_80`           | Returns `null` |

## Threading Model

- **Worker threads**: `server` and `cdp_server` handle network/IPC off the engine thread.
- **Main thread (`run_frame`)**: Engine-bound work is queued via `server::enqueue_main_thread_job` and executed safely on the game's main thread inside `ts_run_frame`.
