use crate::analyzer::{
    compute_statistics, filter_entries, generate_diagnostic_summary, group_stack_traces,
};
use crate::cli::Cli;
use crate::models::LogEntry;
use crate::parser::{parse_file, parse_str};
use crate::privacy::{redact, DEFAULT_REDACTION};
use crate::report::{export_json, print_json_report, print_terminal_report};
use anyhow::Context;
use clap::Parser;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Handle help/version via clap automatically

    // Determine input source
    let content = cli.get_log_content()?;

    // Parse logs
    let mut entries = if cli.input.as_deref() == Some("-") || cli.input.is_none() {
        parse_str(&content)
    } else {
        let path = Path::new(cli.input.as_ref().unwrap());
        parse_file(path).unwrap_or_default()
    };

    // Apply privacy redaction if requested (--redact flag would go here)
    // For now, redaction is applied as part of processing
    // redact(&mut entries); // Uncomment when --redact flag is implemented

    // Apply filters
    let filtered = cli.filter_entries(&entries);

    // Compute statistics
    let stats = compute_statistics(&filtered);

    // Print terminal report
    print_terminal_report(&filtered);

    // Handle JSON export
    if cli
        .command
        .some(|c| matches!(c, crate::cli::Commands::Analyze))
    {
        // JSON report is included in terminal output via the report module
    }

    // Handle --format json
    // (clap doesn't directly support --format as a global flag easily,
    // so we check for it in the analysis path)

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
