//! Covers: fixtures::supertrait_outputs.
//! Trait objects of traits that stand on two traits each of which names an `Output`: operators
//! whose `Output`s differ, methods that name each by its trait, a generic function that takes the
//! object by one of them, and an upcast to each.

use std::future::Future;
use std::ops::{Index, Mul, Neg};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

trait Measured {
    type Output;

    fn measured(&self) -> Self::Output;
}

trait Named {
    type Output;

    fn named(&self) -> Self::Output;
}

/// Its methods name each supertrait's `Output`.
trait Both: Measured<Output = u32> + Named<Output = String> {
    fn measure_again(&self) -> <Self as Measured>::Output;

    fn name_again(&self, suffix: &str) -> Option<<Self as Named>::Output>;

    fn kept(&self, output: <Self as Measured>::Output) -> <Self as Measured>::Output {
        output
    }
}

struct Plank(u32);

impl Measured for Plank {
    type Output = u32;

    fn measured(&self) -> u32 {
        self.0
    }
}

impl Named for Plank {
    type Output = String;

    fn named(&self) -> String {
        format!("plank {}", self.0)
    }
}

impl Both for Plank {
    fn measure_again(&self) -> u32 {
        self.0 * 2
    }

    fn name_again(&self, suffix: &str) -> Option<String> {
        (!suffix.is_empty()).then(|| self.named() + suffix)
    }
}

/// A row read by place, and waited on for its length.
trait Waited: Index<usize, Output = str> + Future<Output = usize> {
    fn longest(&self) -> &<Self as Index<usize>>::Output;

    fn expected(&self) -> Poll<<Self as Future>::Output>;
}

struct Row(Vec<String>);

impl Index<usize> for Row {
    type Output = str;

    fn index(&self, index: usize) -> &str {
        &self.0[index]
    }
}

impl Future for Row {
    type Output = usize;

    fn poll(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<usize> {
        Poll::Ready(self.0.len())
    }
}

impl Waited for Row {
    fn longest(&self) -> &str {
        self.0
            .iter()
            .max_by_key(|text| text.len())
            .map_or("", String::as_str)
    }

    fn expected(&self) -> Poll<usize> {
        Poll::Ready(self.0.len() + 1)
    }
}

/// Operators of one value, each with its own `Output`.
trait Signed: Copy + Neg<Output = i64> + Mul<i32, Output = i32> {
    fn negated(self) -> <Self as Neg>::Output {
        -self
    }

    fn tripled(self) -> <Self as Mul<i32>>::Output {
        self * 3
    }
}

#[derive(Clone, Copy)]
struct Degrees(i32);

impl Neg for Degrees {
    type Output = i64;

    fn neg(self) -> i64 {
        -i64::from(self.0)
    }
}

impl Mul<i32> for Degrees {
    type Output = i32;

    fn mul(self, scale: i32) -> i32 {
        self.0 * scale
    }
}

impl Signed for Degrees {}

fn measure<Thing: Measured + ?Sized>(thing: &Thing) -> Thing::Output {
    thing.measured()
}

fn both<Thing: Both + ?Sized>(
    thing: &Thing,
) -> (<Thing as Measured>::Output, <Thing as Named>::Output) {
    (thing.kept(thing.measured()), thing.named())
}

pub fn main() {
    let object: Box<dyn Both> = Box::new(Plank(4));
    println!("{} {}", object.measured(), object.measure_again());
    println!("{:?} {:?}", object.name_again("!"), object.name_again(""));
    println!("{} {:?}", measure(&*object), both(&*object));
    let measured: &dyn Measured<Output = u32> = &*object;
    let named: &dyn Named<Output = String> = &*object;
    println!("{} {}", measured.measured(), named.named());
    let row = Row(vec!["a".to_owned(), "bcd".to_owned()]);
    let mut waited: Pin<Box<dyn Waited>> = Box::pin(row);
    println!(
        "{} {} {:?}",
        &waited[0],
        waited.longest(),
        waited.expected()
    );
    println!(
        "{:?}",
        waited
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
    );
    println!("{} {}", Degrees(5).negated(), Degrees(5).tripled());
}
