//! Covers: fixtures_islands::island_kept_proxies.
//! A value of the program's an island function is lent by shared reference, through a type
//! parameter or as a trait object, which what the function gives back keeps a reference to: the
//! island keeps it for as long as that value lives, and calls its methods through the program
//! after the call that lent it has returned.

use crate::aside::set_aside;

trait Shape {
    fn area(&self) -> u32;
}

/// The program's shape, which the island borrows past the call that lent it.
struct Square {
    side: u32,
}

impl Shape for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
}

impl Drop for Square {
    fn drop(&mut self) {
        println!("the program drops its square {}", self.side);
    }
}

/// What the island keeps of a shape it was lent, which borrows the shape.
struct Measure<'shape, Measured> {
    shape: &'shape Measured,
    scale: u32,
    at: *const u8,
}

impl<Measured: Shape> Measure<'_, Measured> {
    fn total(&self) -> u32 {
        let _ = self.at;
        self.shape.area() * self.scale
    }
}

impl<Measured> Drop for Measure<'_, Measured> {
    fn drop(&mut self) {
        println!("the island lets go of its measure by {}", self.scale);
    }
}

fn measure<Measured: Shape>(shape: &Measured, scale: u32) -> Measure<'_, Measured> {
    set_aside!();
    Measure {
        shape,
        scale,
        at: std::ptr::null(),
    }
}

fn total<Measured: Shape>(measure: &Measure<'_, Measured>) -> u32 {
    set_aside!();
    measure.total()
}

/// What the island keeps of a shape object it was lent, which borrows the object.
struct Gauge<'shape> {
    shape: &'shape dyn Shape,
    at: *const u8,
}

fn gauge(shape: &dyn Shape) -> Gauge<'_> {
    set_aside!();
    Gauge {
        shape,
        at: std::ptr::null(),
    }
}

fn gauged(gauge: &Gauge<'_>) -> u32 {
    set_aside!();
    let _ = gauge.at;
    gauge.shape.area() + 1
}

#[expect(
    clippy::drop_non_drop,
    reason = "the fixture ends what the island holds at an explicit drop, where its output says it ends"
)]
pub fn main() {
    let square = Square { side: 3 };
    let first = measure(&square, 2);
    let second = measure(&square, 5);
    println!("totals: {} {}", total(&first), total(&second));
    drop(first);
    println!("still: {}", total(&second));
    drop(second);
    let other = Square { side: 4 };
    let held = gauge(&other);
    println!("gauged: {}", gauged(&held));
    println!("gauged again: {}", gauged(&held));
    drop(held);
    println!("end");
}
