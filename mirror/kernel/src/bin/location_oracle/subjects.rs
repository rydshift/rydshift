//! What the oracle's cases make the standard library meet: iterators that misreport their
//! length, and formatting impls that fail or misuse a builder.

use std::fmt;

pub(super) struct BadExact;
pub(super) struct LyingExact;
impl Iterator for BadExact {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        None
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (2, Some(1))
    }
}
impl DoubleEndedIterator for BadExact {
    fn next_back(&mut self) -> Option<u8> {
        None
    }
}
impl ExactSizeIterator for BadExact {}
impl Iterator for LyingExact {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        None
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (1, Some(1))
    }
}

impl DoubleEndedIterator for LyingExact {
    fn next_back(&mut self) -> Option<u8> {
        None
    }
}

impl ExactSizeIterator for LyingExact {}

pub(super) struct BadDisplay;

/// A writer that says it took more bytes than it was handed.
pub(super) struct OverCounting;

impl std::io::Write for OverCounting {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        Ok(bytes.len().saturating_add(1))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl fmt::Display for BadDisplay {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        Err(fmt::Error)
    }
}

pub(super) struct BadMapDebug;
pub(super) struct MismatchedFields;

impl fmt::Debug for MismatchedFields {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct_fields_finish("Many", &["a"], &[])
    }
}

impl fmt::Debug for BadMapDebug {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_map().value(&1_u8).finish()
    }
}
