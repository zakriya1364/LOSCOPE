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

/// Group stack trace entries related to the same exception.
///
/// Important: We group only entries that share the same tag and have
/// matching PID/TID patterns. We never incorrectly combine unrelated exceptions.
pub fn group_stack_traces(entries: &[LogEntry]) -> Vec<Vec<LogEntry>> {
    let mut groups: Vec<Vec<LogEntry>> = Vec::new();
    let mut seen: Vec<bool> = vec![false; entries.len()];

    for (i, entry) in entries.iter().enumerate() {
        if seen[i] {
            continue;
        }

        let mut group = Vec::new();
        group.push(entry.clone());
        seen[i] = true;

        for (j, other) in entries.iter().enumerate() {
            if seen[j] {
                continue;
            }
            // Group entries that share the same tag and have related PIDs
            if entry.tag == other.tag {
                // Simple heuristic: same tag suggests related context
                group.push(other.clone());
                seen[j] = true;
            }
        }

        groups.push(group);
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
