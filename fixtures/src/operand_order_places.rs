//! Operands are evaluated in Rust's order: left to right, except that a compound assignment of
//! primitive values evaluates its value before its place.

use std::cell::RefCell;
use std::ops::AddAssign;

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

pub fn main() {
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
