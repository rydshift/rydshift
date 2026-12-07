//! Collecting options or results into `Option<C>` or `Result<C, E>` where `C` is the crate's
//! own collection, or another option or result: the impl of `C` is handed a shunt of the
//! payloads, which stops at the first `None` or `Err`, and what it made is dropped there. Called
//! directly, through `collect`, through a bound on what is collected, and through one on what
//! gathers it, with the impl reading all of the shunt, part of it, or none; a tuple of the
//! standard library's collections gathered the same way; and a standard collection called
//! directly on a vector, owned or borrowed, which it steps through the vector's `into_iter`.

use std::iter::FromIterator;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl std::fmt::Debug for Noisy {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Noisy({})", self.0)
    }
}

/// Gathers every payload, and says when it is dropped.
struct Bag(Vec<Noisy>, &'static str);

impl Drop for Bag {
    fn drop(&mut self) {
        println!("drop bag {} holding {}", self.1, self.0.len());
    }
}

impl std::fmt::Debug for Bag {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Bag({:?})", self.0)
    }
}

impl FromIterator<Noisy> for Bag {
    fn from_iter<I: IntoIterator<Item = Noisy>>(items: I) -> Self {
        let mut held = Vec::new();
        for item in items {
            println!("bag takes {}", item.0);
            held.push(item);
        }
        Bag(held, "gathered")
    }
}

/// Reads the first two payloads, and leaves the rest of the shunt unread.
struct Pair(Option<u32>, Option<u32>);

impl std::fmt::Debug for Pair {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Pair({:?}, {:?})", self.0, self.1)
    }
}

impl FromIterator<u32> for Pair {
    fn from_iter<I: IntoIterator<Item = u32>>(items: I) -> Self {
        let mut items = items.into_iter();
        let first = items.next();
        let second = items.next();
        println!("pair saw {first:?} {second:?} hint {:?}", items.size_hint());
        Pair(first, second)
    }
}

/// Reads nothing of what it is handed.
#[derive(Debug)]
struct Blank;

impl FromIterator<u32> for Blank {
    fn from_iter<I: IntoIterator<Item = u32>>(_items: I) -> Self {
        println!("blank reads nothing");
        Blank
    }
}

fn noisy(values: &[Result<u32, &'static str>]) -> Vec<Result<Noisy, String>> {
    values
        .iter()
        .map(|value| value.map(Noisy).map_err(str::to_owned))
        .collect()
}

/// A collection into what the caller names, through a bound on it.
fn gathered<C: FromIterator<Result<Noisy, String>>>(items: Vec<Result<Noisy, String>>) -> C {
    items.into_iter().collect()
}

/// A collection into a result of what the caller names, through a bound on what gathers it.
fn bounded<C: FromIterator<u32>>(items: &[Option<u32>]) -> Option<C> {
    items.iter().copied().collect()
}

pub fn main() {
    let made: Result<Bag, String> = noisy(&[Ok(1), Ok(2), Ok(3)]).into_iter().collect();
    println!("{made:?}");
    drop(made);
    let stopped: Result<Bag, String> = noisy(&[Ok(4), Err("four"), Ok(5)]).into_iter().collect();
    println!("{stopped:?}");
    let direct = Result::<Bag, String>::from_iter(noisy(&[Ok(6), Err("six")]));
    println!("{direct:?}");
    let set = std::collections::BTreeSet::from_iter(vec![3, 1, 2]);
    println!("{set:?}");
    let held = Option::<Vec<u32>>::from_iter(vec![Some(4), Some(5)]);
    println!("{held:?}");
    let values = vec![6_u32, 7];
    let borrowed = Vec::<&u32>::from_iter(&values);
    println!("{borrowed:?}");

    let through: Result<Bag, String> = gathered(noisy(&[Ok(7), Ok(8)]));
    println!("{through:?}");
    drop(through);
    let through: Result<Bag, String> = gathered(noisy(&[Err("first"), Ok(9)]));
    println!("{through:?}");

    let pair: Option<Pair> = [Some(1), Some(2), Some(3)].into_iter().collect();
    println!("{pair:?}");
    let pair: Option<Pair> = [Some(1), None, Some(3)].into_iter().collect();
    println!("{pair:?}");
    let blank: Result<Blank, u8> = [Err(1), Ok(2)].into_iter().collect();
    println!("{blank:?}");
    println!("{:?}", bounded::<Pair>(&[Some(10), Some(11)]));
    println!("{:?}", bounded::<Pair>(&[None, Some(11)]));
    println!("{:?}", bounded::<Vec<u32>>(&[Some(12), Some(13)]));

    let nested: Option<Result<Vec<u32>, String>> = [Some(Ok(1)), Some(Ok(2))].into_iter().collect();
    println!("{nested:?}");
    let nested: Option<Result<Vec<u32>, String>> =
        [Some(Ok(1)), Some(Err("inner".to_owned())), None]
            .into_iter()
            .collect();
    println!("{nested:?}");
    let nested: Option<Result<Vec<u32>, String>> =
        [Some(Ok(1)), None, Some(Err("inner".to_owned()))]
            .into_iter()
            .collect();
    println!("{nested:?}");
    let split: Option<(Vec<u32>, String)> = [Some((1, 'a')), Some((2, 'b'))].into_iter().collect();
    println!("{split:?}");
    let split: Result<(Vec<Noisy>, String), u8> =
        [Ok((Noisy(30), 'c')), Err(7), Ok((Noisy(31), 'd'))]
            .into_iter()
            .collect();
    println!("{split:?}");
    let deep: Result<Option<Bag>, String> = [
        Ok(Some(Noisy(20))),
        Ok(Some(Noisy(21))),
        Ok(None),
        Ok(Some(Noisy(22))),
    ]
    .into_iter()
    .collect();
    println!("{deep:?}");
}
