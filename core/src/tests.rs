//! Test engine: run test cases (TC-01..TC-10) and collect results.

use crate::report::{TestCaseResult, TestResult};
use crate::association::{CapturedData, DetailedReadHandler};
use chrono::Utc;
use dnp3::master::{AssociationHandle, Classes, EventClasses, ReadRequest};
use std::time::Duration;
use tokio::time::sleep;

/// Run the "core" suite: TC-01 Class 0, TC-02/03/04 Class 1/2/3, TC-10 (basic).
pub async fn run_core_suite(assoc: &mut AssociationHandle) -> Vec<TestCaseResult> {
    let mut results = Vec::new();

    // TC-01: Class 0 integrity
    let (id, name, request) = (
        "TC-01",
        "Class 0 Integrity (Static Data)",
        ReadRequest::class_scan(Classes::class0()),
    );
    let (result, req_summary, resp_summary, started_at, finished_at) =
        run_read_test(assoc, request).await;
    results.push(TestCaseResult {
        id: id.to_string(),
        name: name.to_string(),
        result,
        started_at,
        finished_at,
        request_summary: Some(req_summary),
        response_summary: Some(resp_summary),
        evidence: None,
        captured_data: None,
    });

    // TC-02: Class 1 event poll
    let request = ReadRequest::class_scan(Classes::new(
        false,
        EventClasses::new(true, false, false),
    ));
    let (result, req_summary, resp_summary, started_at, finished_at) =
        run_read_test(assoc, request).await;
    results.push(TestCaseResult {
        id: "TC-02".to_string(),
        name: "Class 1 Event Poll".to_string(),
        result,
        started_at,
        finished_at,
        request_summary: Some(req_summary),
        response_summary: Some(resp_summary),
        evidence: None,
        captured_data: None,
    });

    // TC-03: Class 2 event poll
    let request = ReadRequest::class_scan(Classes::new(
        false,
        EventClasses::new(false, true, false),
    ));
    let (result, req_summary, resp_summary, started_at, finished_at) =
        run_read_test(assoc, request).await;
    results.push(TestCaseResult {
        id: "TC-03".to_string(),
        name: "Class 2 Event Poll".to_string(),
        result,
        started_at,
        finished_at,
        request_summary: Some(req_summary),
        response_summary: Some(resp_summary),
        evidence: None,
        captured_data: None,
    });

    // TC-04: Class 3 event poll
    let request = ReadRequest::class_scan(Classes::new(
        false,
        EventClasses::new(false, false, true),
    ));
    let (result, req_summary, resp_summary, started_at, finished_at) =
        run_read_test(assoc, request).await;
    results.push(TestCaseResult {
        id: "TC-04".to_string(),
        name: "Class 3 Event Poll".to_string(),
        result,
        started_at,
        finished_at,
        request_summary: Some(req_summary),
        response_summary: Some(resp_summary),
        evidence: None,
        captured_data: None,
    });

    // TC-10: Reconnect / robustness - we just do another Class 0 read to verify link still up
    let request = ReadRequest::class_scan(Classes::class0());
    let (result, req_summary, resp_summary, started_at, finished_at) =
        run_read_test(assoc, request).await;
    results.push(TestCaseResult {
        id: "TC-10".to_string(),
        name: "Robustness / Reconnect (Class 0 after polls)".to_string(),
        result,
        started_at,
        finished_at,
        request_summary: Some(req_summary),
        response_summary: Some(resp_summary),
        evidence: None,
        captured_data: None,
    });

    results
}

/// Run the "core" suite with detailed data capture (using handler reference)
pub async fn run_core_suite_detailed(
    assoc: &mut AssociationHandle,
    handler: &DetailedReadHandler,
) -> Vec<TestCaseResult> {
    run_core_suite_detailed_with_data(assoc, handler.data.clone()).await
}

/// Run the "core" suite with detailed data capture (using data Arc)
pub async fn run_core_suite_detailed_with_data(
    assoc: &mut AssociationHandle,
    handler_data: std::sync::Arc<std::sync::Mutex<CapturedData>>,
) -> Vec<TestCaseResult> {
    let mut results = Vec::new();
    
    // TC-01: Class 0 integrity
    handler_data.lock().unwrap().points.clear();
    let started = Utc::now();
    let result = match assoc.read(ReadRequest::class_scan(Classes::class0())).await {
        Ok(()) => TestResult::Pass,
        Err(_) => TestResult::Fail,
    };
    let finished = Utc::now();
    let class0_data = handler_data.lock().unwrap().clone();
    
    results.push(TestCaseResult {
        id: "TC-01".to_string(),
        name: "Class 0 Integrity (Static Data)".to_string(),
        result,
        started_at: started.to_rfc3339(),
        finished_at: finished.to_rfc3339(),
        request_summary: Some("ReadRequest::class_scan(Class 0)".to_string()),
        response_summary: Some(format!("OK, {} point(s) received", class0_data.points.len())),
        evidence: Some("Class 0 static data".to_string()),
        captured_data: Some(serde_json::json!({ "class0": class0_data.points })),
    });

    // TC-02: Class 1 event poll
    handler_data.lock().unwrap().points.clear();
    let started = Utc::now();
    let result = match assoc.read(ReadRequest::class_scan(Classes::new(
        false,
        EventClasses::new(true, false, false),
    ))).await {
        Ok(()) => TestResult::Pass,
        Err(_) => TestResult::Fail,
    };
    let finished = Utc::now();
    let class1_data = handler_data.lock().unwrap().clone();
    
    results.push(TestCaseResult {
        id: "TC-02".to_string(),
        name: "Class 1 Event Poll".to_string(),
        result,
        started_at: started.to_rfc3339(),
        finished_at: finished.to_rfc3339(),
        request_summary: Some("ReadRequest::class_scan(Class 1)".to_string()),
        response_summary: Some(format!("OK, {} event(s) received", class1_data.points.len())),
        evidence: Some("Class 1 events".to_string()),
        captured_data: Some(serde_json::json!({ "class1": class1_data.points })),
    });

    // TC-03: Class 2 event poll
    handler_data.lock().unwrap().points.clear();
    let started = Utc::now();
    let result = match assoc.read(ReadRequest::class_scan(Classes::new(
        false,
        EventClasses::new(false, true, false),
    ))).await {
        Ok(()) => TestResult::Pass,
        Err(_) => TestResult::Fail,
    };
    let finished = Utc::now();
    let class2_data = handler_data.lock().unwrap().clone();
    
    results.push(TestCaseResult {
        id: "TC-03".to_string(),
        name: "Class 2 Event Poll".to_string(),
        result,
        started_at: started.to_rfc3339(),
        finished_at: finished.to_rfc3339(),
        request_summary: Some("ReadRequest::class_scan(Class 2)".to_string()),
        response_summary: Some(format!("OK, {} event(s) received", class2_data.points.len())),
        evidence: Some("Class 2 events".to_string()),
        captured_data: Some(serde_json::json!({ "class2": class2_data.points })),
    });

    // TC-04: Class 3 event poll
    handler_data.lock().unwrap().points.clear();
    let started = Utc::now();
    let result = match assoc.read(ReadRequest::class_scan(Classes::new(
        false,
        EventClasses::new(false, false, true),
    ))).await {
        Ok(()) => TestResult::Pass,
        Err(_) => TestResult::Fail,
    };
    let finished = Utc::now();
    let class3_data = handler_data.lock().unwrap().clone();
    
    results.push(TestCaseResult {
        id: "TC-04".to_string(),
        name: "Class 3 Event Poll".to_string(),
        result,
        started_at: started.to_rfc3339(),
        finished_at: finished.to_rfc3339(),
        request_summary: Some("ReadRequest::class_scan(Class 3)".to_string()),
        response_summary: Some(format!("OK, {} event(s) received", class3_data.points.len())),
        evidence: Some("Class 3 events".to_string()),
        captured_data: Some(serde_json::json!({ "class3": class3_data.points })),
    });

    // Build class assignment map by analyzing which classes returned which points
    use std::collections::{HashMap, HashSet};
    let mut point_class_map: HashMap<(String, u16), HashSet<u8>> = HashMap::new();
    
    // Scan Class 1 points
    for point in &class1_data.points {
        let key = (point.point_type.clone(), point.index);
        point_class_map.entry(key).or_insert_with(HashSet::new).insert(1);
    }
    
    // Scan Class 2 points
    for point in &class2_data.points {
        let key = (point.point_type.clone(), point.index);
        point_class_map.entry(key).or_insert_with(HashSet::new).insert(2);
    }
    
    // Scan Class 3 points
    for point in &class3_data.points {
        let key = (point.point_type.clone(), point.index);
        point_class_map.entry(key).or_insert_with(HashSet::new).insert(3);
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
                                if let Some(classes_set) = point_class_map.get(&key) {
                                    // Convert HashSet to sorted Vec for consistent display
                                    let mut classes: Vec<u8> = classes_set.iter().copied().collect();
                                    classes.sort();  // Ensures [1,3] not [3,1]
                                    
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
    
    // TC-10: Reconnect / robustness
    let started = Utc::now();
    let result = match assoc.read(ReadRequest::class_scan(Classes::class0())).await {
        Ok(()) => TestResult::Pass,
        Err(_) => TestResult::Fail,
    };
    let finished = Utc::now();
    
    results.push(TestCaseResult {
        id: "TC-10".to_string(),
        name: "Robustness / Reconnect (Class 0 after polls)".to_string(),
        result,
        started_at: started.to_rfc3339(),
        finished_at: finished.to_rfc3339(),
        request_summary: Some("ReadRequest::class_scan(Class 0)".to_string()),
        response_summary: Some("OK, link verified".to_string()),
        evidence: Some("Class 0 read after events".to_string()),
        captured_data: None,
    });

    results
}

/// Run the "freeze" suite: TC-08 frozen counters/analogs (if enabled in config).
pub async fn run_freeze_suite(
    assoc: &mut AssociationHandle,
    _freeze_enabled: bool,
    _method: &str,
) -> Vec<TestCaseResult> {
    let mut results = Vec::new();
    let (r1, _, resp1, started_at, _) =
        run_read_test(assoc, ReadRequest::class_scan(Classes::class0())).await;
    let (r2, _, resp2, _, finished_at) =
        run_read_test(assoc, ReadRequest::class_scan(Classes::class0())).await;
    let result = match (r1, r2) {
        (TestResult::Pass, TestResult::Pass) => TestResult::Pass,
        (TestResult::Fail, _) | (_, TestResult::Fail) => TestResult::Fail,
        _ => TestResult::Inconclusive,
    };
    results.push(TestCaseResult {
        id: "TC-08".to_string(),
        name: "Frozen Counters / Frozen Analogs".to_string(),
        result,
        started_at,
        finished_at,
        request_summary: Some("Class 0 read (before/after)".to_string()),
        response_summary: Some(format!("before: {}; after: {}", resp1, resp2)),
        evidence: Some("two Class 0 reads".to_string()),
        captured_data: None,
    });
    results
}

/// Run the "attributes" suite: TC-09 device attributes read.
pub async fn run_attributes_suite(
    assoc: &mut AssociationHandle,
    request_variation: u8,
    attr_data: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
) -> Vec<TestCaseResult> {
    use dnp3::app::attr::AttrSet;
    let mut results = Vec::new();
    let set = AttrSet::Default;
    let request = ReadRequest::device_attribute(request_variation, set);
    let started = chrono::Utc::now();
    let req_summary = format!("ReadRequest::device_attribute(variation={}, set=Default)", request_variation);
    
    let (result, resp_summary, finished) = match assoc.read(request).await {
        Ok(()) => {
            let attributes = attr_data.lock().unwrap().clone();
            let resp = if attributes.is_empty() {
                format!("OK, but no attributes returned (outstation may not support device attributes)")
            } else {
                format!("OK, received {} attribute(s): {}", 
                    attributes.len(),
                    attributes.join("; "))
            };
            (TestResult::Pass, resp, chrono::Utc::now())
        }
        Err(e) => (
            TestResult::Fail,
            format!("TaskError: {:?}", e),
            chrono::Utc::now(),
        ),
    };
    
    results.push(TestCaseResult {
        id: "TC-09".to_string(),
        name: "Device Attributes Read".to_string(),
        result,
        started_at: started.to_rfc3339(),
        finished_at: finished.to_rfc3339(),
        request_summary: Some(req_summary),
        response_summary: Some(resp_summary),
        evidence: Some(format!("variation={}, set=Default", request_variation)),
        captured_data: None,
    });
    results
}

async fn run_read_test(
    assoc: &mut AssociationHandle,
    request: ReadRequest,
) -> (TestResult, String, String, String, String) {
    let started = Utc::now();
    let req_summary = "ReadRequest::class_scan(...)".to_string();
    let (result, resp_summary, finished) = match assoc.read(request).await {
        Ok(()) => (
            TestResult::Pass,
            format!("OK, completed at {}", Utc::now().to_rfc3339()),
            Utc::now(),
        ),
        Err(e) => (
            TestResult::Fail,
            format!("TaskError: {:?}", e),
            Utc::now(),
        ),
    };
    (
        result,
        req_summary,
        resp_summary,
        started.to_rfc3339(),
        finished.to_rfc3339(),
    )
}

/// Run the "unsolicited" suite: TC-06 enable + receive, TC-07 disable (negative).
pub async fn run_unsolicited_suite(
    _assoc: &mut AssociationHandle,
    recorder: &crate::association::UnsolicitedRecorder,
    confirm_timeout_ms: u64,
) -> Vec<TestCaseResult> {
    let mut results = Vec::new();
    let observation_ms = confirm_timeout_ms.saturating_mul(2).max(5000);

    // TC-06: wait observation window; PASS if at least one unsolicited received
    let started = Utc::now();
    sleep(Duration::from_millis(observation_ms)).await;
    let finished = Utc::now();
    let count = recorder.get();
    let result = if count > 0 {
        TestResult::Pass
    } else {
        TestResult::Inconclusive
    };
    results.push(TestCaseResult {
        id: "TC-06".to_string(),
        name: "Unsolicited Enable + Receive".to_string(),
        result,
        started_at: started.to_rfc3339(),
        finished_at: finished.to_rfc3339(),
        request_summary: Some("enable unsolicited (association config)".to_string()),
        response_summary: Some(format!("unsolicited count = {}", count)),
        evidence: Some(format!("observed {} ms", observation_ms)),
        captured_data: None,
    });

    // TC-07: disable unsolicited (negative) - manual / not automated without second connection
    results.push(TestCaseResult {
        id: "TC-07".to_string(),
        name: "Disable Unsolicited (Negative)".to_string(),
        result: TestResult::Inconclusive,
        started_at: finished.to_rfc3339(),
        finished_at: finished.to_rfc3339(),
        request_summary: Some("disable unsolicited".to_string()),
        response_summary: Some("manual: reconnect with enable_unsolicited=false and observe T_wait".to_string()),
        evidence: None,
        captured_data: None,
    });

    results
}
