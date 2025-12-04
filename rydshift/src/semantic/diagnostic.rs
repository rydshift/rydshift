//! Diagnostic infrastructure for semantic analysis.
//!
//! Provides structured error/warning messages with file, module, and scope context.

use std::fmt;
use std::path::PathBuf;

use super::context::ScopeKind;

/// Severity level of a diagnostic message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Error => write!(f, "error"),
            Severity::Warning => write!(f, "warning"),
            Severity::Note => write!(f, "note"),
        }
    }
}

/// A structured diagnostic message with optional context.
#[derive(Debug, Clone)]
pub struct Diagnostic {
    /// Severity level (error, warning, note).
    pub severity: Severity,
    /// The diagnostic message.
    pub message: String,
    /// Source file path (if known).
    pub file_path: Option<PathBuf>,
    /// Module name (e.g., "crate::utils::helpers").
    pub module_name: Option<String>,
    /// Scope kind where the diagnostic occurred.
    pub scope_kind: Option<ScopeKind>,
    // Future: line/column from syn::Span
    // pub line: Option<usize>,
    // pub column: Option<usize>,
}

impl Diagnostic {
    /// Create a new error diagnostic.
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            message: message.into(),
            file_path: None,
            module_name: None,
            scope_kind: None,
        }
    }

    /// Create a new warning diagnostic.
    pub fn warning(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            message: message.into(),
            file_path: None,
            module_name: None,
            scope_kind: None,
        }
    }

    /// Create a new note diagnostic.
    pub fn note(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Note,
            message: message.into(),
            file_path: None,
            module_name: None,
            scope_kind: None,
        }
    }

    /// Add file path context.
    pub fn with_file(mut self, path: Option<PathBuf>) -> Self {
        self.file_path = path;
        self
    }

    /// Add module name context.
    pub fn with_module(mut self, name: Option<String>) -> Self {
        self.module_name = name;
        self
    }

    /// Add scope kind context.
    pub fn with_scope(mut self, kind: ScopeKind) -> Self {
        self.scope_kind = Some(kind);
        self
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Format: [file:] severity: message [in module] [within scope]
        if let Some(ref path) = self.file_path {
            write!(f, "{}: ", path.display())?;
        }

        write!(f, "{}: {}", self.severity, self.message)?;

        if let Some(ref module) = self.module_name {
            write!(f, " (in {})", module)?;
        }

        if let Some(ref kind) = self.scope_kind {
            write!(f, " [in {:?} scope]", kind)?;
        }

        Ok(())
    }
}

/// Collects diagnostic messages during analysis.
#[derive(Debug, Default)]
pub struct DiagnosticCollector {
    diagnostics: Vec<Diagnostic>,
}

impl DiagnosticCollector {
    /// Create a new empty collector.
    pub fn new() -> Self {
        Self {
            diagnostics: Vec::new(),
        }
    }

    /// Emit a diagnostic.
    pub fn emit(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    /// Check if any diagnostics have been emitted.
    pub fn has_any(&self) -> bool {
        !self.diagnostics.is_empty()
    }

    /// Get the number of errors.
    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count()
    }

    /// Get the number of warnings.
    pub fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count()
    }

    /// Get the number of notes.
    pub fn note_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Note)
            .count()
    }

    /// Report all diagnostics to stderr.
    pub fn report_all(&self) {
        for diagnostic in &self.diagnostics {
            eprintln!("{}", diagnostic);
        }

        // Print summary if there are errors, warnings, or notes
        let errors = self.error_count();
        let warnings = self.warning_count();
        let notes = self.note_count();
        if errors > 0 || warnings > 0 || notes > 0 {
            let mut parts = Vec::new();
            if errors > 0 {
                parts.push(format!(
                    "{} error{}",
                    errors,
                    if errors == 1 { "" } else { "s" }
                ));
            }
            if warnings > 0 {
                parts.push(format!(
                    "{} warning{}",
                    warnings,
                    if warnings == 1 { "" } else { "s" }
                ));
            }
            if notes > 0 {
                parts.push(format!(
                    "{} note{}",
                    notes,
                    if notes == 1 { "" } else { "s" }
                ));
            }
            eprintln!("{} generated", parts.join(", "));
        }
    }

    /// Take all diagnostics, leaving the collector empty.
    pub fn take(&mut self) -> Vec<Diagnostic> {
        std::mem::take(&mut self.diagnostics)
    }

    /// Merge diagnostics from another collector.
    pub fn merge(&mut self, other: &mut DiagnosticCollector) {
        self.diagnostics.append(&mut other.diagnostics);
    }
}

/// Report diagnostics to stderr from a slice.
///
/// This is a standalone function that can be used when you have
/// a `Vec<Diagnostic>` or slice without needing a `DiagnosticCollector`.
pub fn report_diagnostics(diagnostics: &[Diagnostic]) {
    for diagnostic in diagnostics {
        eprintln!("{}", diagnostic);
    }

    // Count by severity
    let errors = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warnings = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warning)
        .count();
    let notes = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Note)
        .count();

    // Print summary if there are any diagnostics
    if errors > 0 || warnings > 0 || notes > 0 {
        let mut parts = Vec::new();
        if errors > 0 {
            parts.push(format!(
                "{} error{}",
                errors,
                if errors == 1 { "" } else { "s" }
            ));
        }
        if warnings > 0 {
            parts.push(format!(
                "{} warning{}",
                warnings,
                if warnings == 1 { "" } else { "s" }
            ));
        }
        if notes > 0 {
            parts.push(format!(
                "{} note{}",
                notes,
                if notes == 1 { "" } else { "s" }
            ));
        }
        eprintln!("{} generated", parts.join(", "));
    }
}

/// Check if a slice of diagnostics contains any errors.
pub fn has_errors(diagnostics: &[Diagnostic]) -> bool {
    diagnostics.iter().any(|d| d.severity == Severity::Error)
}

/// Check if a slice of diagnostics contains any warnings.
pub fn has_warnings(diagnostics: &[Diagnostic]) -> bool {
    diagnostics.iter().any(|d| d.severity == Severity::Warning)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diagnostic_display() {
        let d = Diagnostic::error("type mismatch")
            .with_module(Some("crate::main".to_string()))
            .with_scope(ScopeKind::Function);

        let s = d.to_string();
        assert!(s.contains("error"));
        assert!(s.contains("type mismatch"));
        assert!(s.contains("crate::main"));
        assert!(s.contains("Function"));
    }

    #[test]
    fn test_collector_counts() {
        let mut collector = DiagnosticCollector::new();
        collector.emit(Diagnostic::error("err1"));
        collector.emit(Diagnostic::warning("warn1"));
        collector.emit(Diagnostic::error("err2"));

        assert_eq!(collector.error_count(), 2);
        assert_eq!(collector.warning_count(), 1);

        // Test standalone has_errors function
        let diagnostics = collector.take();
        assert!(has_errors(&diagnostics));
    }

    #[test]
    fn test_standalone_functions() {
        let diagnostics = vec![
            Diagnostic::error("err1"),
            Diagnostic::warning("warn1"),
            Diagnostic::note("note1"),
        ];

        assert!(has_errors(&diagnostics));
        assert!(has_warnings(&diagnostics));

        // Test with no errors
        let warnings_only = vec![Diagnostic::warning("warn1")];
        assert!(!has_errors(&warnings_only));
        assert!(has_warnings(&warnings_only));

        // Test with no warnings
        let errors_only = vec![Diagnostic::error("err1")];
        assert!(has_errors(&errors_only));
        assert!(!has_warnings(&errors_only));

        // Test with notes only
        let notes_only = vec![Diagnostic::note("note1")];
        assert!(!has_errors(&notes_only));
        assert!(!has_warnings(&notes_only));
    }
}
