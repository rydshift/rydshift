//! Where the standard library's adapters call the methods of the iterator they hold: each site is
//! where an impl's own of that method that tracks its caller reports. The held iterator notes
//! where each of its methods is called, and each site is the call a method of an adapter makes.

mod sites;
mod states;
mod wrappers;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io;
use std::ops::Try;
use std::panic::Location;
use std::rc::Rc;

use super::super::record;
use sites::SITES;
use states::called_in_state;
use wrappers::Fused;

type Log = Rc<RefCell<Vec<(String, &'static Location<'static>)>>>;

/// An iterator that notes where each of its methods is called, and steps what it holds.
#[derive(Clone)]
struct Rec { items: std::vec::IntoIter<u32>, log: Log, tag: &'static str }

impl Rec {
    #[track_caller]
    fn note(&self, method: &str) { self.log.borrow_mut().push((format!("{}{}", self.tag, method), Location::caller())); }
}

macro_rules! tracked { ($self:ident, $name:literal) => { $self.note($name) }; }

impl Iterator for Rec {
    type Item = u32;
    #[track_caller] fn next(&mut self) -> Option<u32> { tracked!(self, "next"); self.items.next() }
    #[track_caller] fn size_hint(&self) -> (usize, Option<usize>) { tracked!(self, "size_hint"); self.items.size_hint() }
    #[track_caller] fn count(self) -> usize { tracked!(self, "count"); self.items.count() }
    #[track_caller] fn last(self) -> Option<u32> { tracked!(self, "last"); self.items.last() }
    #[track_caller] fn nth(&mut self, n: usize) -> Option<u32> { tracked!(self, "nth"); self.items.nth(n) }
    #[track_caller] fn advance_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> { tracked!(self, "advance_by"); self.items.advance_by(n) }
    #[track_caller] fn fold<B, F: FnMut(B, u32) -> B>(self, init: B, f: F) -> B { tracked!(self, "fold"); self.items.fold(init, f) }
    #[track_caller] fn try_fold<B, F: FnMut(B, u32) -> R, R: Try<Output = B>>(&mut self, init: B, f: F) -> R { tracked!(self, "try_fold"); self.items.try_fold(init, f) }
    #[track_caller] fn for_each<F: FnMut(u32)>(self, f: F) { tracked!(self, "for_each"); self.items.for_each(f) }
    #[track_caller] fn all<F: FnMut(u32) -> bool>(&mut self, f: F) -> bool { tracked!(self, "all"); self.items.all(f) }
    #[track_caller] fn any<F: FnMut(u32) -> bool>(&mut self, f: F) -> bool { tracked!(self, "any"); self.items.any(f) }
    #[track_caller] fn find<P: FnMut(&u32) -> bool>(&mut self, p: P) -> Option<u32> { tracked!(self, "find"); self.items.find(p) }
    #[track_caller] fn find_map<B, F: FnMut(u32) -> Option<B>>(&mut self, f: F) -> Option<B> { tracked!(self, "find_map"); self.items.find_map(f) }
    #[track_caller] fn position<P: FnMut(u32) -> bool>(&mut self, p: P) -> Option<usize> { tracked!(self, "position"); self.items.position(p) }
    #[track_caller] fn reduce<F: FnMut(u32, u32) -> u32>(self, f: F) -> Option<u32> { tracked!(self, "reduce"); self.items.reduce(f) }
    #[track_caller] fn max_by<F: FnMut(&u32, &u32) -> std::cmp::Ordering>(self, f: F) -> Option<u32> { tracked!(self, "max_by"); self.items.max_by(f) }
    #[track_caller] fn min_by<F: FnMut(&u32, &u32) -> std::cmp::Ordering>(self, f: F) -> Option<u32> { tracked!(self, "min_by"); self.items.min_by(f) }
}
impl DoubleEndedIterator for Rec {
    #[track_caller] fn next_back(&mut self) -> Option<u32> { tracked!(self, "next_back"); self.items.next_back() }
    #[track_caller] fn nth_back(&mut self, n: usize) -> Option<u32> { tracked!(self, "nth_back"); self.items.nth_back(n) }
    #[track_caller] fn advance_back_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> { tracked!(self, "advance_back_by"); self.items.advance_back_by(n) }
    #[track_caller] fn rfold<B, F: FnMut(B, u32) -> B>(self, init: B, f: F) -> B { tracked!(self, "rfold"); self.items.rfold(init, f) }
    #[track_caller] fn try_rfold<B, F: FnMut(B, u32) -> R, R: Try<Output = B>>(&mut self, init: B, f: F) -> R { tracked!(self, "try_rfold"); self.items.try_rfold(init, f) }
    #[track_caller] fn rfind<P: FnMut(&u32) -> bool>(&mut self, p: P) -> Option<u32> { tracked!(self, "rfind"); self.items.rfind(p) }
}
impl ExactSizeIterator for Rec {
    #[track_caller] fn len(&self) -> usize { tracked!(self, "len"); self.items.len() }
    #[track_caller] fn is_empty(&self) -> bool { tracked!(self, "is_empty"); self.items.len() == 0 }
}

/// Items lent from what it holds, for `copied` and `cloned`, each method forwarded to the record.
struct Lent(Rec);
static HELD: [u32; 6] = [1, 2, 3, 4, 5, 6];
impl Iterator for Lent {
    type Item = &'static u32;
    #[track_caller] fn next(&mut self) -> Option<&'static u32> { self.0.next().map(|value| &HELD[value as usize - 1]) }
    #[track_caller] fn size_hint(&self) -> (usize, Option<usize>) { self.0.size_hint() }
    #[track_caller] fn nth(&mut self, n: usize) -> Option<&'static u32> { self.0.nth(n).map(|value| &HELD[value as usize - 1]) }
    #[track_caller] fn advance_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> { self.0.advance_by(n) }
    #[track_caller] fn count(self) -> usize { self.0.count() }
    #[track_caller] fn last(self) -> Option<&'static u32> { self.0.last().map(|value| &HELD[value as usize - 1]) }
    #[track_caller] fn fold<B, F: FnMut(B, &'static u32) -> B>(self, init: B, mut f: F) -> B { self.0.fold(init, |a, v| f(a, &HELD[v as usize - 1])) }
    #[track_caller] fn try_fold<B, F: FnMut(B, &'static u32) -> R, R: Try<Output = B>>(&mut self, init: B, mut f: F) -> R { self.0.try_fold(init, |a, v| f(a, &HELD[v as usize - 1])) }
}
impl DoubleEndedIterator for Lent {
    #[track_caller] fn next_back(&mut self) -> Option<&'static u32> { self.0.next_back().map(|value| &HELD[value as usize - 1]) }
    #[track_caller] fn nth_back(&mut self, n: usize) -> Option<&'static u32> { self.0.nth_back(n).map(|value| &HELD[value as usize - 1]) }
    #[track_caller] fn advance_back_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> { self.0.advance_back_by(n) }
    #[track_caller] fn rfold<B, F: FnMut(B, &'static u32) -> B>(self, init: B, mut f: F) -> B { self.0.rfold(init, |a, v| f(a, &HELD[v as usize - 1])) }
    #[track_caller] fn try_rfold<B, F: FnMut(B, &'static u32) -> R, R: Try<Output = B>>(&mut self, init: B, mut f: F) -> R { self.0.try_rfold(init, |a, v| f(a, &HELD[v as usize - 1])) }
}
impl ExactSizeIterator for Lent {
    #[track_caller] fn len(&self) -> usize { self.0.len() }
    #[track_caller] fn is_empty(&self) -> bool { self.0.is_empty() }
}

/// An iterator of recording iterators, for `flatten` and `flat_map`, which notes where each of its
/// own methods is called, tagged `o.`; what it yields notes its calls tagged `i.`.
struct Outer { items: std::vec::IntoIter<Rec>, log: Log }
impl Outer {
    #[track_caller]
    fn note(&self, method: &str) { self.log.borrow_mut().push((format!("o.{method}"), Location::caller())); }
}
impl Iterator for Outer {
    type Item = Rec;
    #[track_caller] fn next(&mut self) -> Option<Rec> { self.note("next"); self.items.next() }
    #[track_caller] fn size_hint(&self) -> (usize, Option<usize>) { self.note("size_hint"); self.items.size_hint() }
    #[track_caller] fn fold<B, F: FnMut(B, Rec) -> B>(self, init: B, f: F) -> B { self.note("fold"); self.items.fold(init, f) }
    #[track_caller] fn try_fold<B, F: FnMut(B, Rec) -> R, R: Try<Output = B>>(&mut self, init: B, f: F) -> R { self.note("try_fold"); self.items.try_fold(init, f) }
    #[track_caller] fn count(self) -> usize { self.note("count"); self.items.count() }
    #[track_caller] fn last(self) -> Option<Rec> { self.note("last"); self.items.last() }
    #[track_caller] fn nth(&mut self, n: usize) -> Option<Rec> { self.note("nth"); self.items.nth(n) }
    #[track_caller] fn advance_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> { self.note("advance_by"); self.items.advance_by(n) }
}
impl DoubleEndedIterator for Outer {
    #[track_caller] fn next_back(&mut self) -> Option<Rec> { self.note("next_back"); self.items.next_back() }
    #[track_caller] fn rfold<B, F: FnMut(B, Rec) -> B>(self, init: B, f: F) -> B { self.note("rfold"); self.items.rfold(init, f) }
    #[track_caller] fn try_rfold<B, F: FnMut(B, Rec) -> R, R: Try<Output = B>>(&mut self, init: B, f: F) -> R { self.note("try_rfold"); self.items.try_rfold(init, f) }
    #[track_caller] fn nth_back(&mut self, n: usize) -> Option<Rec> { self.note("nth_back"); self.items.nth_back(n) }
    #[track_caller] fn advance_back_by(&mut self, n: usize) -> Result<(), std::num::NonZero<usize>> { self.note("advance_back_by"); self.items.advance_back_by(n) }
}
fn outer(log: &Log) -> Outer {
    let inner = |values: Vec<u32>| Rec { items: values.into_iter(), log: Rc::clone(log), tag: "i." };
    Outer { items: vec![inner(vec![1, 2]), inner(vec![3]), inner(vec![4, 5, 6])].into_iter(), log: Rc::clone(log) }
}

fn rec(log: &Log) -> Rec {
    Rec { items: vec![1, 2, 3, 4, 5, 6].into_iter(), log: Rc::clone(log), tag: "" }
}

fn rec_one(log: &Log) -> Rec {
    Rec { items: vec![1].into_iter(), log: Rc::clone(log), tag: "" }
}

fn rec_b(log: &Log) -> Rec {
    Rec { items: vec![7, 8, 9].into_iter(), log: Rc::clone(log), tag: "b." }
}

/// Calls `method` of what `make` makes, of the methods every iterator has.
macro_rules! base {
    ($method:expr, $make:expr) => {
        match $method {
            "next" => {
                let _answer = $make.next();
            }
            "next_twice" => {
                let stepped = &mut $make;
                let _answers = (stepped.next(), stepped.next(), stepped.next());
            }
            "nth_far" => {
                let _answer = $make.nth(5);
            }
            "advance_by_far" => {
                let _answer = $make.advance_by(5);
            }
            "size_hint" => {
                let _answer = $make.size_hint();
            }
            "count" => {
                let _answer = $make.count();
            }
            "last" => {
                let _answer = $make.last();
            }
            "nth" => {
                let _answer = $make.nth(1);
            }
            "advance_by" => {
                let _answer = $make.advance_by(2);
            }
            "fold" => {
                let _answer = $make.fold(0_u64, |count, _| count + 1);
            }
            "try_fold" => {
                let _answer = $make.try_fold(0_u64, |count, _| Some(count + 1));
            }
            "for_each" => $make.for_each(drop),
            "all" => {
                let _answer = $make.all(|_| true);
            }
            "any" => {
                let _answer = $make.any(|_| false);
            }
            "find" => {
                let _answer = $make.find(|_| false);
            }
            "find_map" => {
                let _answer = $make.find_map(|_| None::<u8>);
            }
            "position" => {
                let _answer = $make.position(|_| false);
            }
            "reduce" => {
                let _answer = $make.reduce(|kept, _| kept);
            }
            "max_by" => {
                let _answer = $make.max_by(|_, _| std::cmp::Ordering::Less);
            }
            "min_by" => {
                let _answer = $make.min_by(|_, _| std::cmp::Ordering::Less);
            }
            _ => return false,
        }
    };
}

/// The same, of a double-ended iterator.
macro_rules! back {
    ($method:expr, $make:expr) => {
        match $method {
            "next_back" => {
                let _answer = $make.next_back();
            }
            "next_back_twice" => {
                let stepped = &mut $make;
                let _answers = (stepped.next_back(), stepped.next_back(), stepped.next_back());
            }
            "nth_back_far" => {
                let _answer = $make.nth_back(5);
            }
            "advance_back_by_far" => {
                let _answer = $make.advance_back_by(5);
            }
            "nth_back" => {
                let _answer = $make.nth_back(1);
            }
            "advance_back_by" => {
                let _answer = $make.advance_back_by(2);
            }
            "rfold" => {
                let _answer = $make.rfold(0_u64, |count, _| count + 1);
            }
            "try_rfold" => {
                let _answer = $make.try_rfold(0_u64, |count, _| Some(count + 1));
            }
            "rfind" => {
                let _answer = $make.rfind(|_| false);
            }
            _ => base!($method, $make),
        }
    };
}

/// The same, of a double-ended, exact-size iterator.
macro_rules! exact {
    ($method:expr, $make:expr) => {
        match $method {
            "len" => {
                let _answer = $make.len();
            }
            "is_empty" => {
                let _answer = $make.is_empty();
            }
            _ => back!($method, $make),
        }
    };
}

/// Calls `method` of `iterator` through a bound, as generic code calls those of `&mut I`.
fn through_bound<I: DoubleEndedIterator<Item = u32> + ExactSizeIterator>(method: &str, mut iterator: I) -> bool {
    exact!(method, iterator);
    true
}

/// Calls `method` of a fresh `adapter` over iterators that note into `log`: whether it knows them.
fn called(adapter: &str, method: &str, log: &Log) -> bool {
    if called_in_state(adapter, method, log) {
        return true;
    }
    match adapter {
        "map" => exact!(method, rec(log).map(|x| x + 1)),
        "filter" => back!(method, rec(log).filter(|x| *x > 0)),
        "filter_map" => back!(method, rec(log).filter_map(Some)),
        "enumerate" => exact!(method, rec(log).enumerate()),
        "peekable" if method.starts_with("peek") || method.starts_with("next_if") => {
            let mut peekable = rec(log).peekable();
            match method {
                "peek" => {
                let _answer = peekable.peek();
            }
                "peek_mut" => {
                let _answer = peekable.peek_mut();
            }
                "next_if" => {
                let _answer = peekable.next_if(|_| false);
            }
                _ => {
                let _answer = peekable.next_if_eq(&0);
            }
            }
        }
        "peekable" => exact!(method, rec(log).peekable()),
        "skip_while" => base!(method, rec(log).skip_while(|x| *x < 2)),
        "take_while" => base!(method, rec(log).take_while(|x| *x < 5)),
        "map_while" => base!(method, rec(log).map_while(Some)),
        "skip" => exact!(method, rec(log).skip(1)),
        "take" => exact!(method, rec(log).take(4)),
        "step_by" => exact!(method, rec(log).step_by(2)),
        "scan" => base!(method, rec(log).scan(0_u32, |state, x| { *state += x; Some(*state) })),
        "inspect" => exact!(method, rec(log).inspect(|_| {})),
        "fuse" => exact!(method, rec(log).fuse()),
        "rev" => exact!(method, rec(log).rev()),
        "chain" => back!(method, rec_one(log).chain(rec_b(log))),
        "zip" => exact!(method, rec(log).zip(rec_b(log))),
        "cycle" => base!(method, rec(log).cycle().take(9)),
        "copied" => exact!(method, Lent(rec(log)).copied()),
        "cloned" => exact!(method, Lent(rec(log)).cloned()),
        "by_ref" => back!(method, Box::leak(Box::new(rec(log))).by_ref()),
        "flat_map" => back!(method, outer(log).flat_map(|inner| inner)),
        "flatten" => back!(method, outer(log).flatten()),
        "mut_ref" => return through_bound(method, Box::leak(Box::new(rec(log)))),
        "box" => exact!(method, Box::new(rec(log))),
        "peekable_peeked" => exact!(method, {
            let mut peekable = rec(log).peekable();
            let _peeked = peekable.peek();
            log.borrow_mut().clear();
            peekable
        }),
        "fuse_fused" => exact!(method, Fused(rec(log)).fuse()),
        _ => return false,
    }
    true
}

/// Where the standard library calls `inner` for the `occurrence`th time a call of `method` of
/// `adapter` makes it, counting each distinct site once.
fn site(adapter: &str, method: &str, inner: &str, occurrence: usize) -> io::Result<String> {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    if !called(adapter, method, &log) {
        return Err(io::Error::other(format!("the oracle calls no `{method}` of `{adapter}`")));
    }
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for (noted, location) in log.borrow().iter() {
        if noted.as_str() == inner && location.file().contains("/library/") && seen.insert(location.to_string()) {
            found.push(super::super::written(location));
        }
    }
    found
        .into_iter()
        .nth(occurrence)
        .ok_or_else(|| io::Error::other(format!("`{method}` of `{adapter}` calls `{inner}` at no site {occurrence}")))
}

pub(super) fn record_adapter_sites() -> io::Result<()> {
    for &(name, adapter, method, inner, occurrence) in SITES {
        record(name, site(adapter, method, inner, occurrence))?;
    }
    Ok(())
}
