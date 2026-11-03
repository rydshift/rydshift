//! Places a function takes through a `&mut` it only passes: fields, elements and boxes handed
//! to functions, trait methods, defaults and destructors; two disjoint fields of one value at
//! once, captured by a closure too; a reference handed on through recursion; and what a place
//! holds as it is dropped after a callee writes it and then panics.

struct Pair {
    left: i32,
    right: i32,
}

struct Holder {
    pair: Pair,
    values: Vec<i32>,
    boxed: Box<i32>,
}

fn bump(value: &mut i32) {
    *value += 1;
}

fn swap_values(left: &mut i32, right: &mut i32) {
    std::mem::swap(left, right);
}

fn add_then_panic(value: &mut i32, by: i32) {
    *value += by;
    if by > 10 {
        panic!("too much: {by}");
    }
    *value += by;
}

fn count_down(value: &mut i32, steps: u32) {
    if steps == 0 {
        return;
    }
    *value -= 1;
    count_down(&mut *value, steps - 1);
}

fn first_of<T: Copy>(values: &mut [T]) -> T {
    values[0]
}

fn kept(value: &mut i32) -> &mut i32 {
    *value += 100;
    value
}

trait Adjust {
    fn adjust(&self, value: &mut i32);

    fn adjust_twice(&self, value: &mut i32) {
        self.adjust(value);
        self.adjust(value);
    }
}

struct Doubling;

impl Adjust for Doubling {
    fn adjust(&self, value: &mut i32) {
        *value *= 2;
    }
}

fn adjust_through<A: Adjust>(adjusting: &A, value: &mut i32) {
    adjusting.adjust_twice(value);
}

struct Counted {
    name: &'static str,
    drops: i32,
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.drops += 1;
        println!("drop {} after {} changes", self.name, self.drops);
    }
}

pub fn main() {
    let mut holder = Holder {
        pair: Pair { left: 1, right: 2 },
        values: vec![10, 20, 30],
        boxed: Box::new(5),
    };
    bump(&mut holder.pair.left);
    bump(&mut holder.values[1]);
    bump(&mut holder.boxed);
    println!(
        "bumped {} {} {}",
        holder.pair.left, holder.values[1], holder.boxed
    );

    swap_values(&mut holder.pair.left, &mut holder.pair.right);
    println!("swapped {} {}", holder.pair.left, holder.pair.right);

    let mut captured = Pair { left: 7, right: 8 };
    let mut swap_captured = || swap_values(&mut captured.left, &mut captured.right);
    swap_captured();
    swap_captured();
    swap_captured();
    println!("captured {} {}", captured.left, captured.right);

    let mut counter = 10;
    count_down(&mut counter, 4);
    println!("counted down to {counter}");

    println!("first {}", first_of(&mut holder.values));

    let mut held = 1;
    let through = kept(&mut held);
    *through += 1;
    println!("kept {held}");

    let mut adjusted = 3;
    Doubling.adjust(&mut adjusted);
    Doubling.adjust_twice(&mut adjusted);
    adjust_through(&Doubling, &mut adjusted);
    let object: &dyn Adjust = &Doubling;
    object.adjust(&mut adjusted);
    println!("adjusted {adjusted}");

    let mut written = 1;
    add_then_panic(&mut written, 2);
    println!("after no panic {written}");

    let counted = Counted {
        name: "counted",
        drops: 0,
    };
    drop(counted);
}

pub fn panic_case_write_then_panic() {
    let mut value = Counted {
        name: "partly written",
        drops: 0,
    };
    add_then_panic(&mut value.drops, 50);
}
