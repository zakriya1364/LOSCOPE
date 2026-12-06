use crate::models::{LogEntry, LogPriority};
use std::collections::HashMap;

/// Classify priority from a log entry's priority field.
/// This is the evidence-based classification — we report what the log says,
/// not infer device faults.
fn classify_priority(priority: &LogPriority) -> &str {
    match priority {
        LogPriority::Verbose => "VERBOSE",
        LogPriority::Debug => "DEBUG",
        LogPriority::Info => "INFO",
        LogPriority::Warn => "WARN",
        LogPriority::Error => "ERROR",
        LogPriority::Fatal => "FATAL",
    }
}

/// Generate statistics from log entries.
pub fn compute_statistics(entries: &[LogEntry]) -> Statistics {
    let total = entries.len();
    let mut error_count = 0u64;
    let mut warning_count = 0u64;
    let mut fatal_count = 0u64;
    let mut entries_by_priority: HashMap<String, u64> = HashMap::new();
    let mut entries_by_tag: HashMap<String, u64> = HashMap::new();

    for entry in entries {
        *entries_by_priority
            .entry(classify_priority(&entry.priority).to_string())
            .or_insert(0) += 1;
        *entries_by_tag.entry(entry.tag.clone()).or_insert(0) += 1;

        match entry.priority {
            LogPriority::Error => error_count += 1,
            LogPriority::Warn => warning_count += 1,
            LogPriority::Fatal => fatal_count += 1,
            _ => {}
        }
    }

    Statistics {
        total_entries: total,
        error_count,
        warning_count,
        fatal_count,
        entries_by_priority,
        entries_by_tag,
    }
}

/// Filter entries by priority, PID, and tag as specified in CLI args.
pub fn filter_entries(
    entries: &[LogEntry],
    level: Option<&str>,
    pid: Option<u32>,
    tag: Option<&str>,
) -> Vec<LogEntry> {
    let mut filtered = entries.to_vec();

    if let Some(level) = level {
        filtered.retain(|e| e.priority.to_string().to_lowercase() == level.to_lowercase());
    }

    if let Some(pid_val) = pid {
        filtered.retain(|e| e.pid == pid_val);
    }

    if let Some(tag_val) = tag {
        filtered.retain(|e| e.tag.to_lowercase().contains(&tag_val.to_lowercase()));
    }

    filtered
}

/// Check if an entry's message indicates it's an explicit exception-start marker.
fn is_exception_start(entry: &LogEntry) -> bool {
    let msg = &entry.message;
    msg.contains("FATAL EXCEPTION")
        || msg.contains("ANR")
        || msg.contains("Exception in")
        || msg.contains("Crash")
}

/// Check if an entry looks like a stack frame or continuation line.
/// This is conservative — only matches clear patterns to avoid
/// incorrectly treating arbitrary text as a confirmed stack frame.
fn is_continuation(entry: &LogEntry) -> bool {
    let msg = entry.message.trim();
    msg.starts_with("at ")
        || msg.starts_with("Caused by:")
        || msg.starts_with("Suppressed:")
        || msg.starts_with("...")
        || msg.contains(".java:")
        || msg.contains(".kt:")
}

/// Group stack trace entries related to the same exception.
///
/// Uses exception-start markers to determine boundaries. Entries without
/// explicit exception-start markers that look like stack frames (e.g., "at ...",
/// "Caused by:", file:line patterns) are associated with the most recent
/// exception-start marker when they share the same tag and PID.
///
/// Ordinary ERROR entries (without exception-start markers or continuation
/// patterns) are each placed in their own group — they do not absorb
/// neighboring entries.
///
/// # Grouping Rules
/// 1. An entry with an exception-start marker starts a new group.
/// 2. Continuation entries (stack frames, "Caused by:") with matching tag AND
///    PID are added to the current group.
/// 3. Ordinary ERROR entries (without exception-start or continuation patterns)
///    each get their own group and reset the current group context.
/// 4. If PID is 0 or unavailable, entries are kept in separate groups to avoid
///    incorrectly merging unrelated processes.
///
/// # Limitations
/// - Groups require matching tag AND same PID. Same tag alone is insufficient.
/// - Ordinary ERROR messages are never treated as exception headers.
/// - If PID is unavailable (0 or None), entries are kept in separate groups
///   to avoid incorrectly merging unrelated processes.
/// - Continuation detection is conservative — only clear stack-frame patterns
///   are recognized; arbitrary text is not treated as a stack frame.
/// - Stack frames must share the same tag and PID as the exception header
///   to be associated with it.
/// - If an ordinary error appears between an exception and its stack frames,
///   the stack frames are not associated with that exception (the ordinary
///   error resets the current group context).
pub fn group_stack_traces(entries: &[LogEntry]) -> Vec<Vec<LogEntry>> {
    // Only consider error and fatal entries for grouping
    let error_entries: Vec<LogEntry> = entries
        .iter()
        .filter(|e| matches!(e.priority, LogPriority::Error | LogPriority::Fatal))
        .cloned()
        .collect();

    if error_entries.is_empty() {
        return Vec::new();
    }

    let mut groups: Vec<Vec<LogEntry>> = Vec::new();
    let mut current_group_idx: Option<usize> = None;

    for entry in &error_entries {
        if is_exception_start(entry) {
            // Start a new group for this exception
            groups.push(vec![entry.clone()]);
            current_group_idx = Some(groups.len() - 1);
        } else if is_continuation(entry) {
            // Try to associate with current group if tag+PID match
            if let Some(idx) = current_group_idx {
                let anchor = &groups[idx][0];
                if entry.tag == anchor.tag && entry.pid == anchor.pid && entry.pid != 0 {
                    groups[idx].push(entry.clone());
                } else {
                    // Different tag/PID or missing PID - own group
                    groups.push(vec![entry.clone()]);
                    current_group_idx = None;
                }
            } else {
                // No current group - own group
                groups.push(vec![entry.clone()]);
                current_group_idx = None;
            }
        } else {
            // Ordinary error - always its own group, reset current context
            groups.push(vec![entry.clone()]);
            current_group_idx = None;
        }
    }

    groups
}

/// Summary diagnostic description based on observed entries.
/// Never invents a root cause — only describes observed events.
pub fn generate_diagnostic_summary(entries: &[LogEntry]) -> Option<String> {
    let error_entries: Vec<&LogEntry> = entries
        .iter()
        .filter(|e| matches!(e.priority, LogPriority::Error | LogPriority::Fatal))
        .collect();

    if error_entries.is_empty() {
        return None;
    }

    // Count by tag
    let mut tag_counts: HashMap<String, u64> = HashMap::new();
    for entry in &error_entries {
        *tag_counts.entry(entry.tag.clone()).or_insert(0) += 1;
    }

    if tag_counts.is_empty() {
        return None;
    }

    // Find most common tag
    let (most_common_tag, count) = tag_counts.iter().max_by_key(|(_, &c)| c).unwrap();

    // Evidence-based description — never invent root cause
    Some(format!(
        "{} error(s) observed from tag '{}'.",
        count, most_common_tag
    ))
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct Statistics {
    pub total_entries: usize,
    pub error_count: u64,
    pub warning_count: u64,
    pub fatal_count: u64,
    /// Entries grouped by priority level (e.g., "ERROR", "WARN", etc.)
    pub entries_by_priority: HashMap<String, u64>,
    /// Entries grouped by tag
    pub entries_by_tag: HashMap<String, u64>,
}
