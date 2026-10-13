//! A copy never runs `clone`: a type whose `Clone` does not agree with its copy, copied and
//! cloned directly, through a `Copy` bound, through a supertrait and inside other values.

use std::fmt::Debug;

trait Cell: Copy + Debug {
    fn bump(self) -> Self;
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
struct Wrapper<T>(T, [T; 2]);

#[derive(Debug)]
struct Holder<T>(T, (T, i32));

impl<T: Cell> Clone for Holder<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Cell> Copy for Holder<T> {}

fn duplicate<V: Clone>(value: &V) -> V {
    value.clone()
}

fn copied<T: Copy>(value: &T) -> (T, T) {
    (*value, *value)
}

fn cloned<T: Clone>(value: &T) -> (T, T) {
    (value.clone(), value.clone())
}

fn through_copy<T: Copy>(value: &T) -> (T, T) {
    (*value, duplicate(value))
}

fn through_cell<T: Cell>(value: &T) -> (T, T, (T, T)) {
    let pair = (*value, value.bump());
    (*value, duplicate(value), duplicate(&pair))
}

fn through_wrapper<T: Cell>(wrapper: &Wrapper<T>) -> (Wrapper<T>, Wrapper<T>) {
    (*wrapper, duplicate(wrapper))
}

fn through_option<T: Copy>(value: &Option<T>) -> (Option<T>, Option<T>) {
    (*value, duplicate(value))
}

fn pair_copied<T: Cell>(pair: &(T, T)) -> (T, T) {
    *pair
}

fn holder_twice<T: Cell>(holder: &Holder<T>) -> [Holder<T>; 2] {
    let mut changed = *holder;
    changed.0 = changed.0.bump();
    changed.1.1 += 1;
    [*holder, changed]
}

pub fn main() {
    let tally = Tally(1, 1);
    let direct = tally;
    println!("{:?} {:?} {:?}", tally, direct, duplicate(&tally));
    println!("{:?} {:?}", copied(&tally), cloned(&tally));
    println!("{:?}", through_copy(&tally));
    println!("{:?}", through_cell(&tally));
    println!(
        "{:?}",
        through_wrapper(&Wrapper(Tally(2, 2), [Tally(3, 3), Tally(4, 4)]))
    );
    println!("{:?}", through_option(&Some(Tally(5, 5))));
    println!("{:?}", through_copy(&(Tally(6, 6), 7)));
    println!("{:?}", through_copy(&[Tally(8, 8), Tally(9, 9)]));
    println!("{:?}", pair_copied(&(Tally(10, 10), Tally(11, 11))));
    println!(
        "{:?}",
        holder_twice(&Holder(Tally(12, 12), (Tally(13, 13), 14)))
    );
    println!("{:?}", copied(&Tally(Tally(15, 15), 16)));
    println!("{:?}", cloned(&Tally(Tally(17, 17), 18)));
}
