//! Covers: fixtures::place_supertraits.
//! Trait objects of traits that stand on an index, a mutable index and compound assignments: a
//! call through the object, generic code bound by the supertrait, and an upcast to it.

use std::fmt::Debug;
use std::ops::{AddAssign, BitOrAssign, Index, IndexMut, ShlAssign};

trait Grid: IndexMut<usize, Output = i32> + Debug {
    fn width(&self) -> usize;
}

#[derive(Debug)]
struct Row(Vec<i32>);

impl Index<usize> for Row {
    type Output = i32;

    fn index(&self, index: usize) -> &i32 {
        println!("read {index}");
        &self.0[index]
    }
}

impl IndexMut<usize> for Row {
    fn index_mut(&mut self, index: usize) -> &mut i32 {
        println!("lent {index}");
        &mut self.0[index]
    }
}

impl Grid for Row {
    fn width(&self) -> usize {
        self.0.len()
    }
}

/// What it gives is left open, which its object fixes.
trait Named<Key>: Index<Key> {
    fn name(&self) -> &'static str;
}

impl Named<usize> for Row {
    fn name(&self) -> &'static str {
        "row"
    }
}

trait Counter: AddAssign<u32> + BitOrAssign<u32> + ShlAssign<u8> {
    fn count(&self) -> u32;
}

struct Tally(u32);

impl AddAssign<u32> for Tally {
    fn add_assign(&mut self, right: u32) {
        self.0 += right;
    }
}

impl BitOrAssign<u32> for Tally {
    fn bitor_assign(&mut self, right: u32) {
        self.0 |= right;
    }
}

impl ShlAssign<u8> for Tally {
    fn shl_assign(&mut self, right: u8) {
        self.0 <<= right;
    }
}

impl Counter for Tally {
    fn count(&self) -> u32 {
        self.0
    }
}

impl Drop for Tally {
    fn drop(&mut self) {
        println!("dropped at {}", self.0);
    }
}

fn swap_ends<Cells: IndexMut<usize, Output = i32> + ?Sized>(cells: &mut Cells, last: usize) {
    let first = cells[0];
    cells[0] = cells[last];
    cells[last] = first;
}

fn add_twice<Sum: AddAssign<u32> + ?Sized>(sum: &mut Sum, right: u32) {
    *sum += right;
    *sum += right;
}

pub fn main() {
    let mut row = Row(vec![1, 2, 3]);
    let grid: &mut dyn Grid = &mut row;
    grid[1] += 10;
    println!("{} {}", grid[1], grid.width());
    swap_ends(grid, 2);
    let lent: &mut dyn IndexMut<usize, Output = i32> = grid;
    lent[0] *= 2;
    let shared: &dyn Index<usize, Output = i32> = lent;
    println!("{}", shared[0]);
    println!("{row:?}");
    let named: Box<dyn Named<usize, Output = i32>> = Box::new(row);
    println!("{} {}", named.name(), named[2]);
    let indexed: Box<dyn Index<usize, Output = i32>> = named;
    println!("{}", indexed[1]);
    let mut counter: Box<dyn Counter> = Box::new(Tally(1));
    *counter += 4;
    add_twice(&mut *counter, 2);
    *counter |= 16;
    *counter <<= 1;
    println!("{}", counter.count());
    let mut adding: Box<dyn AddAssign<u32>> = counter;
    *adding += 1;
    drop(adding);
}
