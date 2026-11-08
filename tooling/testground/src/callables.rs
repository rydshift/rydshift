//! Covers: fixtures::closure_crossings.
//! Closures as values through generic code: closures it returns or holds in an option, a tuple or
//! an array; copies of a `Copy` closure, each with its own state, through generic code and in
//! structs and enums; and unsized cells and closures behind `Rc`, `Weak` and `RefCell`.

use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::rc::{Rc, Weak};

fn twice<F: Fn(i32) -> i32>(step: F) -> impl Fn(i32) -> i32 {
    move |value| step(step(value))
}

fn compose<F: Fn(i32) -> i32, G: Fn(i32) -> i32>(first: F, second: G) -> impl Fn(i32) -> i32 {
    move |value| second(first(value))
}

fn hold<F: Fn(i32) -> i32>(step: F) -> Option<F> {
    Some(step)
}

fn pair<F: FnMut() -> i32>(step: F, count: i32) -> (F, i32) {
    (step, count)
}

fn sum_all<F: Fn(i32) -> i32>(steps: [F; 2], start: i32) -> i32 {
    let [first, second] = steps;
    first(start) + second(start)
}

fn maybe_call<F: Fn(i32) -> i32>(step: (Option<F>, i32)) -> i32 {
    match step {
        (Some(step), value) => step(value),
        (None, value) => value,
    }
}

fn call_ref<F: Fn(i32) -> i32>(step: &F, value: i32) -> i32 {
    step(value)
}

fn call_both<F: Fn(i32) -> i32>(step: F) -> i32 {
    step(1) + step(2)
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "generic code is handed a borrow of a borrow of a closure"
)]
fn crossings() {
    let offset = 10;
    let composed = compose(move |value| value + offset, |value| value * 3);
    println!(
        "{} {} {}",
        twice(|value| value + 1)(3),
        twice(twice(|value| value * 2))(1),
        composed(2)
    );
    if let Some(doubled) = hold(|value| value * 2) {
        println!("held {}", doubled(5));
    }
    let mut count = 0;
    let (mut counter, seed) = pair(
        move || {
            count += 1;
            count
        },
        7,
    );
    println!("pair {} {} {seed}", counter(), counter());
    let base = 5;
    let add = move |value| value + base;
    println!(
        "{} {} {}",
        sum_all([|value| value + 1, |value| value + 2], 10),
        sum_all([add; 2], 1),
        maybe_call((Some(|value| value - 1), 4))
    );
    println!(
        "{} {} {}",
        maybe_call::<fn(i32) -> i32>((None, 4)),
        call_ref(&add, 4),
        call_both(&&add)
    );
}

#[derive(Clone, Copy)]
struct Counted<F> {
    step: F,
    label: &'static str,
}

#[derive(Clone, Copy)]
enum Either<F> {
    Step(F),
    Nothing,
}

fn dup<T: Copy>(value: T) -> (T, T) {
    (value, value)
}

fn copied_twice<T: Copy>(value: Option<T>) -> [Option<T>; 2] {
    [value, value]
}

fn copies() {
    let mut count = 0;
    let step = move || {
        count += 1;
        count
    };
    let held = (step, 1);
    let (mut first, _) = held;
    let (mut second, _) = held;
    let [mut left, mut right] = [step; 2];
    println!(
        "{} {} {} | {} {} {}",
        first(),
        first(),
        second(),
        left(),
        left(),
        right()
    );
    let option = Some(step);
    let mut copied = option;
    if let (Some(mut one), Some(mut other)) = (option, copied.take()) {
        println!("option {} {} {}", one(), one(), other());
    }
    let counted = Counted {
        step,
        label: "counted",
    };
    let mut again = counted;
    let (mut counted_one, mut counted_two) = dup(counted);
    println!(
        "{} {} {} {} {}",
        counted.label,
        (again.step)(),
        (again.step)(),
        (counted_one.step)(),
        (counted_two.step)()
    );
    let (Reverse(mut reversed_one), Reverse(mut reversed_two)) = dup(Reverse(step));
    let (mut one, mut two) = dup(step);
    println!(
        "{} {} {} | {} {} {}",
        reversed_one(),
        reversed_one(),
        reversed_two(),
        one(),
        one(),
        two()
    );
    if let [Some(mut first_step), Some(mut second_step)] = copied_twice(Some(step)) {
        println!(
            "generic option {} {} {}",
            first_step(),
            first_step(),
            second_step()
        );
    }
    let either = Either::Step(step);
    let kept = either;
    for value in [either, kept, Either::Nothing] {
        match value {
            Either::Step(mut call) => print!("either {} ", call()),
            Either::Nothing => println!("either nothing"),
        }
    }
}

fn cells() {
    let slice: Rc<[i32]> = Rc::new([1, 2, 3]);
    let other = Rc::clone(&slice);
    let sized = Rc::new(RefCell::new([6, 7]));
    let sliced: Rc<RefCell<[i32]>> = sized.clone();
    sliced.borrow_mut()[0] = 60;
    sized.borrow_mut()[1] = 70;
    let weak_sized = Rc::downgrade(&sized);
    let weak: Weak<RefCell<[i32]>> = weak_sized;
    println!(
        "{slice:?} {} {} {:?} {:?} {:?}",
        other.len(),
        Rc::strong_count(&slice),
        sized.borrow(),
        sliced.borrow(),
        weak.upgrade().map(|cell| cell.borrow()[1])
    );
    let mut held = RefCell::new([8, 9]);
    let lent: &mut RefCell<[i32]> = &mut held;
    lent.borrow_mut()[1] = 90;
    let boxed: Box<RefCell<[i32]>> = Box::new(RefCell::new([10, 11]));
    boxed.borrow_mut()[0] = 100;
    let plain = Cell::new([12, 13]);
    let viewed: &Cell<[i32]> = &plain;
    let _ = viewed;
    println!(
        "{:?} {:?} {:?}",
        held.borrow(),
        boxed.borrow(),
        plain.into_inner()
    );
    let count = Cell::new(0);
    let callback: Rc<RefCell<dyn FnMut() -> i32 + '_>> = Rc::new(RefCell::new(|| {
        count.set(count.get() + 1);
        count.get()
    }));
    let again = Rc::clone(&callback);
    let first = (callback.borrow_mut())();
    let second = (again.borrow_mut())();
    println!("callback {first} {second} {}", Rc::strong_count(&callback));
    let called = Rc::new(|value: i32| value + 1);
    let concrete = Rc::downgrade(&called);
    let function: Weak<dyn Fn(i32) -> i32> = concrete;
    println!("weak function {:?}", function.upgrade().map(|call| call(6)));
    drop(called);
    println!("weak function dropped {}", function.upgrade().is_none());
}

pub fn main() {
    crossings();
    copies();
    cells();
}
