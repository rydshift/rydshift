//! A `char` from a `u32`, which may be none; the field of a `Reverse`, read, written and moved
//! out; inline constant blocks; `as_deref` of an option of a `Cow`, a pinned box and a type with
//! its own `Deref`; and sums and products of options and results, which end at the first `None`
//! or `Err` and take nothing after it.

use std::borrow::Cow;
use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::ops::Deref;
use std::sync::{Arc, Mutex, RwLock};
use std::task::Poll;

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

fn reversed() {
    let mut ranked = Reverse(3_u8);
    println!("{}", ranked.0);
    ranked.0 += 4;
    println!("{} {:?}", ranked.0, ranked);
    let named = Reverse(String::from("owned"));
    let taken = named.0;
    println!("{taken}");
    let original = Reverse(1_u8);
    let mut copied = original;
    copied.0 = 9;
    println!("{} {}", original.0, copied.0);
    let mut pairs = [Reverse(2), Reverse(9), Reverse(5)];
    pairs.sort();
    println!("{:?}", pairs.map(|pair| pair.0));
}

fn polled() {
    let ready = Poll::Ready(5_u8);
    let kept = ready;
    for poll in [ready, kept, Poll::Pending] {
        match poll {
            Poll::Ready(value) => println!("ready {value}"),
            Poll::Pending => println!("pending"),
        }
    }
}

fn constants() {
    let block = const { doubled(21) };
    let negative: i64 = const { -(1 << 40) };
    let flag = const { doubled(3) > 5 };
    let letter = const { 'z' };
    println!("{block} {negative} {flag} {letter}");
}

fn dereferenced() {
    let text: Option<Cow<'_, str>> = Some(Cow::Borrowed("borrowed"));
    let owned: Option<Cow<'_, str>> = Some(Cow::Owned(String::from("owned")));
    let none: Option<Cow<'_, str>> = None;
    println!(
        "{:?} {:?} {:?}",
        text.as_deref(),
        owned.as_deref(),
        none.as_deref()
    );
    let name = Some(Name(String::from("ada")));
    let length = name.as_deref().map_or(0, str::len);
    println!("{:?} {length}", name.as_deref());
    let missing: Option<Name> = None;
    println!("{:?}", missing.as_deref());

    let pinned = Some(Box::pin(7_u8));
    println!("{:?}", pinned.as_deref());
    let mut pinned_mut = Some(Box::pin(9_u8));
    if let Some(number) = pinned_mut.as_deref_mut() {
        *number += 1;
    }
    println!("{:?}", pinned_mut.as_deref());
}

fn dereferenced_guards() {
    let shared = Some(Arc::new(String::from("arc")));
    println!("{:?}", shared.as_deref().map(String::as_str));

    let cell = RefCell::new(String::from("cell"));
    {
        let borrowed = Some(cell.borrow());
        println!("{:?}", borrowed.as_deref().map(String::as_str));
    }
    {
        let borrowed = Some(cell.borrow_mut());
        println!("{:?}", borrowed.as_deref().map(String::as_str));
    }

    let mutex = Mutex::new(String::from("mutex"));
    let locked = mutex.lock().ok();
    println!("{:?}", locked.as_deref().map(String::as_str));

    let lock = RwLock::new(String::from("rwlock"));
    {
        let read = lock.read().ok();
        println!("{:?}", read.as_deref().map(String::as_str));
    }
    let write = lock.write().ok();
    println!("{:?}", write.as_deref().map(String::as_str));

    let mut heap = BinaryHeap::from([2_u8, 7, 4]);
    let peeked = heap.peek_mut();
    println!("{:?}", peeked.as_deref().copied());
}

fn sums() {
    let present = [Some(2_u8), Some(3), Some(4)];
    let total: Option<u8> = present.iter().copied().sum();
    let product: Option<u8> = present.iter().copied().product();
    println!("{total:?} {product:?}");
    // The `None` ends the sum before the items that would overflow it.
    let ended = [Some(250_u8), None, Some(250), Some(250)];
    let ended_total: Option<u8> = ended.iter().copied().sum();
    println!("{ended_total:?}");
    let empty: Option<f64> = std::iter::empty::<Option<f64>>().sum();
    println!("{empty:?}");
    let parsed: Result<i32, std::num::ParseIntError> =
        ["1", "2", "3"].iter().map(|text| text.parse::<i32>()).sum();
    println!("{parsed:?}");
    let failed: Result<i32, String> = [
        Ok(5),
        Err(String::from("first")),
        Err(String::from("second")),
    ]
    .into_iter()
    .product();
    println!("{failed:?}");
    let mut taken = 0;
    let counted: Option<u32> = (1..10)
        .map(|value| {
            taken += 1;
            (value != 3).then_some(value)
        })
        .sum();
    println!("{counted:?} {taken}");
}

fn characters() {
    let crab = char::try_from(0x1F980_u32);
    let surrogate = char::try_from(0xD800_u32);
    let beyond: Result<char, _> = 0x11_0000_u32.try_into();
    println!("{crab:?} {surrogate:?} {beyond:?}");
    if let Err(error) = surrogate {
        println!("{error}");
    }
    let narrowed = u8::try_from(300_u16);
    if let Err(error) = narrowed {
        println!("{error} {narrowed:?}");
    }
}

pub fn main() {
    characters();
    reversed();
    polled();
    constants();
    dereferenced();
    dereferenced_guards();
    sums();
}

pub fn panic_case_option_sum_overflows() {
    let values = [Some(200_u8), Some(100), None];
    let total: Option<u8> = values.iter().copied().sum();
    println!("{total:?}");
}
