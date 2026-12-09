# VTable & ABI Reference

## `CreateInterface` Export

Source 2 discovers app-systems and tools via the exported C function:

```c
void* CreateInterface(const char* pName, int* pReturnCode);
```

- When `pName == "ToolSystem2_001"`:
  - Sets `*pReturnCode = 0` (`IFACE_OK`) if `pReturnCode != NULL`.
  - Returns `&TOOL_SYSTEM_OBJ`, a `#[repr(C)]` struct whose first field is `*const ToolSystem2VTable`.
- Otherwise:
  - Sets `*pReturnCode = 1` (`IFACE_FAILED`) if `pReturnCode != NULL`.
  - Returns `NULL`.

## `ToolSystem2_001` 17-Slot VTable (`+0x00`..`+0x80`)

| Offset  | Slot | Method                  | Behavior |
|---------|------|-------------------------|----------|
| `+0x00` | 0    | `connect`               | Returns `true` |
| `+0x08` | 1    | `disconnect`            | No-op |
| `+0x10` | 2    | `query_interface`       | Returns `null` |
| `+0x18` | 3    | `init`                  | Returns `1` (`INIT_OK`) |
| `+0x20` | 4    | `shutdown`              | Uninstalls hooks, stops CDP & server, resets `TOOL_INITED` |
| `+0x28` | 5    | `reserved_28`           | Returns `null` |
| `+0x30` | 6    | `reserved_30`           | Returns `null` |
| `+0x38` | 7    | `get_app_system_tier`   | Returns `3` |
| `+0x40` | 8    | `reconnect`             | No-op |
| `+0x48` | 9    | `is_singleton`          | Returns `false` |
| `+0x50` | 10   | `get_build_type`        | Returns `2` |
| `+0x58` | 11   | `init_tool`             | First call: starts `server`, `cdp_server`, spawns `install_hooks`; subsequent calls: opens `settings_ui` |
| `+0x60` | 12   | `process_tool_request`  | Opens `settings_ui` |
| `+0x68` | 13   | `run_frame`             | Increments `FRAME_COUNT` and drains main-thread job queue |
| `+0x70` | 14   | `has_unsaved_changes`   | Returns `false` |
| `+0x78` | 15   | `reserved_78`           | Returns `null` |
| `+0x80` | 16   | `reserved_80`           | Returns `null` |

## Threading Model

- Background threads (`server`, `cdp_server`) handle IPC/network I/O off the engine thread.
- Any work that touches engine/Panorama state is enqueued via `server::enqueue_main_thread_job` and executed on the main thread inside `run_frame`.
