use std::sync::OnceLock;

/// Represents the priority/level of a log entry.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LogPriority {
    /// Verbose, lowest priority.
    Verbose,
    /// Debug.
    Debug,
    /// Informational.
    Info,
    /// Warning.
    Warn,
    /// Error.
    Error,
    /// Fatal event.
    Fatal,
}

impl std::fmt::Display for LogPriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogPriority::Verbose => write!(f, "V"),
            LogPriority::Debug => write!(f, "D"),
            LogPriority::Info => write!(f, "I"),
            LogPriority::Warn => write!(f, "W"),
            LogPriority::Error => write!(f, "E"),
            LogPriority::Fatal => write!(f, "F"),
        }
    }
}

/// Represents a single Android logcat entry.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LogEntry {
    /// Timestamp of the log entry.
    pub timestamp: String,
    /// Process ID.
    pub pid: u32,
    /// Thread ID where available.
    pub tid: Option<u32>,
    /// Priority level.
    pub priority: LogPriority,
    /// Log tag.
    pub tag: String,
    /// The log message, potentially multiline.
    pub message: String,
}

impl LogEntry {
    /// Try to parse a log line in one of the supported Android logcat formats.
    ///
    /// Supported formats (tried in order, first match wins):
    /// 1. Threadtime: `MM-DD HH:MM:SS.mmm PID TID PRIORITY TAG: message`
    ///    Example: `12-06 13:20:15.123 1234 5678 E AndroidRuntime: FATAL EXCEPTION: main`
    /// 2. Time: `MM-DD HH:MM:SS.mmm PRIORITY/TAG(PID): message`
    ///    Example: `12-06 13:20:15.123 E/AndroidRuntime(1234): FATAL EXCEPTION: main`
    /// 3. Brief: `PRIORITY/TAG(PID): message`
    ///    Example: `E/ActivityManager(1234): Starting activity`
    ///
    /// Returns `None` for empty or unparseable lines.
    pub fn parse(line: &str) -> Option<Self> {
        let line = line.trim();
        if line.is_empty() {
            return None;
        }

        // Try threadtime format first: MM-DD HH:MM:SS.mmm PID TID PRIORITY TAG: message
        if let Some(cap) = Self::threadtime_regex().captures(line) {
            let timestamp = cap.get(1)?.as_str().to_string();
            let pid: u32 = cap.get(2)?.as_str().parse().ok()?;
            let tid: Option<u32> = cap.get(3).and_then(|m| m.as_str().parse().ok());
            let priority_char = cap.get(4)?.as_str();
            let priority = Self::parse_priority_char(priority_char.chars().next().unwrap_or('V'));
            let tag = cap.get(5)?.as_str().trim().to_string();
            let message = cap.get(6)?.as_str().trim().to_string();
            Some(LogEntry {
                timestamp,
                pid,
                tid,
                priority,
                tag,
                message,
            })
        } else if let Some(cap) = Self::threadtime_no_tid_regex().captures(line) {
            let timestamp = cap.get(1)?.as_str().to_string();
            let pid: u32 = cap.get(2)?.as_str().parse().ok()?;
            let priority_char = cap.get(3)?.as_str();
            let priority = Self::parse_priority_char(priority_char.chars().next().unwrap_or('V'));
            let tag = cap.get(4)?.as_str().trim().to_string();
            let message = cap.get(5)?.as_str().trim().to_string();
            Some(LogEntry {
                timestamp,
                pid,
                tid: None,
                priority,
                tag,
                message,
            })
        } else if let Some(cap) = Self::time_regex().captures(line) {
            // Time format: MM-DD HH:MM:SS.mmm PRIORITY/TAG(PID): message
            let timestamp = cap.get(1)?.as_str().to_string();
            let priority_char = cap.get(2)?.as_str();
            let priority = Self::parse_priority_char(priority_char.chars().next().unwrap_or('V'));
            let tag = cap.get(3)?.as_str().trim().to_string();
            let pid: u32 = cap.get(4)?.as_str().trim().parse().unwrap_or(0);
            let message = cap.get(5)?.as_str().trim().to_string();
            Some(LogEntry {
                timestamp,
                pid,
                tid: None,
                priority,
                tag,
                message,
            })
        } else if let Some(cap) = Self::brief_regex().captures(line) {
            // Brief format: PRIORITY/TAG(PID): message
            let priority_char = cap.get(1)?.as_str();
            let priority = Self::parse_priority_char(priority_char.chars().next().unwrap_or('V'));
            let tag = cap.get(2)?.as_str().trim().to_string();
            let pid: u32 = cap.get(3)?.as_str().trim().parse().unwrap_or(0);
            let message = cap.get(4)?.as_str().trim().to_string();
            Some(LogEntry {
                timestamp: String::new(),
                pid,
                tid: None,
                priority,
                tag,
                message,
            })
        } else {
            None
        }
    }

    /// Parse a priority character like 'D', 'E', 'W', etc.
    fn parse_priority_char(c: char) -> LogPriority {
        match c.to_ascii_uppercase() {
            'V' => LogPriority::Verbose,
            'D' => LogPriority::Debug,
            'I' => LogPriority::Info,
            'W' => LogPriority::Warn,
            'E' => LogPriority::Error,
            'F' => LogPriority::Fatal,
            _ => LogPriority::Verbose,
        }
    }

    /// Regex for threadtime format: MM-DD HH:MM:SS.mmm PID TID PRIORITY TAG: message
    fn threadtime_regex() -> &'static regex::Regex {
        static CACHE: OnceLock<regex::Regex> = OnceLock::new();
        CACHE.get_or_init(|| {
            regex::Regex::new(
                r#"^(\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2}\.\d{3})\s+(\d+)\s+(\d+)\s+([VDIWEF])\s+([^:]+?):\s*(.+)$"#,
            )
            .expect("Valid regex")
        })
    }

    /// Regex for threadtime without TID: MM-DD HH:MM:SS.mmm PID PRIORITY TAG: message
    fn threadtime_no_tid_regex() -> &'static regex::Regex {
        static CACHE: OnceLock<regex::Regex> = OnceLock::new();
        CACHE.get_or_init(|| {
            regex::Regex::new(
                r#"^(\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2}\.\d{3})\s+(\d+)\s+([VDIWEF])\s+([^:]+?):\s*(.+)$"#,
            )
            .expect("Valid regex")
        })
    }

    /// Regex for time format: MM-DD HH:MM:SS.mmm PRIORITY/TAG(PID): message
    fn time_regex() -> &'static regex::Regex {
        static CACHE: OnceLock<regex::Regex> = OnceLock::new();
        CACHE.get_or_init(|| {
            regex::Regex::new(
                r#"^(\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2}\.\d{3})\s+([VDIWEF])/([^ (]+)\(\s*(\d+)\s*\):\s*(.+)$"#,
            )
            .expect("Valid regex")
        })
    }

    /// Regex for brief format: PRIORITY/TAG(PID): message
    fn brief_regex() -> &'static regex::Regex {
        static CACHE: OnceLock<regex::Regex> = OnceLock::new();
        CACHE.get_or_init(|| {
            regex::Regex::new(r#"^([VDIWEF])/([^ (]+)\(\s*(\d+)\s*\):\s*(.+)$"#)
                .expect("Valid regex")
        })
    }
}
