# AGENTS.md

This file provides guidance to WARP (warp.dev) when working with code in this repository.

## Build Commands

This is a Rust workspace with two crates: `core/` (library) and `cli/` (binary).

```powershell
# Standard build (requires Visual Studio Build Tools or MinGW)
cargo build --release

# Windows without VS Build Tools - use GNU toolchain
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

Binary locations:
- MSVC: `target/release/dnp3-master-test.exe`
- GNU: `target/x86_64-pc-windows-gnu/release/dnp3-master-test.exe`

## Running the Tool

```powershell
# Test connection to outstation
dnp3-master-test --config config.toml connect

# Run test suites (core, unsolicited, freeze, attributes)
dnp3-master-test --config config.toml run --suite core
dnp3-master-test --config config.toml run --suite attributes

# Export support bundle
dnp3-master-test --config config.toml export --bundle out/bundle.zip

# Start web UI
dnp3-master-test --config config.toml serve --port 8080
```

## Architecture

### Workspace Structure
- **`core/`** (`dnp3-master-test-core`) - Library crate containing all DNP3 logic
- **`cli/`** (`dnp3-master-test`) - Binary crate with CLI and web UI

### Core Library Modules (`core/src/`)
- `config.rs` - TOML configuration parsing with `#[serde(deny_unknown_fields)]` for strict validation
- `channel.rs` - Stepfunc DNP3 master TCP channel creation (`spawn_master_tcp_client_2`)
- `gate.rs` - Connection state listener using `tokio::sync::watch` for async state tracking
- `association.rs` - Association configuration, read handlers, and the `DeviceAttributeReadHandler` for TC-09
- `tests.rs` - Test engine implementing TC-01 through TC-10
- `report.rs` - JSON report types (`RunMetadata`, `TestReport`, `TestCaseResult`)

### Key Dependencies
- `dnp3 = "1.6"` - [Stepfunc DNP3](https://stepfunc.io/products/libraries/dnp3/) library (non-commercial by default)
- `axum = "0.7"` - Web UI server for `serve` command
- `clap = "4"` - CLI argument parsing with derive macros

### DNP3 API Patterns
The codebase uses Stepfunc's callback-based architecture:
- `ReadHandler` trait - Implement `begin_fragment`, `end_fragment`, and type-specific handlers like `handle_device_attribute`
- `AssociationInformation` trait - Track task lifecycle (`task_start`, `task_success`, `task_fail`, `unsolicited_response`)
- `Listener<ClientState>` trait - Monitor connection state changes via `gate::StateListener`

Example pattern for device attributes:
```rust path=null start=null
impl ReadHandler for DeviceAttributeReadHandler {
    fn handle_device_attribute(&mut self, info: HeaderInfo, attr: AnyAttribute) {
        // Process attribute using AnyAttribute::Known(KnownAttribute::*) pattern
    }
}
```

### Test Cases
- **TC-01**: Class 0 Integrity (static data)
- **TC-02/03/04**: Class 1/2/3 Event Polls
- **TC-06**: Unsolicited Enable + Receive
- **TC-07**: Disable Unsolicited (manual/negative)
- **TC-08**: Frozen Counters/Analogs
- **TC-09**: Device Attributes Read
- **TC-10**: Robustness/Reconnect

### Configuration
All settings are in `config.toml` with sections: `[app]`, `[logging]`, `[channel]`, `[master]`, `[[associations]]`, `[[scans]]`, `[unsolicited]`, `[freeze]`, `[device_attributes]`.

### Output Files
- `out/run.json` - Connection metadata
- `out/report.json` - Test results
- `out/dnp3.log` - Protocol log (when `logging.protocol = true`)

## Exit Codes
- 0: Success
- 1: OUTSTATION_NOT_REACHABLE
- 2: CONFIG_ERROR
- 3: Run suite error
- 4: Export error
