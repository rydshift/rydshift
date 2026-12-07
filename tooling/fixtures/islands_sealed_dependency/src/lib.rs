//! A dependency with no island functions of its own, whose types no other crate can build: a
//! field only it can name, variants that may grow, a type private to it inside a public one, one
//! generic over what it holds, and one that borrows.
//! A crate that hands one to its island writes its codec into this crate, which alone can name
//! its fields.

mod notes;

pub use notes::Note;

/// A sample whose `taken` only this crate can name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub value: u32,
    taken: bool,
}

impl Sample {
    pub fn new(value: u32) -> Sample {
        Sample {
            value,
            taken: false,
        }
    }

    pub fn taken(&self) -> bool {
        self.taken
    }

    pub fn take(self) -> Sample {
        Sample {
            taken: true,
            ..self
        }
    }
}

/// A level that may gain variants.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Level {
    Low,
    High,
}

/// An error whose cause only this crate can name, which may hold text that lives for the run.
#[derive(Debug, Clone, PartialEq)]
pub struct Unsupported {
    cause: Cause,
}

#[derive(Debug, Clone, PartialEq)]
enum Cause {
    Type(Option<&'static str>),
    Message(String),
}

impl Unsupported {
    pub fn of_type(name: Option<&'static str>) -> Unsupported {
        Unsupported {
            cause: Cause::Type(name),
        }
    }

    pub fn message(text: &str) -> Unsupported {
        Unsupported {
            cause: Cause::Message(text.to_owned()),
        }
    }

    pub fn named(&self) -> Option<&'static str> {
        match self.cause {
            Cause::Type(name) => name,
            Cause::Message(_) => None,
        }
    }
}

/// A value wrapped with a mark only this crate can name, generic over what it wraps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wrapped<T> {
    pub value: T,
    mark: u8,
}

impl<T> Wrapped<T> {
    pub fn new(value: T) -> Wrapped<T> {
        Wrapped { value, mark: 1 }
    }

    pub fn mark(&self) -> u8 {
        self.mark
    }
}

/// A view of text, with a start only this crate can name, which borrows the text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window<'text> {
    pub text: &'text str,
    start: usize,
}

impl<'text> Window<'text> {
    pub fn new(text: &'text str) -> Window<'text> {
        Window { text, start: 1 }
    }

    pub fn start(&self) -> usize {
        self.start
    }
}

/// A module written between braces, whose codecs are written before its closing brace.
pub mod inner {
    /// A stamp whose author only this crate can name.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Stamp {
        pub at: u64,
        by: String,
    }

    impl Stamp {
        pub fn new(at: u64, by: &str) -> Stamp {
            Stamp {
                at,
                by: by.to_owned(),
            }
        }

        pub fn by(&self) -> &str {
            &self.by
        }
    }
}
