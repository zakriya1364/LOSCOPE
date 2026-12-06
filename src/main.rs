mod analyzer;
mod cli;
mod detector;
mod models;
mod parser;
mod privacy;
mod report;

use crate::cli::Cli;
use crate::detector::detect_exceptions;
use crate::parser::{parse_file, parse_str};
use crate::privacy::{redact_entries, RedactionRules};
use crate::report::{print_json_report, print_terminal_report};
use anyhow::Result;
use clap::Parser;
use std::path::Path;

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

    // Optional privacy redaction
    let mut filtered = filtered;
    if cli.redact {
        let rules = RedactionRules::new();
        redact_entries(&mut filtered, &rules);
    }

    // Print report (JSON or terminal)
    if cli.json {
        print_json_report(&filtered)?;
    } else {
        print_terminal_report(&filtered);
    }

    // Exception detection and stack-trace grouping
    if let Ok((stacks, summary)) = detect_exceptions(&filtered) {
        if !stacks.is_empty() {
            eprintln!("\nStack trace groups identified: {}", stacks.len());
        }
        if let Some(s) = summary {
            eprintln!("\nDiagnostic: {}", s);
        }
    }

    Ok(())
}
