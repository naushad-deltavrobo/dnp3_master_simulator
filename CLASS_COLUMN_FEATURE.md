# Class Assignment Column Feature

## Overview

The web UI now displays a **"Class"** column in the data tables, showing which DNP3 class each point is assigned to.

## What Was Added

### Visual Changes

1. **New Column**: "Class" column added to point data tables
2. **Color-Coded Badges**: Each class has a distinct color:
   - **Class 0** (Static): Blue badge `Class 0`
   - **Class 1** (High Priority): Red badge `Class 1`
   - **Class 2** (Medium Priority): Orange badge `Class 2`
   - **Class 3** (Low Priority): Purple badge `Class 3`

### How It Works

```
TC-01 (Class 0 Read) → Shows "Class 0" for all points
                       (Class 0 returns ALL points regardless of assignment)

TC-02 (Class 1 Read) → Shows "Class 1" for all points
                       (Only Class 1 assigned points are returned)

TC-03 (Class 2 Read) → Shows "Class 2" for all points
                       (Only Class 2 assigned points are returned)

TC-04 (Class 3 Read) → Shows "Class 3" for all points
                       (Only Class 3 assigned points are returned)
```

## Understanding DNP3 Classes

### What Classes Mean

| Class | Purpose | When Used | Timestamp Required? |
|-------|---------|-----------|---------------------|
| **Class 0** | Current snapshot | Integrity polls | NO |
| **Class 1** | Critical events | High priority alarms | YES |
| **Class 2** | Important events | Medium priority warnings | YES |
| **Class 3** | Normal events | Low priority status changes | YES |

### How Class Assignment Works

**In the Outstation (Your Device):**

Each point is assigned to one or more classes during configuration:

```c
// Example outstation configuration
database.add_binary_input(0, Class1);     // BI 0 → Class 1
database.add_analog_input(0, Class1);     // AI 0 → Class 1
database.add_analog_input(1, Class1);     // AI 1 → Class 1
database.add_analog_input(2, Class2);     // AI 2 → Class 2
database.add_analog_input(3, Class3);     // AI 3 → Class 3
```

**When the Master Reads:**

```
Master: "Read Class 0"
Outstation: Returns ALL points (1 BI + 9 AI = 10 total)

Master: "Read Class 1"
Outstation: Returns ONLY Class 1 points (1 BI + 9 AI = 10 total)

Master: "Read Class 2"
Outstation: Returns ONLY Class 2 points (0 points)

Master: "Read Class 3"
Outstation: Returns ONLY Class 3 points (0 points)
```

## Example View

### TC-01: Class 0 Integrity

| Type | Index | Value | Flags | **Class** | Variation | Timestamp |
|------|-------|-------|-------|-----------|-----------|-----------|
| BinaryInput | 0 | true | ONLINE | `Class 0` | g1v2 | - |
| AnalogInput | 0 | 161.0 | ONLINE | `Class 0` | g30v1 | - |
| AnalogInput | 1 | 499.0 | ONLINE | `Class 0` | g30v1 | - |

*All 10 points shown with Class 0 badge (blue)*

### TC-02: Class 1 Events

| Type | Index | Value | Flags | **Class** | Variation | Timestamp |
|------|-------|-------|-------|-----------|-----------|-----------|
| BinaryInput | 0 | true | ONLINE | `Class 1` | g1v2 | - |
| AnalogInput | 0 | 161.0 | ONLINE | `Class 1` | g30v1 | - |
| AnalogInput | 1 | 499.0 | ONLINE | `Class 1` | g30v1 | - |

*Only Class 1 assigned points shown with Class 1 badge (red)*

### TC-03: Class 2 Events

```
No data received
```

*Your outstation has no points assigned to Class 2*

### TC-04: Class 3 Events

```
No data received
```

*Your outstation has no points assigned to Class 3*

## What This Tells You About Your Outstation

Looking at your test results:

1. **All points are assigned to Class 1**
   - 1 Binary Input (index 0)
   - 9 Analog Inputs (indices 0-8)

2. **No points assigned to Class 2 or Class 3**
   - These classes return 0 events

3. **Class 0 returns everything**
   - Class 0 always returns ALL points regardless of class assignment

## How to Change Class Assignments

In your outstation code, modify the class assignments:

```c
// Current (all in Class 1):
database.add_binary_input(0, Class1);
database.add_analog_input(0, Class1);
database.add_analog_input(1, Class1);
// ... all Class 1

// Better distribution:
database.add_binary_input(0, Class1);      // Critical alarm
database.add_analog_input(0, Class1);      // High priority
database.add_analog_input(1, Class1);      // High priority
database.add_analog_input(2, Class2);      // Medium priority
database.add_analog_input(3, Class2);      // Medium priority
database.add_analog_input(4, Class3);      // Low priority
database.add_analog_input(5, Class3);      // Low priority
// etc.
```

After changing, the web UI will automatically show:
- TC-02: Only 3 points (Class 1)
- TC-03: Only 2 points (Class 2)
- TC-04: Only 2 points (Class 3)
- TC-01: Still all 10 points (Class 0 gets everything)

## Color Legend

```
🔵 Class 0 (Blue)    - Static data, current snapshot
🔴 Class 1 (Red)     - High priority events (critical)
🟠 Class 2 (Orange)  - Medium priority events (warnings)
🟣 Class 3 (Purple)  - Low priority events (status)
```

## Technical Details

### Modified Files

- `c:\DVAcode\dnp3master\cli\ui\index.html`
  - Added `classNum` parameter to `formatPointsTable()`
  - Added class badge generation logic
  - Added CSS styles for class badges

### CSS Classes

```css
.class-badge         /* Base badge style */
.class-badge.class-0 /* Blue badge for Class 0 */
.class-badge.class-1 /* Red badge for Class 1 */
.class-badge.class-2 /* Orange badge for Class 2 */
.class-badge.class-3 /* Purple badge for Class 3 */
```

## Usage

1. **Start the web server**
   ```powershell
   .\target\x86_64-pc-windows-gnu\release\dnp3-master-test.exe --config config.toml serve --port 8080
   ```

2. **Open browser**: http://localhost:8080

3. **Run tests**: Click "Run core"

4. **Expand test results**: Click on TC-01, TC-02, TC-03, TC-04

5. **View class assignments**: Look at the "Class" column in each table

## Benefits

✅ **Instantly see which class each point belongs to**
✅ **Color-coded for quick identification**
✅ **Helps verify outstation configuration**
✅ **Easier to debug class assignment issues**
✅ **Visual confirmation of event vs static data**

## Notes

- The class shown is based on which test returned the data
- Class 0 reads return ALL points (so Class 0 doesn't mean "assigned to Class 0")
- Class 1/2/3 reads return ONLY points assigned to that class
- If a test returns no data, the table shows "No data received"

## Related Issues

This feature helps identify the **Class 1 bug** in your outstation:
- TC-02 (Class 1) returns 10 points ✅
- But they're returned as static data (g30v1) not events (g32v1) ❌
- And they have no timestamps ❌

See `OUTSTATION_BUGS_FOUND.md` for details on fixing this.
