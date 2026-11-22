//! Closures generic code is handed and gives back inside the standard library's iterators, by
//! value and lent either way, adapters and their state kept; inside enums of the crate's, nested
//! in options and vectors; inside structs whose destructor runs once, where Rust's does; and inside
//! a `ControlFlow`, a `Poll`, a `Bound` and a lazy cell forced once.

use std::cell::LazyCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fmt::Display;
use std::ops::{Bound, ControlFlow};
use std::task::Poll;
use std::vec::IntoIter;

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn offset(base: i32, by: i32) -> impl Fn() -> i32 + Clone {
    move || base + by
}

fn noisy(label: u8) -> impl Fn() -> u8 {
    let held = Noisy(label);
    move || held.0
}

fn run_all<F: Fn() -> i32>(functions: IntoIter<F>) -> i32 {
    functions.map(|function| function()).sum()
}

fn first_only<F: Fn() -> u8>(mut functions: IntoIter<F>) -> u8 {
    functions.next().map_or(0, |function| function())
}

fn collected<F: Fn() -> i32>(functions: IntoIter<F>) -> (usize, usize, i32) {
    let left = functions.len();
    let gathered: Vec<F> = functions.collect();
    (
        left,
        gathered.capacity(),
        gathered.iter().map(|function| function()).sum(),
    )
}

fn made<F: Fn() -> i32 + Clone>(function: F) -> IntoIter<F> {
    vec![function.clone(), function].into_iter()
}

fn counted<F: Fn() -> i32>(functions: &IntoIter<F>) -> (usize, (usize, Option<usize>)) {
    (functions.len(), functions.size_hint())
}

fn stepped<F: Fn() -> i32>(functions: &mut IntoIter<F>) -> i32 {
    functions.next().map_or(-1, |function| function())
}

fn peeked<F: Fn() -> i32>(mut functions: std::iter::Peekable<IntoIter<F>>) -> (i32, usize) {
    let peeked = functions.peek().map_or(0, |function| function());
    (peeked, functions.count())
}

fn peek_lent<F: Fn() -> i32>(functions: &mut std::iter::Peekable<IntoIter<F>>) -> i32 {
    functions.peek().map_or(0, |function| function())
}

fn adapted<F: Fn() -> i32>(
    reversed: std::iter::Rev<IntoIter<F>>,
    taken: std::iter::Take<IntoIter<F>>,
    skipped: std::iter::Skip<IntoIter<F>>,
    chained: std::iter::Chain<IntoIter<F>, std::option::IntoIter<F>>,
) -> Vec<i32> {
    reversed
        .chain(taken)
        .chain(skipped)
        .chain(chained)
        .map(|function| function())
        .collect()
}

fn numbered<F: Fn() -> i32>(functions: std::iter::Enumerate<IntoIter<F>>) -> Vec<(usize, i32)> {
    functions
        .map(|(index, function)| (index, function()))
        .collect()
}

fn zipped<F: Fn() -> i32>(pairs: std::iter::Zip<IntoIter<F>, IntoIter<i32>>) -> Vec<i32> {
    pairs.map(|(function, added)| function() + added).collect()
}

fn mapped<F: Fn() -> i32, G: FnMut(F) -> i32>(results: std::iter::Map<IntoIter<F>, G>) -> i32 {
    results.sum()
}

fn kept<F: Fn() -> i32, P: FnMut(&F) -> bool>(kept: std::iter::Filter<IntoIter<F>, P>) -> Vec<i32> {
    kept.map(|function| function()).collect()
}

fn held_elsewhere<F: Fn() -> i32>(
    queued: std::collections::vec_deque::IntoIter<F>,
    valued: std::collections::hash_map::IntoValues<u8, F>,
    ordered: std::collections::btree_map::IntoValues<u8, F>,
) -> i32 {
    queued
        .chain(valued)
        .chain(ordered)
        .map(|function| function())
        .sum()
}

fn iterators() {
    let base = 3;
    println!(
        "{}",
        run_all(vec![offset(base, 0), offset(base, 1)].into_iter())
    );
    println!(
        "{}",
        first_only(vec![noisy(1), noisy(2), noisy(3)].into_iter())
    );
    let mut partly = Vec::with_capacity(5);
    partly.extend([offset(base, 0), offset(base, 1), offset(base, 2)]);
    let mut partly = partly.into_iter();
    partly.next();
    println!("{:?}", collected(partly));
    let given = made(offset(base, 4));
    println!("{:?}", given.map(|function| function()).collect::<Vec<_>>());
    let mut lent = vec![offset(base, 0), offset(base, 1), offset(base, 2)].into_iter();
    println!("{:?}", counted(&lent));
    println!("{} {}", stepped(&mut lent), stepped(&mut lent));
    println!("{:?}", lent.map(|function| function()).collect::<Vec<_>>());
    let mut peeking = vec![offset(base, 5), offset(base, 6)]
        .into_iter()
        .peekable();
    println!("{}", peek_lent(&mut peeking));
    println!("{:?}", peeked(peeking));
    let make = || vec![offset(base, 0), offset(base, 1), offset(base, 2)].into_iter();
    println!(
        "{:?}",
        adapted(
            make().rev(),
            make().take(2),
            make().skip(1),
            make().chain(Some(offset(base, 9)))
        )
    );
    let mut numbering = make().enumerate();
    numbering.next();
    println!("{:?}", numbered(numbering));
    println!("{:?}", zipped(make().zip(vec![10, 20])));
    println!("{}", mapped(make().map(|function| function() * 2)));
    println!("{:?}", kept(make().filter(|function| function() != 4)));
    println!(
        "{}",
        held_elsewhere(
            VecDeque::from([offset(base, 0)]).into_iter(),
            HashMap::from([(1, offset(base, 1))]).into_values(),
            BTreeMap::from([(1, offset(base, 2)), (2, offset(base, 3))]).into_values(),
        )
    );
}

enum Op<F> {
    Run(F),
    Skip,
}

fn apply<F: Fn() -> i32>(op: Op<F>) -> i32 {
    match op {
        Op::Run(function) => function(),
        Op::Skip => 0,
    }
}

fn apply_lent<F: Fn() -> i32>(op: &Op<F>) -> i32 {
    match op {
        Op::Run(function) => function(),
        Op::Skip => -1,
    }
}

fn replaced<F: Fn() -> i32>(op: &mut Op<F>, with: F) {
    *op = Op::Run(with);
}

fn identity<F: Fn() -> i32>(op: Op<F>) -> Op<F> {
    op
}

fn apply_all<F: Fn() -> i32>(ops: Vec<Op<F>>, maybe: Option<Op<F>>) -> i32 {
    ops.into_iter().map(apply).sum::<i32>() + maybe.map_or(-1, apply)
}

fn enums() {
    let base = 3;
    println!(
        "{} {}",
        apply(Op::Run(move || base)),
        apply::<fn() -> i32>(Op::Skip)
    );
    println!("{}", apply_lent(&Op::Run(move || base + 1)));
    let mut op = Op::Skip;
    replaced(&mut op, offset(base, 2));
    println!("{}", apply(op));
    let back = identity(Op::Run(move || base + 7));
    println!("{}", apply(back));
    println!(
        "{}",
        apply_all(
            vec![Op::Run(offset(base, 0)), Op::Skip],
            Some(Op::Run(offset(base, 1)))
        )
    );
}

struct Guarded<F: Fn() -> i32> {
    function: F,
}

impl<F: Fn() -> i32> Drop for Guarded<F> {
    fn drop(&mut self) {
        println!("dropped {}", (self.function)());
    }
}

fn guarded<F: Fn() -> i32>(guard: Guarded<F>) -> i32 {
    (guard.function)()
}

fn guarded_back<F: Fn() -> i32>(guard: Guarded<F>) -> Guarded<F> {
    println!("inside {}", (guard.function)());
    guard
}

fn guarded_lent<F: Fn() -> i32>(guard: &Guarded<F>) -> i32 {
    (guard.function)()
}

struct Labeled<F, T: Display> {
    function: F,
    label: T,
}

impl<F, T: Display> Drop for Labeled<F, T> {
    fn drop(&mut self) {
        println!("drop label {}", self.label);
    }
}

fn labeled<F: Fn() -> i32, T: Display>(held: Labeled<F, T>) -> i32 {
    (held.function)()
}

fn relabeled<F: Fn() -> i32, T: Display>(held: Labeled<F, T>) -> Labeled<F, T> {
    println!("relabel {}", (held.function)());
    held
}

fn destructors() {
    let base = 3;
    println!(
        "{}",
        guarded(Guarded {
            function: move || base
        })
    );
    let kept = guarded_back(Guarded {
        function: move || base + 1,
    });
    println!("kept {}", guarded_lent(&kept));
    drop(kept);
    println!(
        "{}",
        labeled(Labeled {
            function: move || base + 2,
            label: "one"
        })
    );
    let back = relabeled(Labeled {
        function: move || base + 3,
        label: 2,
    });
    println!("back {}", (back.function)());
    drop(back);
    println!("end");
}

fn flowed<F: Fn() -> i32>(flow: ControlFlow<F, i32>) -> i32 {
    match flow {
        ControlFlow::Break(function) => function(),
        ControlFlow::Continue(value) => value,
    }
}

fn polled<F: Fn() -> i32>(poll: Poll<F>) -> i32 {
    match poll {
        Poll::Ready(function) => function(),
        Poll::Pending => -1,
    }
}

fn bounded<F: Fn() -> i32>(bound: Bound<F>) -> i32 {
    match bound {
        Bound::Included(function) => function(),
        Bound::Excluded(function) => -function(),
        Bound::Unbounded => 0,
    }
}

fn forced<F: Fn() -> i32, I: FnOnce() -> F>(cell: &LazyCell<F, I>) -> i32 {
    (**cell)()
}

fn standard() {
    let base = 3;
    println!(
        "{} {}",
        flowed(ControlFlow::Break(offset(base, 1))),
        flowed::<fn() -> i32>(ControlFlow::Continue(9))
    );
    println!(
        "{} {}",
        polled(Poll::Ready(offset(base, 2))),
        polled::<fn() -> i32>(Poll::Pending)
    );
    println!(
        "{} {}",
        bounded(Bound::Included(offset(base, 0))),
        bounded(Bound::Excluded(offset(base, 1)))
    );
    let cell = LazyCell::new(move || {
        println!("made");
        offset(base, 4)
    });
    println!("{}", forced(&cell));
    println!("{}", forced(&cell));
    println!("{}", (*cell)());
}

pub fn main() {
    iterators();
    enums();
    destructors();
    standard();
}
