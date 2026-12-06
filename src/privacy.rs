/// Privacy-aware processing for log analysis.
/// 
/// - Analyzes files locally, never uploads logs
/// - Provides optional redaction of common sensitive values
/// - Behavior is documented and testable
/// - Never silently modifies the original log file

/// Sensitive patterns that may appear in logcat output.
/// These are common values that developers should be aware of.
#[derive(Debug, Clone)]
pub struct RedactionRules {
    /// Credit card number pattern (Luhn algorithm visible parts)
    cc_pattern: regex::Regex,
    /// API key pattern (common formats)
    api_key_pattern: regex::Regex,
    /// Password pattern in logs
    password_pattern: regex::Regex,
    /// UUID pattern
    uuid_pattern: regex::Regex,
    /// Email address pattern
    email_pattern: regex::Regex,
}

impl RedactionRules {
    /// Create a new set of redaction rules with default patterns.
    pub fn new() -> Self {
        Self {
            cc_pattern: regex::Regex::new(r#"\b\d{4}[- ]\d{4}[- ]\d{4}[- ]\d{4}\b"#)
                .expect("Valid regex"),
            api_key_pattern: regex::Regex::new(r#"(?i)(api[_-]?key|apikey)\s*[:=]\s*["']?[a-zA-Z0-9]{20,}["']?"#)
                .expect("Valid regex"),
            password_pattern: regex::Regex::new(r#"(?i)(password|passwd|pwd)\s*[:=]\s*["']?[^\s"']+["']?"#)
                .expect("Valid regex"),
            uuid_pattern: regex::Regex::new(r#"\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-5][0-9a-fA-F]{3}-[89ab][0-9a-fA-F]{3}-[0-9a-fA-F]{12}\b"#)
                .expect("Valid regex"),
            email_pattern: regex::Regex::new(r#"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}"#)
                .expect("Valid regex"),
        }
    }

    /// Redact sensitive values from a log entry's message.
    pub fn redact_message(&self, message: &str) -> String {
        let mut result = message.to_string();

        // Redact credit card numbers
        result = self.cc_pattern.replace_all(&result, "[REDACTED]").to_string();

        // Redact API keys
        result = self.api_key_pattern.replace_all(&result, "$1=[REDACTED]").to_string();

        // Redact passwords
        result = self.password_pattern.replace_all(&result, "$1=[REDACTED]").to_string();

        // Redact UUIDs
        result = self.uuid_pattern.replace_all(&result, "[REDACTED]").to_string();

        // Redact email addresses (last, for privacy)
        result = self.email_pattern.replace_all(&result, "[email protected]").to_string();

        result
    }

    /// Redact sensitive values from a log entry.
    pub fn redact_entry(&self, entry: &mut LogEntry) {
        entry.message = self.redact_message(&entry.message);
    }

    /// Redact sensitive values from a slice of log entries (in-place).
    pub fn redact_entries(&self, entries: &mut Vec<LogEntry>) {
        for entry in entries {
            self.redact_entry(entry);
        }
    }
}

/// Default redaction rules instance.
pub static DEFAULT_REDACTION: RedactionRules = RedactionRules::new();

/// Apply default redaction to an entry.
pub fn redact(entry: &mut LogEntry) {
    DEFAULT_REDACTION.redact_entry(entry);
}

/// Apply default redaction to a slice of entries.
pub fn redact_entries(entries: &mut Vec<LogEntry>) {
    DEFAULT_REDACTION.redact_entries(entries);
}
