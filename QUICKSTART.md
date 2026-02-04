# Quick Start Guide - Build and Run with Web UI

## Step-by-Step Instructions

### Step 1: Build the Project (One-Time Setup)

Open PowerShell and navigate to the project:

```powershell
cd C:\DVAcode\dnp3master
cargo build --release --target x86_64-pc-windows-gnu
```

**Build time:** 1-2 minutes (first time), faster on subsequent builds.

**Expected output:**
```
Compiling dnp3-master-test-core v0.1.0
Compiling dnp3-master-test v0.1.0
Finished `release` profile [optimized] target(s) in XX.XXs
```

**Binary location:** `target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe`

### Step 2: Verify Your Configuration

Check your `config.toml` settings:

```powershell
cat config.toml
```

Make sure the endpoint matches your outstation:
```toml
[channel]
endpoint = "192.168.18.152:20000"  # Your outstation IP and port
```

### Step 3: Start the Web Server

Run this command:

```powershell
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml serve --port 8080
```

**Expected output:**
```
INFO UI server at http://0.0.0.0:8080
```

**Note:** The server is now running. Keep this PowerShell window open.

### Step 4: Open Your Browser

Open your web browser and go to:

```
http://localhost:8080
```

You should see the **DNP3 Master Test Harness** interface!

### Step 5: Connect to Your Outstation

In the web interface:

1. Click the **"Connect"** button
2. Wait 2-5 seconds
3. Status should change to **"ONLINE"** (green text)

### Step 6: Run Tests and View Data

**To see Class 0 data (current values):**
1. Click **"Run core"** button
2. Wait for tests to complete
3. Click on **"TC-01 Class 0 Integrity (Static Data): PASS"** to expand
4. You'll see a table with all your points!

**To see Class 1 events (with timestamps):**
1. After running core tests
2. Click on **"TC-02 Class 1 Event Poll: PASS"** to expand
3. You'll see events with timestamps (if any occurred)

**To see device attributes:**
1. Click **"Run attributes"** button
2. Click on **"TC-09 Device Attributes Read"** to expand
3. You'll see device information (if supported)

### Step 7: View Logs

In the web interface:
1. Scroll down to **"Logs & Evidence"** section
2. Click **"Refresh logs"** button
3. See detailed DNP3 protocol logs

## Visual Guide

### Web Interface Layout

```
┌─────────────────────────────────────────────────┐
│ DNP3 Master Test Harness                        │
├─────────────────────────────────────────────────┤
│ Connection                                      │
│ Config: config.toml                             │
│ [Connect]  ONLINE                              │
├─────────────────────────────────────────────────┤
│ Test Runner                                     │
│ [Run core] [Run unsolicited] [Run freeze]      │
│ [Run attributes]                                │
│                                                 │
│ ▶ TC-01 Class 0 Integrity: PASS  (click to expand)
│                                                 │
│ ▶ TC-02 Class 1 Event Poll: PASS               │
│                                                 │
│ ▶ TC-03 Class 2 Event Poll: PASS               │
│                                                 │
│ ▶ TC-04 Class 3 Event Poll: PASS               │
├─────────────────────────────────────────────────┤
│ Logs & Evidence                                 │
│ [Refresh logs]                                  │
│ (log content appears here)                      │
├─────────────────────────────────────────────────┤
│ Export                                          │
│ [Export support bundle]                         │
└─────────────────────────────────────────────────┘
```

### When You Expand TC-01 (Class 0)

```
▼ TC-01 Class 0 Integrity (Static Data): PASS

Request: ReadRequest::class_scan(Class 0)
Started: 2026-02-04T17:45:16.575...
Finished: 2026-02-04T17:45:16.588...

Class 0 - Static Data (Current Values)
┌────────────────────────────────────────────────┐
│ Type        │ Idx │ Value  │ Flags │ Variation│
├────────────────────────────────────────────────┤
│ BinaryInput │ 0   │ TRUE   │[ONLINE]│ g1v2   │
│             │     │        │[STATE] │         │
│ AnalogInput │ 0   │ 282.00 │[ONLINE]│ g30v1  │
│ AnalogInput │ 1   │ 383.00 │[ONLINE]│ g30v1  │
│ ...         │ ... │ ...    │ ...    │ ...    │
└────────────────────────────────────────────────┘
```

## Common Issues and Solutions

### Issue: "cargo: command not found"
**Solution:** Install Rust from https://rustup.rs/

### Issue: "error calling dlltool" or "gcc not found"
**Solution:** Install MinGW:
```powershell
choco install mingw -y
rustup target add x86_64-pc-windows-gnu
```

### Issue: Browser shows "can't reach localhost:8080"
**Solution:** 
- Make sure the server is running (check PowerShell window)
- Try http://127.0.0.1:8080 instead
- Check firewall isn't blocking port 8080

### Issue: "OUTSTATION_NOT_REACHABLE"
**Solution:**
- Verify outstation is running: `ping 192.168.18.152`
- Check port 20000 is open
- Verify IP address in config.toml
- Check firewall rules

### Issue: Web UI not showing new features
**Solution:** Hard refresh browser
- Windows: `Ctrl + Shift + R` or `Ctrl + F5`
- Mac: `Cmd + Shift + R`

## Quick Commands Summary

```powershell
# Build (first time or after code changes)
cargo build --release --target x86_64-pc-windows-gnu

# Start web server
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml serve --port 8080

# Open browser (from PowerShell)
start http://localhost:8080

# Stop server
Press Ctrl+C in the PowerShell window
```

## What You Can Do in the Web UI

### 1. Connect
- Test connection to outstation
- Verify communication is working
- See connection status in real-time

### 2. Run Tests
- **Run core** - Class 0, 1, 2, 3 tests
- **Run unsolicited** - Unsolicited response tests
- **Run freeze** - Frozen counter tests
- **Run attributes** - Device attribute tests

### 3. View Results
- Click any test to expand details
- See complete data tables
- View timestamps on events
- Check flags and quality

### 4. View Logs
- Real-time DNP3 protocol logs
- See all requests and responses
- Debug communication issues

### 5. Export Bundle
- Create support bundle ZIP
- Contains: config, reports, logs, metadata
- Share with team or vendor

## Running Without Web UI (Command Line)

If you prefer command line:

```powershell
# Just connect
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml connect

# Run core tests
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite core

# View report
cat out\report.json
```

## Stopping the Server

To stop the web server:
1. Go to the PowerShell window where it's running
2. Press **Ctrl+C**
3. Server will shut down gracefully

## Next Steps

1. Build the project (Step 1)
2. Start web server (Step 3)
3. Open browser (Step 4)
4. Connect and test (Steps 5-6)
5. Explore your outstation data!

## Pro Tips

- **Keep server running**: Once started, you can refresh the browser to reload UI changes
- **Multiple tests**: Run different test suites without restarting server
- **Real-time logs**: Click "Refresh logs" to see latest protocol activity
- **Screenshots**: Perfect for documentation and reports
- **Remote access**: Change `--port 8080` to access from other machines on your network

The web interface is now ready to show you detailed class data with timestamps! 🎉
