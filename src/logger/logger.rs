//! Logger implementation

use std::sync::OnceLock;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

static LOGGER_INIT: OnceLock<()> = OnceLock::new();

/// Log level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Default for Level {
    fn default() -> Self {
        Self::Info
    }
}

impl std::fmt::Display for Level {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Level::Debug => write!(f, "DEBUG"),
            Level::Info => write!(f, "INFO"),
            Level::Warn => write!(f, "WARN"),
            Level::Error => write!(f, "ERROR"),
        }
    }
}

/// Initialize the logger
pub fn init(level: Level) {
    LOGGER_INIT.get_or_init(|| {
        let filter = match level {
            Level::Debug => EnvFilter::new("debug"),
            Level::Info => EnvFilter::new("info"),
            Level::Warn => EnvFilter::new("warn"),
            Level::Error => EnvFilter::new("error"),
        };
        
        tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer().with_target(false))
            .init();
    });
}

/// Log a debug message
pub fn debug(category: &str, message: &str) {
    tracing::debug!("[{}] {}", category, message);
}

/// Log an info message
pub fn info(category: &str, message: &str) {
    tracing::info!("[{}] {}", category, message);
}

/// Log a warning message
pub fn warn(category: &str, message: &str) {
    tracing::warn!("[{}] {}", category, message);
}

/// Log an error message
pub fn error(category: &str, message: &str) {
    tracing::error!("[{}] {}", category, message);
}

/// Log a debug message with fields
pub fn debug_f(category: &str, message: &str, fields: &[(&str, &str)]) {
    let fields_str = fields.iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join(" ");
    tracing::debug!("[{}] {} | {}", category, message, fields_str);
}

/// Log an info message with fields
pub fn info_f(category: &str, message: &str, fields: &[(&str, &str)]) {
    let fields_str = fields.iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join(" ");
    tracing::info!("[{}] {} | {}", category, message, fields_str);
}

/// Log a warning message with fields
pub fn warn_f(category: &str, message: &str, fields: &[(&str, &str)]) {
    let fields_str = fields.iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join(" ");
    tracing::warn!("[{}] {} | {}", category, message, fields_str);
}

/// Log an error message with fields
pub fn error_f(category: &str, message: &str, fields: &[(&str, &str)]) {
    let fields_str = fields.iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join(" ");
    tracing::error!("[{}] {} | {}", category, message, fields_str);
}

/// Set log level
pub fn set_level(level: Level) {
    // Note: In tracing, we can't dynamically change the level after initialization
    // This is a no-op if already initialized
    init(level);
}
