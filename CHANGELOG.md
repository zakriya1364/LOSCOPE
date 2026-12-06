# CHANGELOG

All notable changes to LOSCOPE will be documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/lang/en/).

## [0.1.0] - 2024-01-01

### Added
- Initial release with core log parsing capabilities
- Support for threadtime, time, and brief logcat formats
- Priority classification (VERBOSE, DEBUG, INFO, WARN, ERROR, FATAL)
- Error and warning statistics
- Terminal reports with colored output
- JSON export with stable schema
- Filtering by priority, PID, and tag
- Stack trace grouping
- Privacy-aware redaction (credit cards, API keys, passwords, UUIDs, emails)
- CLI with analyze, stats, and filter commands
- GitHub Actions CI workflow
- Modular architecture (cli, parser, analyzer, detector, report, privacy, models)

### Changed
- (none for initial release)

### Fixed
- (none for initial release)
