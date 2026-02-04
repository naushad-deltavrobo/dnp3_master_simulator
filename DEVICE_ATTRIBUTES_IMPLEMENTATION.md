# Device Attributes Reading Implementation

## Overview
This document describes the implementation of DNP3 device attributes reading functionality in the DNP3 Master Test Harness.

## What Was Implemented

### 1. DeviceAttributeReadHandler (core/src/association.rs)
A new read handler that properly captures and processes device attribute data:

- **`DeviceAttributeReadHandler`**: A struct that implements the `ReadHandler` trait and captures attribute data
- **Attribute Storage**: Uses `Arc<Mutex<Vec<String>>>` to store captured attributes in a thread-safe manner
- **Attribute Formatting**: Handles all DNP3 attribute types:
  - VisibleString (text)
  - UnsignedInt / Int (integers)
  - Float (floating point numbers)
  - OctetString / BitString (binary data)
  - DNP3Time (timestamps)
  - List (nested attributes)

### 2. Enhanced Test Suite (core/src/tests.rs)
Updated `run_attributes_suite` function to:
- Accept a shared reference to the attribute storage
- Execute device attribute read request with configurable variation
- Return detailed results including:
  - All captured attributes
  - Count of attributes received
  - Proper error handling if read fails
  - Informative message if no attributes are returned

### 3. CLI Integration (cli/src/main.rs)
Modified the attributes test suite execution to:
- Create `DeviceAttributeReadHandler` before association setup
- Pass the handler to the association
- Share the attribute data collector with the test suite
- Properly handle the enabled/disabled config flag

### 4. Configuration (config.toml)
Enabled device attributes by default:
```toml
[device_attributes]
enabled = true  # Enable device attributes reading
request_variation = 0  # 0 = any variation (default)
```

## How It Works

1. **Request Flow**:
   - When running the `attributes` test suite
   - Creates a `DeviceAttributeReadHandler` instance
   - Adds association with this handler
   - Sends DNP3 device attribute read request (Function Code 0x02 with Group 0)
   - Handler's `handle_device_attribute` method is called for each attribute received
   - Attributes are formatted and stored in the shared vector

2. **Response Processing**:
   - Each attribute is logged with its set, variation, and formatted value
   - All attributes are collected and included in the test report
   - Response summary shows count and details of all attributes received

3. **Test Results**:
   - **Pass**: If the read completes successfully (with or without attributes)
   - **Fail**: If the read request fails (TaskError)
   - **Inconclusive**: If device attributes are disabled in config

## Usage

### Running Device Attributes Test

```powershell
# Run the attributes test suite
dnp3-master-test --config config.toml run --suite attributes

# View results
cat out\report.json
```

### Expected Output
The test report will include:
- TC-09: Device Attributes Read
- Request summary: variation used and attribute set
- Response summary: 
  - If successful: "OK, received N attribute(s): [details]"
  - If no attributes: "OK, but no attributes returned..."
  - If failed: "TaskError: [error details]"

### Example Response
```json
{
  "id": "TC-09",
  "name": "Device Attributes Read",
  "result": "Pass",
  "request_summary": "ReadRequest::device_attribute(variation=0, set=Default)",
  "response_summary": "OK, received 3 attribute(s): Set: Default, Variation: 245, Value: String(MyDevice); Set: Default, Variation: 246, Value: String(1.0.0); Set: Default, Variation: 252, Value: String(Stepfunc)",
  "evidence": "variation=0, set=Default"
}
```

## Configuration Options

### request_variation
- **0**: Any variation (default) - outstation decides which attributes to return
- **Specific values** (e.g., 245, 246): Request specific attribute types
  - 245: Device Manufacturer Name
  - 246: Device Manufacturer Software Version
  - 247: Device Manufacturer Hardware Version
  - 252: User-assigned Owner Name
  - etc.

### enabled
- **true**: Enable device attributes testing
- **false**: Skip device attributes test (returns Inconclusive result)

## Troubleshooting

### "No attributes returned"
- Outstation may not support device attributes (FC 0x02, Group 0)
- Outstation may support a different attribute set
- Try different request_variation values

### "TaskError: ResponseTimeout"
- Outstation may not support the requested variation
- Increase response_timeout_ms in config
- Check outstation logs for error responses

### Build Issues
If you encounter build errors:
```powershell
# Ensure MinGW-w64 is installed for Windows
rustup target add x86_64-pc-windows-gnu
cargo build --target x86_64-pc-windows-gnu

# Or install Visual Studio Build Tools for MSVC toolchain
```

## Implementation Details

### Handler Lifecycle
1. Handler created in CLI before association setup
2. Handler cloned reference (Arc) passed to test suite
3. Association setup with handler
4. Read request executed
5. DNP3 library calls `handle_device_attribute` for each attribute
6. Test suite retrieves collected attributes via shared Arc
7. Results formatted and included in test report

### Thread Safety
The implementation uses `Arc<Mutex<Vec<String>>>` to ensure:
- Handler can be moved into the association
- Test suite can access the same data
- Thread-safe concurrent access
- No data races or unsafe operations

## Files Modified
- `core/src/association.rs`: Added DeviceAttributeReadHandler
- `core/src/lib.rs`: Exported new handler
- `core/src/tests.rs`: Enhanced run_attributes_suite
- `cli/src/main.rs`: Integrated handler with attributes test
- `config.toml`: Enabled device attributes by default
