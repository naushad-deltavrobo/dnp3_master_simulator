# Class Assignment Detection Implementation

## Summary

This document describes the implementation of the class assignment detection feature that analyzes DNP3 class read responses to determine actual class assignments and detect outstation configuration issues.

## Problem Statement

The user reported that the UI was showing incorrect class assignments. All points appeared to be in "Class 1" even though they had configured their outstation with points in different classes. The root cause was:

1. The UI was displaying which **test** returned the data, not which **classes** the points were actually assigned to
2. The outstation was incorrectly returning ALL points for Class 1 reads instead of filtering by class assignment

## Solution Overview

The solution involves three components:

1. **Backend Class Detection**: Analyze all class read responses to build a map of actual class assignments
2. **UI Display Updates**: Show detected class assignments instead of test-based classes
3. **Diagnostic Warnings**: Alert users when outstation behavior is incorrect

## Implementation Details

### 1. Backend Changes

#### File: `core/src/association.rs`

Added `actual_classes` field to `DataPoint` struct:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataPoint {
    pub point_type: String,
    pub index: u16,
    pub value: serde_json::Value,
    pub flags: u8,
    pub flags_decoded: Vec<String>,
    pub timestamp: Option<String>,
    pub variation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_classes: Option<Vec<u8>>,  // NEW: detected class assignments
}
```

Updated all DataPoint instantiations to include `actual_classes: None`.

#### File: `core/src/tests.rs`

Added class detection logic in `run_core_suite_detailed_with_data`:

```rust
// Build class assignment map by analyzing which classes returned which points
use std::collections::HashMap;
let mut point_class_map: HashMap<(String, u16), Vec<u8>> = HashMap::new();

// Scan Class 1 points
for point in &class1_data.points {
    let key = (point.point_type.clone(), point.index);
    point_class_map.entry(key).or_insert_with(Vec::new).push(1);
}

// Scan Class 2 points
for point in &class2_data.points {
    let key = (point.point_type.clone(), point.index);
    point_class_map.entry(key).or_insert_with(Vec::new).push(2);
}

// Scan Class 3 points
for point in &class3_data.points {
    let key = (point.point_type.clone(), point.index);
    point_class_map.entry(key).or_insert_with(Vec::new).push(3);
}

// Update actual_classes for each test result's points
for test_result in &mut results {
    if let Some(captured_data) = &mut test_result.captured_data {
        if let Some(obj) = captured_data.as_object_mut() {
            for (_class_key, class_points) in obj.iter_mut() {
                if let Some(points_array) = class_points.as_array_mut() {
                    for point_val in points_array {
                        if let Some(point_obj) = point_val.as_object_mut() {
                            // Get point type and index
                            let point_type = point_obj.get("point_type")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let index = point_obj.get("index")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0) as u16;
                            
                            // Look up actual classes
                            let key = (point_type, index);
                            if let Some(classes) = point_class_map.get(&key) {
                                point_obj.insert(
                                    "actual_classes".to_string(),
                                    serde_json::json!(classes)
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
```

### 2. UI Changes

#### File: `cli/ui/index.html`

**Added `formatActualClasses` function:**

```javascript
function formatActualClasses(classes) {
  if (!classes || classes.length === 0) {
    return '<span class="class-badge class-static">Static Only</span>';
  }
  
  let html = '';
  classes.forEach(c => {
    let badgeClass = 'class-badge class-' + c;
    html += '<span class="' + badgeClass + '">Class ' + c + '</span> ';
  });
  return html;
}
```

**Updated `formatPointsTable` to use detected classes:**

```javascript
// Display actual detected classes or fall back to test-based class
if (point.actual_classes && point.actual_classes.length > 0) {
  html += '<td>' + formatActualClasses(point.actual_classes) + '</td>';
} else {
  // Fallback to test-based class
  let classLabel = 'Class ' + classNum;
  let classBadgeClass = 'class-badge';
  if (classNum === 0) {
    classBadgeClass += ' class-0';
  } else if (classNum === 1) {
    classBadgeClass += ' class-1';
  } else if (classNum === 2) {
    classBadgeClass += ' class-2';
  } else if (classNum === 3) {
    classBadgeClass += ' class-3';
  }
  html += '<td><span class="' + classBadgeClass + '">' + classLabel + '</span></td>';
}
```

**Added `formatClassDiagnostics` function:**

```javascript
function formatClassDiagnostics(allTests) {
  const class0Test = allTests.find(t => t.id === 'TC-01');
  const class1Test = allTests.find(t => t.id === 'TC-02');
  const class2Test = allTests.find(t => t.id === 'TC-03');
  const class3Test = allTests.find(t => t.id === 'TC-04');
  
  const class0Count = class0Test?.captured_data?.class0?.length || 0;
  const class1Count = class1Test?.captured_data?.class1?.length || 0;
  const class2Count = class2Test?.captured_data?.class2?.length || 0;
  const class3Count = class3Test?.captured_data?.class3?.length || 0;
  
  let html = '<div class="diagnostic-section">';
  html += '<h4>Class Distribution Diagnostics</h4>';
  html += '<table class="diagnostic-table">';
  html += '<tr><td>Class 0 (Static)</td><td>' + class0Count + ' points</td><td>' + (class0Test?.result || 'N/A') + '</td></tr>';
  html += '<tr><td>Class 1 (Events)</td><td>' + class1Count + ' points</td><td>' + (class1Test?.result || 'N/A') + '</td></tr>';
  html += '<tr><td>Class 2 (Events)</td><td>' + class2Count + ' points</td><td>' + (class2Test?.result || 'N/A') + '</td></tr>';
  html += '<tr><td>Class 3 (Events)</td><td>' + class3Count + ' points</td><td>' + (class3Test?.result || 'N/A') + '</td></tr>';
  html += '</table>';
  
  // Detect anomalies
  if (class1Count === class0Count && class1Count > 0 && class2Count === 0 && class3Count === 0) {
    html += '<div class="warning-box">';
    html += '<strong>⚠️ Warning:</strong> Your outstation is returning ALL points for Class 1 read. ';
    html += 'This suggests your outstation is not filtering by class correctly. ';
    html += '<br><br><strong>Expected:</strong> Class 1 should only return points assigned to Class 1.<br>';
    html += '<strong>Actual:</strong> Class 1 returned ' + class1Count + ' points (same as Class 0).<br><br>';
    html += '<strong>Fix:</strong> Update your outstation code to filter points by their assigned class. ';
    html += 'See OUTSTATION_CLASS_DEBUGGING.md for details.';
    html += '</div>';
  } else if (class1Count > 0 && class2Count === 0 && class3Count === 0) {
    html += '<div class="info-box">';
    html += '<strong>ℹ️ Info:</strong> All event points are assigned to Class 1. ';
    html += 'Classes 2 and 3 are not used. ';
    html += 'This is valid but consider distributing points across classes by priority.';
    html += '</div>';
  }
  
  html += '</div>';
  return html;
}
```

**Updated `runSuite` to display diagnostics:**

```javascript
let html = '';

// Add diagnostics section if we have class data
if (report.tests && report.tests.some(t => t.id.startsWith('TC-0') && t.id <= 'TC-04')) {
  html += formatClassDiagnostics(report.tests);
}

(report.tests || []).forEach(t => {
  // ... existing test rendering code
});
```

**Added CSS styles:**

```css
.class-badge.class-static { background: #e0e0e0; color: #424242; border: 1px solid #bdbdbd; }
.diagnostic-section { margin: 1.5rem 0; padding: 1rem; background: #fff3cd; border-left: 4px solid #ffc107; border-radius: 4px; }
.diagnostic-section h4 { margin: 0 0 0.5rem 0; color: #856404; font-size: 1rem; }
.diagnostic-table { width: 100%; font-size: 0.9rem; border-collapse: collapse; }
.diagnostic-table td { padding: 0.3rem 0.5rem; border-bottom: 1px solid #f0e5b8; }
.diagnostic-table td:first-child { font-weight: 600; width: 35%; }
.diagnostic-table td:nth-child(2) { width: 35%; }
.diagnostic-table td:last-child { font-weight: 600; text-align: right; }
.warning-box { margin: 1rem 0; padding: 1rem; background: #f8d7da; border: 1px solid #f5c6cb; border-radius: 4px; color: #721c24; font-size: 0.9rem; line-height: 1.5; }
.warning-box strong { color: #721c24; }
.info-box { margin: 1rem 0; padding: 1rem; background: #d1ecf1; border: 1px solid #bee5eb; border-radius: 4px; color: #0c5460; font-size: 0.9rem; line-height: 1.5; }
.info-box strong { color: #0c5460; }
```

### 3. Documentation

Created `OUTSTATION_CLASS_DEBUGGING.md` with:
- Explanation of the problem
- How DNP3 classes work
- Common mistakes in outstation implementations
- Step-by-step fix instructions
- Code examples (correct vs incorrect)
- Testing procedures

## How It Works

### Detection Algorithm

1. **Collect Class Reads**: Run TC-01 (Class 0), TC-02 (Class 1), TC-03 (Class 2), TC-04 (Class 3)
2. **Build Class Map**: For each point (type, index), record which classes returned it
3. **Annotate Points**: Add `actual_classes` array to each point with detected class assignments
4. **Display Results**: Show colored badges for each detected class
5. **Diagnose Issues**: Compare class distributions to detect anomalies

### Example Detection

**Input (from outstation):**
- Class 0: BI0, AI0-AI8 (10 points)
- Class 1: BI0, AI0-AI8 (10 points) ← Problem!
- Class 2: (0 points)
- Class 3: (0 points)

**Detected Assignments:**
- BI0: [1] (appears in Class 1)
- AI0: [1] (appears in Class 1)
- AI1: [1] (appears in Class 1)
- ... etc

**Diagnostic:**
```
⚠️ Warning: Your outstation is returning ALL points for Class 1 read.
Expected: Class 1 should only return points assigned to Class 1.
Actual: Class 1 returned 10 points (same as Class 0).
Fix: Update your outstation code to filter points by their assigned class.
```

## Benefits

1. **Accurate Display**: Shows actual class assignments instead of test-based assumptions
2. **Problem Detection**: Automatically identifies outstation configuration issues
3. **User Guidance**: Provides actionable fix instructions
4. **Visual Clarity**: Color-coded badges for quick identification
5. **Debugging Aid**: Helps users understand their outstation behavior

## Testing

### Build Verification

```bash
cargo check --release --target x86_64-pc-windows-gnu
# Result: ✓ Compiles without warnings or errors
```

### Expected UI Behavior

**Before Fix:**
- All points show "Class 1" badge (incorrect)
- No warning about misconfiguration

**After Fix:**
- Points show actual detected class badges (e.g., "Class 1" for all points if that's what outstation returns)
- Warning box appears: "Your outstation is returning ALL points for Class 1 read"
- Diagnostic table shows class distribution
- OUTSTATION_CLASS_DEBUGGING.md referenced for fixes

### User Testing Steps

1. Start web server: `.\target\...\dnp3-master-test.exe --config config.toml serve --port 8080`
2. Open browser: http://localhost:8080
3. Click "Run core"
4. Check diagnostic section at top of results
5. Expand TC-01, TC-02, TC-03, TC-04
6. Verify "Class" column shows detected assignments
7. Read warning message if present

## Files Modified

1. `core/src/association.rs` - Added `actual_classes` field to DataPoint
2. `core/src/tests.rs` - Implemented class detection algorithm
3. `cli/ui/index.html` - Added UI display logic, diagnostics, and CSS

## Files Created

1. `OUTSTATION_CLASS_DEBUGGING.md` - Comprehensive debugging guide
2. `CLASS_DETECTION_IMPLEMENTATION.md` - This document

## Future Enhancements

Potential improvements:
1. Detect points assigned to multiple classes (e.g., Class 1 + Class 2)
2. Show timestamp validation for event classes
3. Verify variation usage (static vs event)
4. Compare with device attributes (if available)
5. Export class assignment report

## Conclusion

This implementation solves the user's problem by:
1. Detecting actual class assignments from outstation responses
2. Displaying accurate class information in the UI
3. Identifying and explaining outstation configuration bugs
4. Providing actionable guidance for fixes

The user can now see exactly which classes their points are assigned to and receive clear warnings when their outstation isn't filtering by class correctly.
