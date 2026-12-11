//! A trait's method generic over a parameter of its own, whose impls each read the layout of a
//! type that parameter builds through a bound only that impl meets. A call of the method hands
//! what every impl reads, and what an impl it does not select reads is a type that does not
//! exist there: called on each impl, through a generic function, and through an adapter that
//! calls it through its bound, as a parallel iterator's adapters do.

use std::any::type_name;
use std::mem::size_of;

trait Consume<T> {
    type Out;
    fn take(self, value: T) -> Self::Out;
}

trait Source {
    type Item;
    fn drive<C: Consume<Self::Item>>(self, consumer: C) -> C::Out;
}

struct Numbers(u64);

struct Words(&'static str);

impl Source for Numbers {
    type Item = u64;

    fn drive<C: Consume<u64>>(self, consumer: C) -> C::Out {
        println!(
            "numbers into {} of {} bytes",
            type_name::<C::Out>(),
            size_of::<C::Out>()
        );
        consumer.take(self.0)
    }
}

impl Source for Words {
    type Item = &'static str;

    fn drive<C: Consume<&'static str>>(self, consumer: C) -> C::Out {
        println!(
            "words into {} of {} bytes",
            type_name::<C::Out>(),
            size_of::<C::Out>()
        );
        consumer.take(self.0)
    }
}

struct Mapped<S, F> {
    base: S,
    map: F,
}

impl<S: Source, F: Fn(S::Item) -> R, R> Source for Mapped<S, F> {
    type Item = R;

    fn drive<C: Consume<R>>(self, consumer: C) -> C::Out {
        self.base.drive(MapConsume {
            inner: consumer,
            map: self.map,
        })
    }
}

struct MapConsume<C, F> {
    inner: C,
    map: F,
}

impl<T, R, C: Consume<R>, F: Fn(T) -> R> Consume<T> for MapConsume<C, F> {
    type Out = C::Out;

    fn take(self, value: T) -> C::Out {
        self.inner.take((self.map)(value))
    }
}

/// Consumes only numbers.
struct Doubled;

impl Consume<u64> for Doubled {
    type Out = (u64, bool);

    fn take(self, value: u64) -> (u64, bool) {
        (value * 2, value % 2 == 0)
    }
}

/// Consumes only text.
struct Shouted;

impl Consume<&'static str> for Shouted {
    type Out = String;

    fn take(self, value: &'static str) -> String {
        value.to_uppercase()
    }
}

/// Consumes only lengths.
struct Measured;

impl Consume<usize> for Measured {
    type Out = [usize; 2];

    fn take(self, value: usize) -> [usize; 2] {
        [value, value * value]
    }
}

fn through<S: Source, C: Consume<S::Item>>(source: S, consumer: C) -> C::Out {
    source.drive(consumer)
}

pub fn main() {
    println!("{:?}", Numbers(7).drive(Doubled));
    println!("{:?}", Words("loud").drive(Shouted));
    println!("{:?}", through(Numbers(4), Doubled));
    println!("{:?}", through(Words("quiet"), Shouted));
    let lengths = Mapped {
        base: Words("layout"),
        map: |word: &'static str| word.len(),
    };
    println!("{:?}", lengths.drive(Measured));
    let halves = Mapped {
        base: Numbers(10),
        map: |number: u64| usize::try_from(number / 2).unwrap_or(usize::MAX),
    };
    println!("{:?}", through(halves, Measured));
    let nested = Mapped {
        base: Mapped {
            base: Words("deep"),
            map: |word: &'static str| word.len(),
        },
        map: |length: usize| u64::try_from(length).unwrap_or(u64::MAX),
    };
    println!("{:?}", nested.drive(Doubled));
}
