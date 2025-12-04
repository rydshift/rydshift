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

    /// Check if any errors have been emitted.
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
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

    /// Get all diagnostics.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// Report all diagnostics to stderr.
    pub fn report_all(&self) {
        for diagnostic in &self.diagnostics {
            eprintln!("{}", diagnostic);
        }

        // Print summary if there are errors or warnings
        let errors = self.error_count();
        let warnings = self.warning_count();
        if errors > 0 || warnings > 0 {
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
            eprintln!("{} generated", parts.join(" and "));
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
        assert!(collector.has_errors());
    }
}
