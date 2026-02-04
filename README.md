# DNP3 Master Test Harness

DNP3 Master Test Harness using the [Stepfunc DNP3](https://stepfunc.io/products/libraries/dnp3/) Rust library. All master/channel/association/scans/logging settings are loaded from a TOML file. The tool waits for the outstation to be online before running tests and validates Class 0 / Class 1–3 / Unsolicited / Frozen / Device Attributes.

## Requirements

- Rust 1.70+ (install via [rustup](https://rustup.rs))
- Stepfunc DNP3 is non-commercial by default; see [Step Function I/O](https://stepfunc.io/contact/) for commercial licensing.

## Build

```bash
cargo build --release
```

Binary: `target/release/dnp3-master-test` (or `dnp3-master-test.exe` on Windows).

### Windows: "link.exe not found"

If you see **linker `link.exe` not found** (no Visual Studio Build Tools), use the GNU toolchain instead:

1. Add the GNU target and install MinGW-w64 (GCC in PATH):
   ```powershell
   rustup target add x86_64-pc-windows-gnu
   # Install MinGW: e.g. choco install mingw, or install MSYS2 and add its bin to PATH
   ```
2. Build with the GNU target:
   ```powershell
   cargo build --release --target x86_64-pc-windows-gnu
   ```
   The binary will be at `target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe`.

## Configuration

Edit `config.toml` (see example in repo). Key sections:

- **`[app]`** – name, `out_dir`, `report_file`
- **`[logging]`** – level, protocol, log file path
- **`[channel]`** – type (`tcp`|`tls`), endpoint (e.g. `127.0.0.1:20000`), timeouts
- **`[master]`** – master_address, decode_level, optional link/app timeouts
- **`[[associations]]`** – outstation address, enable_unsolicited, startup_integrity_classes
- **`[[scans]]`** – name, type (class0|class123), period_ms (0 = on-demand)
- **`[unsolicited]`**, **`[freeze]`**, **`[device_attributes]`** – test expectations

## Commands

- **Connect** – load config, start master TCP client, add association, wait until outstation is `Connected`, write `out/run.json`:
  ```bash
  dnp3-master-test --config config.toml connect
  ```

- **Run** – connect, then run a test suite and write `out/report.json`:
  ```bash
  dnp3-master-test --config config.toml run --suite core
  dnp3-master-test --config config.toml run --suite unsolicited
  dnp3-master-test --config config.toml run --suite freeze
  dnp3-master-test --config config.toml run --suite attributes
  ```

- **Export** – create a support bundle zip (config, report, run.json, logs, metadata):
  ```bash
  dnp3-master-test --config config.toml export --bundle out/bundle.zip
  ```

- **Serve** – start web UI server (connect, run suites, view logs, export bundle):
  ```bash
  dnp3-master-test --config config.toml serve --port 8080
  ```
  Then open http://localhost:8080

## Test Suites

- **core** – TC-01 Class 0 integrity, TC-02/03/04 Class 1/2/3 event polls, TC-10 robustness
- **unsolicited** – TC-06 enable + receive, TC-07 disable (negative)
- **freeze** – TC-08 frozen counters/analogs (Class 0 before/after)
- **attributes** – TC-09 device attributes read

## Outputs

- `out/run.json` – run metadata (config path, connection status, timestamps)
- `out/report.json` – test report (config summary, connection, test matrix, log file path)
- `out/dnp3.log` – protocol log when `[logging].protocol = true`
- `out/bundle.zip` – support bundle from `export --bundle`

## Exit codes

- 0 – success (e.g. connect online, run completed)
- 1 – OUTSTATION_NOT_REACHABLE
- 2 – CONFIG_ERROR
- 3 – run suite error
- 4 – export error

## Project layout

- `core/` – config loader, Stepfunc master channel/gate, association, test engine, report types
- `cli/` – binary `dnp3-master-test` (connect, run, export, serve)
- `cli/ui/` – web UI (single HTML page) for serve command
- `config.toml` – example TOML configuration
