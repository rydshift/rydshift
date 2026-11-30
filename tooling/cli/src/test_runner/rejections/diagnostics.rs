//! The diagnostics in what the compiler printed.

use std::fmt;

/// Summary lines rustc and cargo print after the diagnostics themselves.
const SUMMARIES: [&str; 3] = [
    "error: aborting due to",
    "error: could not compile",
    "warning: build failed",
];

/// One error or warning: its message line, where it points, and the lines under it.
pub(super) struct Diagnostic {
    header: String,
    /// The file and line of the primary span, when the diagnostic has one.
    pub(super) location: Option<(String, usize)>,
    notes: Vec<String>,
}

impl Diagnostic {
    /// Whether `text` is in the message, or anywhere under it. A diagnostic with no location
    /// is free text from the driver, whose first line need not be the one that says it.
    pub(super) fn says(&self, text: &str) -> bool {
        self.header.contains(text)
            || (self.location.is_none() && self.notes.iter().any(|note| note.contains(text)))
    }

    /// Whether the diagnostic carries a help note containing `text`.
    pub(super) fn helps(&self, text: &str) -> bool {
        self.notes
            .iter()
            .any(|note| note.contains("help: ") && note.contains(text))
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.location {
            Some((file, line)) => write!(formatter, "`{}` at {file}:{line}", self.header),
            None => write!(formatter, "`{}`", self.header),
        }
    }
}

/// The `path:line:column` a `-->` line names, as the path and the line.
fn location(line: &str) -> Option<(String, usize)> {
    let pointed = line.trim_start().strip_prefix("--> ")?;
    let mut parts = pointed.rsplitn(3, ':');
    let _column = parts.next()?;
    let line = parts.next()?.parse().ok()?;
    Some((parts.next()?.to_owned(), line))
}

/// Every error and warning in `stderr`, in order, without the closing summaries.
pub(super) fn parse_diagnostics(stderr: &str) -> Vec<Diagnostic> {
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    for line in stderr.lines() {
        if line.starts_with("error") || line.starts_with("warning") {
            diagnostics.push(Diagnostic {
                header: line.to_owned(),
                location: None,
                notes: Vec::new(),
            });
        } else if let Some(current) = diagnostics.last_mut() {
            if current.location.is_none() {
                current.location = location(line);
            }
            current.notes.push(line.to_owned());
        }
    }
    diagnostics.retain(|diagnostic| {
        !SUMMARIES
            .iter()
            .any(|summary| diagnostic.header.starts_with(summary))
    });
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::parse_diagnostics;

    const STDERR: &str = "\
warning: unused variable: `value`
 --> src/lib.rs:2:9
error: rydshift: unions need an island
 --> /work/fixtures/fail/union.rs:1:1
  |
1 | pub union Bits {
  | ^^^^^^^^^^^^^^
  |
  = help: set `islands = true` in rydshift.toml, or pass `--islands`

error: invalid /work/rydshift.toml: TOML parse error at line 1, column 1
unknown field `wsam`, expected `wasm`
error: aborting due to 2 previous errors; 1 warning emitted
error: could not compile `fixtures` (lib) due to 2 previous errors
";

    #[test]
    fn diagnostics_carry_their_location_and_summaries_are_dropped() {
        let diagnostics = parse_diagnostics(STDERR);
        let locations: Vec<Option<(String, usize)>> = diagnostics
            .iter()
            .map(|diagnostic| diagnostic.location.clone())
            .collect();
        assert_eq!(
            locations,
            vec![
                Some(("src/lib.rs".to_owned(), 2)),
                Some(("/work/fixtures/fail/union.rs".to_owned(), 1)),
                None,
            ]
        );
    }

    #[test]
    fn a_help_note_belongs_to_its_error() {
        let diagnostics = parse_diagnostics(STDERR);
        let helped: Vec<bool> = diagnostics
            .iter()
            .map(|diagnostic| diagnostic.helps("pass `--islands`"))
            .collect();
        assert_eq!(helped, vec![false, true, false]);
    }

    #[test]
    fn only_an_unlocated_diagnostic_is_matched_below_its_first_line() {
        let diagnostics = parse_diagnostics(STDERR);
        let said: Vec<bool> = diagnostics
            .iter()
            .map(|diagnostic| {
                diagnostic.says("unknown field `wsam`") || diagnostic.says("pub union")
            })
            .collect();
        assert_eq!(said, vec![false, false, true]);
    }
}
