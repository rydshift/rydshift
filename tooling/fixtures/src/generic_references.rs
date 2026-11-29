//! A mutable reference to a type parameter works whether the caller keeps the value as a number
//! or as a struct.

trait Bump {
    fn bump(&mut self);
    fn level(&self) -> i32;

    fn bump_twice(&mut self) {
        self.bump();
        self.bump();
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Counter {
    count: i32,
    label: String,
}

impl Bump for Counter {
    fn bump(&mut self) {
        self.count += 1;
    }

    fn level(&self) -> i32 {
        self.count
    }
}

impl Bump for i32 {
    fn bump(&mut self) {
        *self += 10;
    }

    fn level(&self) -> i32 {
        *self
    }
}

fn replace_with<T>(slot: &mut T, value: T) {
    *slot = value;
}

fn bump_through<T: Bump>(value: &mut T) -> i32 {
    value.bump();
    value.bump_twice();
    value.level()
}

fn make_and_bump<T: Bump + Default>() -> T {
    let mut made = T::default();
    made.bump();
    bump_through(&mut made);
    made
}

fn first_of<T>(pair: &mut (T, T)) -> &mut T {
    &mut pair.0
}

fn pick<'a, T>(left: &'a mut T, right: &'a mut T, first: bool) -> &'a mut T {
    if first { left } else { right }
}

fn swap_them<T>(left: &mut T, right: &mut T) {
    std::mem::swap(left, right);
}

fn replace_it<T>(slot: &mut T, value: T) -> T {
    std::mem::replace(slot, value)
}

fn take_it<T: Default>(slot: &mut T) -> T {
    std::mem::take(slot)
}

fn fill<T: Clone>(items: &mut [T], value: &T) {
    for item in items.iter_mut() {
        *item = value.clone();
    }
}

fn set_first<T>(items: &mut [T], value: T) -> bool {
    match items.first_mut() {
        Some(first) => {
            *first = value;
            true
        }
        None => false,
    }
}

fn twice<T>(value: &mut T, mut change: impl FnMut(&mut T)) {
    change(value);
    change(value);
}

trait Select {
    type Item;

    fn select<'a>(&self, value: &'a mut Self::Item) -> &'a mut Self::Item;
}

struct Selected;

impl Select for Selected {
    type Item = Vec<i32>;

    fn select<'a>(&self, value: &'a mut Vec<i32>) -> &'a mut Vec<i32> {
        value
    }
}

fn replace_selected<S: Select<Item = Vec<i32>>>(select: &S, value: &mut Vec<i32>) {
    *select.select(value) = vec![7, 8];
}

trait ChangeSlice<T: ?Sized> {
    fn change(&self, value: &mut T);
}

struct FirstSlice;

impl ChangeSlice<[i32]> for FirstSlice {
    fn change(&self, value: &mut [i32]) {
        value[0] = 9;
    }
}

fn change_slice<C: ChangeSlice<[i32]>>(change: &C, value: &mut [i32]) {
    change.change(value);
}

trait SliceValue {
    type Item: ?Sized;

    fn value(&mut self) -> &mut Self::Item;
}

struct SliceArray([i32; 3]);

impl SliceValue for SliceArray {
    type Item = [i32];

    fn value(&mut self) -> &mut [i32] {
        &mut self.0
    }
}

fn change_slice_value<V: SliceValue<Item = [i32]>>(value: &mut V) {
    value.value()[1] = 8;
}

fn counter(count: i32, label: &str) -> Counter {
    Counter {
        count,
        label: label.to_owned(),
    }
}

pub fn main() {
    let mut number = 1;
    replace_with(&mut number, 2);
    println!("number {number}");
    let mut held = counter(1, "held");
    replace_with(&mut held, counter(2, "replaced"));
    println!("held {held:?}");
    let mut text = String::from("before");
    replace_with(&mut text, String::from("after"));
    println!("text {text}");
    let mut list = vec![1, 2, 3];
    replace_with(&mut list, vec![9]);
    println!("list {list:?}");

    let mut level = 5;
    println!("bumped number to {}", bump_through(&mut level));
    println!("level {level}");
    let mut bumped = counter(0, "bumped");
    println!("bumped counter to {}", bump_through(&mut bumped));
    println!("bumped {bumped:?}");
    let made: Counter = make_and_bump();
    println!("made {made:?}");
    let made: i32 = make_and_bump();
    println!("made {made}");

    let mut numbers = (1, 2);
    *first_of(&mut numbers) = 7;
    *first_of(&mut numbers) += 1;
    println!("numbers {numbers:?}");
    let mut counters = (counter(1, "first"), counter(2, "second"));
    first_of(&mut counters).count = 70;
    *first_of(&mut counters) = counter(71, "swapped in");
    first_of(&mut counters).bump();
    println!("counters {counters:?}");

    let (mut left, mut right) = (1, 2);
    *pick(&mut left, &mut right, false) = 20;
    println!("picked {left} {right}");
    let (mut left, mut right) = (counter(1, "left"), counter(2, "right"));
    pick(&mut left, &mut right, true).label.push_str(" picked");
    println!("picked {left:?} {right:?}");

    let (mut one, mut two) = (1, 2);
    swap_them(&mut one, &mut two);
    println!("swapped {one} {two}");
    let (mut one, mut two) = (counter(1, "one"), counter(2, "two"));
    swap_them(&mut one, &mut two);
    println!("swapped {one:?} {two:?}");

    let mut slot = 3;
    println!("replaced {} with {slot}", replace_it(&mut slot, 4));
    let mut slot = counter(3, "old");
    let old = replace_it(&mut slot, counter(4, "new"));
    println!("replaced {old:?} with {slot:?}");
    let mut slot = 8;
    println!("took {} and left {slot}", take_it(&mut slot));
    let mut slot = counter(8, "taken");
    let taken = take_it(&mut slot);
    println!("took {taken:?} and left {slot:?}");

    let mut numbers = [1, 2, 3];
    fill(&mut numbers, &0);
    println!("filled {numbers:?}");
    let mut counters = vec![counter(1, "a"), counter(2, "b")];
    fill(&mut counters, &counter(9, "same"));
    counters[0].bump();
    println!("filled {counters:?}");
    println!("set first: {}", set_first(&mut numbers, 5));
    println!(
        "set first: {}",
        set_first(&mut counters, counter(5, "first"))
    );
    let mut none: Vec<i32> = Vec::new();
    println!("set first: {}", set_first(&mut none, 5));
    println!("after set_first {numbers:?} {counters:?}");

    let mut number = 1;
    twice(&mut number, |value| *value *= 3);
    println!("twice {number}");
    let mut held = counter(1, "twice");
    twice(&mut held, |value| value.count *= 3);
    twice(&mut held, Counter::bump);
    println!("twice {held:?}");

    let mut selected = vec![1, 2, 3];
    replace_selected(&Selected, &mut selected);
    println!("selected {selected:?}");

    let mut sliced = [1, 2, 3];
    change_slice(&FirstSlice, &mut sliced);
    println!("slice parameter {sliced:?}");
    let mut returned = SliceArray([4, 5, 6]);
    change_slice_value(&mut returned);
    println!("slice result {:?}", returned.0);
}
