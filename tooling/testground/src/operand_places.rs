//! Covers: fixtures::operand_order, fixtures::operand_order_places, fixtures::assignment_order,
//! fixtures::reference_rebinding, fixtures::mutable_bindings, fixtures::mutable_views.
//! Evaluation order: operands keep the value they had when evaluated, places evaluated before
//! the value assigned to them, bindings by mutable reference writing the place they matched,
//! references rebound, and mutable views of what a binding holds.

use std::borrow::{Borrow, BorrowMut};
use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::ops::{AddAssign, Deref};

struct Reading {
    before: i32,
    after: i32,
}

fn pair(left: i32, right: i32) -> i32 {
    println!("pair {left} {right}");
    left * 10 + right
}

fn lengths(before: usize, after: usize) -> usize {
    println!("lengths {before} {after}");
    after - before
}

fn operands_bump(value: &mut i32) -> i32 {
    *value += 1;
    *value
}

fn operands() {
    let mut count = 1;
    let result = pair(count, {
        count += 1;
        count
    });
    println!("{result} {count}");
    let mut other = 5;
    let second = pair(other, operands_bump(&mut other));
    println!("{second} {other}");
    let mut text = String::from("a");
    let grown = lengths(text.len(), {
        text.push('b');
        text.len()
    });
    println!("{grown} {text}");
    let mut step = 3;
    let reading = Reading {
        before: step,
        after: {
            step *= 2;
            step
        },
    };
    println!("{} {}", reading.before, reading.after);
    let tuple = (step, {
        step += 1;
        step
    });
    println!("{} {}", tuple.0, tuple.1);
    let sum = step + {
        step = 100;
        step
    };
    println!("{sum} {step}");
}

struct Log(RefCell<Vec<&'static str>>);

impl Log {
    fn note<T>(&self, label: &'static str, value: T) -> T {
        self.0.borrow_mut().push(label);
        value
    }

    fn take(&self) -> String {
        let joined = self.0.borrow().join(" ");
        self.0.borrow_mut().clear();
        joined
    }
}

#[derive(Debug, Clone, Copy)]
struct Meters(u32);

impl AddAssign for Meters {
    fn add_assign(&mut self, other: Meters) {
        self.0 += other.0;
    }
}

struct Pair {
    first: u32,
    second: u32,
}

fn sum3(first: u32, second: u32, third: u32) -> u32 {
    first + second + third
}

fn operand_places() {
    let log = Log(RefCell::new(Vec::new()));
    let mut cells = [0_u32; 4];
    cells[log.note("index", 1)] += log.note("value", 5);
    println!("primitive compound: {} {:?}", log.take(), cells);
    let mut lengths = [Meters(0), Meters(0)];
    lengths[log.note("index", 0)] += log.note("value", Meters(3));
    println!("overloaded compound: {} {:?}", log.take(), lengths);
    cells[log.note("index", 2)] = log.note("value", 7);
    println!("assignment: {} {:?}", log.take(), cells);
    let total = log.note("left", 1) + log.note("right", 2) * log.note("factor", 3);
    println!("binary: {} {}", log.take(), total);
    let summed = sum3(log.note("a", 1), log.note("b", 2), log.note("c", 3));
    println!("arguments: {} {}", log.take(), summed);
    let pair = Pair {
        second: log.note("second", 2),
        first: log.note("first", 1),
    };
    println!(
        "struct literal: {} {} {}",
        log.take(),
        pair.first,
        pair.second
    );
    let tuple = (log.note("zero", 0), log.note("one", 1));
    println!("tuple: {} {:?}", log.take(), tuple);
    let mut items = vec![1_u32, 2];
    items.push(log.note("pushed", items.len()).try_into().unwrap_or(0));
    println!("two-phase: {} {:?}", log.take(), items);
    let compared = log.note("lhs", 2) < log.note("rhs", 3) && log.note("and", true);
    println!("logical: {} {}", log.take(), compared);
    let mut grid = [[0_u32; 2]; 2];
    grid[log.note("row", 1)][log.note("column", 0)] += log.note("amount", 4);
    println!("nested index: {} {:?}", log.take(), grid);
    let mut shift = 1_u32;
    shift <<= log.note("shift", 3);
    shift -= log.note("minus", 2);
    println!("operators: {} {}", log.take(), shift);
}

fn step(log: &Cell<u32>, name: &str, value: usize) -> usize {
    log.set(log.get() * 10 + value as u32);
    println!("{name}");
    value
}

fn assignments() {
    let log = Cell::new(0);
    let mut cells = [0_usize; 4];
    cells[step(&log, "place", 1)] = step(&log, "value", 2);
    println!("{cells:?} {}", log.get());
    cells[step(&log, "compound place", 3)] += step(&log, "compound value", 4);
    println!("{cells:?} {}", log.get());
    let mut grid = vec![vec![0_usize; 2]; 2];
    grid[step(&log, "row", 1)][step(&log, "column", 0)] = step(&log, "cell", 9);
    println!("{grid:?} {}", log.get());
}

#[derive(Debug)]
struct Node {
    value: u8,
}

fn pick<'a>(slot: &mut &'a Node, other: &'a Node) {
    *slot = other;
}

fn advance(input: &mut &[u8]) -> u8 {
    let first = input[0];
    *input = &input[1..];
    first
}

fn shrink(output: &mut &mut [u8]) {
    let taken = std::mem::take(output);
    taken[0] = 9;
    *output = &mut taken[1..];
}

fn rebinding() {
    let first = Node { value: 1 };
    let second = Node { value: 2 };
    let mut slot = &first;
    pick(&mut slot, &second);
    println!("{slot:?} {first:?} {second:?} {}", slot.value);
    let arrays = [[1u8, 2], [3, 4]];
    let mut chosen: &[u8; 2] = &arrays[0];
    let place = &mut chosen;
    *place = &arrays[1];
    println!("{chosen:?} {arrays:?}");
    let bytes = [5u8, 6, 7];
    let mut input: &[u8] = &bytes;
    let taken = advance(&mut input);
    println!("{taken} {input:?} {bytes:?}");
    let mut storage = [0u8; 3];
    let mut output: &mut [u8] = &mut storage;
    shrink(&mut output);
    shrink(&mut output);
    println!("{}", output.len());
    println!("{storage:?}");
}

#[derive(Debug)]
enum Shape {
    Circle { radius: i32 },
    Rectangle { width: i32, height: i32 },
    Empty,
}

impl Shape {
    fn grow(&mut self, by: i32) {
        match self {
            Shape::Circle { radius } => *radius += by,
            Shape::Rectangle { width, height } => {
                *width += by;
                *height *= 2;
            }
            Shape::Empty => {}
        }
    }
}

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn bindings_bump(slot: &mut Option<i32>) {
    if let Some(value) = slot {
        *value += 100;
    }
}

#[expect(
    clippy::toplevel_ref_arg,
    reason = "whole-pattern mutable reference lowering is the behavior under test"
)]
fn bindings() {
    let mut direct = 4;
    #[expect(
        clippy::toplevel_ref_arg,
        reason = "the fixture exercises a direct mutable-reference binding"
    )]
    let ref mut direct_borrow = direct;
    *direct_borrow += 3;
    println!("{direct}");
    let ref mut whole = String::from("whole");
    whole.push('!');
    println!("{whole}");

    let mut number = 1;
    let ref mut borrowed = number;
    *borrowed += 2;
    println!("{number}");

    let mut count = Some(1);
    if let Some(value) = &mut count {
        *value += 1;
    }
    bindings_bump(&mut count);
    let mut missing: Option<i32> = None;
    bindings_bump(&mut missing);
    println!("{:?} {:?}", count, missing);

    let mut owned = Some(10);
    match owned {
        Some(ref mut value) if *value > 5 => *value -= 5,
        Some(ref mut value) => *value += 5,
        None => {}
    }
    println!("{:?}", owned);

    let mut shapes = vec![
        Shape::Circle { radius: 1 },
        Shape::Rectangle {
            width: 2,
            height: 3,
        },
        Shape::Empty,
    ];
    for shape in &mut shapes {
        shape.grow(10);
    }
    println!("{:?}", shapes);

    let mut pair = (3, 4);
    let (first, second) = &mut pair;
    *first += *second;
    *second = 0;
    println!("{:?}", pair);

    let mut point = Point { x: 1, y: 2 };
    let Point { x, .. } = &mut point;
    *x = -7;
    println!("{:?} {}", point, point.y);

    let mut list = Some(vec![1]);
    if let Some(values) = &mut list {
        values.push(2);
    }
    println!("{:?}", list);

    let mut nested = Some((1, Some(2)));
    if let Some((outer, Some(inner))) = &mut nested {
        *outer *= 10;
        *inner *= 20;
    }
    println!("{:?}", nested);
}

fn derefed<T: Deref<Target = U>, U: ?Sized + Debug>(value: T) {
    println!("{:?}", &*value);
}

fn viewed<T: AsRef<[i32]>>(value: T) {
    println!("{:?}", value.as_ref());
}

fn borrowed<T: Borrow<[i32]>>(value: T) {
    println!("{:?}", value.borrow());
}

fn mutated<T: AsMut<[i32]>>(mut value: T) {
    value.as_mut()[0] = 9;
    println!("{:?}", value.as_mut());
}

fn borrowed_mut<T: BorrowMut<[i32]>>(mut value: T) {
    value.borrow_mut()[0] = 7;
    println!("{:?}", value.borrow_mut());
}

fn reset<T: AsMut<U>, U: Debug + Default>(mut value: T) {
    *value.as_mut() = U::default();
    println!("{:?}", value.as_mut());
}

fn reset_borrowed<T: BorrowMut<U>, U: Debug + Default>(mut value: T) {
    *value.borrow_mut() = U::default();
    println!("{:?}", value.borrow_mut());
}

#[expect(
    clippy::useless_asref,
    reason = "the fixture exercises the selected reflexive AsMut witness"
)]
fn same<T: ?Sized + AsMut<T> + Debug>(value: &mut T) {
    println!("{:?}", value.as_mut());
}

fn viewed_mut<T: AsMut<U>, U: ?Sized + Debug>(mut value: T) {
    println!("{:?}", value.as_mut());
}

fn forwarded<T, U: ?Sized + Debug>(mut value: &mut T)
where
    for<'value> &'value mut T: AsMut<U>,
{
    println!("{:?}", <&mut T as AsMut<U>>::as_mut(&mut value));
}

fn mutable_views() {
    let mut number = 5;
    derefed::<&mut i32, i32>(&mut number);
    let mut text = String::from("deref");
    derefed::<&mut String, String>(&mut text);
    let mut list = vec![1, 2];
    derefed::<&mut [i32], [i32]>(&mut list[..]);
    viewed(&mut list[..]);
    borrowed(&mut list[..]);
    mutated(&mut list[..]);
    borrowed_mut(&mut list[1..]);
    println!("{list:?}");
    reset::<Box<i32>, i32>(Box::new(4));
    reset_borrowed::<Box<u8>, u8>(Box::new(3));
    let boxed_slice: Box<[i32]> = vec![4, 5].into_boxed_slice();
    mutated(boxed_slice);
    same::<[i32]>(&mut list);
    viewed_mut::<&mut [i32], [i32]>(&mut list);
    reset::<Box<String>, String>(Box::new(String::from("reset")));
    let mut boxed = Box::new(4_i32);
    forwarded::<Box<i32>, i32>(&mut boxed);
    println!("{number} {text}");
}

pub fn main() {
    operands();
    operand_places();
    assignments();
    rebinding();
    bindings();
    mutable_views();
}
