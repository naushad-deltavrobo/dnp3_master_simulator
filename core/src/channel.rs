//! Build Stepfunc master channel (TCP) from config.

use crate::config::{Config, ConfigError};
use crate::gate::StateListener;
use dnp3::app::ConnectStrategy;
use dnp3::decode::{AppDecodeLevel, DecodeLevel};
use dnp3::link::{EndpointAddress, LinkErrorMode};
use dnp3::master::MasterChannelConfig;
use dnp3::tcp::{ClientState, ConnectOptions, EndpointList};

/// Create MasterChannelConfig from config.
pub fn master_channel_config(cfg: &Config) -> Result<MasterChannelConfig, ConfigError> {
    let addr = EndpointAddress::try_from(cfg.master.master_address)
        .map_err(|e| ConfigError::InvalidValue(format!("invalid master_address: {:?}", e)))?;
    let mut mcc = MasterChannelConfig::new(addr);
    let decode_level = decode_level_from_str(&cfg.master.decode_level)?;
    mcc.decode_level = decode_level;
    Ok(mcc)
}

fn decode_level_from_str(s: &str) -> Result<DecodeLevel, ConfigError> {
    let app = match s.to_lowercase().as_str() {
        "nothing" => AppDecodeLevel::Nothing,
        "header" => AppDecodeLevel::Header,
        "object_headers" | "objectheaders" => AppDecodeLevel::ObjectHeaders,
        "object_values" | "objectvalues" => AppDecodeLevel::ObjectValues,
        _ => return Err(ConfigError::InvalidValue(format!("unknown decode_level: {}", s))),
    };
    Ok(DecodeLevel::from(app))
}

/// Spawn master TCP client and return (MasterChannel, watch receiver for ClientState).
/// Caller must run within a Tokio runtime.
pub fn spawn_master_tcp(
    cfg: &Config,
) -> Result<
    (
        dnp3::master::MasterChannel,
        tokio::sync::watch::Receiver<ClientState>,
    ),
    ConfigError,
> {
    if cfg.channel.channel_type() != "tcp" {
        return Err(ConfigError::InvalidValue(
            "only tcp channel is supported in Phase 1".to_string(),
        ));
    }

    let (listener, rx) = StateListener::new(ClientState::Disabled);
    let link_error_mode = LinkErrorMode::Discard;
    let config = master_channel_config(cfg)?;
    let endpoints = EndpointList::single(cfg.channel.endpoint.clone());
    let connect_strategy = ConnectStrategy::default();
    let mut connect_options = ConnectOptions::default();
    connect_options.set_connect_timeout(cfg.connect_timeout_duration());

    let channel = dnp3::tcp::spawn_master_tcp_client_2(
        link_error_mode,
        config,
        endpoints,
        connect_strategy,
        connect_options,
        Box::new(listener),
    );

    tracing::info!("master TCP client spawned, endpoint={}", cfg.channel.endpoint);
    Ok((channel, rx))
}