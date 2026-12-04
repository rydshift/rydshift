//! A note whose body is of a type private to this crate, in a module with a file of its own.

/// A note with a public title and a body only this crate can name.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub title: String,
    body: Body,
}

/// What a note says: nothing, a line, or several lines with the first kept.
#[derive(Debug, Clone, PartialEq)]
enum Body {
    Empty,
    Line(String),
    Lines { count: u8, first: Box<str> },
}

impl Note {
    pub fn new(title: &str, text: &str) -> Note {
        let count = text.lines().count();
        let body = match (count, text.lines().next()) {
            (0, _) | (_, None) => Body::Empty,
            (1, Some(line)) => Body::Line(line.to_owned()),
            (_, Some(first)) => Body::Lines {
                count: u8::try_from(count).unwrap_or(u8::MAX),
                first: first.into(),
            },
        };
        Note {
            title: title.to_owned(),
            body,
        }
    }

    pub fn describe(&self) -> String {
        match &self.body {
            Body::Empty => format!("{}: empty", self.title),
            Body::Line(line) => format!("{}: {line}", self.title),
            Body::Lines { count, first } => {
                format!("{}: {first} and {} more", self.title, count - 1)
            }
        }
    }
}
