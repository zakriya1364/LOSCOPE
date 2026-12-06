use crate::analyzer::{generate_diagnostic_summary, group_stack_traces};
use crate::models::LogEntry;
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
