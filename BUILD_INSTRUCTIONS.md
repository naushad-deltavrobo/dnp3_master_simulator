# Build Instructions - DNP3 Master Test Harness

## ✅ Current Status
- ✅ **Code compiles successfully!**
- ⚠️ **Need to install build tools (one-time setup)**

## Quick Start (Choose One Method)

### Method 1: Automated Setup (Easiest)

Run the installation script as **Administrator**:
```powershell
# Right-click PowerShell -> Run as Administrator
cd C:\DVAcode\dnp3master
.\install-mingw.ps1
```

This will:
1. Install MinGW-w64 via Chocolatey
2. Add Rust GNU target
3. Set up your environment

Then build:
```powershell
cargo build --release --target x86_64-pc-windows-gnu
```

### Method 2: Manual MinGW Setup

1. **Install Chocolatey** (if you don't have it):
```powershell
Set-ExecutionPolicy Bypass -Scope Process -Force
[System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072
iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))
```

2. **Install MinGW**:
```powershell
choco install mingw -y
```

3. **Add Rust target**:
```powershell
rustup target add x86_64-pc-windows-gnu
```

4. **Build**:
```powershell
cargo build --release --target x86_64-pc-windows-gnu
```

Binary location: `target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe`

### Method 3: MSYS2 (Alternative)

1. Download MSYS2 from https://www.msys2.org/
2. Install to `C:\msys64`
3. Open MSYS2 terminal:
```bash
pacman -S mingw-w64-x86_64-gcc
```
4. Add to Windows PATH: `C:\msys64\mingw64\bin`
5. In regular PowerShell:
```powershell
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

### Method 4: Visual Studio Build Tools (Larger Download)

1. Download from https://visualstudio.microsoft.com/downloads/
2. Install "Desktop development with C++" workload (~7GB)
3. Build without target specification:
```powershell
cargo build --release
```

Binary location: `target\release\dnp3-master-test.exe`

## Verification

After installation, verify GCC is available:
```powershell
gcc --version
```

Should output something like:
```
gcc (MinGW-W64 x86_64-posix-seh...) 13.2.0
```

## Running the Program

Once built, test the connection:
```powershell
# Using MinGW build
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml connect

# Using MSVC build
.\target\release\dnp3-master-test.exe --config config.toml connect
```

Run device attributes test:
```powershell
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite attributes
```

## Troubleshooting

### "gcc not found" after installing MinGW
- **Solution**: Restart your terminal/PowerShell
- The PATH environment variable needs to be reloaded

### "error calling dlltool"
- **Solution**: MinGW installation incomplete
- Try: `choco reinstall mingw -y`
- Or manually verify `C:\ProgramData\chocolatey\bin` is in PATH

### Still having issues?
1. Check if MinGW is in PATH:
```powershell
$env:PATH -split ';' | Select-String mingw
```

2. Manually add MinGW to PATH (if needed):
```powershell
$env:PATH += ";C:\ProgramData\mingw64\mingw64\bin"
```

3. Make it permanent via System Environment Variables:
   - Search "Environment Variables" in Windows
   - Edit "Path" under System variables
   - Add MinGW bin directory

## What Was Fixed

The code had compilation errors due to incorrect DNP3 API usage:
- ❌ Used `DeviceAttributeInfo` (doesn't exist)
- ❌ Used wrong `AnyAttribute` enum variants
- ✅ Fixed to use `HeaderInfo` from `dnp3::master`
- ✅ Fixed to use correct `AnyAttribute::Known(KnownAttribute)` pattern
- ✅ Properly handles all attribute types: String, UInt, Float, Bool, OctetString, DNP3Time, AttributeList

All code now compiles successfully! Only the build tools need to be installed.
