//! DNP3 Master Test Harness core library.

pub mod config;
pub mod channel;
pub mod gate;
pub mod association;
pub mod report;
pub mod tests;

pub use config::{Config, ConfigError};
pub use channel::{spawn_master_tcp, master_channel_config};
pub use gate::{StateListener, wait_for_connected};
pub use association::{
    association_config,
    outstation_address,
    NoOpReadHandler,
    DeviceAttributeReadHandler,
    DetailedReadHandler,
    NoOpAssociationHandler,
    NoOpAssociationInformation,
    UnsolicitedRecorder,
    UnsolicitedRecorderWrapper,
    CapturedData,
    DataPoint,
    decode_flags,
};
pub use report::{RunMetadata, ConnectionStatus, TestReport, TestCaseResult, TestResult, ConfigSummary};
pub use tests::{run_core_suite, run_core_suite_detailed, run_core_suite_detailed_with_data, run_unsolicited_suite, run_freeze_suite, run_attributes_suite};
