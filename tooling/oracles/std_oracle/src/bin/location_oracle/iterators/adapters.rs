//! Where the standard library's adapters call the methods of the iterator they hold: each site is
//! where an impl's own of that method that tracks its caller reports. The held iterator notes
//! where each of its methods is called, and each site is the call a method of an adapter makes.

mod held;
mod sites;
mod states;
mod wrappers;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io;
use std::rc::Rc;

use super::super::record;
use held::{Lent, Log, outer, rec, rec_b, rec_one};
use sites::SITES;
use states::called_in_state;
use wrappers::Fused;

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
                let _answers = (
                    stepped.next_back(),
                    stepped.next_back(),
                    stepped.next_back(),
                );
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
fn through_bound<I: DoubleEndedIterator<Item = u32> + ExactSizeIterator>(
    method: &str,
    mut iterator: I,
) -> bool {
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
        "scan" => base!(
            method,
            rec(log).scan(0_u32, |state, x| {
                *state += x;
                Some(*state)
            })
        ),
        "inspect" => exact!(method, rec(log).inspect(|_| {})),
        "fuse" => exact!(method, rec(log).fuse()),
        "rev" => exact!(method, rec(log).rev()),
        "chain" => back!(method, rec_one(log).chain(rec_b(log))),
        "zip" => exact!(method, rec(log).zip(rec_b(log))),
        "cycle" => base!(method, rec(log).cycle().take(9)),
        "copied" => exact!(method, Lent(rec(log)).copied()),
        "cloned" => exact!(method, Lent(rec(log)).cloned()),
        "by_ref" => back!(method, Box::leak(Box::new(rec(log))).by_ref()),
        "flat_map" => back!(method, outer(log).flat_map(IntoIterator::into_iter)),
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
        return Err(io::Error::other(format!(
            "the oracle calls no `{method}` of `{adapter}`"
        )));
    }
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for (noted, location) in log.borrow().iter() {
        if noted.as_str() == inner
            && location.file().contains("/library/")
            && seen.insert(location.to_string())
        {
            found.push(super::super::written(location));
        }
    }
    found.into_iter().nth(occurrence).ok_or_else(|| {
        io::Error::other(format!(
            "`{method}` of `{adapter}` calls `{inner}` at no site {occurrence}"
        ))
    })
}

pub(super) fn record_adapter_sites() -> io::Result<()> {
    for &(name, adapter, method, inner, occurrence) in SITES.iter().copied().flatten() {
        record(name, site(adapter, method, inner, occurrence))?;
    }
    Ok(())
}
