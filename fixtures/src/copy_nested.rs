//! Copies by shape of generic structs and enums whose fields are tuples and arrays of a
//! parameter that is `Copy` only through a supertrait.

use std::fmt::Debug;

trait Cell: Copy + Debug {
    fn bump(self) -> Self;
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Count(i32);

impl Cell for Count {
    fn bump(self) -> Self {
        Count(self.0 + 1)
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

fn wrapper_twice<T: Cell>(wrapper: &Wrapper<T>) -> [Wrapper<T>; 2] {
    let mut changed = *wrapper;
    changed.0.0 = changed.0.0.bump();
    changed.1[1] = changed.1[1].bump();
    [*wrapper, changed]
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

fn grid_twice<T: Cell>(grid: &[[T; 2]; 2]) -> [[[T; 2]; 2]; 2] {
    let mut changed = *grid;
    changed[1][0] = changed[1][0].bump();
    [*grid, changed]
}

fn outcome_twice<T: Cell>(outcome: &Result<T, (T, T)>) -> [Result<T, (T, T)>; 2] {
    let mut changed = *outcome;
    match &mut changed {
        Ok(value) => *value = value.bump(),
        Err(pair) => pair.0 = pair.0.bump(),
    }
    [*outcome, changed]
}

fn duplicate<V: Clone>(value: &V) -> V {
    value.clone()
}

fn cloned_pair<T: Cell>(pair: &(T, T)) -> ((T, T), (T, T)) {
    let mut changed = duplicate(pair);
    changed.1 = changed.1.bump();
    (duplicate(pair), changed)
}

pub fn main() {
    println!(
        "{:?}",
        wrapper_twice(&Wrapper((Count(1), 2), [Count(3), Count(4)]))
    );
    println!(
        "{:?}",
        slot_twice(&Slot::Held(Count(1), [Count(2), Count(3)]))
    );
    println!(
        "{:?}",
        slot_twice(&Slot::Paired {
            pair: (Count(5), Count(6))
        })
    );
    println!("{:?}", slot_twice::<Count>(&Slot::Empty));
    println!(
        "{:?}",
        grid_twice(&[[Count(1), Count(2)], [Count(3), Count(4)]])
    );
    println!("{:?}", outcome_twice(&Ok(Count(7))));
    println!("{:?}", outcome_twice(&Err((Count(8), Count(9)))));
    println!("{:?}", cloned_pair(&(Count(11), Count(12))));
}
