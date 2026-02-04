# How to Run the DNP3 Master Test Harness

## Prerequisites

✅ **Rust 1.70+** is already installed (you have version 1.93.0)

For Windows, you need either:
- **Option A**: Visual Studio Build Tools (MSVC toolchain)
- **Option B**: MinGW-w64 (GNU toolchain) - easier and faster

## Step 1: Install Build Tools (Choose One)

### Option A: Install MinGW-w64 (Recommended for Windows)

Using Chocolatey (if you have it):
```powershell
choco install mingw
```

Or using MSYS2:
1. Download MSYS2 from https://www.msys2.org/
2. Install and add to PATH: `C:\msys64\mingw64\bin`
3. Open MSYS2 terminal and run:
   ```bash
   pacman -S mingw-w64-x86_64-gcc
   ```

Then add the GNU target to Rust:
```powershell
rustup target add x86_64-pc-windows-gnu
```

### Option B: Install Visual Studio Build Tools

Download and install from: https://visualstudio.microsoft.com/downloads/
- Select "Desktop development with C++"
- This is a large download (~7GB)

## Step 2: Build the Project

### If using MinGW-w64 (Option A):
```powershell
cd C:\DVAcode\dnp3master
cargo build --release --target x86_64-pc-windows-gnu
```

Binary will be at: `target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe`

### If using Visual Studio Build Tools (Option B):
```powershell
cd C:\DVAcode\dnp3master
cargo build --release
```

Binary will be at: `target\release\dnp3-master-test.exe`

## Step 3: Configure Your Outstation

Edit `config.toml` to match your DNP3 outstation settings:

```toml
[channel]
endpoint = "127.0.0.1:20000"  # Change IP and port to match your outstation

[master]
master_address = 2            # Master DNP3 address

[[associations]]
outstation_address = 1        # Outstation DNP3 address
```

## Step 4: Run the Program

### Test Connection
```powershell
# Using MinGW build
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml connect

# OR using MSVC build
.\target\release\dnp3-master-test.exe --config config.toml connect
```

Expected output:
```
connection: ONLINE
wrote out\run.json
```

### Run Test Suites

**Core Suite** (Class 0, Class 1-3 reads, robustness):
```powershell
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite core
```

**Unsolicited Suite** (enable/disable unsolicited):
```powershell
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite unsolicited
```

**Freeze Suite** (frozen counters/analogs):
```powershell
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite freeze
```

**Device Attributes Suite** (NEW - reads device attributes):
```powershell
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite attributes
```

### View Results
```powershell
# View test report
cat out\report.json

# View detailed logs
cat out\dnp3.log

# View run metadata
cat out\run.json
```

### Export Support Bundle
```powershell
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml export --bundle out\bundle.zip
```

Creates a zip file with:
- config.toml (redacted)
- report.json
- run.json
- dnp3.log
- metadata.txt

### Web UI Mode (Interactive)
```powershell
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml serve --port 8080
```

Then open browser to: http://localhost:8080

## Quick Start Example

```powershell
# 1. Make sure your DNP3 outstation is running on 127.0.0.1:20000

# 2. Build the project
cargo build --release --target x86_64-pc-windows-gnu

# 3. Test connection
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml connect

# 4. Run all test suites
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite core
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite unsolicited
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite freeze
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite attributes

# 5. View results
cat out\report.json
```

## Troubleshooting

### "linker `link.exe` not found"
→ Install MinGW-w64 and build with `--target x86_64-pc-windows-gnu`

### "error calling dlltool"
→ MinGW-w64 is not properly installed or not in PATH
→ Add `C:\msys64\mingw64\bin` to your PATH environment variable

### "OUTSTATION_NOT_REACHABLE"
→ Check that your outstation is running and listening
→ Verify IP address and port in config.toml
→ Check firewall settings
→ Try increasing `connect_timeout_ms` in config

### "CONFIG_ERROR"
→ Check config.toml syntax
→ Verify all required fields are present
→ Check file paths exist

### "No attributes returned"
→ Your outstation may not support device attributes
→ Try setting `device_attributes.enabled = false` in config.toml
→ Test will return Inconclusive instead of failing

## Creating an Alias (Optional)

For easier running, create a PowerShell alias:

```powershell
# Add to your PowerShell profile
Set-Alias dnp3test "C:\DVAcode\dnp3master\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe"

# Then you can run:
dnp3test --config config.toml connect
dnp3test --config config.toml run --suite attributes
```

## Exit Codes

- **0**: Success
- **1**: OUTSTATION_NOT_REACHABLE
- **2**: CONFIG_ERROR
- **3**: Run suite error
- **4**: Export error

## Next Steps

1. Review `config.toml` and adjust to your needs
2. Read `DEVICE_ATTRIBUTES_IMPLEMENTATION.md` for details on the new feature
3. Customize test expectations in config sections
4. Set up periodic scans if needed
5. Integrate into your CI/CD pipeline
