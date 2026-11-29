//! A clone of an iterator goes on from where the iterator is, apart from it: what it owns is
//! cloned, what it borrows shared, and a closure it holds cloned with what the closure holds.
//! `cycle` runs a clone of the iterator again each time it ends, its closures included.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
}

/// Says when it is cloned and when it is dropped.
#[derive(Debug)]
struct Loud(u32);

impl Clone for Loud {
    fn clone(&self) -> Loud {
        println!("clone {}", self.0);
        Loud(self.0 + 100)
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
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

fn halves<I: Iterator<Item = i32> + Clone>(iterator: I) -> (Vec<i32>, Vec<i32>) {
    let copy = iterator.clone();
    (iterator.collect(), copy.collect())
}

fn cycles() {
    let values = [1, 2, 3];
    let doubled: Vec<i32> = values
        .iter()
        .map(|value| {
            println!("map {value}");
            value * 2
        })
        .cycle()
        .take(5)
        .collect();
    println!("{doubled:?}");
    let mut count = 0;
    let counted: Vec<i32> = (0..2)
        .map(move |value| {
            count += 1;
            value * 10 + count
        })
        .cycle()
        .take(5)
        .collect();
    println!("{counted:?}");
    let own: Vec<u32> = Countdown {
        left: 2,
        name: "own",
    }
    .cycle()
    .take(5)
    .collect();
    println!("{own:?}");
    let loud: Vec<u32> = vec![Loud(1), Loud(2)]
        .into_iter()
        .cycle()
        .take(3)
        .map(|loud| loud.0)
        .collect();
    println!("{loud:?}");
    let mut empty = std::iter::empty::<i32>().cycle();
    println!("{:?}", empty.next());
}

fn clones() {
    let values = [1, 2, 3, 4, 5, 6];
    let mut iterator = values
        .iter()
        .map(|value| value * 3)
        .filter(|value| value % 2 == 0);
    iterator.next();
    let copy = iterator.clone();
    println!(
        "{:?} {:?}",
        iterator.collect::<Vec<_>>(),
        copy.collect::<Vec<_>>()
    );
    let mut enumerated = values.iter().enumerate().skip(1).step_by(2);
    enumerated.next();
    println!(
        "{:?}",
        halves(enumerated.map(|(index, value)| index as i32 * 100 + value))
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
    let copy = peekable.clone();
    println!(
        "{:?} {:?}",
        peekable.collect::<Vec<_>>(),
        copy.collect::<Vec<_>>()
    );
    let nested = vec![vec![1, 2, 3], vec![4], vec![5, 6]];
    let mut flat = nested.clone().into_iter().flatten();
    flat.next();
    println!("{:?}", halves(flat));
    let mut flat_mapped = (1..4).flat_map(|count| std::iter::repeat_n(count, count as usize));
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
    println!("{:?}", halves(successors));
    let mut repeated = std::iter::repeat_n(7, 3);
    repeated.next();
    println!("{:?}", halves(repeated));
    println!("{:?}", halves(std::iter::once(4).chain(Some(5))));
}

fn sources() {
    let text = "héllo wörld";
    let mut characters = text.chars();
    characters.next();
    let copy = characters.clone();
    println!(
        "{} {}",
        characters.collect::<String>(),
        copy.collect::<String>()
    );
    let mut indices = text.char_indices();
    indices.next_back();
    println!("{:?}", indices.clone().last());
    let mut words = text.split(' ');
    words.next();
    println!(
        "{:?} {:?}",
        words.clone().collect::<Vec<_>>(),
        words.collect::<Vec<_>>()
    );
    let lower = 'İ'.to_lowercase();
    println!("{} {}", lower.clone().count(), lower.count());
    let map: BTreeMap<u32, &str> = [(1, "a"), (2, "b"), (3, "c")].into_iter().collect();
    let mut range = map.range(1..);
    range.next();
    println!(
        "{:?} {:?}",
        range.clone().collect::<Vec<_>>(),
        range.collect::<Vec<_>>()
    );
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
    let iterator = points.into_iter();
    let mut first: Vec<Point> = iterator.clone().collect();
    let second: Vec<Point> = iterator.collect();
    first[0].x = 9;
    println!("{first:?} {second:?}");
    let owned = vec![Loud(7)].into_iter();
    let copy = owned.clone();
    println!("cloned owned");
    drop(owned);
    println!("dropped original");
    drop(copy);
}

fn copies_and_fuses() {
    let points = vec![Point { x: 1 }, Point { x: 2 }];
    let mut copied: Vec<Point> = points.iter().copied().take(points.len()).collect();
    copied[0].x = 9;
    println!("{points:?} {copied:?}");
    let mut fused = Countdown {
        left: 1,
        name: "fused",
    }
    .fuse();
    println!("{:?}", fused.next());
    println!("{:?}", fused.next());
    println!("after the end");
    println!("{:?}", fused.next());
    drop(fused);
    let mut chained = Countdown {
        left: 1,
        name: "first",
    }
    .chain(Countdown {
        left: 1,
        name: "second",
    });
    println!("{:?}", chained.next());
    println!("{:?}", chained.next());
    println!("past the first");
    println!("{:?}", chained.next());
    drop(chained);
    let mut skipped = [1, 2, 3, 4].iter().skip(1);
    skipped.next();
    println!("{:?} {:?}", skipped.next_back(), skipped.next_back());
    let mut peeked = [1].iter().peekable();
    peeked.next();
    peeked.peek();
    println!("{:?} {:?}", peeked.next_back(), peeked.size_hint());
    let mut pending = std::iter::successors(Some(Loud(1)), |loud| Some(Loud(loud.0 + 1)));
    println!("{:?}", pending.next().map(|loud| loud.0));
    drop(pending);
}

#[expect(
    clippy::chunks_exact_to_as_chunks,
    reason = "the fixture specifically translates ChunksExact::clone"
)]
fn remaining_sources() {
    let mut owned_result = Ok::<u8, ()>(3).into_iter();
    owned_result.next();
    println!(
        "result owned {:?}",
        owned_result.clone().collect::<Vec<_>>()
    );
    let result = Ok::<u8, ()>(4);
    println!("result borrowed {:?}", result.iter().clone().next());

    let values = [1, 2, 3, 4, 5];
    let mut chunks = values.chunks_exact(2);
    chunks.next();
    println!("chunks {:?}", chunks.clone().collect::<Vec<_>>());
    let mut pieces = "a1b2".match_indices(char::is_numeric);
    pieces.next();
    println!("matches {:?}", pieces.clone().collect::<Vec<_>>());

    let left_hash: HashSet<u8> = [1, 2, 3].into_iter().collect();
    let right_hash: HashSet<u8> = [2, 3, 4].into_iter().collect();
    let shown = |name: &str, values: Vec<u8>| {
        let mut values = values;
        values.sort_unstable();
        println!("hash {name} {values:?}");
    };
    shown(
        "difference",
        left_hash.difference(&right_hash).clone().copied().collect(),
    );
    shown(
        "intersection",
        left_hash
            .intersection(&right_hash)
            .clone()
            .copied()
            .collect(),
    );
    shown(
        "union",
        left_hash.union(&right_hash).clone().copied().collect(),
    );
    shown(
        "symmetric",
        left_hash
            .symmetric_difference(&right_hash)
            .clone()
            .copied()
            .collect(),
    );

    let left_tree: BTreeSet<u8> = [1, 2, 3].into_iter().collect();
    let right_tree: BTreeSet<u8> = [2, 3, 4].into_iter().collect();
    println!(
        "tree {:?} {:?} {:?} {:?}",
        left_tree
            .difference(&right_tree)
            .clone()
            .collect::<Vec<_>>(),
        left_tree
            .intersection(&right_tree)
            .clone()
            .collect::<Vec<_>>(),
        left_tree.union(&right_tree).clone().collect::<Vec<_>>(),
        left_tree
            .symmetric_difference(&right_tree)
            .clone()
            .collect::<Vec<_>>()
    );
}

pub fn main() {
    cycles();
    clones();
    sources();
    copies_and_fuses();
    remaining_sources();
}
