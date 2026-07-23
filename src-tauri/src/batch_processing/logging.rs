use serde::{Deserialize, Serialize};

/// A single log entry for a batch job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchLogEntry {
    pub timestamp: String,
    pub level: LogLevel,
    pub message: String,
    pub item_info: Option<String>,
}

/// Log severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

/// In-memory logger for batch job execution
pub struct BatchLogger {
    entries: Vec<BatchLogEntry>,
    max_entries: usize,
}

impl BatchLogger {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries,
        }
    }

    /// Add a log entry
    pub fn log(&mut self, level: LogLevel, message: String, item_info: Option<String>) {
        if self.entries.len() >= self.max_entries {
            self.entries.remove(0);
        }
        self.entries.push(BatchLogEntry {
            timestamp: chrono_now(),
            level,
            message,
            item_info,
        });
    }

    /// Get all log entries
    pub fn entries(&self) -> &[BatchLogEntry] {
        &self.entries
    }

    /// Get entries filtered by level
    pub fn entries_by_level(&self, level: LogLevel) -> Vec<&BatchLogEntry> {
        self.entries.iter().filter(|e| e.level == level).collect()
    }

    /// Clear all entries
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Generate a consistent epoch-seconds timestamp
fn chrono_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}", now.as_secs())
}

impl Default for BatchLogger {
    fn default() -> Self {
        Self::new(1000)
    }
}
