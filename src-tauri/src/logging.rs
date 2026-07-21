use std::path::Path;
use std::str::FromStr;

use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{fmt, EnvFilter};

use crate::config::LoggingConfig;
use crate::error::AppResult;

/// Initialize the logging system
pub fn init_logging(config: &LoggingConfig, log_dir: &Path) -> AppResult<()> {
    std::fs::create_dir_all(log_dir)?;

    // Parse log level
    let level = LevelFilter::from_str(&config.level).unwrap_or(LevelFilter::INFO);

    // Environment filter (overrides config level if RUST_LOG is set)
    let env_filter = EnvFilter::builder()
        .with_default_directive(level.into())
        .from_env_lossy();

    // File appender with daily rotation
    let log_file = log_dir.join("comic_reader.log");
    let file_appender = tracing_appender::rolling::daily(log_dir, "comic_reader.log");
    let (non_blocking_file, _guard) = tracing_appender::non_blocking(file_appender);

    // File logger: JSON structured, includes all fields
    let file_layer = fmt::layer()
        .json()
        .with_writer(non_blocking_file)
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true);

    // Console logger: human-readable
    let console_layer = fmt::layer()
        .with_writer(std::io::stderr)
        .with_ansi(true)
        .with_target(true)
        .with_file(true)
        .with_line_number(true);

    // Combine layers
    tracing_subscriber::registry()
        .with(env_filter)
        .with(file_layer)
        .with(console_layer)
        .init();

    tracing::info!(
        log_level = %config.level,
        log_file = %log_file.display(),
        "Logging initialized"
    );

    Ok(())
}
