//! Markdown diagnostics report generation.
//!
//! Generates a human-readable report of all diagnostics emitted during compilation,
//! grouped by file and severity.

use crate::config::ReportConfig;
use crate::semantic::{Diagnostic, Severity};
use chrono::Local;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Generates markdown diagnostics reports.
pub struct ReportGenerator<'a> {
    diagnostics: &'a [Diagnostic],
    config: &'a ReportConfig,
}

impl<'a> ReportGenerator<'a> {
    /// Create a new report generator.
    pub fn new(diagnostics: &'a [Diagnostic], config: &'a ReportConfig) -> Self {
        Self {
            diagnostics,
            config,
        }
    }

    /// Generate the report to the specified output directory.
    /// Returns the path where the report was written.
    pub fn generate(&self, output_dir: &Path) -> io::Result<PathBuf> {
        let report_path = self
            .config
            .path
            .clone()
            .unwrap_or_else(|| output_dir.join("rydshift-report.md"));

        // Ensure parent directory exists
        if let Some(parent) = report_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = self.render();
        fs::write(&report_path, content)?;
        Ok(report_path)
    }

    /// Render the complete markdown report.
    fn render(&self) -> String {
        let mut output = String::new();

        // Header
        output.push_str("# Rydshift Compilation Report\n\n");
        output.push_str(&format!(
            "Generated: {}\n\n",
            Local::now().format("%Y-%m-%d %H:%M:%S")
        ));

        // Summary section
        output.push_str(&self.render_summary());

        // Diagnostics grouped by file
        output.push_str(&self.render_by_file());

        // Notes section (sensible defaults applied)
        output.push_str(&self.render_notes_section());

        output
    }

    /// Render the summary table.
    fn render_summary(&self) -> String {
        let errors = self
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count();
        let warnings = self
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count();
        let notes = self
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Note)
            .count();

        let mut output = String::from("## Summary\n\n");
        output.push_str("| Severity | Count |\n");
        output.push_str("|----------|-------|\n");
        output.push_str(&format!("| Errors   | {}     |\n", errors));
        output.push_str(&format!("| Warnings | {}     |\n", warnings));
        output.push_str(&format!("| Notes    | {}     |\n", notes));
        output.push('\n');

        if errors == 0 && warnings == 0 && notes == 0 {
            output.push_str("*No diagnostics emitted - compilation successful!*\n\n");
        }

        output
    }

    /// Render diagnostics grouped by file.
    fn render_by_file(&self) -> String {
        // Filter out notes (they go in their own section)
        let non_notes: Vec<_> = self
            .diagnostics
            .iter()
            .filter(|d| d.severity != Severity::Note)
            .collect();

        if non_notes.is_empty() {
            return String::new();
        }

        let mut output = String::from("## Diagnostics by File\n\n");

        // Group diagnostics by file path
        let mut by_file: HashMap<Option<&PathBuf>, Vec<&Diagnostic>> = HashMap::new();
        for diag in &non_notes {
            by_file
                .entry(diag.file_path.as_ref())
                .or_default()
                .push(diag);
        }

        // Sort file paths for consistent output
        let mut file_paths: Vec<_> = by_file.keys().collect();
        file_paths.sort_by(|a, b| {
            let a_str = a.map(|p| p.display().to_string()).unwrap_or_default();
            let b_str = b.map(|p| p.display().to_string()).unwrap_or_default();
            a_str.cmp(&b_str)
        });

        for file_path in file_paths {
            let file_name = file_path
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "(unknown file)".to_string());

            output.push_str(&format!("### {}\n\n", file_name));

            if let Some(diags) = by_file.get(file_path) {
                for diag in diags {
                    output.push_str(&self.render_diagnostic(diag));
                }
            }

            output.push('\n');
        }

        output
    }

    /// Render a single diagnostic as a markdown list item.
    fn render_diagnostic(&self, diag: &Diagnostic) -> String {
        let severity_icon = match diag.severity {
            Severity::Error => "**error**",
            Severity::Warning => "**warning**",
            Severity::Note => "**note**",
        };

        let mut line = format!("- {}: {}", severity_icon, diag.message);

        if let Some(ref module) = diag.module_name {
            line.push_str(&format!(" (in `{}`)", module));
        }

        if let Some(ref scope) = diag.scope_kind {
            line.push_str(&format!(" [in {:?} scope]", scope));
        }

        line.push('\n');
        line
    }

    /// Render the notes section (sensible defaults applied).
    fn render_notes_section(&self) -> String {
        let notes: Vec<_> = self
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Note)
            .collect();

        if notes.is_empty() {
            return String::new();
        }

        let mut output = String::from("## Sensible Defaults Applied\n\n");
        output.push_str("The following assumptions were made during compilation:\n\n");

        for note in notes {
            output.push_str(&format!("- {}", note.message));

            if let Some(ref module) = note.module_name {
                output.push_str(&format!(" (Module: `{}`)", module));
            }

            output.push('\n');
        }

        output.push('\n');
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::semantic::context::ScopeKind;

    fn make_test_diagnostics() -> Vec<Diagnostic> {
        vec![
            Diagnostic::error("type mismatch")
                .with_file(Some(PathBuf::from("src/lib.rs")))
                .with_module(Some("crate::main".to_string()))
                .with_scope(ScopeKind::Function),
            Diagnostic::warning("unsupported item type: macro")
                .with_file(Some(PathBuf::from("src/lib.rs")))
                .with_module(Some("crate".to_string()))
                .with_scope(ScopeKind::Module),
            Diagnostic::note("this item will be represented as Unknown")
                .with_module(Some("crate".to_string())),
        ]
    }

    #[test]
    fn test_render_summary() {
        let diags = make_test_diagnostics();
        let config = ReportConfig::default();
        let generator = ReportGenerator::new(&diags, &config);

        let summary = generator.render_summary();
        assert!(summary.contains("| Errors   | 1"));
        assert!(summary.contains("| Warnings | 1"));
        assert!(summary.contains("| Notes    | 1"));
    }

    #[test]
    fn test_render_by_file() {
        let diags = make_test_diagnostics();
        let config = ReportConfig::default();
        let generator = ReportGenerator::new(&diags, &config);

        let by_file = generator.render_by_file();
        assert!(by_file.contains("### src/lib.rs"));
        assert!(by_file.contains("**error**: type mismatch"));
        assert!(by_file.contains("**warning**: unsupported item type"));
    }

    #[test]
    fn test_render_notes_section() {
        let diags = make_test_diagnostics();
        let config = ReportConfig::default();
        let generator = ReportGenerator::new(&diags, &config);

        let notes = generator.render_notes_section();
        assert!(notes.contains("Sensible Defaults Applied"));
        assert!(notes.contains("this item will be represented as Unknown"));
    }

    #[test]
    fn test_empty_diagnostics() {
        let diags: Vec<Diagnostic> = vec![];
        let config = ReportConfig::default();
        let generator = ReportGenerator::new(&diags, &config);

        let report = generator.render();
        assert!(report.contains("compilation successful"));
    }
}
