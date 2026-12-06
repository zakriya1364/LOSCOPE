# LOSCOPE — Android Log Intelligence

A lightweight, Rust-powered Android log analyzer for Linux. Parse logcat output, detect errors, analyze stack traces and generate structured debugging reports.

## Tagline

"Understand your Android logs. Debug smarter."

## Features

- **Parse Android logcat files** — Support for threadtime, time, brief, and tag-based formats
- **Identify errors, warnings and fatal events** — Priority classification (VERBOSE, DEBUG, INFO, WARN, ERROR, FATAL)
- **Group related exceptions and stack traces** — Intelligent grouping without incorrectly combining unrelated exceptions
- **Provide useful statistics** — Total entries, error/warning/fatal counts, entries by priority and tag
- **Support filtering** — Filter by priority, PID, and tag
- **Generate readable terminal reports** — Attractive, color-coded output
- **Export machine-readable JSON reports** — Stable schema with total entries, counts, priority/tag breakdowns, and diagnostic summaries
- **Privacy-aware processing** — Optional redaction of common sensitive values (credit cards, API keys, passwords, UUIDs, emails)
- **Handle malformed and incomplete log entries gracefully** — Never crashes on bad input; preserves unparsed content

## Architecture

LOSCOPE uses a modular architecture keeping parsing, analysis, reporting, and CLI responsibilities separate:

- `cli.rs` — Command-line argument parsing and input handling
- `parser.rs` — Logcat format parsing with multiple format support
- `analyzer.rs` — Statistics, filtering, stack trace grouping, and diagnostic summaries
- `detector.rs` — Exception detection and analysis
- `report.rs` — Terminal and JSON report generation
- `privacy.rs` — Redaction of sensitive values
- `models.rs` — Data structures for log entries and priorities

## Installation

Since LOSCOPE is a Rust project, you'll need Rust and Cargo installed.

### Using cargo install (after building):

```bash
cargo install --path .
```

### From source:

```bash
# Clone the repository
git clone https://github.com/zakriya1364/LOSCOPE.git
cd LOSCOPE

# Build in release mode
cargo build --release
```

The binary will be available at `target/release/loscope`.

### Pre-built binaries

Check the GitHub Releases page for pre-built binaries for x86_64 and aarch64 Linux.

## Usage

### Basic analysis

```bash
loscope analyze logcat.txt
```

### Filter by priority

```bash
loscope analyze logcat.txt --level error
```

### Filter by PID

```bash
loscope analyze logcat.txt --pid 1234
```

### Filter by tag

```bash
loscope analyze logcat.txt --tag ActivityManager
```

### JSON export

```bash
loscope analyze logcat.txt --format json --output report.json
```

### Statistics

```bash
loscope stats logcat.txt
```

### Help

```bash
loscope --help
```

### Read from stdin

```bash
adb logcat | loscope analyze -
```

### Redact sensitive data

```bash
loscope analyze logcat.txt --redact
```

## Supported Log Formats

LOSCOPE initially supports the most common Android logcat formats:

| Format | Example |
|--------|---------|
| **threadtime** | `01-06 10:15:23.123 1234  5678 D/ActivityManager: Starting activity` |
| **time** | `01-06 10:15:23.123 ActivityManager 1234: Starting activity` |
| **brief** | `1234/5678 D/ActivityManager: Starting activity` |
| **tag-based** | Variants without explicit format markers |

### Format details

- **threadtime**: `MM-dd HH:mm:ss.SSS PID TID Tag: message`
  - Includes month-day, timestamp, PID, TID (may be absent), tag, and message
- **time**: `MM-dd HH:mm:ss.SSS tag PID message`
  - Includes timestamp, tag, PID, and message
- **brief**: `PID/TID priority/tag: message`
  - Compact format with PID, TID (optional), priority letter, tag, and message

## Example Output

```
 LOSCOPE — Android Log Intelligence 
========================================================================
ANALYSIS SUMMARY
========================================================================
Total entries: 24,850
Errors: 124
Warnings: 386
Fatal events: 3

Entries by priority:
 ERROR: 124
 WARN: 386
 INFO: 892
 DEBUG: 1523
 VERBOSE: 4278

Top error/warning tags:
  ActivityManager: 42
  PackageManager: 31
  SystemServer: 19

Stack trace groups:
  1: 5 entries (same tag: ActivityManager)
  2: 3 entries (same tag: PackageManager)

Diagnostic: 3 potential exception groups identified.

Analysis completed.
```

## JSON Report

Export machine-readable reports:

```bash
loscope analyze logcat.txt --format json --output report.json
```

Sample JSON schema:

```json
{
  "total_entries": 24850,
  "error_count": 124,
  "warning_count": 386,
  "fatal_count": 3,
  "entries_by_priority": {
    "ERROR": 124,
    "WARN": 386,
    "INFO": 892,
    "DEBUG": 1523,
    "VERBOSE": 4278
  },
  "entries_by_tag": {
    "ActivityManager": 42,
    "PackageManager": 31,
    "SystemServer": 19
  },
  "diagnostic_summary": "3 error(s) observed from tag 'ActivityManager'."
}
```

## Privacy

LOSCOPE is designed with privacy as a core requirement:

- **Analyzes files locally** — Logs are never automatically uploaded
- **Never transmits log content to external AI services**
- **Does not expose environment variables or credentials**
- **Provides optional redaction** of common sensitive values before report export
- **Redaction behavior is documented and testable**
- **Never silently modifies the original log file**

Automated redaction has limitations — it uses pattern matching that may miss context-specific sensitive data. Developers should review reports before sharing, especially when logs may contain personal data or credentials.

## Development

### Project structure

```
LOSCOPE/
├── .github/
│   └── workflows/
│       └── ci.yml
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── parser.rs
│   ├── analyzer.rs
│   ├── detector.rs
│   ├── statistics.rs
│   ├── report.rs
│   ├── privacy.rs
│   └── models.rs
├── tests/
│   ├── parser_tests.rs
│   ├── analyzer_tests.rs
│   ├── report_tests.rs
│   └── fixtures/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── CHANGELOG.md
└── .gitignore
```

### Running tests

```bash
cargo test
```

### Code quality

```bash
cargo fmt --all -- --check
cargo check --locked
cargo clippy --all-targets --all-features -- -D warnings
```

## License

Licensed under Apache-2.0. See [LICENSE](LICENSE) for details.

## Contribution

See [CONTRIBUTING.md] for branch conventions, commit conventions, and pull request requirements.

---

*LOSCOPE is an independent community project. It is not officially affiliated with LineageOS or the Android Open Source Project.*