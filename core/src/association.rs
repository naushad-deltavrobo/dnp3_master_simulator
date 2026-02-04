//! Build AssociationConfig and no-op handlers from config.

use crate::config::{AssociationEntry, Config, ConfigError};
use dnp3::app::{MaybeAsync, ResponseHeader, Timeout};
use dnp3::link::EndpointAddress;
use dnp3::master::{
    AssociationConfig, AssociationHandler, AssociationInformation, Classes, EventClasses,
    ReadHandler, ReadType, HeaderInfo,
};
use std::time::Duration;
use tracing::info;

/// Build AssociationConfig for the given association entry.
pub fn association_config(
    cfg: &Config,
    assoc: &AssociationEntry,
) -> Result<AssociationConfig, ConfigError> {
    let disable_unsol = if assoc.enable_unsolicited {
        EventClasses::none()
    } else {
        EventClasses::all()
    };
    let enable_unsol = if assoc.enable_unsolicited {
        EventClasses::all()
    } else {
        EventClasses::none()
    };
    let startup_integrity = assoc
        .startup_integrity_classes
        .unwrap_or(true);
    let startup_integrity_classes = if startup_integrity {
        Classes::class0()
    } else {
        Classes::none()
    };
    let event_scan_on_events_available = EventClasses::none();

    let mut config = AssociationConfig::new(
        disable_unsol,
        enable_unsol,
        startup_integrity_classes,
        event_scan_on_events_available,
    );

    let timeout_ms = assoc
        .response_timeout_ms
        .or(cfg.master.app_timeout_ms)
        .unwrap_or(5000);
    config.response_timeout = Timeout::saturating(Duration::from_millis(timeout_ms));

    Ok(config)
}

/// No-op ReadHandler for Phase 1 (connect only).
pub struct NoOpReadHandler;

impl ReadHandler for NoOpReadHandler {
    fn begin_fragment(
        &mut self,
        _read_type: ReadType,
        _header: ResponseHeader,
    ) -> MaybeAsync<()> {
        MaybeAsync::ready(())
    }
    fn end_fragment(
        &mut self,
        _read_type: ReadType,
        _header: ResponseHeader,
    ) -> MaybeAsync<()> {
        MaybeAsync::ready(())
    }
}

/// Device Attribute ReadHandler that captures attribute data.
pub struct DeviceAttributeReadHandler {
    pub attributes: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl DeviceAttributeReadHandler {
    pub fn new() -> Self {
        Self {
            attributes: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }

    pub fn get_attributes(&self) -> Vec<String> {
        self.attributes.lock().unwrap().clone()
    }
}

impl ReadHandler for DeviceAttributeReadHandler {
    fn begin_fragment(
        &mut self,
        read_type: ReadType,
        header: ResponseHeader,
    ) -> MaybeAsync<()> {
        info!("begin_fragment read_type={:?} header={:?}", read_type, header);
        MaybeAsync::ready(())
    }

    fn end_fragment(
        &mut self,
        read_type: ReadType,
        header: ResponseHeader,
    ) -> MaybeAsync<()> {
        info!("end_fragment read_type={:?} header={:?}", read_type, header);
        MaybeAsync::ready(())
    }

    fn handle_device_attribute(
        &mut self,
        info: HeaderInfo,
        attr: dnp3::app::attr::AnyAttribute,
    ) {
        let attr_str = format!(
            "Variation: {}, Value: {}",
            info.variation,
            format_attribute(&attr)
        );
        info!("device_attribute: {}", attr_str);
        self.attributes.lock().unwrap().push(attr_str);
    }
}

fn format_attribute(attr: &dnp3::app::attr::AnyAttribute) -> String {
    use dnp3::app::attr::{AnyAttribute, KnownAttribute};
    match attr {
        AnyAttribute::Known(known) => match known {
            KnownAttribute::String(attr_type, s) => format!("{:?}: '{}'", attr_type, s),
            KnownAttribute::UInt(attr_type, v) => format!("{:?}: {}", attr_type, v),
            KnownAttribute::Float(attr_type, v) => format!("{:?}: {:?}", attr_type, v),
            KnownAttribute::Bool(attr_type, v) => format!("{:?}: {}", attr_type, v),
            KnownAttribute::OctetString(attr_type, bytes) => {
                format!("{:?}: {} bytes", attr_type, bytes.len())
            }
            KnownAttribute::DNP3Time(attr_type, timestamp) => {
                format!("{:?}: {}", attr_type, timestamp.raw_value())
            }
            KnownAttribute::AttributeList(attr_type, _list) => {
                format!("{:?}: variation list", attr_type)
            }
        },
        AnyAttribute::Other(attr) => format!("Unknown attribute: {:?}", attr),
    }
}

/// No-op AssociationHandler (get_current_time returns None).
pub struct NoOpAssociationHandler;

impl AssociationHandler for NoOpAssociationHandler {
    fn get_current_time(&self) -> Option<dnp3::app::Timestamp> {
        None
    }
}

/// No-op AssociationInformation (log task events only).
pub struct NoOpAssociationInformation;

impl AssociationInformation for NoOpAssociationInformation {
    fn task_start(
        &mut self,
        task_type: dnp3::master::TaskType,
        fc: dnp3::app::FunctionCode,
        seq: dnp3::app::Sequence,
    ) {
        info!("task_start type={:?} fc={:?} seq={:?}", task_type, fc, seq);
    }
    fn task_success(
        &mut self,
        task_type: dnp3::master::TaskType,
        fc: dnp3::app::FunctionCode,
        seq: dnp3::app::Sequence,
    ) {
        info!("task_success type={:?} fc={:?} seq={:?}", task_type, fc, seq);
    }
    fn task_fail(
        &mut self,
        task_type: dnp3::master::TaskType,
        error: dnp3::master::TaskError,
    ) {
        info!("task_fail type={:?} error={:?}", task_type, error);
    }
    fn unsolicited_response(&mut self, is_duplicate: bool, seq: dnp3::app::Sequence) {
        info!("unsolicited_response duplicate={} seq={:?}", is_duplicate, seq);
    }
}

pub fn outstation_address(assoc: &AssociationEntry) -> Result<EndpointAddress, ConfigError> {
    EndpointAddress::try_from(assoc.outstation_address)
        .map_err(|e| ConfigError::InvalidValue(format!("invalid outstation_address: {:?}", e)))
}

/// Records unsolicited_response count; use with UnsolicitedRecorderWrapper for add_association.
pub struct UnsolicitedRecorder {
    pub count: std::sync::atomic::AtomicUsize,
}

impl UnsolicitedRecorder {
    pub fn new() -> Self {
        Self {
            count: std::sync::atomic::AtomicUsize::new(0),
        }
    }
    pub fn get(&self) -> usize {
        self.count.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl Default for UnsolicitedRecorder {
    fn default() -> Self {
        Self::new()
    }
}

/// Wrapper so we can pass Arc<UnsolicitedRecorder> to add_association and read count later.
pub struct UnsolicitedRecorderWrapper(pub std::sync::Arc<UnsolicitedRecorder>);

impl AssociationInformation for UnsolicitedRecorderWrapper {
    fn unsolicited_response(&mut self, _is_duplicate: bool, _seq: dnp3::app::Sequence) {
        self.0.count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}
