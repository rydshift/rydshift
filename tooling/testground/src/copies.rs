//! Covers: fixtures::copy_shapes, fixtures::copy_nested, fixtures::copy_not_clone,
//! fixtures::generic_copy, fixtures::issue_value_semantics.
//! Copies by shape: tuples, arrays, options, results, generic structs and enums whose leaves
//! are `Copy` only through a supertrait, each copy independent of what it was copied from. A
//! copy never runs `clone`: `Tally`'s `Clone` disagrees with its copy, and runs through every
//! generic the plain `Count` does. A struct whose field is a projection is copied at what its
//! type argument's impl names it.

use std::collections::HashMap;
use std::fmt::Debug;

trait Cell: Copy + Debug {
    fn bump(self) -> Self;
}

trait Key: Eq + Debug {
    fn code(&self) -> i32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Count(i32);

impl Cell for Count {
    fn bump(self) -> Self {
        Count(self.0 + 1)
    }
}

impl Key for Count {
    fn code(&self) -> i32 {
        self.0
    }
}

#[derive(Debug)]
struct Tally<T>(T, i32);

impl<T: Clone> Clone for Tally<T> {
    fn clone(&self) -> Self {
        Tally(self.0.clone(), self.1 + 100)
    }
}

impl<T: Copy> Copy for Tally<T> {}

impl Cell for Tally<i32> {
    fn bump(self) -> Self {
        Tally(self.0 + 1, self.1)
    }
}

#[derive(Clone, Copy, Debug)]
struct Wrapper<T>((T, i32), [T; 2]);

#[derive(Clone, Copy, Debug)]
enum Slot<T> {
    Empty,
    Held(T, [T; 2]),
    Paired { pair: (T, T) },
}

/// A `Clone` written as a copy, over a parameter `Copy` through a supertrait.
#[derive(Debug)]
struct Holder<T>(T, (T, i32));

impl<T: Cell> Clone for Holder<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Cell> Copy for Holder<T> {}

struct History<T> {
    current: T,
    previous: T,
}

impl<T: Copy> History<T> {
    fn new(value: T) -> Self {
        History {
            current: value,
            previous: value,
        }
    }

    fn set(&mut self, value: T) {
        self.previous = self.current;
        self.current = value;
    }
}

fn duplicate<V: Clone>(value: &V) -> V {
    value.clone()
}

fn copied<T: Copy>(value: &T) -> (T, T) {
    (*value, duplicate(value))
}

fn cloned<T: Clone>(value: &T) -> (T, T) {
    (value.clone(), value.clone())
}

fn pair_twice<T: Cell>(pair: &(T, T)) -> ((T, T), (T, T), (T, T)) {
    let mut changed = *pair;
    changed.0 = changed.0.bump();
    (*pair, changed, duplicate(pair))
}

fn row_twice<T: Cell>(row: &[T; 3]) -> ([T; 3], [T; 3]) {
    let mut changed = *row;
    changed[1] = changed[1].bump();
    (*row, changed)
}

fn grid_twice<T: Cell>(grid: &[[T; 2]; 2]) -> [[[T; 2]; 2]; 2] {
    let mut changed = *grid;
    changed[1][0] = changed[1][0].bump();
    [*grid, changed]
}

fn maybe_twice<T: Cell>(held: &Option<(T, i32)>) -> [Option<(T, i32)>; 3] {
    let mut changed = *held;
    if let Some((cell, count)) = &mut changed {
        *cell = cell.bump();
        *count += 1;
    }
    [*held, changed, duplicate(held)]
}

fn outcome_twice<T: Cell>(outcome: &Result<T, (T, T)>) -> [Result<T, (T, T)>; 2] {
    let mut changed = *outcome;
    match &mut changed {
        Ok(value) => *value = value.bump(),
        Err(pair) => pair.0 = pair.0.bump(),
    }
    [*outcome, changed]
}

fn wrapper_twice<T: Cell>(wrapper: &Wrapper<T>) -> [Wrapper<T>; 3] {
    let mut changed = *wrapper;
    changed.0.0 = changed.0.0.bump();
    changed.1[1] = changed.1[1].bump();
    [*wrapper, changed, duplicate(wrapper)]
}

fn slot_twice<T: Cell>(slot: &Slot<T>) -> [Slot<T>; 2] {
    let mut changed = *slot;
    match &mut changed {
        Slot::Empty => {}
        Slot::Held(first, rest) => {
            *first = first.bump();
            rest[0] = rest[0].bump();
        }
        Slot::Paired { pair } => pair.1 = pair.1.bump(),
    }
    [*slot, changed]
}

fn holder_twice<T: Cell>(holder: &Holder<T>) -> [Holder<T>; 3] {
    let mut changed = *holder;
    changed.0 = changed.0.bump();
    changed.1.1 += 1;
    [*holder, changed, duplicate(holder)]
}

fn through_cell<T: Cell>(value: &T) -> (T, T, (T, T)) {
    let pair = (*value, value.bump());
    (*value, duplicate(value), duplicate(&pair))
}

fn keys_match<K: Key>(left: &(K, K), right: &(K, K)) -> bool {
    left == right && left.0.code() == right.0.code()
}

fn by_value<T: Copy>(value: T, count: usize) -> Vec<T> {
    let mut items = Vec::new();
    for _ in 0..count {
        items.push(value);
    }
    items
}

fn swap_pair<T: Copy>(pair: &mut (T, T)) {
    let (first, second) = *pair;
    *pair = (second, first);
}

fn mutated_argument(mut count: Count) -> Count {
    count.0 = 77;
    count
}

fn generic() {
    println!("{:?}", pair_twice(&(Count(1), Count(2))));
    println!("{:?}", pair_twice(&(Tally(1, 1), Tally(2, 2))));
    println!("{:?}", row_twice(&[Count(1), Count(2), Count(3)]));
    println!(
        "{:?}",
        grid_twice(&[[Tally(1, 1), Tally(2, 2)], [Tally(3, 3), Tally(4, 4)]])
    );
    println!(
        "{:?} {:?}",
        maybe_twice(&Some((Count(4), 0))),
        maybe_twice::<Count>(&None)
    );
    println!("{:?}", maybe_twice(&Some((Tally(5, 5), 0))));
    println!("{:?}", outcome_twice(&Ok(Count(7))));
    println!("{:?}", outcome_twice(&Err((Tally(8, 8), Tally(9, 9)))));
    println!(
        "{:?}",
        wrapper_twice(&Wrapper((Count(1), 2), [Count(3), Count(4)]))
    );
    println!(
        "{:?}",
        wrapper_twice(&Wrapper((Tally(2, 2), 2), [Tally(3, 3), Tally(4, 4)]))
    );
    println!(
        "{:?}",
        slot_twice(&Slot::Held(Count(1), [Count(2), Count(3)]))
    );
    println!(
        "{:?}",
        slot_twice(&Slot::Paired {
            pair: (Tally(5, 5), Tally(6, 6))
        })
    );
    println!("{:?}", slot_twice::<Count>(&Slot::Empty));
    println!(
        "{:?}",
        holder_twice(&Holder(Tally(12, 12), (Tally(13, 13), 14)))
    );
    println!("{:?}", through_cell(&Tally(1, 1)));
    let tally = Tally(1, 1);
    let direct = tally;
    println!(
        "{tally:?} {direct:?} {:?} {:?}",
        copied(&tally),
        cloned(&tally)
    );
    println!(
        "{:?} {:?}",
        copied(&(Tally(6, 6), 7)),
        copied(&Tally(Tally(15, 15), 16))
    );
    println!("{:?}", cloned(&Tally(Tally(17, 17), 18)));
    println!("{} {}", Count(1) == Count(1), Count(1) == Count(2));
    println!(
        "{} {}",
        keys_match(&(Count(1), Count(2)), &(Count(1), Count(2))),
        keys_match(&(Count(1), Count(2)), &(Count(1), Count(3)))
    );
}

fn concrete() {
    let mut points = by_value(Count(0), 3);
    points[0].0 = 7;
    let mut pair = (Count(1), Count(2));
    swap_pair(&mut pair);
    pair.0.0 = 9;
    println!("by value {points:?} {pair:?}");
    let mut history = History::new(Count(3));
    history.current.0 = 30;
    history.set(Count(4));
    history.current.0 = 40;
    println!("history {:?} {:?}", history.current, history.previous);
    let original = Slot::Paired {
        pair: (Count(0), Count(1)),
    };
    let mut moved = original;
    if let Slot::Paired { pair } = &mut moved {
        pair.0.0 = 5;
    }
    println!("enum copy {original:?} {moved:?}");
    let count = Count(1);
    println!("argument {:?} {count:?}", mutated_argument(count));
    let mut array = [Count(1), Count(2)];
    let first = array[0];
    array[0].0 = 9;
    let both = array;
    array[1].0 = 8;
    println!("array copy {first:?} {array:?} {both:?}");
    let pair = Wrapper((Count(2), 0), [Count(3), Count(3)]);
    let updated = Wrapper {
        0: (Count(8), 1),
        ..pair
    };
    let nested = Wrapper {
        1: [Count(10), Count(10)],
        ..updated
    };
    println!("update {pair:?} {updated:?} {nested:?}");
    let original_map = HashMap::from([("a".to_owned(), vec![1, 2]), ("b".to_owned(), vec![3])]);
    let mut cloned_map = original_map.clone();
    if let Some(values) = cloned_map.get_mut("a") {
        values.push(9);
    }
    cloned_map.insert("c".to_owned(), vec![4]);
    let mut original_pairs: Vec<_> = original_map.into_iter().collect();
    original_pairs.sort();
    let mut cloned_pairs: Vec<_> = cloned_map.into_iter().collect();
    cloned_pairs.sort();
    println!("map clone {original_pairs:?} {cloned_pairs:?}");
    let nested_original = vec![vec![1, 2], vec![3]];
    let mut nested_clone = nested_original.clone();
    nested_clone[0][1] = 9;
    nested_clone[1].push(4);
    println!("nested clone {nested_original:?} {nested_clone:?}");
}

/// A copy of a type whose lifetime parameter comes before its type parameter.
#[derive(Clone, Copy)]
struct Tagged<'tag, T> {
    tag: &'tag str,
    value: T,
}

fn tagged() {
    let first = Tagged {
        tag: "first",
        value: [1_u8, 2],
    };
    let mut second = first;
    second.value[0] = 9;
    println!("{} {:?} {:?}", first.tag, first.value, second.value);
}

/// What a zone measures its offset in, as a time zone names its offset type.
trait Zone {
    type Offset: Copy + Debug;

    fn offset(&self) -> Self::Offset;
}

#[derive(Clone, Copy, Debug)]
struct Universal;

#[derive(Clone, Copy, Debug)]
struct Minutes([i16; 2]);

#[derive(Clone, Copy, Debug)]
struct Fixed(i16);

impl Zone for Universal {
    type Offset = Universal;

    fn offset(&self) -> Universal {
        Universal
    }
}

impl Zone for Fixed {
    type Offset = Minutes;

    fn offset(&self) -> Minutes {
        Minutes([self.0, self.0 * 60])
    }
}

/// A moment whose field is its zone's offset: `Copy` only where that offset is, and copied
/// field by field, the offset at what the zone names.
#[derive(Debug)]
struct Moment<Z: Zone> {
    seconds: i64,
    offset: Z::Offset,
}

impl<Z: Zone> Clone for Moment<Z> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Z: Zone> Copy for Moment<Z> where Z::Offset: Copy {}

fn moment<Z: Zone>(zone: &Z, seconds: i64) -> Option<Moment<Z>> {
    Some(Moment {
        seconds,
        offset: zone.offset(),
    })
}

fn moments() {
    if let Some(universal) = moment(&Universal, 5) {
        let mut later = universal;
        later.seconds += 1;
        println!("{universal:?} {later:?}");
    }
    if let Some(fixed) = moment(&Fixed(2), 7) {
        let mut shifted = fixed;
        shifted.offset.0[0] = 9;
        println!("{fixed:?} {shifted:?}");
    }
}

pub fn main() {
    generic();
    concrete();
    tagged();
    moments();
}
