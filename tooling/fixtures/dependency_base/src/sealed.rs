//! Traits whose supertrait is private to this crate, so no crate that uses them names its impls,
//! and nothing of this crate does either: only the impls of the traits it bounds need them.

/// Shown as another value, as `thiserror` shows the fields of an error.
pub trait Shown<'a>: hidden::Sealed {
    type Target: std::fmt::Display;

    fn shown(&'a self) -> Self::Target;
}

impl<'a, T: std::fmt::Display + ?Sized + 'a> Shown<'a> for &T {
    type Target = &'a T;

    fn shown(&'a self) -> Self::Target {
        self
    }
}

impl Shown<'_> for Vec<u8> {
    type Target = usize;

    fn shown(&self) -> usize {
        self.len()
    }
}

#[derive(Clone, Copy)]
pub struct Reach {
    pub start: usize,
    pub end: usize,
}

/// What a part of a text is found by, as `toml_parser` finds one.
pub trait Finds: hidden::Sealed {
    fn find(self, text: &str) -> Option<&str>;
}

impl Finds for Reach {
    fn find(self, text: &str) -> Option<&str> {
        (&self).find(text)
    }
}

impl Finds for &Reach {
    fn find(self, text: &str) -> Option<&str> {
        text.get(self.start..self.end)
    }
}

/// Finds through the trait, so its caller hands the record of the impl.
pub fn found<F: Finds>(text: &str, by: F) -> String {
    by.find(text).unwrap_or("nothing").to_owned()
}

/// Shows through the trait, so its caller hands the record of the impl.
pub fn shown<'a, S: Shown<'a>>(value: &'a S) -> String {
    value.shown().to_string()
}

mod hidden {
    pub trait Sealed {}

    impl<T: std::fmt::Display + ?Sized> Sealed for &T {}
    impl Sealed for Vec<u8> {}
    impl Sealed for super::Reach {}
    impl Sealed for &super::Reach {}
}
