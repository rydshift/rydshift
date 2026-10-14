//! The operands of an assignment are evaluated in Rust's order: the value assigned first, then
//! the place it goes to, and a compound assignment of a primitive the same way.

use std::cell::Cell;

fn step(log: &Cell<u32>, name: &str, value: usize) -> usize {
    log.set(log.get() * 10 + value as u32);
    println!("{name}");
    value
}

pub fn main() {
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
