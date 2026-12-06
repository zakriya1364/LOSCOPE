use crate::models::LogEntry;
use crate::analyzer::{Statistics, filter_entries, generate_diagnostic_summary};
use colored::Colorize;
use serde::Serialize;
use std::io::Write;

/// Terminal report formatting for log analysis results.
/// Keeps formatting separate from analysis logic.

/// Color for each priority level.
fn priority_color(priority: &str) -> colored::Color {
    match priority.to_lowercase().as_str() {
        "verbose" => colored::Color::BrightBlack,
        "debug" => colored::Color::BrightBlack,
        "info" => colored::Color::White,
        "warn" => colored::Color::Yellow,
        "error" => colored::Color::Red,
        "fatal" => colored::Color::Red,
        _ => colored::Color::White,
    }
}

/// Format a single log entry for terminal display.
fn format_entry(entry: &LogEntry, show_pid: bool, show_tag: bool) -> String {
    let pid_part = if show_pid {
        format!(" [{}", entry.pid)
    } else {
        String::new()
    };
    let tag_part = if show_tag {
        format!(" {}", entry.tag)
    } else {
        String::new()
    };
    // Truncate long messages for display
    let msg = if entry.message.len() > 80 {
        format!("{}...", &entry.message[..77])
    } else {
        entry.message.clone()
    };
    format!("{}{}{}: {}", entry.priority, pid_part, tag_part, msg)
}

/// Print an attractive terminal report using actual parsed data.
pub fn print_terminal_report(entries: &[LogEntry]) {
    let stats = compute_statistics(entries);
    let total = stats.total_entries;

    // Header
    let header = format!(
        "{:-^60}",
        " LOSCOPE — Android Log Intelligence "
    );
    println!("{}", header.bold());
    println!("{}", "ANALYSIS SUMMARY".bold());
    println!("{}", "=".repeat(60));

    // Summary stats
    println!("Total entries: {}", total);
    println!("Errors: {}", stats.error_count);
    println!("Warnings: {}", stats.warning_count);
    println!("Fatal events: {}", stats.fatal_count);

    // Entries by priority
    if !stats.entries_by_priority.is_empty() {
        println!("\nEntries by priority:");
        for (priority, count) in &stats.entries_by_priority {
            let color = priority_color(priority);
            let labeled = format!("{}: {}", priority, count);
            println!("  {color}{labeled}{reset}", color = color.on_truecolor(0, 0, 0), reset = colored::Color::on_default());
        }
    }

    // Entries by tag (top 10)
    let mut tags: Vec<(&String, &u64)> = stats.entries_by_tag.iter().collect();
    tags.sort_by(|a, b| b.1.cmp(a.1));
    println!("\nTop error/warning tags:");
    for (tag, count) in tags.iter().take(10) {
        println!("  {}: {}", tag, count);
    }

    // Stack trace groups
    let stacks = group_stack_traces(entries);
    if !stacks.is_empty() {
        println!("\nStack trace groups:");
        for (i, group) in stacks.iter().enumerate() {
            if group.len() > 1 {
                println!("  {}: {} entries (same tag: {})", i + 1, group.len(), group[0].tag);
            }
        }
    }

    // Diagnostic summary
    if let Some(summary) = generate_diagnostic_summary(entries) {
        println!("\nDiagnostic: {}", summary);
    }

    println!("\nAnalysis completed.");
}

/// Export analysis results as JSON.
/// 
/// Schema:
/// ```json
/// {
///   "total_entries": number,
///   "error_count": number,
///   "warning_count": number,
///   "fatal_count": number,
///   "entries_by_priority": { "ERROR": number, "WARN": number, ... },
///   "entries_by_tag": { "TagName": number, ... },
///   "diagnostic_summary": string | null
/// }
/// ```
#[derive(serde::Serialize)]
pub struct JsonReport {
    pub total_entries: usize,
    pub error_count: u64,
    pub warning_count: u64,
    pub fatal_count: u64,
    pub entries_by_priority: std::collections::HashMap<String, u64>,
    pub entries_by_tag: std::collections::HashMap<String, u64>,
    pub diagnostic_summary: Option<String>,
}

pub fn export_json(entries: &[LogEntry]) -> anyhow::Result<String> {
    let stats = compute_statistics(entries);
    let summary = generate_diagnostic_summary(entries);

    let report = JsonReport {
        total_entries: stats.total_entries,
        error_count: stats.error_count,
        warning_count: stats.warning_count,
        fatal_count: stats.fatal_count,
        entries_by_priority: stats.entries_by_priority,
        entries_by_tag: stats.entries_by_tag,
        diagnostic_summary: summary,
    };

    Ok(serde_json::to_string_pretty(&report)?)
}

/// Print a concise JSON report to stdout.
pub fn print_json_report(entries: &[LogEntry]) -> anyhow::Result<()> {
    let json = export_json(entries)?;
    println!("{}", json);
    Ok(())
}
