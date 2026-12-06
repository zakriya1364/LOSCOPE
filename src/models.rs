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
    /// Try to parse a log line in threadtime format: `01-06 10:15:23.123 1234  5678 D/Tag: message`
    /// Also supports: brief, time, and tag-based formats.
    pub fn parse(line: &str) -> Option<Self> {
        let line = line.trim();
        if line.is_empty() {
            return None;
        }

        // Try threadtime format: MM-dd HH:mm:ss.SSS PID TID Tag: message
        // Example: 01-06 10:15:23.123 1234  5678 D/ActivityManager: Starting activity
        if let Some(cap) = Self::threadtime_regex().captures(line) {
            let timestamp = cap.get(1)?.as_str().to_string();
            let pid: u32 = cap.get(2)?.as_str().parse().ok()?;
            let tid_str = cap.get(3)?.as_str().trim();
            let tid: Option<u32> = if tid_str.is_empty() || tid_str == "-" {
                None
            } else {
                tid_str.parse().ok()
            };
            let tag_part = cap.get(4)?.as_str();
            // Tag may have leading slash; strip it
            let tag = tag_part.strip_prefix('/').unwrap_or(tag_part).to_string();
            let message = cap.get(5)?.as_str().trim().to_string();
            // Reconstruct full message in case it contains structured content
            Some(LogEntry {
                timestamp,
                pid,
                tid,
                priority: Self::parse_priority_from_char(tag.chars().next().unwrap_or('V')),
                tag,
                message,
            })
        } else if let Some(cap) = Self::brief_regex().captures(line) {
            // Brief format: PID/TID/ priority/ tag: message
            let pid_str = cap.get(1)?.as_str();
            let pid: u32 = pid_str.parse().ok()?;
            let tag = cap.get(2)?.as_str().to_string();
            let message = cap.get(3)?.as_str().trim().to_string();
            let priority_char = cap.get(4)?.as_str();
            let priority =
                Self::parse_priority_from_char(priority_char.chars().next().unwrap_or('V'));
            Some(LogEntry {
                timestamp: String::new(),
                pid,
                tid: None,
                priority,
                tag,
                message,
            })
        } else if let Some(cap) = Self::time_regex().captures(line) {
            // Time format: MM-dd HH:mm:ss.SSS tag PID message
            let timestamp = cap.get(1)?.as_str().to_string();
            let tag = cap.get(2)?.as_str().to_string();
            let pid_str = cap.get(3)?.as_str();
            let pid: u32 = pid_str.parse().ok()?;
            let message = cap.get(4)?.as_str().trim().to_string();
            Some(LogEntry {
                timestamp,
                pid,
                tid: None,
                priority: Self::parse_priority_from_char(tag.chars().next().unwrap_or('V')),
                tag,
                message,
            })
        } else {
            // Unknown format; preserve as unparsed entry
            Some(LogEntry {
                timestamp: line.to_string(),
                pid: 0,
                tid: None,
                priority: LogPriority::Verbose,
                tag: String::new(),
                message: line.to_string(),
            })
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

    /// Parse a tag character prefix to priority.
    fn parse_priority_from_char(c: char) -> LogPriority {
        Self::parse_priority_char(c)
    }

    /// Regex for threadtime format: MM-dd HH:mm:ss.SSS PID TID Tag: message
    fn threadtime_regex() -> regex::Regex {
        regex::Regex::new(
            r#"^(\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2}\.\d{3})\s+(\d+)\s+(\S*)\s+([^/]+?):(.+)$"#,
        )
        .expect("Valid regex")
    }

    /// Regex for brief format: PID/TID priority/tag: message
    fn brief_regex() -> regex::Regex {
        regex::Regex::new(r#"^(\d+)/(\S*)\s+([IDWEF]):(.+)$"#).expect("Valid regex")
    }

    /// Regex for time format: MM-dd HH:mm:ss.SSS tag PID message
    fn time_regex() -> regex::Regex {
        regex::Regex::new(
            r#"^(\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2}\.\d{3})\s+([^/]+?)\s+(\d+)\s+(.+)$"#,
        )
        .expect("Valid regex")
    }
}
