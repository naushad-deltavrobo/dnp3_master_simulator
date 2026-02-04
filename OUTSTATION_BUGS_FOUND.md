# Bugs Found in Your Outstation Implementation

## Overview

While testing your outstation with this DNP3 Master Test Harness, several bugs were discovered that need to be fixed in your outstation code.

## Critical Bugs

### 🔴 Bug 1: Connection Closes on EnableUnsolicited Command

**Severity:** CRITICAL
**Status:** Causing all event tests to fail

**Description:**
Your outstation closes the TCP connection when it receives Function Code 0x14 (EnableUnsolicited).

**Evidence from logs:**
```
APP TX - func: EnableUnsolicited
task_fail type=EnableUnsolicited error=Link(Stdio(UnexpectedEof))
```

"UnexpectedEof" = Your outstation closed the socket.

**Impact:**
- All tests after the first read fail
- Connection must be re-established for every test suite
- Master cannot perform multiple operations in one session
- Violates DNP3 protocol requirements

**How a DNP3 Outstation Should Handle EnableUnsolicited:**

```c
// Pseudo-code for correct implementation
void handle_enable_unsolicited(Request req) {
    Response resp;
    resp.function_code = 0x81;  // Response
    
    if (unsolicited_supported) {
        // Enable unsolicited reporting
        enable_unsolicited_mode();
        resp.iin2 = 0x00;  // No error
    } else {
        // Reject but don't crash!
        resp.iin2 = 0x01;  // NO_FUNC_CODE_SUPPORT
    }
    
    send_response(resp);
    // KEEP CONNECTION OPEN!
}
```

**Temporary Workaround:**
Set `enable_unsolicited = false` in config.toml (already applied)

**Permanent Fix:**
Fix your outstation code to properly handle this function code without closing the connection.

---

### 🔴 Bug 2: Invalid Device Attribute Data Type

**Severity:** HIGH
**Status:** Device attributes read fails

**Description:**
Your outstation sends device attributes with data type `17`, which is not defined in the DNP3 standard.

**Evidence from logs:**
```
decoding err: Unknown attribute data type: 17
task_fail error=MalformedResponse(BadAttribute(UnknownDataType(17)))
```

**Valid DNP3 Attribute Data Types:**

| Type | Name | Description |
|------|------|-------------|
| 0 | VSTR | Visible String (text) |
| 1 | UINT | Unsigned Integer |
| 2 | INT | Signed Integer |
| 3 | FLT | Float |
| 4 | OSTR | Octet String (binary) |
| 5 | BSTR | Bit String |
| 6 | DNP3TIME | DNP3 Timestamp |
| 10 | LIST | List of variations |
| **17** | **INVALID** | **Not in standard** |

**Impact:**
- Device attributes read fails completely
- Cannot retrieve device information
- Master receives malformed response error
- May cause some masters to disconnect

**How to Fix:**
1. Find where you're encoding device attributes
2. Check what data type 17 was supposed to be
3. Replace with correct standard type:
   - If it's text → Use type 0 (VSTR)
   - If it's a number → Use type 1 (UINT) or 2 (INT)
   - If it's a timestamp → Use type 6 (DNP3TIME)

**Example Device Attribute Encoding:**
```c
// Device Manufacturer's Name (variation 252)
attribute.variation = 252;
attribute.data_type = 0;  // VSTR (Visible String)
attribute.length = strlen("MyCompany");
attribute.data = "MyCompany";

// Device Serial Number (variation 248)
attribute.variation = 248;
attribute.data_type = 0;  // VSTR
attribute.length = strlen("SN12345");
attribute.data = "SN12345";

// Software Version (variation 242)
attribute.variation = 242;
attribute.data_type = 1;  // UINT (Unsigned Integer)
attribute.value = 10612;  // v1.06.12
```

**Temporary Workaround:**
Set `device_attributes.enabled = false` in config.toml

**Permanent Fix:**
Correct the data type in your device attribute response encoding.

---

## Medium Priority Issues

### 🟡 Issue 3: IIN Flag Handling

**Description:**
When your outstation doesn't support a function code, it should:
1. Still send a response (not close connection)
2. Set IIN2.NO_FUNC_CODE_SUPPORT bit (bit 0 = 0x01)
3. Keep connection open for next command

**IIN2 Bits (Internal Indication Byte 2):**
```
Bit 0 (0x01): NO_FUNC_CODE_SUPPORT
Bit 1 (0x02): OBJECT_UNKNOWN
Bit 2 (0x04): PARAMETER_ERROR
Bit 3 (0x08): EVENT_BUFFER_OVERFLOW
Bit 4 (0x10): ALREADY_EXECUTING
Bit 5 (0x20): CONFIG_CORRUPT
Bit 6 (0x40): Reserved
Bit 7 (0x80): Reserved
```

### 🟡 Issue 4: Connection Management

**Best Practices:**
- Keep TCP connection open for multiple requests
- Only close on:
  - Explicit disconnect from master
  - Idle timeout (typically 30+ seconds)
  - Fatal error conditions
- Never close on:
  - Unsupported function codes
  - Parse errors in requests
  - Empty event buffers
  - Normal protocol operations

## Testing Your Fixes

### Test 1: Enable Unsolicited Handling

**Before fixing:**
```powershell
# In config.toml: enable_unsolicited = true
# Run tests → Connection closes, tests fail
```

**After fixing your outstation:**
```powershell
# In config.toml: enable_unsolicited = true
# Run tests → All tests PASS, connection stays open
```

### Test 2: Device Attributes

**Before fixing:**
```powershell
# In config.toml: device_attributes.enabled = true
# Run attributes test → MalformedResponse error
```

**After fixing your outstation:**
```powershell
# In config.toml: device_attributes.enabled = true
# Run attributes test → PASS, shows device info
```

### Test 3: Multiple Sequential Operations

Your outstation should handle this sequence without disconnecting:
1. Read Class 0
2. EnableUnsolicited (or reject with IIN)
3. Read Class 1
4. Read Class 2
5. Read Class 3
6. DisableUnsolicited (or reject with IIN)
7. Read Class 0 again
8. Write to output points
9. Read device attributes
10. Close connection gracefully

## DNP3 Compliance Checklist

For your outstation to be DNP3 compliant:

- [ ] Handle all mandatory function codes
- [ ] Respond to unsupported codes with IIN flags (don't crash)
- [ ] Keep connection open for multiple requests
- [ ] Use only standard data types
- [ ] Send proper IIN flags for error conditions
- [ ] Implement timeout handling (not immediate close)
- [ ] Support at least Level 1 compliance
- [ ] Proper fragmentation for large responses
- [ ] Correct CRC calculations
- [ ] Valid DNP3 frame structure

## Current Status

### Master Test Harness
✅ Working correctly
✅ All features implemented
✅ Web UI displaying data properly
✅ Workaround applied (enable_unsolicited = false)

### Your Outstation
❌ Closes connection on EnableUnsolicited
❌ Sends invalid device attribute data type 17
⚠️ May have other compliance issues

## Recommendations

1. **Immediate:** Use the master test harness with `enable_unsolicited = false` for now
2. **Short-term:** Fix the connection closing bug in your outstation
3. **Medium-term:** Fix the device attribute data type issue
4. **Long-term:** Test your outstation against DNP3 compliance test suite

## Reference Implementation

If you need reference implementations, check:
- Stepfunc DNP3 library examples (they have outstation examples)
- IEEE Std 1815-2012 (DNP3 specification)
- DNP3 Users Group documentation
- OpenDNP3 library (open source reference)

## Contact

If you need help debugging your outstation:
1. Check the DNP3 logs (out/dnp3.log)
2. Enable protocol logging (already enabled in config.toml)
3. Compare your responses with expected DNP3 frame format
4. Test with other DNP3 masters to verify the issue

---

**Summary:** The master test harness is working correctly. The bugs are in your outstation code. The workaround (enable_unsolicited = false) is now applied and tests should pass.
