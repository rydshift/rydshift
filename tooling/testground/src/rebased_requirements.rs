//! Covers: fixtures::concrete_impl_requirements.
//! A trait's method implemented for `i8` that holds values of a family its own type parameter
//! names, over a closure the method makes, whose kind rustc writes as `i8`; called on the type,
//! through a bound at a concrete family, and from generic code handed the family. What a call
//! through the trait hands the method is written in the trait's generics, the impl's `i8` as the
//! trait's `Self`, and only that argument, never an equal type elsewhere in it.

/// What a key is held as, a family over the closure that makes it.
pub trait Keyed {
    type Out<F: Fn(u32) -> u32>;

    fn make<F: Fn(u32) -> u32>(make: F) -> Self::Out<F>;

    fn read<F: Fn(u32) -> u32>(out: &Self::Out<F>, value: u32) -> u32;
}

/// Holds the closure itself.
pub struct Direct;

impl Keyed for Direct {
    type Out<F: Fn(u32) -> u32> = F;

    fn make<F: Fn(u32) -> u32>(make: F) -> F {
        make
    }

    fn read<F: Fn(u32) -> u32>(out: &F, value: u32) -> u32 {
        out(value)
    }
}

/// Holds the closure beside a count it adds.
pub struct Counted;

impl Keyed for Counted {
    type Out<F: Fn(u32) -> u32> = (F, u32);

    fn make<F: Fn(u32) -> u32>(make: F) -> (F, u32) {
        (make, 100)
    }

    fn read<F: Fn(u32) -> u32>(out: &(F, u32), value: u32) -> u32 {
        out.0(value) + out.1
    }
}

pub trait Ranking {
    fn ranked<K: Keyed>(&self) -> Vec<u32>;
}

/// The impl is for `i8` itself, the type rustc writes a `Fn` closure's kind as.
impl Ranking for i8 {
    fn ranked<K: Keyed>(&self) -> Vec<u32> {
        let offset = u32::from(self.unsigned_abs());
        let mut held: Vec<(K::Out<_>, u32)> = [9_u32, 2, 7, 4, 1]
            .into_iter()
            .map(|value| {
                (
                    K::make(move |input: u32| input * 10 + value + offset),
                    value,
                )
            })
            .collect();
        held.sort_by(|left, right| K::read(&right.0, 1).cmp(&K::read(&left.0, 1)));
        held.iter()
            .map(|(out, value)| {
                println!("{value} reads {}", K::read(out, 2));
                *value
            })
            .collect()
    }
}

fn through_bound<R: Ranking>(ranking: &R) -> Vec<u32> {
    ranking.ranked::<Counted>()
}

fn handed_on<R: Ranking, K: Keyed>(ranking: &R) -> Vec<u32> {
    ranking.ranked::<K>()
}

pub fn main() {
    println!("concrete {:?}", 3_i8.ranked::<Direct>());
    println!("bound {:?}", through_bound(&-5_i8));
    println!("handed {:?}", handed_on::<i8, Direct>(&1_i8));
}
