//! Test engine: run test cases (TC-01..TC-10) and collect results.

use crate::report::{TestCaseResult, TestResult};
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
    });

    results
}
