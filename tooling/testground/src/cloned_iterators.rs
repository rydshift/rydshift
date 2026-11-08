//! Covers: fixtures::iterator_clones, fixtures::cycle_repeats.
//! A clone of an iterator goes on from where the iterator is, apart from it: what it owns is
//! cloned, what it borrows shared, a closure it holds cloned with what the closure holds; `cycle`
//! runs a clone again each time it ends; `fuse` and `chain` stop asking a finished iterator.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use crate::kit::Cloned;

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
}

/// An iterator of the program's own, which says when it is dropped.
#[derive(Clone)]
struct Countdown {
    left: u32,
    name: &'static str,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.left = self.left.checked_sub(1)?;
        Some(self.left)
    }
}

impl Drop for Countdown {
    fn drop(&mut self) {
        println!("drop countdown {} at {}", self.name, self.left);
    }
}

/// What an iterator gives, and what a clone made before it gives.
fn halves<I: Iterator + Clone>(iterator: I) -> (Vec<I::Item>, Vec<I::Item>) {
    let copy = iterator.clone();
    (iterator.collect(), copy.collect())
}

fn cycles() {
    let doubled: Vec<i32> = [1, 2, 3]
        .iter()
        .map(|value| {
            println!("map {value}");
            value * 2
        })
        .cycle()
        .take(5)
        .collect();
    let mut count = 0;
    let counted: Vec<i32> = (0..2)
        .map(move |value| {
            count += 1;
            value * 10 + count
        })
        .cycle()
        .take(5)
        .collect();
    let own: Vec<u32> = Countdown {
        left: 2,
        name: "own",
    }
    .cycle()
    .take(5)
    .collect();
    let owned: Vec<u32> = vec![Cloned(1), Cloned(2)]
        .into_iter()
        .cycle()
        .take(3)
        .map(|item| item.0)
        .collect();
    println!(
        "{doubled:?} {counted:?} {own:?} {owned:?} {:?}",
        std::iter::empty::<i32>().cycle().next()
    );
    let names = [String::from("ann"), String::from("bo")];
    let turns: Vec<&str> = names.iter().cycle().take(5).map(String::as_str).collect();
    let repeated: Vec<String> = vec![String::from("x"), String::from("y")]
        .into_iter()
        .cycle()
        .take(5)
        .collect();
    let mut moved: Vec<Point> = vec![Point { x: 1 }, Point { x: 2 }]
        .into_iter()
        .cycle()
        .take(3)
        .collect();
    moved[0].x = 9;
    let letters: String = "ab".chars().cycle().take(5).collect();
    let paired: Vec<(i32, char)> = (1..3).zip("xyz".chars()).cycle().take(5).collect();
    let chained: Vec<i32> = (0..2)
        .chain(5..6)
        .cycle()
        .skip(1)
        .step_by(2)
        .take(4)
        .collect();
    let mut empty = Vec::<i32>::new().into_iter().cycle();
    println!("{turns:?} {repeated:?} {moved:?} {letters} {paired:?} {chained:?}");
    println!(
        "{:?} {:?} {:?}",
        empty.next(),
        empty.size_hint(),
        (0..3).cycle().size_hint()
    );
}

fn adapters() {
    let values = [1, 2, 3, 4, 5, 6];
    let mut filtered = values
        .iter()
        .map(|value| value * 3)
        .filter(|value| value % 2 == 0);
    filtered.next();
    println!("{:?}", halves(filtered));
    let mut enumerated = values.iter().enumerate().skip(1).step_by(2);
    enumerated.next();
    println!(
        "{:?}",
        halves(enumerated.map(|(index, value)| index * 100 + value))
    );
    let mut zipped = values.iter().zip(values.iter().rev()).take(4);
    zipped.next();
    println!("{:?}", halves(zipped.map(|(left, right)| left * right)));
    let mut chained = (0..2).chain(7..9);
    chained.next();
    chained.next();
    chained.next();
    println!("{:?}", halves(chained));
    let mut peekable = values.iter().copied().peekable();
    peekable.peek();
    println!("{:?}", halves(peekable));
    let mut flat = vec![vec![1, 2, 3], vec![4], vec![5, 6]]
        .into_iter()
        .flatten();
    flat.next();
    println!("{:?}", halves(flat));
    let mut flat_mapped = (1..4).flat_map(|count| std::iter::repeat_n(count, count));
    flat_mapped.next();
    flat_mapped.next();
    println!("{:?}", halves(flat_mapped));
    let mut scanned = values.iter().scan(0, |total, value| {
        *total += value;
        Some(*total)
    });
    scanned.next();
    scanned.next();
    println!("{:?}", halves(scanned));
    let mut taken = values
        .iter()
        .copied()
        .take_while(|value| *value < 5)
        .skip_while(|value| *value < 2);
    taken.next();
    println!("{:?}", halves(taken));
    let mut inspected = values
        .iter()
        .copied()
        .inspect(|value| println!("saw {value}"))
        .rev();
    inspected.next();
    println!("{:?}", halves(inspected));
    let mut successors = std::iter::successors(Some(1), |value| (*value < 50).then_some(value * 3));
    successors.next();
    let mut repeated = std::iter::repeat_n(7, 3);
    repeated.next();
    println!("{:?} {:?}", halves(successors), halves(repeated));
    println!("{:?}", halves(std::iter::once(4).chain(Some(5))));
}

#[expect(
    clippy::chunks_exact_to_as_chunks,
    reason = "`ChunksExact`'s own clone is the case"
)]
fn sources() {
    let text = "héllo wörld";
    let mut characters = text.chars();
    characters.next();
    println!("{:?}", halves(characters));
    let mut indices = text.char_indices();
    indices.next_back();
    println!("{:?}", indices.clone().last());
    let mut words = text.split(' ');
    words.next();
    println!("{:?} {:?}", halves(words), halves('İ'.to_lowercase()));
    let map: BTreeMap<u32, &str> = [(1, "a"), (2, "b"), (3, "c")].into_iter().collect();
    let mut range = map.range(1..);
    range.next();
    println!("{:?}", halves(range));
    let hashed: HashMap<u32, u32> = [(1, 10)].into_iter().collect();
    println!(
        "{:?}",
        hashed
            .iter()
            .clone()
            .map(|(key, value)| key + value)
            .sum::<u32>()
    );
    let points = VecDeque::from([Point { x: 1 }, Point { x: 2 }]);
    let (mut first, second) = halves(points.into_iter());
    first[0].x = 9;
    println!("{first:?} {second:?}");
    let owned = vec![Cloned(7)].into_iter();
    let copy = owned.clone();
    println!("cloned owned");
    drop(owned);
    println!("dropped original");
    drop(copy);
    let mut owned_result = Ok::<u8, ()>(3).into_iter();
    owned_result.next();
    let result = Ok::<u8, ()>(4);
    println!(
        "results {:?} {:?}",
        owned_result.clone().collect::<Vec<_>>(),
        result.iter().clone().next()
    );
    let values = [1, 2, 3, 4, 5];
    let mut chunks = values.chunks_exact(2);
    chunks.next();
    let mut pieces = "a1b2".match_indices(char::is_numeric);
    pieces.next();
    println!(
        "{:?} {:?}",
        chunks.clone().collect::<Vec<_>>(),
        pieces.clone().collect::<Vec<_>>()
    );
    let left: HashSet<u8> = [1, 2, 3].into_iter().collect();
    let right: HashSet<u8> = [2, 3, 4].into_iter().collect();
    let sorted = |values: Vec<u8>| {
        let mut values = values;
        values.sort_unstable();
        values
    };
    println!(
        "hash {:?} {:?} {:?} {:?}",
        sorted(left.difference(&right).clone().copied().collect()),
        sorted(left.intersection(&right).clone().copied().collect()),
        sorted(left.union(&right).clone().copied().collect()),
        sorted(left.symmetric_difference(&right).clone().copied().collect())
    );
    let left: BTreeSet<u8> = [1, 2, 3].into_iter().collect();
    let right: BTreeSet<u8> = [2, 3, 4].into_iter().collect();
    println!(
        "tree {:?} {:?} {:?} {:?}",
        left.difference(&right).clone().collect::<Vec<_>>(),
        left.intersection(&right).clone().collect::<Vec<_>>(),
        left.union(&right).clone().collect::<Vec<_>>(),
        left.symmetric_difference(&right)
            .clone()
            .collect::<Vec<_>>()
    );
}

fn ends() {
    let points = vec![Point { x: 1 }, Point { x: 2 }];
    let mut copied: Vec<Point> = points.iter().copied().take(points.len()).collect();
    copied[0].x = 9;
    println!("{points:?} {copied:?}");
    let mut fused = Countdown {
        left: 1,
        name: "fused",
    }
    .fuse();
    println!("{:?} {:?}", fused.next(), fused.next());
    println!("after the end {:?}", fused.next());
    drop(fused);
    let mut chained = Countdown {
        left: 1,
        name: "first",
    }
    .chain(Countdown {
        left: 1,
        name: "second",
    });
    println!("{:?} {:?}", chained.next(), chained.next());
    println!("past the first {:?}", chained.next());
    drop(chained);
    let mut skipped = [1, 2, 3, 4].iter().skip(1);
    skipped.next();
    println!("{:?} {:?}", skipped.next_back(), skipped.next_back());
    let mut peeked = [1].iter().peekable();
    peeked.next();
    peeked.peek();
    println!("{:?} {:?}", peeked.next_back(), peeked.size_hint());
    let mut pending = std::iter::successors(Some(Cloned(1)), |item| Some(Cloned(item.0 + 1)));
    println!("{:?}", pending.next().map(|item| item.0));
    drop(pending);
}

pub fn main() {
    cycles();
    adapters();
    sources();
    ends();
}
