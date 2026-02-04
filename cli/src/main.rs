//! DNP3 Master Test Harness CLI.

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use dnp3_master_test_core::{
    association_config, outstation_address, wait_for_connected, Config, ConfigError,
    ConnectionStatus, NoOpAssociationHandler, NoOpAssociationInformation, NoOpReadHandler,
    DeviceAttributeReadHandler, DetailedReadHandler, RunMetadata, spawn_master_tcp, 
    run_core_suite_detailed_with_data, run_unsolicited_suite, run_freeze_suite, run_attributes_suite,
    report::{ConnectionResult, TestReport, ConfigSummary, TestCaseResult, TestResult},
    UnsolicitedRecorder, UnsolicitedRecorderWrapper,
};
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;
use tracing::info;
use axum::response::IntoResponse;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "dnp3-master-test")]
#[command(about = "DNP3 Master Test Harness")]
struct Cli {
    #[arg(long, short, default_value = "config.toml")]
    config: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Connect to outstation and wait until online; write run.json.
    Connect,
    /// Run test suite (core | unsolicited | freeze | attributes).
    Run {
        #[arg(long, default_value = "core")]
        suite: String,
    },
    /// Export support bundle (report + logs) to zip.
    Export {
        #[arg(long)]
        bundle: PathBuf,
    },
    /// Start web UI server (load/save TOML, connect, run suites, view logs, export bundle).
    Serve {
        #[arg(long, default_value = "8080")]
        port: u16,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match &cli.command {
        Commands::Connect => run_connect(&cli.config),
        Commands::Run { suite } => run_suite(&cli.config, suite),
        Commands::Export { bundle } => run_export(&cli.config, bundle),
        Commands::Serve { port } => {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .context("build tokio runtime")?;
            rt.block_on(run_serve(&cli.config, *port))
        }
    }
}

fn run_connect(config_path: &std::path::Path) -> Result<()> {
    let started = chrono::Utc::now();
    let config = load_config(config_path)?;
    init_logging(&config)?;
    let out_dir = config.app.out_dir.clone();
    std::fs::create_dir_all(&out_dir).context("create out_dir")?;

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("build tokio runtime")?;

    let result: Result<(ConnectionStatus, Option<String>), ConfigError> = rt.block_on(async {
        let (mut channel, state_rx) = spawn_master_tcp(&config).map_err(|e| {
            let finished = chrono::Utc::now();
            let run = RunMetadata::new(
                Some(config_path.to_path_buf()),
                ConnectionStatus::ConfigError,
                Some(e.to_string()),
                started,
                finished,
            );
            let run_path = out_dir.join("run.json");
            let _ = std::fs::write(
                &run_path,
                serde_json::to_string_pretty(&run).unwrap_or_default(),
            );
            e
        })?;

        let assoc = &config.associations[0];
        let assoc_cfg = association_config(&config, assoc)?;
        let addr = outstation_address(assoc)?;
        channel
            .add_association(
                addr,
                assoc_cfg,
                Box::new(NoOpReadHandler),
                Box::new(NoOpAssociationHandler),
                Box::new(NoOpAssociationInformation),
            )
            .await
            .map_err(|e| {
                ConfigError::InvalidValue(format!("add_association failed: {:?}", e))
            })?;
        channel.enable().await.map_err(|_| {
            ConfigError::InvalidValue("channel enable failed".to_string())
        })?;

        let timeout = config.connect_timeout_duration() + Duration::from_secs(5);
        match wait_for_connected(state_rx, timeout).await {
            Ok(()) => Ok((ConnectionStatus::Online, None)),
            Err(()) => Ok((
                ConnectionStatus::OutstationNotReachable,
                Some("timeout waiting for Connected".to_string()),
            )),
        }
    });
    let (status, message) = result?;

    let finished = chrono::Utc::now();
    let run = RunMetadata::new(
        Some(config_path.to_path_buf()),
        status.clone(),
        message,
        started,
        finished,
    );
    let run_path = out_dir.join("run.json");
    std::fs::write(
        &run_path,
        serde_json::to_string_pretty(&run).context("serialize run.json")?,
    )
    .context("write run.json")?;
    info!("wrote {}", run_path.display());

    match status {
        ConnectionStatus::Online => {
            info!("connection: ONLINE");
            Ok(())
        }
        ConnectionStatus::OutstationNotReachable => {
            eprintln!("OUTSTATION_NOT_REACHABLE");
            std::process::exit(1);
        }
        ConnectionStatus::ConfigError => {
            eprintln!("CONFIG_ERROR");
            std::process::exit(2);
        }
    }
}

fn run_suite(config_path: &std::path::Path, suite: &str) -> Result<()> {
    let config = load_config(config_path)?;
    init_logging(&config)?;
    let out_dir = config.app.out_dir.clone();
    std::fs::create_dir_all(&out_dir).context("create out_dir")?;

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("build tokio runtime")?;

    let test_results = rt.block_on(async {
        let (mut channel, state_rx) = spawn_master_tcp(&config).map_err(anyhow::Error::from)?;
        let assoc = &config.associations[0];
        let assoc_cfg = association_config(&config, assoc).map_err(anyhow::Error::from)?;
        let addr = outstation_address(assoc).map_err(anyhow::Error::from)?;

        let test_results = match suite {
            "core" => {
                let detailed_handler = DetailedReadHandler::new();
                let handler_data = detailed_handler.data.clone();
                let mut assoc_handle = channel
                    .add_association(
                        addr,
                        assoc_cfg,
                        Box::new(detailed_handler),
                        Box::new(NoOpAssociationHandler),
                        Box::new(NoOpAssociationInformation),
                    )
                    .await
                    .map_err(|e| anyhow::anyhow!("add_association: {:?}", e))?;
                channel.enable().await.map_err(|_| anyhow::anyhow!("channel enable failed"))?;
                let timeout = config.connect_timeout_duration() + std::time::Duration::from_secs(5);
                wait_for_connected(state_rx, timeout)
                    .await
                    .map_err(|()| anyhow::anyhow!("outstation not reachable"))?;
                run_core_suite_detailed_with_data(&mut assoc_handle, handler_data).await
            }
            "unsolicited" => {
                let recorder = std::sync::Arc::new(UnsolicitedRecorder::new());
                let mut assoc_handle = channel
                    .add_association(
                        addr,
                        assoc_cfg,
                        Box::new(NoOpReadHandler),
                        Box::new(NoOpAssociationHandler),
                        Box::new(UnsolicitedRecorderWrapper(recorder.clone())),
                    )
                    .await
                    .map_err(|e| anyhow::anyhow!("add_association: {:?}", e))?;
                channel.enable().await.map_err(|_| anyhow::anyhow!("channel enable failed"))?;
                let timeout = config.connect_timeout_duration() + std::time::Duration::from_secs(5);
                wait_for_connected(state_rx, timeout)
                    .await
                    .map_err(|()| anyhow::anyhow!("outstation not reachable"))?;
                run_unsolicited_suite(
                    &mut assoc_handle,
                    &recorder,
                    config.unsolicited.confirm_timeout_ms,
                )
                .await
            }
            "freeze" => {
                let mut assoc_handle = channel
                    .add_association(
                        addr,
                        assoc_cfg,
                        Box::new(NoOpReadHandler),
                        Box::new(NoOpAssociationHandler),
                        Box::new(NoOpAssociationInformation),
                    )
                    .await
                    .map_err(|e| anyhow::anyhow!("add_association: {:?}", e))?;
                channel.enable().await.map_err(|_| anyhow::anyhow!("channel enable failed"))?;
                let timeout = config.connect_timeout_duration() + std::time::Duration::from_secs(5);
                wait_for_connected(state_rx, timeout)
                    .await
                    .map_err(|()| anyhow::anyhow!("outstation not reachable"))?;
                run_freeze_suite(
                    &mut assoc_handle,
                    config.freeze.enabled,
                    &config.freeze.method,
                )
                .await
            }
            "attributes" => {
                // Check if device attributes are disabled
                if !config.device_attributes.enabled {
                    vec![TestCaseResult {
                        id: "TC-09".to_string(),
                        name: "Device Attributes Read".to_string(),
                        result: TestResult::Inconclusive,
                        started_at: chrono::Utc::now().to_rfc3339(),
                        finished_at: chrono::Utc::now().to_rfc3339(),
                        request_summary: Some("Skipped".to_string()),
                        response_summary: Some("device_attributes.enabled = false in config".to_string()),
                        evidence: None,
                        captured_data: None,
                    }]
                } else {
                    let attr_handler = DeviceAttributeReadHandler::new();
                    let attr_handler_clone = attr_handler.attributes.clone();
                    let mut assoc_handle = channel
                        .add_association(
                            addr,
                            assoc_cfg,
                            Box::new(attr_handler),
                            Box::new(NoOpAssociationHandler),
                            Box::new(NoOpAssociationInformation),
                        )
                        .await
                        .map_err(|e| anyhow::anyhow!("add_association: {:?}", e))?;
                    channel.enable().await.map_err(|_| anyhow::anyhow!("channel enable failed"))?;
                    let timeout = config.connect_timeout_duration() + std::time::Duration::from_secs(5);
                    wait_for_connected(state_rx, timeout)
                        .await
                        .map_err(|()| anyhow::anyhow!("outstation not reachable"))?;
                    run_attributes_suite(
                        &mut assoc_handle,
                        config.device_attributes.request_variation,
                        attr_handler_clone,
                    )
                    .await
                }
            }
            _ => anyhow::bail!("unknown suite: {} (use: core, unsolicited, freeze, attributes)", suite),
        };

        Ok(test_results)
    })?;

    let report = TestReport {
        config_used: ConfigSummary {
            endpoint: config.channel.endpoint.clone(),
            master_address: config.master.master_address,
            outstation_address: Some(config.associations[0].outstation_address),
        },
        connection: ConnectionResult {
            status: ConnectionStatus::Online,
            message: None,
        },
        tests: test_results,
        log_file: config.logging.log_file.clone(),
    };

    let report_path = out_dir.join(&config.app.report_file);
    std::fs::write(
        &report_path,
        serde_json::to_string_pretty(&report).context("serialize report")?,
    )
    .context("write report.json")?;
    info!("wrote {}", report_path.display());

    Ok(())
}

fn run_export(config_path: &std::path::Path, bundle_path: &std::path::Path) -> Result<()> {
    let config = load_config(config_path)?;
    let out_dir = &config.app.out_dir;
    std::fs::create_dir_all(bundle_path.parent().unwrap_or(std::path::Path::new(".")))
        .context("create bundle parent dir")?;

    let file = std::fs::File::create(bundle_path).context("create bundle zip")?;
    let mut zip = zip::ZipWriter::new(file);
    let options: zip::write::FileOptions<()> = zip::write::FileOptions::default()
        .unix_permissions(0o644)
        .compression_method(zip::CompressionMethod::Deflated);

    // Redacted config (same content, no secrets field in our schema; add config as-is)
    if let Ok(contents) = std::fs::read_to_string(config_path) {
        zip.start_file("config.toml", options)?;
        zip.write_all(contents.as_bytes())?;
    }

    // report.json
    let report_path = out_dir.join(&config.app.report_file);
    if report_path.exists() {
        if let Ok(contents) = std::fs::read_to_string(&report_path) {
            zip.start_file("report.json", options)?;
            zip.write_all(contents.as_bytes())?;
        }
    }

    // run.json
    let run_path = out_dir.join("run.json");
    if run_path.exists() {
        if let Ok(contents) = std::fs::read_to_string(&run_path) {
            zip.start_file("run.json", options)?;
            zip.write_all(contents.as_bytes())?;
        }
    }

    // Log file
    if let Some(log_path) = &config.logging.log_file {
        if log_path.exists() {
            if let Ok(contents) = std::fs::read_to_string(log_path) {
                zip.start_file("dnp3.log", options)?;
                zip.write_all(contents.as_bytes())?;
            }
        }
    }

    // metadata
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let version = option_env!("CARGO_PKG_VERSION").unwrap_or("0.1.0");
    let metadata = format!(
        "OS: {}\nArch: {}\nVersion: {}\nTimestamp: {}",
        os,
        arch,
        version,
        chrono::Utc::now().to_rfc3339()
    );
    zip.start_file("metadata.txt", options)?;
    zip.write_all(metadata.as_bytes())?;

    zip.finish().context("finish zip")?;
    info!("wrote bundle {}", bundle_path.display());
    Ok(())
}

#[derive(Clone)]
struct AppState {
    config_path: PathBuf,
}

async fn run_serve(config_path: &std::path::Path, port: u16) -> Result<()> {
    let state = AppState {
        config_path: config_path.to_path_buf(),
    };
    let app = axum::Router::new()
        .route("/", axum::routing::get(serve_index))
        .route("/api/report", axum::routing::get(api_report))
        .route("/api/logs", axum::routing::get(api_logs))
        .route("/api/connect", axum::routing::post(api_connect))
        .route("/api/run", axum::routing::post(api_run))
        .route("/api/export", axum::routing::post(api_export))
        .with_state(state);

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
    info!("UI server at http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.context("bind")?;
    axum::serve(listener, app).await.context("serve")?;
    Ok(())
}

async fn serve_index() -> axum::response::Html<&'static str> {
    axum::response::Html(include_str!("../ui/index.html"))
}

async fn api_report(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> axum::response::Response {
    let config = match load_config(&state.config_path) {
        Ok(c) => c,
        Err(_) => return axum::response::Json(serde_json::json!({"error": "config load failed"})).into_response(),
    };
    let path = config.app.out_dir.join(&config.app.report_file);
    match std::fs::read_to_string(&path) {
        Ok(s) => match serde_json::from_str::<serde_json::Value>(&s) {
            Ok(v) => axum::response::Json(v).into_response(),
            Err(_) => axum::response::Json(serde_json::json!({"error": "invalid json"})).into_response(),
        },
        Err(_) => axum::response::Json(serde_json::json!({"error": "report not found"})).into_response(),
    }
}

async fn api_logs(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> axum::response::Response {
    let config = match load_config(&state.config_path) {
        Ok(c) => c,
        Err(_) => return axum::response::Json(serde_json::json!({"error": "config load failed"})).into_response(),
    };
    let path = match &config.logging.log_file {
        Some(p) => p.clone(),
        None => return axum::response::Json(serde_json::json!({"logs": ""})).into_response(),
    };
    match std::fs::read_to_string(&path) {
        Ok(s) => axum::response::Json(serde_json::json!({"logs": s})).into_response(),
        Err(_) => axum::response::Json(serde_json::json!({"logs": ""})).into_response(),
    }
}

async fn api_connect(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> axum::response::Response {
    let path = state.config_path.clone();
    let result = tokio::task::spawn_blocking(move || run_connect(&path)).await;
    match result {
        Ok(Ok(())) => axum::response::Json(serde_json::json!({"status": "ONLINE"})).into_response(),
        Ok(Err(e)) => axum::response::Json(serde_json::json!({"status": "FAIL", "error": e.to_string()})).into_response(),
        Err(e) => axum::response::Json(serde_json::json!({"status": "FAIL", "error": e.to_string()})).into_response(),
    }
}

async fn api_run(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::extract::Json(body): axum::extract::Json<serde_json::Value>,
) -> axum::response::Response {
    let suite = body.get("suite").and_then(|v| v.as_str()).unwrap_or("core").to_string();
    let path = state.config_path.clone();
    let result = tokio::task::spawn_blocking(move || run_suite(&path, &suite)).await;
    match result {
        Ok(Ok(())) => axum::response::Json(serde_json::json!({"status": "OK"})).into_response(),
        Ok(Err(e)) => axum::response::Json(serde_json::json!({"status": "FAIL", "error": e.to_string()})).into_response(),
        Err(e) => axum::response::Json(serde_json::json!({"status": "FAIL", "error": e.to_string()})).into_response(),
    }
}

async fn api_export(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> axum::response::Response {
    let config = match load_config(&state.config_path) {
        Ok(c) => c,
        Err(_) => return axum::response::Json(serde_json::json!({"error": "config load failed"})).into_response(),
    };
    let bundle_path = config.app.out_dir.join("bundle.zip");
    let path = state.config_path.clone();
    let out_path = bundle_path.clone();
    let result = tokio::task::spawn_blocking(move || run_export(&path, &bundle_path)).await;
    match result {
        Ok(Ok(())) => axum::response::Json(serde_json::json!({"status": "OK", "path": out_path.to_string_lossy()})).into_response(),
        Ok(Err(e)) => axum::response::Json(serde_json::json!({"status": "FAIL", "error": e.to_string()})).into_response(),
        Err(e) => axum::response::Json(serde_json::json!({"status": "FAIL", "error": e.to_string()})).into_response(),
    }
}

fn load_config(path: &std::path::Path) -> Result<Config> {
    Config::load_from_path(path).map_err(Into::into)
}

fn init_logging(config: &Config) -> Result<()> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static LOGGING_INITIALIZED: AtomicBool = AtomicBool::new(false);

    // Only initialize once; subsequent calls are no-ops
    if LOGGING_INITIALIZED.swap(true, Ordering::SeqCst) {
        return Ok(());
    }

    let level = config.logging.level.as_str();
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(level));
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr);
    if let Some(log_path) = &config.logging.log_file {
        if let Some(parent) = log_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path)
            .context("open log file")?;
        let subscriber = subscriber.with_writer(std::sync::Mutex::new(file));
        let _ = tracing_subscriber::util::SubscriberInitExt::try_init(subscriber);
    } else {
        let _ = tracing_subscriber::util::SubscriberInitExt::try_init(subscriber);
    }
    Ok(())
}
