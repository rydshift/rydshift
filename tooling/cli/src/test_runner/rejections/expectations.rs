//! What a reject fixture's sources say about how they are compiled and what must be reported.

use std::fmt;
use std::fs;
use std::path::Path;

use super::super::arguments::RunnerError;

const DIRECTIVE: &str = "//@ ";
const EXPECTATION: &str = "//~";

/// How a single-file fixture is compiled.
#[derive(Default)]
pub(super) struct Directives {
    /// Extra arguments for `rydshift compile`.
    pub(super) flags: Vec<String>,
    /// Whether the file is a binary crate.
    pub(super) binary: bool,
    /// The back end whose wording or capabilities the expectations are of, which alone is held
    /// to them; `None` when every back end must reject the program so.
    pub(super) back_end: Option<String>,
}

impl Directives {
    /// Whether these say how a single file is compiled, which a package's manifest says instead.
    pub(super) fn compile_a_file(&self) -> bool {
        !self.flags.is_empty() || self.binary
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Level {
    Error,
    Help,
}

impl Level {
    fn parse(word: &str) -> Option<Level> {
        match word {
            "ERROR" => Some(Level::Error),
            "HELP" => Some(Level::Help),
            _ => None,
        }
    }
}

/// Something the compiler must report.
pub(super) struct Expectation {
    pub(super) level: Level,
    /// The file and line the diagnostic is reported at; `None` for one without a location.
    pub(super) location: Option<(String, usize)>,
    pub(super) text: String,
}

impl fmt::Display for Expectation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level = match self.level {
            Level::Error => "error",
            Level::Help => "help",
        };
        match &self.location {
            Some((file, line)) => write!(formatter, "{level} `{}` at {file}:{line}", self.text),
            None => write!(formatter, "{level} `{}`", self.text),
        }
    }
}

fn malformed(source: &Path, line: usize, problem: &str) -> RunnerError {
    RunnerError::Message(format!("{}:{line}: {problem}", source.display()))
}

/// The expectation written after `//~` on `line`, which names a line by how many `^` it has.
fn expectation(
    marked: &str,
    source: &Path,
    located: &Path,
    line: usize,
) -> Result<Expectation, RunnerError> {
    let carets = marked
        .chars()
        .take_while(|character| *character == '^')
        .count();
    let (location, rest) = match marked.strip_prefix('?') {
        Some(rest) => (None, rest),
        None => {
            let target = line
                .checked_sub(carets)
                .filter(|target| *target != 0)
                .ok_or_else(|| {
                    malformed(source, line, "the expectation points above the first line")
                })?;
            (
                Some((located.to_string_lossy().into_owned(), target)),
                marked.trim_start_matches('^'),
            )
        }
    };
    let (word, text) = rest
        .strip_prefix(' ')
        .and_then(|rest| rest.split_once(' '))
        .ok_or_else(|| malformed(source, line, "expected `//~ ERROR <text>`"))?;
    let level = Level::parse(word)
        .ok_or_else(|| malformed(source, line, "an expectation is `ERROR` or `HELP`"))?;
    Ok(Expectation {
        level,
        location,
        text: text.trim().to_owned(),
    })
}

/// The directives and expectations in `text`, the content of `source`, which diagnostics name
/// as `located`.
fn parse_program(
    text: &str,
    source: &Path,
    located: &Path,
) -> Result<(Directives, Vec<Expectation>), RunnerError> {
    let mut directives = Directives::default();
    let mut expected = Vec::new();
    for (line, content) in (1_usize..).zip(text.lines()) {
        if let Some(directive) = content.strip_prefix(DIRECTIVE) {
            match directive.split_once(": ") {
                Some(("flags", flags)) => directives
                    .flags
                    .extend(flags.split_whitespace().map(str::to_owned)),
                Some(("kind", "bin")) => directives.binary = true,
                Some(("backend", name)) => directives.back_end = Some(name.trim().to_owned()),
                _ => return Err(malformed(source, line, "unknown directive")),
            }
        }
        if let Some((_, marked)) = content.split_once(EXPECTATION) {
            expected.push(expectation(marked, source, located, line)?);
        }
    }
    Ok((directives, expected))
}

/// Reads the directives and expectations of `source`, which diagnostics name as `located`.
pub(super) fn read_program(
    source: &Path,
    located: &Path,
) -> Result<(Directives, Vec<Expectation>), RunnerError> {
    let text = fs::read_to_string(source)
        .map_err(|error| RunnerError::io(format!("failed to read {}", source.display()), error))?;
    parse_program(&text, source, located)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{Level, parse_program};

    fn parse(text: &str) -> Result<Vec<(bool, Option<usize>, String)>, String> {
        let file = Path::new("program.rs");
        parse_program(text, file, file)
            .map(|(_, expected)| {
                expected
                    .into_iter()
                    .map(|expectation| {
                        (
                            expectation.level == Level::Help,
                            expectation.location.map(|(_, line)| line),
                            expectation.text,
                        )
                    })
                    .collect()
            })
            .map_err(|error| error.to_string())
    }

    #[test]
    fn an_expectation_names_its_own_line_or_one_above() {
        let text = "fn bad() {} //~ ERROR here\n//~^ ERROR above\n\n//~^^^ HELP far above\n";
        assert_eq!(
            parse(text),
            Ok(vec![
                (false, Some(1), "here".to_owned()),
                (false, Some(1), "above".to_owned()),
                (true, Some(1), "far above".to_owned()),
            ])
        );
    }

    #[test]
    fn an_expectation_may_have_no_location() {
        assert_eq!(
            parse("//~? ERROR unknown field `wsam`\n"),
            Ok(vec![(false, None, "unknown field `wsam`".to_owned())])
        );
    }

    #[test]
    fn a_malformed_expectation_is_an_error() {
        assert_eq!(
            parse("//~ WARNING no such level\n"),
            Err("program.rs:1: an expectation is `ERROR` or `HELP`".to_owned())
        );
        assert_eq!(
            parse("//~^ ERROR nothing above\n"),
            Err("program.rs:1: the expectation points above the first line".to_owned())
        );
        assert_eq!(
            parse("//~ERROR no space\n"),
            Err("program.rs:1: expected `//~ ERROR <text>`".to_owned())
        );
    }

    #[test]
    fn directives_set_flags_and_kind() {
        let file = Path::new("program.rs");
        let (directives, _) = parse_program(
            "//@ flags: --islands\n//@ kind: bin\n//@ backend: typescript\n",
            file,
            file,
        )
        .expect("directives");
        assert_eq!(directives.flags, vec!["--islands".to_owned()]);
        assert!(directives.binary);
        assert_eq!(directives.back_end.as_deref(), Some("typescript"));
        assert!(parse_program("//@ edition: 2021\n", file, file).is_err());
    }
}
