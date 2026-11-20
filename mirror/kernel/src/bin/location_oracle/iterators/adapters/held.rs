//! The iterators the adapters hold: each notes where each of its methods is called.

use std::cell::RefCell;
use std::ops::Try;
use std::panic::Location;
use std::rc::Rc;

pub(super) type Log = Rc<RefCell<Vec<(String, &'static Location<'static>)>>>;

/// An iterator that notes where each of its methods is called, and steps what it holds.
#[derive(Clone)]
pub(super) struct Rec {
    items: std::vec::IntoIter<u32>,
    log: Log,
    tag: &'static str,
}

impl Rec {
    #[track_caller]
    pub(super) fn note(&self, method: &str) {
        self.log
            .borrow_mut()
            .push((format!("{}{}", self.tag, method), Location::caller()));
    }
}

macro_rules! tracked {
    ($self:ident, $name:literal) => {
        $self.note($name)
    };
}

impl Iterator for Rec {
    type Item = u32;
    #[track_caller]
    fn next(&mut self) -> Option<u32> {
        tracked!(self, "next");
        self.items.next()
    }
    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        tracked!(self, "size_hint");
        self.items.size_hint()
    }
    #[track_caller]
    fn count(self) -> usize {
        tracked!(self, "count");
        self.items.count()
    }
    #[track_caller]
    fn last(self) -> Option<u32> {
        tracked!(self, "last");
        self.items.last()
    }
    #[track_caller]
    fn nth(&mut self, n: usize) -> Option<u32> {
        tracked!(self, "nth");
        self.items.nth(n)
    }
    #[track_caller]
    fn advance_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> {
        tracked!(self, "advance_by");
        self.items.advance_by(n)
    }
    #[track_caller]
    fn fold<B, F: FnMut(B, u32) -> B>(self, init: B, f: F) -> B {
        tracked!(self, "fold");
        self.items.fold(init, f)
    }
    #[track_caller]
    fn try_fold<B, F: FnMut(B, u32) -> R, R: Try<Output = B>>(&mut self, init: B, f: F) -> R {
        tracked!(self, "try_fold");
        self.items.try_fold(init, f)
    }
    #[track_caller]
    fn for_each<F: FnMut(u32)>(self, f: F) {
        tracked!(self, "for_each");
        self.items.for_each(f)
    }
    #[track_caller]
    fn all<F: FnMut(u32) -> bool>(&mut self, f: F) -> bool {
        tracked!(self, "all");
        self.items.all(f)
    }
    #[track_caller]
    fn any<F: FnMut(u32) -> bool>(&mut self, f: F) -> bool {
        tracked!(self, "any");
        self.items.any(f)
    }
    #[track_caller]
    fn find<P: FnMut(&u32) -> bool>(&mut self, p: P) -> Option<u32> {
        tracked!(self, "find");
        self.items.find(p)
    }
    #[track_caller]
    fn find_map<B, F: FnMut(u32) -> Option<B>>(&mut self, f: F) -> Option<B> {
        tracked!(self, "find_map");
        self.items.find_map(f)
    }
    #[track_caller]
    fn position<P: FnMut(u32) -> bool>(&mut self, p: P) -> Option<usize> {
        tracked!(self, "position");
        self.items.position(p)
    }
    #[track_caller]
    fn reduce<F: FnMut(u32, u32) -> u32>(self, f: F) -> Option<u32> {
        tracked!(self, "reduce");
        self.items.reduce(f)
    }
    #[track_caller]
    fn max_by<F: FnMut(&u32, &u32) -> std::cmp::Ordering>(self, f: F) -> Option<u32> {
        tracked!(self, "max_by");
        self.items.max_by(f)
    }
    #[track_caller]
    fn min_by<F: FnMut(&u32, &u32) -> std::cmp::Ordering>(self, f: F) -> Option<u32> {
        tracked!(self, "min_by");
        self.items.min_by(f)
    }
}
impl DoubleEndedIterator for Rec {
    #[track_caller]
    fn next_back(&mut self) -> Option<u32> {
        tracked!(self, "next_back");
        self.items.next_back()
    }
    #[track_caller]
    fn nth_back(&mut self, n: usize) -> Option<u32> {
        tracked!(self, "nth_back");
        self.items.nth_back(n)
    }
    #[track_caller]
    fn advance_back_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> {
        tracked!(self, "advance_back_by");
        self.items.advance_back_by(n)
    }
    #[track_caller]
    fn rfold<B, F: FnMut(B, u32) -> B>(self, init: B, f: F) -> B {
        tracked!(self, "rfold");
        self.items.rfold(init, f)
    }
    #[track_caller]
    fn try_rfold<B, F: FnMut(B, u32) -> R, R: Try<Output = B>>(&mut self, init: B, f: F) -> R {
        tracked!(self, "try_rfold");
        self.items.try_rfold(init, f)
    }
    #[track_caller]
    fn rfind<P: FnMut(&u32) -> bool>(&mut self, p: P) -> Option<u32> {
        tracked!(self, "rfind");
        self.items.rfind(p)
    }
}
impl ExactSizeIterator for Rec {
    #[track_caller]
    fn len(&self) -> usize {
        tracked!(self, "len");
        self.items.len()
    }
    #[track_caller]
    fn is_empty(&self) -> bool {
        tracked!(self, "is_empty");
        self.items.len() == 0
    }
}

/// Items lent from what it holds, for `copied` and `cloned`, each method forwarded to the record.
pub(super) struct Lent(pub(super) Rec);

/// A borrow of `value` that lives as long as the oracle, as `Lent` lends.
fn lent(value: u32) -> &'static u32 {
    Box::leak(Box::new(value))
}

impl Iterator for Lent {
    type Item = &'static u32;
    #[track_caller]
    fn next(&mut self) -> Option<&'static u32> {
        self.0.next().map(|value| lent(value))
    }
    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
    #[track_caller]
    fn nth(&mut self, n: usize) -> Option<&'static u32> {
        self.0.nth(n).map(|value| lent(value))
    }
    #[track_caller]
    fn advance_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> {
        self.0.advance_by(n)
    }
    #[track_caller]
    fn count(self) -> usize {
        self.0.count()
    }
    #[track_caller]
    fn last(self) -> Option<&'static u32> {
        self.0.last().map(|value| lent(value))
    }
    #[track_caller]
    fn fold<B, F: FnMut(B, &'static u32) -> B>(self, init: B, mut f: F) -> B {
        self.0
            .fold(init, |accumulated, value| f(accumulated, lent(value)))
    }
    #[track_caller]
    fn try_fold<B, F: FnMut(B, &'static u32) -> R, R: Try<Output = B>>(
        &mut self,
        init: B,
        mut f: F,
    ) -> R {
        self.0
            .try_fold(init, |accumulated, value| f(accumulated, lent(value)))
    }
}
impl DoubleEndedIterator for Lent {
    #[track_caller]
    fn next_back(&mut self) -> Option<&'static u32> {
        self.0.next_back().map(|value| lent(value))
    }
    #[track_caller]
    fn nth_back(&mut self, n: usize) -> Option<&'static u32> {
        self.0.nth_back(n).map(|value| lent(value))
    }
    #[track_caller]
    fn advance_back_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> {
        self.0.advance_back_by(n)
    }
    #[track_caller]
    fn rfold<B, F: FnMut(B, &'static u32) -> B>(self, init: B, mut f: F) -> B {
        self.0
            .rfold(init, |accumulated, value| f(accumulated, lent(value)))
    }
    #[track_caller]
    fn try_rfold<B, F: FnMut(B, &'static u32) -> R, R: Try<Output = B>>(
        &mut self,
        init: B,
        mut f: F,
    ) -> R {
        self.0
            .try_rfold(init, |accumulated, value| f(accumulated, lent(value)))
    }
}
impl ExactSizeIterator for Lent {
    #[track_caller]
    fn len(&self) -> usize {
        self.0.len()
    }
    #[track_caller]
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// An iterator of recording iterators, for `flatten` and `flat_map`, which notes where each of its
/// own methods is called, tagged `o.`; what it yields notes its calls tagged `i.`.
pub(super) struct Outer {
    items: std::vec::IntoIter<Rec>,
    log: Log,
}
impl Outer {
    #[track_caller]
    fn note(&self, method: &str) {
        self.log
            .borrow_mut()
            .push((format!("o.{method}"), Location::caller()));
    }
}
impl Iterator for Outer {
    type Item = Rec;
    #[track_caller]
    fn next(&mut self) -> Option<Rec> {
        self.note("next");
        self.items.next()
    }
    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.note("size_hint");
        self.items.size_hint()
    }
    #[track_caller]
    fn fold<B, F: FnMut(B, Rec) -> B>(self, init: B, f: F) -> B {
        self.note("fold");
        self.items.fold(init, f)
    }
    #[track_caller]
    fn try_fold<B, F: FnMut(B, Rec) -> R, R: Try<Output = B>>(&mut self, init: B, f: F) -> R {
        self.note("try_fold");
        self.items.try_fold(init, f)
    }
    #[track_caller]
    fn count(self) -> usize {
        self.note("count");
        self.items.count()
    }
    #[track_caller]
    fn last(self) -> Option<Rec> {
        self.note("last");
        self.items.last()
    }
    #[track_caller]
    fn nth(&mut self, n: usize) -> Option<Rec> {
        self.note("nth");
        self.items.nth(n)
    }
    #[track_caller]
    fn advance_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> {
        self.note("advance_by");
        self.items.advance_by(n)
    }
}
impl DoubleEndedIterator for Outer {
    #[track_caller]
    fn next_back(&mut self) -> Option<Rec> {
        self.note("next_back");
        self.items.next_back()
    }
    #[track_caller]
    fn rfold<B, F: FnMut(B, Rec) -> B>(self, init: B, f: F) -> B {
        self.note("rfold");
        self.items.rfold(init, f)
    }
    #[track_caller]
    fn try_rfold<B, F: FnMut(B, Rec) -> R, R: Try<Output = B>>(&mut self, init: B, f: F) -> R {
        self.note("try_rfold");
        self.items.try_rfold(init, f)
    }
    #[track_caller]
    fn nth_back(&mut self, n: usize) -> Option<Rec> {
        self.note("nth_back");
        self.items.nth_back(n)
    }
    #[track_caller]
    fn advance_back_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> {
        self.note("advance_back_by");
        self.items.advance_back_by(n)
    }
}
pub(super) fn outer(log: &Log) -> Outer {
    let inner = |values: Vec<u32>| Rec {
        items: values.into_iter(),
        log: Rc::clone(log),
        tag: "i.",
    };
    Outer {
        items: vec![inner(vec![1, 2]), inner(vec![3]), inner(vec![4, 5, 6])].into_iter(),
        log: Rc::clone(log),
    }
}

pub(super) fn rec(log: &Log) -> Rec {
    Rec {
        items: vec![1, 2, 3, 4, 5, 6].into_iter(),
        log: Rc::clone(log),
        tag: "",
    }
}

pub(super) fn rec_one(log: &Log) -> Rec {
    Rec {
        items: vec![1].into_iter(),
        log: Rc::clone(log),
        tag: "",
    }
}

pub(super) fn rec_b(log: &Log) -> Rec {
    Rec {
        items: vec![7, 8, 9].into_iter(),
        log: Rc::clone(log),
        tag: "b.",
    }
}
