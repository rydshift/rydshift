//! `equality = "reference"`, set for the module by its table: `==` and `!=` compare what
//! JavaScript's `===` does, the identity of an object. Each comparison here is one where identity
//! and value agree; the item that sets `structural` back finds two equal values equal, which
//! only Rust's `PartialEq` does.

#[derive(PartialEq, Debug)]
struct Point {
    x: i32,
    y: i32,
}

/// Two distinct points of the same value, compared by value, as Rust does.
#[cfg_attr(rydshift, rydshift::translate(equality = "structural"))]
fn equal_values() -> bool {
    let left = Point { x: 1, y: 2 };
    let right = Point { x: 1, y: 2 };
    left == right
}

/// Whether two borrowed points are equal, and whether they differ, as the module compares.
fn compared(left: &Point, right: &Point) -> (bool, bool) {
    (left == right, left != right)
}

pub fn main() {
    let point = Point { x: 3, y: 4 };
    let other = Point { x: 5, y: 6 };
    println!(
        "{:?} {:?}",
        compared(&point, &point),
        compared(&point, &other)
    );
    let count = 7_u64;
    let owned = String::from("same");
    println!("{} {}", count == 7, owned == "same");
    println!("{}", equal_values());
}
