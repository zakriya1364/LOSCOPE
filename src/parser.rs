use crate::models::LogEntry;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

/// Parse a single logcat line into a `LogEntry`.
///
/// Returns `None` if the line is empty or completely unparseable,
/// but never crashes on malformed input.
pub fn parse_line(line: &str) -> Option<LogEntry> {
    LogEntry::parse(line)
}

/// Parse a logcat file and return all entries.
///
/// Handles multiple logcat formats (threadtime, time, brief, tag-based).
/// Malformed lines are preserved as best-effort entries rather than causing errors.
pub fn parse_file(path: &Path) -> Result<Vec<LogEntry>> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read log file: {}", path.display()))?;

    let entries: Vec<LogEntry> = content
        .lines()
        .filter_map(|line| parse_line(line))
        .collect();

    Ok(entries)
}

/// Parse logcat from a string (e.g., stdin).
pub fn parse_str(content: &str) -> Vec<LogEntry> {
    content
        .lines()
        .filter_map(|line| parse_line(line))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_parse_threadtime_format() {
        let line = "01-06 10:15:23.123 1234  5678 D/ActivityManager: Starting activity";
        let entry = parse_line(line);
        assert!(entry.is_some());
        let e = entry.unwrap();
        assert_eq!(e.tag, "ActivityManager");
        assert_eq!(e.pid, 1234);
        assert!(e.tid.is_some());
        assert_eq!(e.priority.to_string(), "D");
    }

    #[test]
    fn test_parse_threadtime_without_tid() {
        let line = "01-06 10:15:23.123 1234    D/ActivityManager: Starting activity";
        let entry = parse_line(line);
        assert!(entry.is_some());
        let e = entry.unwrap();
        assert_eq!(e.tag, "ActivityManager");
        assert_eq!(e.pid, 1234);
        assert!(e.tid.is_none());
    }

    #[test]
    fn test_parse_brief_format() {
        let line = "1234/5678 D/ActivityManager: Starting activity";
        let entry = parse_line(line);
        assert!(entry.is_some());
        let e = entry.unwrap();
        assert_eq!(e.tag, "ActivityManager");
        assert_eq!(e.pid, 1234);
        assert_eq!(e.priority.to_string(), "D");
    }

    #[test]
    fn test_parse_time_format() {
        let line = "01-06 10:15:23.123 ActivityManager 1234: Starting activity";
        let entry = parse_line(line);
        assert!(entry.is_some());
        let e = entry.unwrap();
        assert_eq!(e.tag, "ActivityManager");
        assert_eq!(e.pid, 1234);
    }

    #[test]
    fn test_parse_malformed_line() {
        let entry = parse_line("this is not a valid log line");
        // Should not crash, may produce a best-effort entry
        assert!(entry.is_some());
    }

    #[test]
    fn test_parse_empty_line() {
        let entry = parse_line("");
        assert!(entry.is_none());
    }

    #[test]
    fn test_parse_file_with_mixed_formats() {
        let tmpdir = tempfile::tempdir().unwrap();
        let file = tmpdir.path().join("test_logcat.txt");
        fs::write(&file, "01-06 10:15:23.123 1234  5678 D/Tag: msg\nsome random text\n01-06 10:16:00.000 5678 I/Tag: info msg\n").unwrap();
        let entries = parse_file(&file).unwrap();
        assert_eq!(entries.len(), 2);
    }
}
