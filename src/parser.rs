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
/// Handles multiple logcat formats (threadtime, time, brief).
/// Malformed lines are safely skipped (not crash-causing).
pub fn parse_file(path: &Path) -> Result<Vec<LogEntry>> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read log file: {}", path.display()))?;

    let entries: Vec<LogEntry> = content.lines().filter_map(parse_line).collect();

    Ok(entries)
}

/// Parse logcat from a string (e.g., stdin).
pub fn parse_str(content: &str) -> Vec<LogEntry> {
    content.lines().filter_map(parse_line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- Threadtime format tests ---

    #[test]
    fn test_parse_threadtime_format() {
        let line = "12-06 13:20:15.123 1234 5678 E AndroidRuntime: FATAL EXCEPTION: main";
        let entry = parse_line(line);
        assert!(entry.is_some());
        let e = entry.unwrap();
        assert_eq!(e.tag, "AndroidRuntime");
        assert_eq!(e.pid, 1234);
        assert_eq!(e.tid, Some(5678));
        assert_eq!(e.priority.to_string(), "E");
        assert_eq!(e.timestamp, "12-06 13:20:15.123");
        assert!(e.message.contains("FATAL EXCEPTION"));
    }

    #[test]
    fn test_parse_threadtime_without_tid() {
        let line = "12-06 13:20:15.123 1234 E AndroidRuntime: FATAL EXCEPTION: main";
        let entry = parse_line(line);
        assert!(entry.is_some());
        let e = entry.unwrap();
        assert_eq!(e.tag, "AndroidRuntime");
        assert_eq!(e.pid, 1234);
        assert!(e.tid.is_none());
        assert_eq!(e.priority.to_string(), "E");
    }

    #[test]
    fn test_parse_threadtime_all_priorities() {
        let priorities = ['V', 'D', 'I', 'W', 'E', 'F'];
        for p in priorities {
            let line = format!("12-06 13:20:15.123 1000 2000 {} MyApp: test message", p);
            let entry = parse_line(&line);
            assert!(entry.is_some(), "Failed to parse priority {}", p);
            let e = entry.unwrap();
            assert_eq!(e.priority.to_string(), p.to_string());
            assert_eq!(e.tag, "MyApp");
            assert_eq!(e.pid, 1000);
            assert_eq!(e.tid, Some(2000));
        }
    }

    // --- Brief format tests ---

    #[test]
    fn test_parse_brief_format() {
        let line = "D/ActivityManager( 1234): Starting activity";
        let entry = parse_line(line);
        assert!(entry.is_some());
        let e = entry.unwrap();
        assert_eq!(e.tag, "ActivityManager");
        assert_eq!(e.pid, 1234);
        assert_eq!(e.priority.to_string(), "D");
        assert_eq!(e.message, "Starting activity");
    }

    #[test]
    fn test_parse_brief_all_priorities() {
        let priorities = ['V', 'D', 'I', 'W', 'E', 'F'];
        for p in priorities {
            let line = format!("{}/MyApp( 999): test message", p);
            let entry = parse_line(&line);
            assert!(entry.is_some(), "Failed to parse priority {}", p);
            let e = entry.unwrap();
            assert_eq!(e.priority.to_string(), p.to_string());
            assert_eq!(e.tag, "MyApp");
            assert_eq!(e.pid, 999);
        }
    }

    // --- Time format tests ---

    #[test]
    fn test_parse_time_format() {
        let line = "12-06 13:20:15.123 E/AndroidRuntime( 1234): FATAL EXCEPTION: main";
        let entry = parse_line(line);
        assert!(entry.is_some());
        let e = entry.unwrap();
        assert_eq!(e.tag, "AndroidRuntime");
        assert_eq!(e.pid, 1234);
        assert_eq!(e.priority.to_string(), "E");
        assert!(e.message.contains("FATAL EXCEPTION"));
    }

    #[test]
    fn test_parse_time_all_priorities() {
        let priorities = ['V', 'D', 'I', 'W', 'E', 'F'];
        for p in priorities {
            let line = format!("12-06 13:20:15.123 {}/MyApp( 500): test message", p);
            let entry = parse_line(&line);
            assert!(entry.is_some(), "Failed to parse priority {}", p);
            let e = entry.unwrap();
            assert_eq!(e.priority.to_string(), p.to_string());
            assert_eq!(e.tag, "MyApp");
            assert_eq!(e.pid, 500);
        }
    }

    // --- Malformed input tests ---

    #[test]
    fn test_parse_malformed_line() {
        let entry = parse_line("this is not a valid log line");
        // Should not crash; unparseable lines are skipped
        assert!(entry.is_none());
    }

    #[test]
    fn test_parse_empty_line() {
        let entry = parse_line("");
        assert!(entry.is_none());
    }

    #[test]
    fn test_parse_whitespace_only() {
        let entry = parse_line("   ");
        assert!(entry.is_none());
    }

    // --- Mixed format file tests ---

    #[test]
    fn test_parse_file_with_mixed_formats() {
        let tmpdir = tempfile::tempdir().unwrap();
        let file = tmpdir.path().join("test_logcat.txt");
        let content = "12-06 13:20:15.123 1234 5678 D AndroidRuntime: Starting activity\nsome random text\n12-06 13:21:00.000 E/AndroidRuntime( 999): error msg\n";
        fs::write(&file, content).unwrap();
        let entries = parse_file(&file).unwrap();
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn test_parse_file_mixed_all_formats() {
        let tmpdir = tempfile::tempdir().unwrap();
        let file = tmpdir.path().join("test_logcat.txt");
        let content = "E/ActivityManager( 1234): Starting activity\n12-06 13:20:15.123 E/AndroidRuntime( 5678): FATAL EXCEPTION: main\n12-06 13:20:16.456 9999 1111 W MyApp: warning msg\n";
        fs::write(&file, content).unwrap();
        let entries = parse_file(&file).unwrap();
        assert_eq!(entries.len(), 3);
    }

    #[test]
    fn test_pid_tid_extraction() {
        let line = "12-06 13:20:15.123 1234 5678 I MyApp: hello";
        let entry = parse_line(line).unwrap();
        assert_eq!(entry.pid, 1234);
        assert_eq!(entry.tid, Some(5678));
    }

    #[test]
    fn test_message_with_colons() {
        let line = "12-06 13:20:15.123 1234 5678 E MyApp: Error: something: went wrong";
        let entry = parse_line(line).unwrap();
        assert!(entry.message.contains("Error: something: went wrong"));
    }
}
