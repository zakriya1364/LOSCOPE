use crate::models::LogEntry;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::fs;
use std::io::Read;
use std::path::Path;

/// LOSCOPE - Android Log Intelligence
/// A lightweight, Rust-powered Android log analyzer for Linux.
#[derive(Parser)]
#[command(name = "loscope")]
#[command(about = "Android Log Intelligence", long_about = Some("A lightweight, Rust-powered Android log analyzer for Linux. Parse logcat output, detect errors, analyze stack traces and generate structured debugging reports."))]
#[command(version = "0.1.0")]
pub struct Cli {
    /// Input logcat file. Use "-" to read from stdin.
    #[arg()]
    pub input: Option<String>,

    /// Filter by priority level (V, D, I, W, E, F)
    #[arg(short = 'l', long = "level")]
    pub level: Option<String>,

    /// Filter by PID
    #[arg(short = 'p', long = "pid")]
    pub pid: Option<u32>,

    /// Filter by tag
    #[arg(short = 't', long = "tag")]
    pub tag: Option<String>,

    /// Redact sensitive information
    #[arg(short = 'r', long = "redact")]
    pub redact: bool,

    /// Generate JSON output
    #[arg(short = 'j', long = "json")]
    pub json: bool,

    /// Subcommand to execute
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Analyze logcat output
    Analyze,
    /// Show statistics
    Stats,
    /// Redact sensitive information
    Redact,
    /// Generate JSON output
    Json,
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

    /// Filter entries by priority, PID, and tag.
    pub fn filter_entries(&self, entries: &[LogEntry]) -> Vec<LogEntry> {
        crate::analyzer::filter_entries(
            entries,
            self.level.as_deref(),
            self.pid,
            self.tag.as_deref(),
        )
    }
}
