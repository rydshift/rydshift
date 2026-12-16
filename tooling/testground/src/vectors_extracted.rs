//! Covers: fixtures::vec_extract_if.
//! `Vec::extract_if`: what its closure picks of a range taken out as the iterator steps, what it
//! leaves where it was, an iterator dropped before its end, its hint and its `Debug`, elements held
//! by value and elements with destructors, a closure that tracks its caller, a closure that panics
//! and a range past the end.

use std::panic::Location;

#[derive(Debug)]
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn numbers() {
    let mut values: Vec<u32> = (1..=10).collect();
    let evens: Vec<u32> = values.extract_if(.., |value| *value % 2 == 0).collect();
    println!("{evens:?} {values:?}");
    let mut values: Vec<u32> = (1..=10).collect();
    let mut picked = values.extract_if(2..8, |value| {
        *value *= 10;
        *value % 30 == 0
    });
    println!("{:?}", picked.size_hint());
    println!("{:?}", picked.next());
    println!("{picked:?}");
    println!("{:?}", picked.size_hint());
    drop(picked);
    println!("{values:?}");
    let mut values = vec![5_u8, 6, 7];
    println!(
        "{:?}",
        values.extract_if(1..=1, |_| true).collect::<Vec<_>>()
    );
    println!("{values:?}");
    println!("{:?}", values.extract_if(..0, |_| true).next());
}

fn owned() {
    let mut words = vec![Loud("a"), Loud("bb"), Loud("c"), Loud("dd")];
    let long: Vec<Loud> = words.extract_if(.., |word| word.0.len() > 1).collect();
    println!("{long:?} {words:?}");
    drop(long);
    let mut words = vec![String::from("x"), String::from("yy"), String::from("z")];
    for taken in words.extract_if(.., |word| {
        word.push('!');
        word.len() == 2
    }) {
        println!("taken {taken}");
    }
    println!("{words:?}");
}

fn tracked() {
    let mut values = vec![1_u8, 2, 3];
    let taken: Vec<u8> = values
        .extract_if(
            ..,
            #[track_caller]
            |value| {
                println!("asked {}", Location::caller());
                *value != 2
            },
        )
        .collect();
    println!("{taken:?} {values:?}");
}

pub fn main() {
    numbers();
    owned();
    tracked();
}

/// A closure that panics leaves the element it was asked about, and the rest, in place.
pub fn panic_case_closure_panics() {
    let mut values = vec![1_u8, 2, 3, 4];
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        values
            .extract_if(.., |value| {
                assert!(*value != 3, "asked about three");
                *value == 1
            })
            .count()
    }));
    println!("{} {values:?}", outcome.is_err());
    panic!("after {values:?}");
}

pub fn panic_case_range_past_the_end() {
    let mut values = vec![1_u8];
    let _extracted = values.extract_if(std::hint::black_box(2).., |_| true);
}
