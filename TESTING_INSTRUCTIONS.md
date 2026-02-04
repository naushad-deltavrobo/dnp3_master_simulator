# Testing Instructions - Class Data Display Feature

## Build Complete!

The project has been successfully built with all new features implemented.

Binary location: `target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe`

## Testing the New Feature

### Step 1: Start the Web Server

```powershell
cd C:\DVAcode\dnp3master
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml serve --port 8080
```

Expected output:
```
INFO UI server at http://0.0.0.0:8080
```

### Step 2: Open Web Browser

Navigate to: http://localhost:8080

You should see the DNP3 Master Test Harness web interface.

### Step 3: Ensure Your Outstation is Running

Your config is set to: `192.168.18.152:20000`

Verify:
- Your outstation device is powered on
- Connected to network
- Listening on port 20000
- Reachable from your PC (ping 192.168.18.152)

### Step 4: Connect to Outstation

Click the **"Connect"** button

Expected result: Status should change to **"ONLINE"** (green)

If you see "OUTSTATION_NOT_REACHABLE":
- Check network connectivity
- Verify outstation is running
- Check firewall settings
- Verify IP address and port in config.toml

### Step 5: Run Core Test Suite

Click the **"Run core"** button

Wait for the tests to complete (usually 5-10 seconds).

You should see:
```
TC-01 Class 0 Integrity (Static Data): PASS
TC-02 Class 1 Event Poll: PASS
TC-03 Class 2 Event Poll: PASS
TC-04 Class 3 Event Poll: PASS
TC-10 Robustness / Reconnect (Class 0 after polls): PASS
```

### Step 6: View Class 0 Data

**Click on "TC-01 Class 0 Integrity (Static Data): PASS"**

The section will expand and show:

**Expected display:**
```
Request: ReadRequest::class_scan(Class 0)
Started: [timestamp]
Finished: [timestamp]
Evidence: Class 0 static data

Class 0 - Static Data (Current Values)
┌─────────────────────────────────────────────────────────┐
│ Type         │ Index │ Value  │ Flags    │ Variation  │
├─────────────────────────────────────────────────────────┤
│ BinaryInput  │ 0     │ TRUE   │ [ONLINE] │ g1v2       │
│              │       │        │ [STATE]  │            │
│ AnalogInput  │ 0     │ 282.00 │ [ONLINE] │ g30v1      │
│ AnalogInput  │ 1     │ 383.00 │ [ONLINE] │ g30v1      │
│ AnalogInput  │ 2     │ 231.00 │ [ONLINE] │ g30v1      │
│ AnalogInput  │ 3     │ 896.00 │ [ONLINE] │ g30v1      │
│ AnalogInput  │ 4     │ 233.00 │ [ONLINE] │ g30v1      │
│ AnalogInput  │ 5     │ 405.00 │ [ONLINE] │ g30v1      │
│ AnalogInput  │ 6     │ 586.00 │ [ONLINE] │ g30v1      │
│ AnalogInput  │ 7     │ 892.00 │ [ONLINE] │ g30v1      │
│ AnalogInput  │ 8     │ 826.00 │ [ONLINE] │ g30v1      │
└─────────────────────────────────────────────────────────┘
```

This shows all current values from your outstation!

### Step 7: View Class 1 Events

**Click on "TC-02 Class 1 Event Poll: PASS"**

You'll see events with timestamps:

**If events exist:**
```
Class 1 - High Priority Events
┌────────────────────────────────────────────────────────────────────┐
│ Type        │ Index │ Value │ Flags    │ Variation │ Timestamp      │
├────────────────────────────────────────────────────────────────────┤
│ BinaryInput │ 0     │ TRUE  │ [ONLINE] │ g2v2      │ 02/04/26 5:45PM│
│ AnalogInput │ 5     │ 405.00│ [ONLINE] │ g32v3     │ 02/04/26 5:45PM│
└────────────────────────────────────────────────────────────────────┘
```

**If no events:**
```
Class 1 - High Priority Events
No data received
```

This is normal if no changes occurred since last poll.

### Step 8: View Class 2 and 3 Events

Click on **TC-03** and **TC-04** to see Class 2 and Class 3 events (if any).

### Step 9: Verify Data Accuracy

Compare the displayed data with:
- Your outstation's actual values
- Expected point configurations
- Known changes that should generate events

### Step 10: Generate Some Events (Optional)

To see events with timestamps:
1. Make changes on your outstation (toggle inputs, change analogs)
2. Wait a few seconds
3. Click "Run core" again in the web UI
4. Expand TC-02, TC-03, TC-04 to see the events with timestamps

## What to Look For

### Successful Test Indicators

✅ **Class 0 shows all points** - Verifies static data reading
✅ **Values match outstation** - Confirms correct communication
✅ **Flags are decoded** - Shows ONLINE, RESTART, etc.
✅ **Variations displayed** - Shows g1v2, g30v1, etc.
✅ **Events have timestamps** - Class 1/2/3 show date/time
✅ **Professional display** - Clean tables with proper formatting

### Potential Issues

❌ **"No data received"** for Class 0
- Outstation not configured with points
- Check outstation database configuration

❌ **Flags show OFFLINE or COMM_LOST**
- Communication issues
- Point quality problems on outstation

❌ **No timestamps on events**
- Outstation not sending timestamps
- Check outstation time synchronization
- May need to enable timestamp support

❌ **Events always empty**
- No changes occurred between polls
- Try manual changes on outstation
- Check event generation configuration

## Command Line Alternative

If you prefer command line over web UI:

```powershell
# Run core tests
.\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml run --suite core

# View results
cat out\report.json
```

The report.json will now include `captured_data` with all point information in JSON format.

## Next Steps

1. Run the tests with your outstation
2. Verify all data displays correctly
3. Test event generation by making changes
4. Share screenshots with team if needed
5. Use for commissioning and troubleshooting

## Troubleshooting

### Web UI doesn't show expanded data
- Hard refresh browser (Ctrl+Shift+R or Cmd+Shift+R)
- Check browser console for JavaScript errors (F12)
- Verify report.json contains captured_data field

### Binary not found
- Rebuild: `cargo build --release --target x86_64-pc-windows-gnu`
- Check: `ls target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe`

### "Connection FAIL"
- Check outstation is running
- Verify IP/port in config.toml
- Test network: `ping 192.168.18.152`
- Check firewall rules

## Documentation

- `CLASS_DATA_DISPLAY_FEATURE.md` - Complete technical documentation
- `HOW_TO_RUN.md` - General usage instructions
- `BUILD_INSTRUCTIONS.md` - Build setup guide
- `DEVICE_ATTRIBUTES_IMPLEMENTATION.md` - Device attributes feature

## Success Criteria

Feature is working correctly if:
1. Core tests all PASS
2. TC-01 shows your outstation's points (1 Binary, 9 Analogs)
3. Values displayed match actual outstation values
4. Flags are decoded and displayed
5. Interface is responsive and professional

Happy testing! 🎉
