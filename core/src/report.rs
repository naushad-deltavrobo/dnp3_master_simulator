//! Test report and run metadata (run.json, report.json).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunMetadata {
    pub config_path: Option<PathBuf>,
    pub connection: ConnectionResult,
    pub started_at: String,
    pub finished_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionResult {
    pub status: ConnectionStatus,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConnectionStatus {
    Online,
    OutstationNotReachable,
    ConfigError,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestReport {
    pub config_used: ConfigSummary,
    pub connection: ConnectionResult,
    pub tests: Vec<TestCaseResult>,
    pub log_file: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigSummary {
    pub endpoint: String,
    pub master_address: u16,
    pub outstation_address: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestCaseResult {
    pub id: String,
    pub name: String,
    pub result: TestResult,
    pub started_at: String,
    pub finished_at: String,
    pub request_summary: Option<String>,
    pub response_summary: Option<String>,
    pub evidence: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captured_data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TestResult {
    Pass,
    Fail,
    Inconclusive,
}

impl RunMetadata {
    pub fn new(
        config_path: Option<PathBuf>,
        status: ConnectionStatus,
        message: Option<String>,
        started_at: DateTime<Utc>,
        finished_at: DateTime<Utc>,
    ) -> Self {
        Self {
            config_path,
            connection: ConnectionResult { status, message },
            started_at: started_at.to_rfc3339(),
            finished_at: finished_at.to_rfc3339(),
        }
    }
}
