mod analyzer;
mod cli;
mod detector;
mod models;
mod parser;
mod privacy;
mod report;

use crate::cli::Cli;
use crate::detector::detect_exceptions;
use crate::models::LogEntry;
use crate::parser::{parse_file, parse_str};
use crate::privacy::scrub_entry;
use crate::privacy::RedactionRules;
use crate::report::{print_json_report, print_terminal_report};
use anyhow::Result;
use clap::Parser;
use std::path::Path;

fn print_stats(entries: &[LogEntry]) {
    let stats = crate::analyzer::compute_statistics(entries);
    println!("Total entries: {}", stats.total_entries);
    println!("Errors: {}", stats.error_count);
    println!("Warnings: {}", stats.warning_count);
    println!("Fatal events: {}", stats.fatal_count);
    if !stats.entries_by_priority.is_empty() {
        println!("\nEntries by priority:");
        for (priority, count) in &stats.entries_by_priority {
            println!("  {}: {}", priority, count);
        }
    }
    if !stats.entries_by_tag.is_empty() {
        println!("\nTop tags:");
        let mut tags: Vec<(&String, &u64)> = stats.entries_by_tag.iter().collect();
        tags.sort_by(|a, b| b.1.cmp(a.1));
        for (tag, count) in tags.iter().take(10) {
            println!("  {}: {}", tag, count);
        }
    }
}

fn run_analysis(entries: &[LogEntry]) {
    // Exception detection and stack-trace grouping
    if let Ok((stacks, summary)) = detect_exceptions(entries) {
        if !stacks.is_empty() {
            eprintln!("\nStack trace groups identified: {}", stacks.len());
        }
        if let Some(s) = summary {
            eprintln!("\nDiagnostic: {}", s);
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Determine input source
    let content = cli.get_log_content()?;

    // Parse logs
    let entries = match &cli.input {
        Some(path) if path == "-" => parse_str(&content),
        Some(path) => parse_file(Path::new(path)).unwrap_or_default(),
        None => parse_str(&content),
    };

    // Apply filters
    let filtered = cli.filter_entries(&entries);

    // Handle subcommand dispatch
    match &cli.command {
        Some(crate::cli::Commands::Stats) => {
            print_stats(&filtered);
        }
        Some(crate::cli::Commands::Redact) => {
            let mut redacted = filtered.clone();
            let rules = RedactionRules::new();
            for entry in redacted.iter_mut() {
                scrub_entry(entry, &rules);
            }
            print_terminal_report(&redacted);
            // Also emit diagnostics after redaction
            if let Ok((stacks, summary)) = detect_exceptions(&redacted) {
                if !stacks.is_empty() {
                    eprintln!("\nStack trace groups identified: {}", stacks.len());
                }
                if let Some(s) = summary {
                    eprintln!("\nDiagnostic: {}", s);
                }
            }
        }
        Some(crate::cli::Commands::Json) => {
            // Apply redaction before JSON output when --redact flag is set
            let mut redacted = filtered.clone();
            if cli.redact {
                let rules = RedactionRules::new();
                for entry in redacted.iter_mut() {
                    scrub_entry(entry, &rules);
                }
            }
            print_json_report(&redacted)?;
        }
        _ => {
            // Default: Analyze mode (full report)
            // Optional privacy redaction
            let mut filtered = filtered;
            if cli.redact {
                let rules = RedactionRules::new();
                for entry in filtered.iter_mut() {
                    scrub_entry(entry, &rules);
                }
            }

            // Print report (JSON or terminal)
            if cli.json {
                print_json_report(&filtered)?;
            } else {
                print_terminal_report(&filtered);
            }

            // Exception detection and stack-trace grouping
            run_analysis(&filtered);
        }
    }

    Ok(())
}
