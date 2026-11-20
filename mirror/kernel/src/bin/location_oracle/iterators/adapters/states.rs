//! Adapters in states the fresh ones of `called` never reach: a branch taken only once something
//! was peeked, skipped, cleared or ended, or only past `usize::MAX`.

use super::held::{Log, outer, rec, rec_b, rec_one};
use super::wrappers::Endless;

/// Calls `method` of `adapter` in the state its name says: whether it knows that pair.
pub(super) fn called_in_state(adapter: &str, method: &str, log: &Log) -> bool {
    let clear = || log.borrow_mut().clear();
    match (adapter, method) {
        ("skip", "nth_twice") => {
            let mut skipping = rec(log).skip(1);
            let _answers = (skipping.nth(1), skipping.nth(1));
        }
        ("skip", "nth_max") => {
            let _answer = rec(log).skip(1).nth(usize::MAX);
        }
        ("skip", "advance_by_max") => {
            let _answer = Endless(rec(log)).skip(1).advance_by(usize::MAX);
        }
        ("step_by", "nth_max") => {
            let mut stepping = rec(log).step_by(2);
            let _answers = (stepping.next(), stepping.nth(usize::MAX));
        }
        ("step_by", "nth_overflow") => {
            let mut stepping = rec(log).step_by(2);
            let _answers = (stepping.next(), stepping.nth(usize::MAX / 2));
        }
        ("chain_front_gone", "size_hint") => {
            let mut chained = rec_one(log).chain(rec_b(log));
            let _answers = (chained.next(), chained.next());
            clear();
            let _answer = chained.size_hint();
        }
        ("chain_back_gone", "size_hint" | "next_back") => {
            let mut chained = rec_one(log).chain(rec_b(log));
            for _ in 0..4 {
                let _answer = chained.next_back();
            }
            clear();
            if method == "size_hint" {
                let _answer = chained.size_hint();
            } else {
                let _answer = chained.next_back();
            }
        }
        ("cycle_restart", "next") => {
            let mut cycled = rec(log).cycle();
            for _ in 0..6 {
                let _answer = cycled.next();
            }
            clear();
            let _answer = cycled.next();
        }
        ("cycle_long", "try_fold") => {
            let _answer = rec(log)
                .cycle()
                .take(15)
                .try_fold(0_u64, |count, _| Some(count + 1));
        }
        ("flatten_started", "size_hint") => {
            let mut flattened = outer(log).flatten();
            let _answers = (flattened.next(), flattened.next_back());
            clear();
            let _answer = flattened.size_hint();
        }
        ("flat_map_started", "size_hint") => {
            let mut flattened = outer(log).flat_map(IntoIterator::into_iter);
            let _answers = (flattened.next(), flattened.next_back());
            clear();
            let _answer = flattened.size_hint();
        }
        ("flatten_drained", "next_back") => {
            let mut flattened = outer(log).flatten();
            let _answer = flattened.next();
            for _ in 0..4 {
                let _answer = flattened.next_back();
            }
            clear();
            let _answer = flattened.next_back();
        }
        ("flat_map_drained", "next_back") => {
            let mut flattened = outer(log).flat_map(IntoIterator::into_iter);
            let _answer = flattened.next();
            for _ in 0..4 {
                let _answer = flattened.next_back();
            }
            clear();
            let _answer = flattened.next_back();
        }
        _ => return false,
    }
    true
}
