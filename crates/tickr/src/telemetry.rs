mod error;

use tracing::Level;
use tracing_subscriber::{EnvFilter, fmt, fmt::format::FmtSpan};

use crate::config::{LogConfig, log::Format};

pub use error::TelemetryError;

pub fn init(config: &LogConfig) -> Result<(), TelemetryError> {
    let filter = create_env_filter(&config.level);
    match config.format {
        Format::Json => init_json_subscriber(filter)?,
        Format::Pretty => init_pretty_subscriber(filter)?,
    }
    Ok(())
}

fn create_env_filter(level: &str) -> EnvFilter {
    EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new(level))
        .unwrap_or_else(|_| EnvFilter::new(Level::INFO.as_str()))
}

fn init_json_subscriber(filter: EnvFilter) -> Result<(), TelemetryError> {
    fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_file(true)
        .with_line_number(true)
        .with_ansi(false)
        .with_thread_ids(true)
        .json()
        .with_current_span(true)
        .with_span_list(true)
        .with_span_events(FmtSpan::CLOSE)
        .try_init()?;
    Ok(())
}

fn init_pretty_subscriber(filter: EnvFilter) -> Result<(), TelemetryError> {
    fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_file(true)
        .with_line_number(true)
        .with_ansi(true)
        .with_thread_ids(true)
        .pretty()
        .with_span_events(FmtSpan::CLOSE | FmtSpan::ENTER)
        .try_init()?;
    Ok(())
}
