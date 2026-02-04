//! TOML configuration types and validation.

use serde::Deserialize;
use std::path::PathBuf;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("missing required field: {0}")]
    MissingField(String),
    #[error("invalid value: {0}")]
    InvalidValue(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("TOML parse error: {0}")]
    Toml(#[from] toml::de::Error),
}

/// Root configuration loaded from config.toml
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub app: AppConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
    pub channel: ChannelConfig,
    pub master: MasterConfig,
    pub associations: Vec<AssociationEntry>,
    #[serde(default)]
    pub scans: Vec<ScanEntry>,
    #[serde(default)]
    pub unsolicited: UnsolicitedConfig,
    #[serde(default)]
    pub freeze: FreezeConfig,
    #[serde(default)]
    pub device_attributes: DeviceAttributesConfig,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    #[serde(default = "default_app_name")]
    pub name: String,
    #[serde(default = "default_out_dir")]
    pub out_dir: PathBuf,
    #[serde(default = "default_report_file")]
    pub report_file: String,
}

fn default_app_name() -> String {
    "dnp3-master-test-harness".to_string()
}
fn default_out_dir() -> PathBuf {
    PathBuf::from("./out")
}
fn default_report_file() -> String {
    "report.json".to_string()
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct LoggingConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
    #[serde(default)]
    pub protocol: bool,
    #[serde(default)]
    pub log_file: Option<PathBuf>,
}

fn default_log_level() -> String {
    "info".to_string()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelConfig {
    #[serde(default = "default_channel_type", rename = "type")]
    pub type_: String,
    pub endpoint: String,
    #[serde(default = "default_connect_timeout_ms")]
    pub connect_timeout_ms: u64,
    #[serde(default = "default_idle_timeout_ms")]
    pub idle_timeout_ms: u64,
    pub local_bind: Option<String>,
}

fn default_channel_type() -> String {
    "tcp".to_string()
}
fn default_connect_timeout_ms() -> u64 {
    5000
}
fn default_idle_timeout_ms() -> u64 {
    30000
}

impl Config {
    pub fn parse_toml(s: &str) -> Result<Self, ConfigError> {
        let mut config: Config = toml::from_str(s)?;
        config.apply_defaults()?;
        config.validate()?;
        Ok(config)
    }

    pub fn load_from_path(path: &std::path::Path) -> Result<Self, ConfigError> {
        let s = std::fs::read_to_string(path)?;
        Self::parse_toml(&s)
    }

    fn apply_defaults(&mut self) -> Result<(), ConfigError> {
        if self.associations.is_empty() {
            return Err(ConfigError::MissingField(
                "at least one [[associations]] entry required".to_string(),
            ));
        }
        for assoc in &mut self.associations {
            if assoc.startup_integrity_classes.is_none() {
                assoc.startup_integrity_classes = Some(true);
            }
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), ConfigError> {
        if self.channel.endpoint.is_empty() {
            return Err(ConfigError::MissingField("channel.endpoint".to_string()));
        }
        match self.channel.type_.as_str() {
            "tcp" | "tls" => {}
            _ => {
                return Err(ConfigError::InvalidValue(format!(
                    "channel.type must be 'tcp' or 'tls', got '{}'",
                    self.channel.type_
                )))
            }
        }
        if self.channel.connect_timeout_ms == 0 {
            return Err(ConfigError::InvalidValue(
                "channel.connect_timeout_ms must be > 0".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasterConfig {
    pub master_address: u16,
    #[serde(default = "default_decode_level")]
    pub decode_level: String,
    #[serde(default)]
    pub link_timeout_ms: Option<u64>,
    #[serde(default)]
    pub app_timeout_ms: Option<u64>,
}

fn default_decode_level() -> String {
    "object_values".to_string()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssociationEntry {
    pub name: String,
    pub outstation_address: u16,
    #[serde(default)]
    pub enable_unsolicited: bool,
    pub startup_integrity_classes: Option<bool>,
    #[serde(default)]
    pub response_timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScanEntry {
    pub name: String,
    #[serde(rename = "type")]
    pub type_: String,
    #[serde(default)]
    pub classes: Vec<u8>,
    #[serde(default)]
    pub period_ms: u64,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct UnsolicitedConfig {
    #[serde(default)]
    pub expect_enabled: bool,
    #[serde(default = "default_confirm_timeout_ms")]
    pub confirm_timeout_ms: u64,
}

fn default_confirm_timeout_ms() -> u64 {
    2000
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct FreezeConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_freeze_method")]
    pub method: String,
    #[serde(default)]
    pub expect_frozen_events: bool,
}

fn default_freeze_method() -> String {
    "freeze_and_clear".to_string()
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct DeviceAttributesConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub request_variation: u8,
}

// Serde uses type_ for "type" keyword
impl ChannelConfig {
    pub fn channel_type(&self) -> &str {
        &self.type_
    }
}

impl ScanEntry {
    pub fn scan_type(&self) -> &str {
        &self.type_
    }
}

impl Config {
    pub fn connect_timeout_duration(&self) -> Duration {
        Duration::from_millis(self.channel.connect_timeout_ms)
    }

    pub fn app_timeout_duration(&self) -> Duration {
        self.master
            .app_timeout_ms
            .map(Duration::from_millis)
            .unwrap_or(Duration::from_secs(5))
    }
}
