//! Covers: fixtures::std_coverage, fixtures::std_values_rest.
//! Pieces of the standard library real code reaches: a deque split and joined, exit codes
//! formatted, `Infallible`, the platform's constants, inline constant blocks; a `char` from a
//! `u32`, which may be none; a `Reverse`'s field read, written and moved out; a `Poll` copied;
//! `as_deref` of options of a `Cow`, a pinned box, a crate's `Deref`, and the guards of cells,
//! locks and a heap; and sums and products of options and results, which stop at the first
//! `None` or `Err`, of durations too.

use std::borrow::Cow;
use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::convert::Infallible;
use std::ops::Deref;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};
use std::task::Poll;
use std::time::Duration;

struct Name(String);

impl Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

const fn doubled(value: u32) -> u32 {
    value * 2
}

fn duration_total(durations: Vec<Option<Duration>>) -> Option<Duration> {
    durations.into_iter().sum()
}

fn reached() {
    let mut deque: VecDeque<u8> = (1..=6).collect();
    let back = deque.split_off(4);
    let mut other = VecDeque::from([9, 8]);
    deque.append(&mut other);
    println!("{deque:?} {back:?} {other:?} {:?}", deque.split_off(6));
    let parsed: Result<String, Infallible> = "text".parse();
    println!(
        "{:?} {:?} {:#?} {parsed:?}",
        ExitCode::SUCCESS,
        ExitCode::from(42),
        ExitCode::FAILURE
    );
    println!(
        "{} {} {} {:?} {:?} {:?}",
        std::env::consts::OS,
        std::env::consts::FAMILY,
        std::env::consts::ARCH,
        std::env::consts::DLL_EXTENSION,
        std::env::consts::EXE_SUFFIX,
        std::env::consts::DLL_PREFIX
    );
    let built: Vec<String> = const { Vec::new() };
    let mut cleared = [const { Vec::<u8>::new() }; 3];
    cleared[1].push(7);
    let negative: i64 = const { -(1 << 40) };
    println!(
        "{built:?} {:?} {cleared:?} {} {negative} {} {}",
        const { String::new() },
        const { doubled(21) },
        const { doubled(3) > 5 },
        const { 'z' }
    );
    let crab = char::try_from(0x1F980_u32);
    let surrogate = char::try_from(0xD800_u32);
    let beyond: Result<char, _> = 0x11_0000_u32.try_into();
    println!(
        "{crab:?} {surrogate:?} {beyond:?} {:?}",
        u8::try_from(300_u16).map_err(|error| error.to_string())
    );
    if let Err(error) = surrogate {
        println!("{error}");
    }
    let mut ranked = Reverse(3_u8);
    ranked.0 += 4;
    let taken = Reverse(String::from("owned")).0;
    let original = Reverse(1_u8);
    let mut copied = original;
    copied.0 = 9;
    let mut pairs = [Reverse(2), Reverse(9), Reverse(5)];
    pairs.sort();
    println!(
        "{ranked:?} {taken} {} {} {:?}",
        original.0,
        copied.0,
        pairs.map(|pair| pair.0)
    );
    let ready = Poll::Ready(5_u8);
    let kept = ready;
    println!("{:?}", [ready, kept, Poll::Pending]);
}

#[expect(
    clippy::needless_option_as_deref,
    reason = "`as_deref` of a borrowed `Rc` and guard goes through the blanket `&T: Deref`"
)]
fn dereferenced() {
    let texts: [Option<Cow<'_, str>>; 3] = [
        Some(Cow::Borrowed("borrowed")),
        Some(Cow::Owned(String::from("owned"))),
        None,
    ];
    println!(
        "{:?}",
        texts.iter().map(Option::as_deref).collect::<Vec<_>>()
    );
    let name = Some(Name(String::from("ada")));
    let missing: Option<Name> = None;
    println!(
        "{:?} {} {:?}",
        name.as_deref(),
        name.as_deref().map_or(0, str::len),
        missing.as_deref()
    );
    let pinned = Some(Box::pin(7_u8));
    let mut pinned_mut = Some(Box::pin(9_u8));
    if let Some(number) = pinned_mut.as_deref_mut() {
        *number += 1;
    }
    println!("{:?} {:?}", pinned.as_deref(), pinned_mut.as_deref());
    let shared = Some(Arc::new(String::from("arc")));
    let cell = RefCell::new(String::from("cell"));
    println!(
        "{:?} {:?}",
        shared.as_deref().map(String::as_str),
        Some(cell.borrow()).as_deref().map(String::as_str)
    );
    println!(
        "{:?}",
        Some(cell.borrow_mut()).as_deref().map(String::as_str)
    );
    let counted = Rc::new(String::from("counted"));
    let guard = cell.borrow();
    println!(
        "{:?} {:?}",
        Some(&counted).as_deref().map(Rc::strong_count),
        Some(&guard).as_deref().map(|held| held.len())
    );
    drop(guard);
    let mutex = Mutex::new(String::from("mutex"));
    let lock = RwLock::new(String::from("rwlock"));
    println!(
        "{:?} {:?}",
        mutex.lock().ok().as_deref().map(String::as_str),
        lock.read().ok().as_deref().map(String::as_str)
    );
    println!("{:?}", lock.write().ok().as_deref().map(String::as_str));
    let mut heap = BinaryHeap::from([2_u8, 7, 4]);
    println!("{:?}", heap.peek_mut().as_deref().copied());
}

fn sums() {
    let present = [Some(2_u8), Some(3), Some(4)];
    let total: Option<u8> = present.iter().copied().sum();
    let product: Option<u8> = present.iter().copied().product();
    let ended: Option<u8> = [Some(250_u8), None, Some(250), Some(250)]
        .iter()
        .copied()
        .sum();
    let empty: Option<f64> = std::iter::empty::<Option<f64>>().sum();
    println!("{total:?} {product:?} {ended:?} {empty:?}");
    let parsed: Result<i32, std::num::ParseIntError> =
        ["1", "2", "3"].iter().map(|text| text.parse::<i32>()).sum();
    let failed: Result<i32, String> = [
        Ok(5),
        Err(String::from("first")),
        Err(String::from("second")),
    ]
    .into_iter()
    .product();
    let mut taken = 0;
    let counted: Option<u32> = (1..10)
        .map(|value| {
            taken += 1;
            (value != 3).then_some(value)
        })
        .sum();
    println!("{parsed:?} {failed:?} {counted:?} {taken}");
    let durations: Result<Duration, String> =
        [Ok(Duration::from_nanos(5)), Ok(Duration::from_nanos(7))]
            .into_iter()
            .sum();
    let late: Result<Duration, String> = [Ok(Duration::ZERO), Err(String::from("late"))]
        .into_iter()
        .sum();
    println!(
        "{:?} {:?} {durations:?} {late:?}",
        duration_total(vec![
            Some(Duration::from_millis(1500)),
            Some(Duration::from_secs(2))
        ]),
        duration_total(vec![Some(Duration::from_secs(1)), None])
    );
    let bytes = |cow: Cow<'_, [u8]>| (cow.len(), cow.into_owned());
    println!(
        "{:?} {:?}",
        bytes(Cow::Borrowed(&[1, 2, 3])),
        bytes(Cow::Owned(vec![4, 5]))
    );
}

pub fn main() {
    reached();
    dereferenced();
    sums();
}

pub fn panic_case_split_past_the_end() {
    let mut deque: VecDeque<u8> = VecDeque::from([1, 2]);
    let _ = deque.split_off(3);
}

pub fn panic_case_duration_sum_overflow() {
    let _ = duration_total(vec![Some(Duration::MAX), Some(Duration::from_secs(1))]);
}

pub fn panic_case_option_sum_overflows() {
    let total: Option<u8> = [Some(200_u8), Some(100), None].iter().copied().sum();
    println!("{total:?}");
}
