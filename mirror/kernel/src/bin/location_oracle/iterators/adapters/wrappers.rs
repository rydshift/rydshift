//! The recording iterator as other kinds of iterator, whose adapters take paths of their own:
//! one Rust knows to be fused, and one that advances as far as it is asked.

use std::iter::FusedIterator;
use std::num::NonZero;
use std::ops::Try;

use super::held::Rec;

/// The record, as an iterator Rust knows to be fused, which `fuse` keeps once it ends.
pub(super) struct Fused(pub(super) Rec);

impl Iterator for Fused {
    type Item = u32;
    #[track_caller]
    fn next(&mut self) -> Option<u32> {
        self.0.next()
    }
    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
    #[track_caller]
    fn count(self) -> usize {
        self.0.count()
    }
    #[track_caller]
    fn last(self) -> Option<u32> {
        self.0.last()
    }
    #[track_caller]
    fn nth(&mut self, n: usize) -> Option<u32> {
        self.0.nth(n)
    }
    #[track_caller]
    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        self.0.advance_by(n)
    }
    #[track_caller]
    fn fold<B, F: FnMut(B, u32) -> B>(self, init: B, f: F) -> B {
        self.0.fold(init, f)
    }
    #[track_caller]
    fn try_fold<B, F: FnMut(B, u32) -> R, R: Try<Output = B>>(&mut self, init: B, f: F) -> R {
        self.0.try_fold(init, f)
    }
    #[track_caller]
    fn find<P: FnMut(&u32) -> bool>(&mut self, p: P) -> Option<u32> {
        self.0.find(p)
    }
}

impl DoubleEndedIterator for Fused {
    #[track_caller]
    fn next_back(&mut self) -> Option<u32> {
        self.0.next_back()
    }
    #[track_caller]
    fn nth_back(&mut self, n: usize) -> Option<u32> {
        self.0.nth_back(n)
    }
    #[track_caller]
    fn advance_back_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        self.0.advance_back_by(n)
    }
    #[track_caller]
    fn rfold<B, F: FnMut(B, u32) -> B>(self, init: B, f: F) -> B {
        self.0.rfold(init, f)
    }
    #[track_caller]
    fn try_rfold<B, F: FnMut(B, u32) -> R, R: Try<Output = B>>(&mut self, init: B, f: F) -> R {
        self.0.try_rfold(init, f)
    }
    #[track_caller]
    fn rfind<P: FnMut(&u32) -> bool>(&mut self, p: P) -> Option<u32> {
        self.0.rfind(p)
    }
}

impl ExactSizeIterator for Fused {
    #[track_caller]
    fn len(&self) -> usize {
        self.0.len()
    }
    #[track_caller]
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl FusedIterator for Fused {}

/// The record, whose `advance_by` advances as far as it is asked, as one over an endless source.
pub(super) struct Endless(pub(super) Rec);

impl Iterator for Endless {
    type Item = u32;
    #[track_caller]
    fn next(&mut self) -> Option<u32> {
        self.0.next()
    }
    #[track_caller]
    fn advance_by(&mut self, _: usize) -> Result<(), NonZero<usize>> {
        self.0.note("advance_by");
        Ok(())
    }
}
