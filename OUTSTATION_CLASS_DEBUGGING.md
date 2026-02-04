# Outstation Class Assignment Debugging Guide

## Problem Overview

The DNP3 Master Test Harness has detected that your outstation is **not correctly filtering points by class assignment**.

### What We Found

When the master requests "Class 1 events", your outstation returns ALL points instead of only the points assigned to Class 1.

```
Master Request: "Read Class 1"
Expected Response: Only points configured as Class 1
Actual Response: All 10 points (same as Class 0)
```

This indicates a bug in your outstation's class filtering implementation.

## Understanding DNP3 Classes

### Class System

DNP3 uses a class-based system to organize data points by priority:

| Class | Purpose | Type | Timestamp Required? |
|-------|---------|------|---------------------|
| **Class 0** | Current snapshot | Static | NO |
| **Class 1** | Critical alarms | Events | YES |
| **Class 2** | Warnings | Events | YES |
| **Class 3** | Status updates | Events | YES |

### How Classes Work

1. **Configuration Phase**: Each point in your outstation database is assigned to one or more event classes (1, 2, or 3)
2. **Class 0 Read**: Master requests current values → Outstation returns ALL points
3. **Class 1/2/3 Read**: Master requests events → Outstation returns ONLY points assigned to that class

### Example Configuration

```c
// Correct class assignment in outstation
database.add_binary_input(0, Class1);      // Critical alarm
database.add_analog_input(0, Class1);      // High priority sensor
database.add_analog_input(1, Class1);      // High priority sensor
database.add_analog_input(2, Class2);      // Medium priority
database.add_analog_input(3, Class2);      // Medium priority
database.add_analog_input(4, Class3);      // Low priority
database.add_analog_input(5, Class3);      // Low priority
database.add_analog_input(6, Class3);      // Low priority
database.add_analog_input(7, Class3);      // Low priority
database.add_analog_input(8, Class3);      // Low priority
```

With this configuration:
- **Class 0 read**: Returns 10 points (1 BI + 9 AI)
- **Class 1 read**: Returns 3 points (BI0, AI0, AI1)
- **Class 2 read**: Returns 2 points (AI2, AI3)
- **Class 3 read**: Returns 5 points (AI4-AI8)

## The Bug in Your Outstation

### Current Behavior (WRONG)

```c
// BUG: This is what your outstation is doing
Response handle_read_class(int class_number) {
    Response resp;
    
    // Problem: No filtering by class!
    for (Point point : database.all_points()) {
        resp.add_point(point);  // Adds ALL points regardless of class
    }
    
    return resp;
}
```

**Result**: Class 1 read returns 10 points (wrong!)

### Correct Implementation

```c
// CORRECT: Filter by requested class
Response handle_read_class(int class_number) {
    Response resp;
    
    // Only add points assigned to the requested class
    for (Point point : database.all_points()) {
        if (point.is_assigned_to_class(class_number)) {
            resp.add_point(point);
        }
    }
    
    return resp;
}
```

**Result**: Class 1 read returns only Class 1 points (correct!)

## How to Fix Your Outstation

### Step 1: Verify Class Configuration

Check how you're assigning points to classes in your outstation initialization:

```c
// Example: Reviewing your database configuration
void initialize_database() {
    // For each point, verify which classes it's assigned to
    db.add_binary_input(0, EventClasses::Class1);
    db.add_analog_input(0, EventClasses::Class1);
    db.add_analog_input(1, EventClasses::Class1);
    // ... etc
}
```

### Step 2: Implement Class Filtering

Locate your function code handler (typically `0x01` Read):

```c
Response handle_read_request(Request req) {
    if (req.function_code == FC_READ) {
        if (req.is_class_read()) {
            // Extract requested classes
            bool class0 = req.includes_class0();
            bool class1 = req.includes_class1();
            bool class2 = req.includes_class2();
            bool class3 = req.includes_class3();
            
            return build_class_response(class0, class1, class2, class3);
        }
    }
    // ... handle other request types
}
```

### Step 3: Build Filtered Response

```c
Response build_class_response(bool c0, bool c1, bool c2, bool c3) {
    Response resp;
    
    if (c0) {
        // Class 0: Return ALL static data
        for (Point p : database.all_points()) {
            resp.add_static_point(p);
        }
    }
    
    if (c1 || c2 || c3) {
        // Event classes: Return ONLY assigned points
        for (Event e : database.get_events()) {
            Point p = e.get_point();
            
            if (c1 && p.is_class1()) {
                resp.add_event_point(e);
            }
            if (c2 && p.is_class2()) {
                resp.add_event_point(e);
            }
            if (c3 && p.is_class3()) {
                resp.add_event_point(e);
            }
        }
    }
    
    return resp;
}
```

### Step 4: Use Event Variations for Events

When responding to Class 1/2/3 reads, use **event variations** not static variations:

**Static Variations (Class 0):**
- Binary: Group 1, Variation 1/2 (g1v1, g1v2)
- Analog: Group 30, Variation 1-6 (g30v1-g30v6)

**Event Variations (Class 1/2/3):**
- Binary: Group 2, Variation 1-3 (g2v1, g2v2, g2v3) - **with timestamp**
- Analog: Group 32, Variation 1-8 (g32v1-g32v8) - **with timestamp**

```c
// WRONG: Using static variation for event
if (is_event_read) {
    resp.add_analog_g30v1(value);  // BUG: This is static!
}

// CORRECT: Using event variation with timestamp
if (is_event_read) {
    resp.add_analog_g32v1(value, timestamp);  // Correct: Event with time
}
```

## Testing the Fix

### Before Fix

```
TC-01 Class 0: PASS (10 points)
TC-02 Class 1: PASS (10 points) ← WRONG: Should be fewer
TC-03 Class 2: PASS (0 points)
TC-04 Class 3: PASS (0 points)

Diagnostic: ⚠️ Warning - All points returned for Class 1
```

### After Fix

```
TC-01 Class 0: PASS (10 points)
TC-02 Class 1: PASS (3 points) ← CORRECT: Only Class 1 points
TC-03 Class 2: PASS (2 points) ← CORRECT: Only Class 2 points
TC-04 Class 3: PASS (5 points) ← CORRECT: Only Class 3 points

Diagnostic: ✓ Class distribution looks correct
```

## Common Mistakes

### Mistake 1: No Class Filtering

```c
// WRONG
Response read_class1() {
    return read_all_points();  // BUG: Returns everything
}
```

**Fix**: Add class filtering logic.

### Mistake 2: Not Assigning Classes

```c
// WRONG: Points have no class assignments
db.add_analog_input(0);  // No class specified!
```

**Fix**: Always assign at least one event class.

```c
// CORRECT
db.add_analog_input(0, EventClasses::Class1);
```

### Mistake 3: Using Static Variations for Events

```c
// WRONG: Class 1 read with static variation
resp.add_analog_g30v1(value);  // Static, no timestamp
```

**Fix**: Use event variations with timestamps.

```c
// CORRECT
resp.add_analog_g32v1(value, timestamp);  // Event with timestamp
```

### Mistake 4: Returning Static Data for Event Reads

```c
// WRONG: Class 1 read returns current values
if (class1_requested) {
    for (point : database) {
        resp.add_current_value(point);  // BUG: Not events!
    }
}
```

**Fix**: Return events, not current values.

```c
// CORRECT
if (class1_requested) {
    for (event : database.class1_events) {
        resp.add_event(event);  // Events with timestamps
    }
}
```

## DNP3 Specification Reference

### Object Groups for Classes

- **Class 0**: Groups 1, 10, 20, 30, 40, 50 (static variations)
- **Class 1**: Groups 2, 22, 32 (event variations with timestamps)
- **Class 2**: Groups 2, 22, 32 (event variations with timestamps)
- **Class 3**: Groups 2, 22, 32 (event variations with timestamps)

### Read Request Object 60

- **Object 60 Variation 1**: Class 0
- **Object 60 Variation 2**: Class 1
- **Object 60 Variation 3**: Class 2
- **Object 60 Variation 4**: Class 3

## Using the Test Harness to Verify

### Check Diagnostics

After fixing your outstation:

1. Start the test harness web UI
2. Click "Run core"
3. Look at the **Class Distribution Diagnostics** section
4. Verify no warnings appear
5. Expand TC-02, TC-03, TC-04 to see which points are in each class

### Check Class Column

In the web UI, the **Class** column shows detected class assignments:

- **Class 1** badge (red) = Point appears in Class 1 read
- **Class 2** badge (orange) = Point appears in Class 2 read
- **Class 3** badge (purple) = Point appears in Class 3 read
- Multiple badges = Point assigned to multiple classes

### Expected Results

For a properly configured outstation with the example above:

**TC-01 (Class 0):**
- Shows all 10 points
- Class column shows "Class 0" (blue)

**TC-02 (Class 1):**
- Shows 3 points (BI0, AI0, AI1)
- Class column shows "Class 1" (red)
- Variation should be g2v1/g2v2 for binary, g32v1 for analog
- Timestamps should be present

**TC-03 (Class 2):**
- Shows 2 points (AI2, AI3)
- Class column shows "Class 2" (orange)

**TC-04 (Class 3):**
- Shows 5 points (AI4-AI8)
- Class column shows "Class 3" (purple)

## Additional Resources

- IEEE Std 1815-2012 (DNP3 Specification) - Section 5.2.3 (Classes)
- DNP3 Technical Bulletins - Object Groups and Variations
- OpenDNP3 Documentation - Outstation Class Configuration
- Stepfunc DNP3 Library Examples - Outstation implementation

## Summary

**The Issue**: Your outstation returns all points for Class 1 read instead of filtering by class.

**The Fix**: 
1. Verify each point has a class assignment
2. Implement class filtering in your read handler
3. Use event variations (not static) for event reads
4. Include timestamps for all events

**The Test**: Run "Run core" in the web UI and check that different class reads return different points.

---

**Need Help?**

Check the DNP3 logs in `out/dnp3.log` for detailed protocol traces showing what your outstation is sending.
