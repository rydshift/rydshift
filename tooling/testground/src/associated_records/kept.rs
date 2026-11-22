//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's whose methods take and give types of the crate's that keep
//! their destructors and name the trait's associated type: given back and dropped in generic code,
//! handed to the impl and dropped there, changed by their destructors, held inside a type of the
//! crate's without one, and an enum that keeps one.

use std::fmt::Debug;

/// A struct whose destructor reads its part, and writes its count.
struct Noisy<P: Debug> {
    part: P,
    count: u8,
}

impl<P: Debug> Drop for Noisy<P> {
    fn drop(&mut self) {
        self.count = self.count.wrapping_add(100);
        println!("drop noisy {:?} {}", self.part, self.count);
    }
}

/// A struct without a destructor that holds one that keeps its own.
struct Holder<P: Debug> {
    inner: Noisy<P>,
    label: &'static str,
}

/// An enum whose destructor reads what it holds.
enum Signal<P: Debug> {
    Loud(P),
    Quiet,
}

impl<P: Debug> Drop for Signal<P> {
    fn drop(&mut self) {
        match self {
            Signal::Loud(part) => println!("drop loud {part:?}"),
            Signal::Quiet => println!("drop quiet"),
        }
    }
}

trait Sounding: Debug {
    type Part: Debug + Clone;

    fn noisy(&self, count: u8) -> Noisy<Self::Part>;

    fn quieted(&self, noisy: Noisy<Self::Part>) -> u8;

    fn held(&self, label: &'static str) -> Holder<Self::Part>;

    fn signal(&self, loud: bool) -> Signal<Self::Part>;

    fn heard(&self, signal: Signal<Self::Part>) -> bool;
}

trait Sounder {
    type Sound<V>: Sounding
    where
        V: Debug + Clone;

    fn sound<V: Debug + Clone>(&self, value: V) -> Self::Sound<V>;
}

#[derive(Debug)]
struct Bell<V>(V, u8);

impl<V: Debug + Clone> Sounding for Bell<V> {
    type Part = Vec<V>;

    fn noisy(&self, count: u8) -> Noisy<Vec<V>> {
        Noisy {
            part: vec![self.0.clone(); usize::from(self.1)],
            count,
        }
    }

    fn quieted(&self, noisy: Noisy<Vec<V>>) -> u8 {
        println!("quieting {:?}", noisy.part);
        noisy.count
    }

    fn held(&self, label: &'static str) -> Holder<Vec<V>> {
        Holder {
            inner: self.noisy(self.1),
            label,
        }
    }

    fn signal(&self, loud: bool) -> Signal<Vec<V>> {
        if loud {
            Signal::Loud(vec![self.0.clone()])
        } else {
            Signal::Quiet
        }
    }

    fn heard(&self, signal: Signal<Vec<V>>) -> bool {
        matches!(signal, Signal::Loud(_))
    }
}

struct Ringer(u8);

impl Sounder for Ringer {
    type Sound<V>
        = Bell<V>
    where
        V: Debug + Clone;

    fn sound<V: Debug + Clone>(&self, value: V) -> Bell<V> {
        Bell(value, self.0)
    }
}

fn sounds<S: Sounder>(sounder: &S) -> String {
    let bell = sounder.sound('x');
    let noisy = bell.noisy(3);
    println!("noisy {:?} {}", noisy.part, noisy.count);
    drop(noisy);
    let count = bell.quieted(bell.noisy(4));
    let held = bell.held("held");
    println!("{} {:?}", held.label, held.inner.part);
    drop(held);
    let loud = bell.signal(true);
    let heard = bell.heard(loud);
    let quiet = bell.signal(false);
    let unheard = bell.heard(quiet);
    let kept = bell.signal(true);
    format!(
        "{count} {heard} {unheard} {}",
        matches!(kept, Signal::Loud(_))
    )
}

pub(super) fn kept_destructors() {
    println!("{}", sounds(&Ringer(2)));
    println!("{}", sounds(&Ringer(1)));
}
