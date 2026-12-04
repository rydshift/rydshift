// Types a binary of the package hands to its own island that only this crate can build and that
// its codec cannot write through this crate's: one generic over what the binary gives it, and
// one that borrows.

/// A value tagged with a mark only this crate can name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tagged<T> {
    pub value: T,
    mark: u8,
}

impl<T> Tagged<T> {
    pub fn new(value: T) -> Tagged<T> {
        Tagged { value, mark: 1 }
    }

    pub fn mark(&self) -> u8 {
        self.mark
    }
}

/// A view of text, with a start only this crate can name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View<'text> {
    pub text: &'text str,
    start: usize,
}

impl<'text> View<'text> {
    pub fn new(text: &'text str) -> View<'text> {
        View { text, start: 0 }
    }

    pub fn start(&self) -> usize {
        self.start
    }
}
