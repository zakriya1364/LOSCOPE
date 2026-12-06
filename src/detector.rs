use crate::models::LogEntry;
use crate::analyzer::{group_stack_traces, compute_statistics, filter_entries, generate_diagnostic_summary};
use anyhow::Result;

/// Detect and group potential exceptions from log entries.
/// 
/// Returns grouped stack traces and diagnostic summaries based on observed data.
/// Distinguishes observed events from inferred suggestions.
pub fn detect_exceptions(entries: &[LogEntry]) -> Result<(Vec<Vec<LogEntry>>, Option<String>)> {
    let stacks = group_stack_traces(entries);
    let summary = generate_diagnostic_summary(entries);
    Ok((stacks, summary))
}

/// Detect error entries and provide statistics.
pub fn count_errors(entries: &[LogEntry]) -> (u64, u64, u64) {
    let mut error_count = 0u64;
    let mut warning_count = 0u64;
    let mut fatal_count = 0u64;

    for entry in entries {
        match entry.priority {
            crate::models::LogPriority::Error => error_count += 1,
            crate::models::LogPriority::Warn => warning_count += 1,
            crate::models::LogPriority::Fatal => fatal_count += 1,
            _ => {}
        }
    }

    (error_count, warning_count, fatal_count)
}
