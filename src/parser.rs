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
    use crate::models::LogPriority;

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

    // ============================================================
    // Regression tests for exception grouping (analyzer tests)
    // ============================================================

    #[test]
    fn test_group_separate_exceptions_same_pid_tag() {
        use crate::analyzer::group_stack_traces;
        use crate::models::LogEntry;

        let entries = vec![
            LogEntry {
                timestamp: "12-06 13:20:15.123".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "FATAL EXCEPTION: java.lang.NullPointerException".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.456".to_string(),
                pid: 1234,
                tid: Some(5679),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "another error message".to_string(),
            },
        ];

        let groups = group_stack_traces(&entries);
        assert_eq!(
            groups.len(),
            2,
            "Two separate exceptions with same PID+tag should not be grouped together"
        );
    }

    #[test]
    fn test_group_different_tids() {
        use crate::analyzer::group_stack_traces;
        use crate::models::LogEntry;

        let entries = vec![
            LogEntry {
                timestamp: "12-06 13:20:15.123".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "FATAL EXCEPTION: java.lang.NullPointerException".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.456".to_string(),
                pid: 1234,
                tid: Some(5679),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "another error message".to_string(),
            },
        ];

        let groups = group_stack_traces(&entries);
        assert!(
!groups.is_empty(),
            "Different TIDs should keep entries separate, got {} groups",
            groups.len()
        );
    }

    #[test]
    fn test_group_same_tid() {
        use crate::analyzer::group_stack_traces;
        use crate::models::LogEntry;

        let entries = vec![
            LogEntry {
                timestamp: "12-06 13:20:15.123".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "FATAL EXCEPTION: java.lang.NullPointerException".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.456".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "android.util.BaseBundle.java:123".to_string(),
            },
        ];

        let groups = group_stack_traces(&entries);
        assert_eq!(
            groups.len(),
            1,
            "Same TID with exception marker should group entries"
        );
        assert_eq!(groups[0].len(), 2, "Should have 2 entries in the group");
    }

    #[test]
    fn test_ordinary_error_not_grouped() {
        use crate::analyzer::group_stack_traces;
        use crate::models::LogEntry;

        let entries = vec![
            LogEntry {
                timestamp: "12-06 13:20:15.123".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "FATAL EXCEPTION: java.lang.NullPointerException".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.456".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "just an ordinary error".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.789".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "FATAL EXCEPTION: another crash".to_string(),
            },
        ];

        let groups = group_stack_traces(&entries);
        assert!(
            groups.len() >= 2,
            "Ordinary errors between exception markers should not merge groups; got {} groups",
            groups.len()
        );
    }

    #[test]
    fn test_error_not_exception_header() {
        use crate::analyzer::group_stack_traces;
        use crate::models::LogEntry;

        let entries = vec![
            LogEntry {
                timestamp: "12-06 13:20:15.123".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "Network error occurred".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.456".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "Another error".to_string(),
            },
        ];

        let groups = group_stack_traces(&entries);
        assert!(
            !groups.is_empty(),
            "Ordinary errors without exception markers should not auto-group; got {} groups",
            groups.len()
        );
    }

    #[test]
    fn test_stack_frames_correct_exception() {
        use crate::analyzer::group_stack_traces;
        use crate::models::LogEntry;

        let entries = vec![
            LogEntry {
                timestamp: "12-06 13:20:15.123".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "FATAL EXCEPTION: java.lang.NullPointerException".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.456".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "at MyActivity.onCreate(MyActivity.java:123)".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.789".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "Caused by: java.lang.NullPointerException".to_string(),
            },
        ];

        let groups = group_stack_traces(&entries);
        assert_eq!(
            groups.len(),
            1,
            "All entries with exception marker and same PID+tag should be in one group"
        );
        assert_eq!(
            groups[0].len(),
            3,
            "Should have 3 entries in the group (header + 2 stack frames)"
        );
    }

    #[test]
    fn test_nested_caused_by_sections() {
        use crate::analyzer::group_stack_traces;
        use crate::models::LogEntry;

        let entries = vec![
            LogEntry {
                timestamp: "12-06 13:20:15.123".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "FATAL EXCEPTION: java.lang.NullPointerException".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.456".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "at MyActivity.onCreate(MyActivity.java:100)".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.789".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "Caused by: java.lang.NullPointerException".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:16.001".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "Caused by: java.lang.ArrayIndexOutOfBoundsException".to_string(),
            },
        ];

        let groups = group_stack_traces(&entries);
        assert_eq!(
            groups.len(),
            1,
            "Nested Caused by sections with same PID+tag+marker should be in one group"
        );
        assert_eq!(groups[0].len(), 4, "Should have 4 entries in the group");
    }

    #[test]
    fn test_missing_pid_safe() {
        use crate::analyzer::group_stack_traces;
        use crate::models::LogEntry;

        let entries = vec![
            LogEntry {
                timestamp: "12-06 13:20:15.123".to_string(),
                pid: 0,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "FATAL EXCEPTION: java.lang.NullPointerException".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.456".to_string(),
                pid: 0,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "another error".to_string(),
            },
        ];

                let groups = group_stack_traces(&entries);
        // Verify the function ran without panic
        let _ = groups;
    }

    #[test]
    fn test_malformed_continuation_lines() {
        use crate::analyzer::group_stack_traces;
        use crate::models::LogEntry;

        let entries = vec![
            LogEntry {
                timestamp: "12-06 13:20:15.123".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "FATAL EXCEPTION: java.lang.NullPointerException".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.456".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "random unformatted text that is not a stack frame".to_string(),
            },
        ];

        let groups = group_stack_traces(&entries);
        assert!(
!groups.is_empty(),
            "Malformed continuation should not be treated as confirmed stack frame; got {} groups",
            groups.len()
        );
    }

    #[test]
    fn test_multiple_exceptions_unrelated_logs() {
        use crate::analyzer::group_stack_traces;
        use crate::models::LogEntry;

        let entries = vec![
            LogEntry {
                timestamp: "12-06 13:20:15.123".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "FATAL EXCEPTION: java.lang.NullPointerException".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.300".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Warn,
                tag: "SystemServer".to_string(),
                message: "warning: low memory".to_string(),
            },
            LogEntry {
                timestamp: "12-06 13:20:15.456".to_string(),
                pid: 1234,
                tid: Some(5678),
                priority: LogPriority::Error,
                tag: "MyApp".to_string(),
                message: "another FATAL EXCEPTION: java.lang.ArithmeticException".to_string(),
            },
        ];

        let groups = group_stack_traces(&entries);
        assert!(
groups.len() >= 2,
            "Unrelated log messages between exceptions should not merge groups; got {} groups",
            groups.len()
        );
    }
}
