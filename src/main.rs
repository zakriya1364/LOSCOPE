mod analyzer;
mod cli;
mod detector;
mod models;
mod parser;
mod privacy;
mod report;

use crate::analyzer::{compute_statistics, generate_diagnostic_summary, group_stack_traces};
use crate::cli::Cli;
use crate::parser::{parse_file, parse_str};
use crate::report::print_terminal_report;
use anyhow::Result;
use clap::Parser;
use std::path::Path;

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Determine input source
    let content = cli.get_log_content()?;

    // Parse logs
    let mut entries = if cli.input.as_deref() == Some("-") || cli.input.is_none() {
        parse_str(&content)
    } else {
        let path = Path::new(cli.input.as_ref().unwrap());
        parse_file(path).unwrap_or_default()
    };

    // Apply filters
    let filtered = cli.filter_entries(&entries);

    // Compute statistics
    let stats = compute_statistics(&filtered);

    // Print terminal report
    print_terminal_report(&filtered);

    // Handle command-specific behavior
    if matches!(cli.command, Some(crate::cli::Commands::Analyze)) {
        // JSON report is included in terminal output via the report module
    }

    // Stack trace grouping
    let stacks = group_stack_traces(&filtered);
    if !stacks.is_empty() {
        eprintln!("\nStack trace groups identified: {}", stacks.len());
    }

    // Diagnostic summary
    if let Some(summary) = generate_diagnostic_summary(&filtered) {
        eprintln!("\nDiagnostic: {}", summary);
    }

    Ok(())
}
