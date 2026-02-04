//! Build AssociationConfig and no-op handlers from config.

use crate::config::{AssociationEntry, Config, ConfigError};
use dnp3::app::{MaybeAsync, ResponseHeader, Timeout};
use dnp3::app::measurement::{
    BinaryInput, AnalogInput, Counter, DoubleBitBinaryInput,
    FrozenCounter, FrozenAnalogInput, BinaryOutputStatus, AnalogOutputStatus,
};
use dnp3::link::EndpointAddress;
use dnp3::master::{
    AssociationConfig, AssociationHandler, AssociationInformation, Classes, EventClasses,
    ReadHandler, ReadType, HeaderInfo,
};
use std::time::Duration;
use tracing::info;
use serde::{Serialize, Deserialize};

/// Captured data point for all point types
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
    pub actual_classes: Option<Vec<u8>>,
}

/// Container for all captured data
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CapturedData {
    pub points: Vec<DataPoint>,
}

/// Decode DNP3 flags byte to human-readable strings
pub fn decode_flags(flags: u8) -> Vec<String> {
    let mut result = Vec::new();
    if flags & 0x01 != 0 { result.push("ONLINE".to_string()); }
    if flags & 0x02 != 0 { result.push("RESTART".to_string()); }
    if flags & 0x04 != 0 { result.push("COMM_LOST".to_string()); }
    if flags & 0x08 != 0 { result.push("REMOTE_FORCED".to_string()); }
    if flags & 0x10 != 0 { result.push("LOCAL_FORCED".to_string()); }
    if flags & 0x20 != 0 { result.push("CHATTER_FILTER".to_string()); }
    if flags & 0x40 != 0 { result.push("OVER_RANGE".to_string()); }
    if flags & 0x80 != 0 { result.push("REFERENCE_ERR".to_string()); }
    if result.is_empty() { result.push("NONE".to_string()); }
    result
}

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

/// Detailed ReadHandler that captures all point data with timestamps
pub struct DetailedReadHandler {
    pub data: std::sync::Arc<std::sync::Mutex<CapturedData>>,
    current_variation: std::sync::Arc<std::sync::Mutex<String>>,
    current_read_type: std::sync::Arc<std::sync::Mutex<Option<ReadType>>>,
}

impl DetailedReadHandler {
    pub fn new() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(CapturedData::default())),
            current_variation: std::sync::Arc::new(std::sync::Mutex::new(String::new())),
            current_read_type: std::sync::Arc::new(std::sync::Mutex::new(None)),
        }
    }

    pub fn get_data(&self) -> CapturedData {
        self.data.lock().unwrap().clone()
    }

    pub fn clear(&self) {
        self.data.lock().unwrap().points.clear();
    }
    
    fn should_capture_data(&self) -> bool {
        if let Some(read_type) = *self.current_read_type.lock().unwrap() {
            match read_type {
                ReadType::StartupIntegrity => true,  // Capture startup integrity
                ReadType::SinglePoll => true,        // Capture manual polls
                ReadType::PeriodicPoll => true,      // Capture periodic polls
                ReadType::Unsolicited => false,      // IGNORE unsolicited!
            }
        } else {
            // If no read type, don't capture (defensive)
            false
        }
    }
}

impl ReadHandler for DetailedReadHandler {
    fn begin_fragment(
        &mut self,
        read_type: ReadType,
        header: ResponseHeader,
    ) -> MaybeAsync<()> {
        info!("begin_fragment read_type={:?} header={:?}", read_type, header);
        
        // Store the current read type for filtering
        *self.current_read_type.lock().unwrap() = Some(read_type);
        
        MaybeAsync::ready(())
    }

    fn end_fragment(
        &mut self,
        read_type: ReadType,
        header: ResponseHeader,
    ) -> MaybeAsync<()> {
        info!("end_fragment read_type={:?} header={:?}", read_type, header);
        
        // Clear the read type after fragment completes
        *self.current_read_type.lock().unwrap() = None;
        
        MaybeAsync::ready(())
    }

    fn handle_binary_input(
        &mut self,
        info: HeaderInfo,
        iter: &mut dyn Iterator<Item = (BinaryInput, u16)>,
    ) {
        // Only capture if this is a solicited response
        if !self.should_capture_data() {
            info!("Ignoring unsolicited BinaryInput data");
            // Still need to consume the iterator
            for _ in iter {}
            return;
        }
        
        let variation = format!("{}", info.variation);
        *self.current_variation.lock().unwrap() = variation.clone();
        
        for (point, index) in iter {
            let timestamp = point.time.map(|t| format!("{:?}", t));
            
            let data_point = DataPoint {
                point_type: "BinaryInput".to_string(),
                index,
                value: serde_json::json!(point.value),
                flags: point.flags.value,
                flags_decoded: decode_flags(point.flags.value),
                timestamp,
                variation: variation.clone(),
                actual_classes: None,
            };
            
            self.data.lock().unwrap().points.push(data_point);
        }
    }

    fn handle_double_bit_binary_input(
        &mut self,
        info: HeaderInfo,
        iter: &mut dyn Iterator<Item = (DoubleBitBinaryInput, u16)>,
    ) {
        // Only capture if this is a solicited response
        if !self.should_capture_data() {
            info!("Ignoring unsolicited DoubleBitBinaryInput data");
            for _ in iter {}
            return;
        }
        
        let variation = format!("{}", info.variation);
        
        for (point, index) in iter {
            let timestamp = point.time.map(|t| format!("{:?}", t));
            
            let data_point = DataPoint {
                point_type: "DoubleBitBinaryInput".to_string(),
                index,
                value: serde_json::json!(format!("{:?}", point.value)),
                flags: point.flags.value,
                flags_decoded: decode_flags(point.flags.value),
                timestamp,
                variation: variation.clone(),
                actual_classes: None,
            };
            
            self.data.lock().unwrap().points.push(data_point);
        }
    }

    fn handle_analog_input(
        &mut self,
        info: HeaderInfo,
        iter: &mut dyn Iterator<Item = (AnalogInput, u16)>,
    ) {
        // Only capture if this is a solicited response
        if !self.should_capture_data() {
            info!("Ignoring unsolicited AnalogInput data");
            for _ in iter {}
            return;
        }
        
        let variation = format!("{}", info.variation);
        
        for (point, index) in iter {
            let timestamp = point.time.map(|t| format!("{:?}", t));
            
            let data_point = DataPoint {
                point_type: "AnalogInput".to_string(),
                index,
                value: serde_json::json!(point.value),
                flags: point.flags.value,
                flags_decoded: decode_flags(point.flags.value),
                timestamp,
                variation: variation.clone(),
                actual_classes: None,
            };
            
            self.data.lock().unwrap().points.push(data_point);
        }
    }

    fn handle_counter(
        &mut self,
        info: HeaderInfo,
        iter: &mut dyn Iterator<Item = (Counter, u16)>,
    ) {
        // Only capture if this is a solicited response
        if !self.should_capture_data() {
            info!("Ignoring unsolicited Counter data");
            for _ in iter {}
            return;
        }
        
        let variation = format!("{}", info.variation);
        
        for (point, index) in iter {
            let timestamp = point.time.map(|t| format!("{:?}", t));
            
            let data_point = DataPoint {
                point_type: "Counter".to_string(),
                index,
                value: serde_json::json!(point.value),
                flags: point.flags.value,
                flags_decoded: decode_flags(point.flags.value),
                timestamp,
                variation: variation.clone(),
                actual_classes: None,
            };
            
            self.data.lock().unwrap().points.push(data_point);
        }
    }

    fn handle_frozen_counter(
        &mut self,
        info: HeaderInfo,
        iter: &mut dyn Iterator<Item = (FrozenCounter, u16)>,
    ) {
        // Only capture if this is a solicited response
        if !self.should_capture_data() {
            info!("Ignoring unsolicited FrozenCounter data");
            for _ in iter {}
            return;
        }
        
        let variation = format!("{}", info.variation);
        
        for (point, index) in iter {
            let timestamp = point.time.map(|t| format!("{:?}", t));
            
            let data_point = DataPoint {
                point_type: "FrozenCounter".to_string(),
                index,
                value: serde_json::json!(point.value),
                flags: point.flags.value,
                flags_decoded: decode_flags(point.flags.value),
                timestamp,
                variation: variation.clone(),
                actual_classes: None,
            };
            
            self.data.lock().unwrap().points.push(data_point);
        }
    }

    fn handle_frozen_analog_input(
        &mut self,
        info: HeaderInfo,
        iter: &mut dyn Iterator<Item = (FrozenAnalogInput, u16)>,
    ) {
        // Only capture if this is a solicited response
        if !self.should_capture_data() {
            info!("Ignoring unsolicited FrozenAnalogInput data");
            for _ in iter {}
            return;
        }
        
        let variation = format!("{}", info.variation);
        
        for (point, index) in iter {
            let timestamp = point.time.map(|t| format!("{:?}", t));
            
            let data_point = DataPoint {
                point_type: "FrozenAnalogInput".to_string(),
                index,
                value: serde_json::json!(point.value),
                flags: point.flags.value,
                flags_decoded: decode_flags(point.flags.value),
                timestamp,
                variation: variation.clone(),
                actual_classes: None,
            };
            
            self.data.lock().unwrap().points.push(data_point);
        }
    }

    fn handle_binary_output_status(
        &mut self,
        info: HeaderInfo,
        iter: &mut dyn Iterator<Item = (BinaryOutputStatus, u16)>,
    ) {
        // Only capture if this is a solicited response
        if !self.should_capture_data() {
            info!("Ignoring unsolicited BinaryOutputStatus data");
            for _ in iter {}
            return;
        }
        
        let variation = format!("{}", info.variation);
        
        for (point, index) in iter {
            let timestamp = point.time.map(|t| format!("{:?}", t));
            
            let data_point = DataPoint {
                point_type: "BinaryOutputStatus".to_string(),
                index,
                value: serde_json::json!(point.value),
                flags: point.flags.value,
                flags_decoded: decode_flags(point.flags.value),
                timestamp,
                variation: variation.clone(),
                actual_classes: None,
            };
            
            self.data.lock().unwrap().points.push(data_point);
        }
    }

    fn handle_analog_output_status(
        &mut self,
        info: HeaderInfo,
        iter: &mut dyn Iterator<Item = (AnalogOutputStatus, u16)>,
    ) {
        // Only capture if this is a solicited response
        if !self.should_capture_data() {
            info!("Ignoring unsolicited AnalogOutputStatus data");
            for _ in iter {}
            return;
        }
        
        let variation = format!("{}", info.variation);
        
        for (point, index) in iter {
            let timestamp = point.time.map(|t| format!("{:?}", t));
            
            let data_point = DataPoint {
                point_type: "AnalogOutputStatus".to_string(),
                index,
                value: serde_json::json!(point.value),
                flags: point.flags.value,
                flags_decoded: decode_flags(point.flags.value),
                timestamp,
                variation: variation.clone(),
                actual_classes: None,
            };
            
            self.data.lock().unwrap().points.push(data_point);
        }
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
