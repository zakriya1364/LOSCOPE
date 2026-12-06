use clap::{Parser, Subcommand};
use crate::parser::{parse_file, parse_str};
use crate::models::LogEntry;
use anyhow::{Context, Result};
use std::path::Path;
use std::io::Read;
use std::fs;

/// LOSCOPE - Android Log Intelligence
///
/// A lightweight, Rust-powered Android log analyzer for Linux.
/// Parse logcat output, detect errors, analyze stack traces and generate structured debugging reports.
#[derive(Parser)]
#[command(name = "loscope")]
#[command(about = "Android Log Intelligence", long_about = Some("A lightweight, Rust-powered Android log analyzer for Linux. Parse logcat output, detect errors, analyze stack traces and generate structured debugging reports."))]
#[command(version = "0.1.0")]
pub struct Cli {
    /// Input logcat file. Use "-" to read from stdin.
    #[arg()]
    pub input: Option<String>,
    /// Input logcat file. Use "-" to read from stdin.

    /// Subcommand to execute
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Filter by priority level (V, D, I, W, E, F)
    #[arg(short = 'l', long = "level")]
    level: Option<String>,

    /// Filter by PID
    #[arg(short = 'p', long = "pid")]
    pid: Option<u32>,

    /// Filter by tag
    #[arg(short = 't', long = "tag")]
    tag: Option<String>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Analyze logcat output
    Analyze,
    /// Show statistics
    Stats,
}

impl Cli {
    /// Read log content from file or stdin.
    pub fn get_log_content(&self) -> Result<String> {
        match &self.input {
            Some(path) if path == "-" => {
                let mut buffer = String::new();
                std::io::stdin()
                    .read_to_string(&mut buffer)
                    .context("Failed to read from stdin")?;
                Ok(buffer)
            }
            Some(path) => {
                let path = Path::new(path);
                if !path.exists() {
                    anyhow::bail!("Input file not found: {}", path.display());
                }
                fs::read_to_string(path)
                    .with_context(|| format!("Failed to read file: {}", path.display()))
            }
            None => anyhow::bail!("No input specified. Use --help for usage information."),
        }
    }

    /// Parse the log content into entries.
    fn parse_logs(&self, content: &str) -> Vec<LogEntry> {
        // If no file specified, try reading from stdin; otherwise parse the content
        if self.input.as_deref() == Some("-") || self.input.is_none() {
            parse_str(content)
        } else {
            // Parse from file using parser
            let path = Path::new(self.input.as_ref().unwrap());
            parse_file(path).unwrap_or_default()
        }
    }

    /// Filter entries by priority.
    fn filter_by_priority(&self, entries: &[LogEntry]) -> Vec<LogEntry> {
        let Some(ref level) = self.level else {
            return entries.to_vec();
        };
        entries
            .iter()
            .filter(|e| e.priority.to_string().to_lowercase() == level.to_lowercase())
            .cloned()
            .collect()
    }

    /// Filter entries by PID.
    fn filter_by_pid(&self, entries: &[LogEntry]) -> Vec<LogEntry> {
        let Some(pid) = self.pid else {
            return entries.to_vec();
        };
        entries
            .iter()
            .filter(|e| e.pid == pid)
            .cloned()
            .collect()
    }

    /// Filter entries by tag.
    fn filter_by_tag(&self, entries: &[LogEntry]) -> Vec<LogEntry> {
        let Some(ref tag) = self.tag else {
            return entries.to_vec();
        };
        entries
            .iter()
            .filter(|e| e.tag.to_lowercase().contains(&tag.to_lowercase()))
            .cloned()
            .collect()
    }

    /// Apply all filters in sequence.
    pub fn filter_entries(&self, entries: &[LogEntry]) -> Vec<LogEntry> {
        let mut filtered = entries.to_vec();
        filtered = self.filter_by_priority(&filtered);
        filtered = self.filter_by_pid(&filtered);
        filtered = self.filter_by_tag(&filtered);
        filtered
    }
}
