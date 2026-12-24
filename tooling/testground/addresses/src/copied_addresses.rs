//! The addresses of the copies the standard library lends closures and functions made values: of
//! the items of a copying iterator, an owning one and an option, in code of known types and in
//! generic code, which lie in a slot of the adapter's apart from what they were copied from and
//! from each other, aligned and laid out as their type is, and the same for every pointer made of
//! one reference.

use std::cell::Cell;
use std::cmp::Ordering;
use std::ptr;

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn address<T>(place: &T) -> usize {
    ptr::from_ref(place).addr()
}

/// The program the reject fixture `copied_item_address` was: each copy has an address.
fn addresses(ends: &[u32]) -> usize {
    ends.iter()
        .copied()
        .filter(|end| std::ptr::from_ref(end).addr() != 0)
        .count()
}

fn copied(ends: &[u32]) {
    println!("addressed {}", addresses(ends));
    let apart = ends
        .iter()
        .copied()
        .filter(|end| {
            let at = ptr::from_ref(end);
            !ends.iter().any(|element| ptr::eq(element, at))
        })
        .count();
    println!("apart {apart}");
    let same = ends
        .iter()
        .copied()
        .filter(|end| {
            let first = ptr::from_ref(end);
            let again: *const u32 = end;
            first == again && address(end) == first.addr()
        })
        .count();
    println!("same {same}");
    let aligned = ends
        .iter()
        .copied()
        .filter(|end| address(end).is_multiple_of(align_of::<u32>()))
        .count();
    println!("aligned {aligned}");
    let read = ends
        .iter()
        .copied()
        .skip_while(|end| unsafe { *ptr::from_ref(end) } != *end)
        .map(|end| end * 10)
        .collect::<Vec<_>>();
    println!("read {read:?}");
    let distinct = Cell::new(0);
    let least = ends.iter().copied().min_by(|left, right| {
        if !ptr::eq(left, right) {
            distinct.set(distinct.get() + 1);
        }
        left.cmp(right)
    });
    println!("least {least:?} distinct {}", distinct.get());
}

fn cloned(points: &[Point]) {
    let sums: Vec<i32> = points
        .iter()
        .cloned()
        .inspect(|point| assert_ne!(address(point), 0))
        .filter(|point| point.x < 3)
        .map(|point| point.x + point.y)
        .collect();
    println!("sums {sums:?}");
    let parts = points
        .iter()
        .cloned()
        .filter(|point| {
            address(&point.y).wrapping_sub(address(point))
                == address(&points[0].y).wrapping_sub(address(&points[0]))
        })
        .count();
    println!("parts {parts}");
    let unshared = points
        .iter()
        .cloned()
        .take_while(|point| !points.iter().any(|held| ptr::eq(held, point)))
        .count();
    println!("unshared {unshared}");
}

fn owned() {
    let kept = [4u64, 5, 6]
        .into_iter()
        .filter(|value| address(value).is_multiple_of(align_of::<u64>()) && *value != 5)
        .collect::<Vec<_>>();
    println!("owned {kept:?}");
    let held = Some(7u32);
    println!(
        "option {:?} {:?}",
        held.filter(|value| address(value) != 0),
        held.filter(|value| held.as_ref().is_some_and(|inner| ptr::eq(value, inner))),
    );
}

/// What generic code's closures are lent of the copies of its items: each has an address, apart
/// from the item it copies.
fn generic_copies<T: Copy>(items: &[T]) -> (usize, usize) {
    let addressed = items
        .iter()
        .copied()
        .filter(|item| address(item) != 0)
        .count();
    let apart = items
        .iter()
        .copied()
        .filter(|item| !items.iter().any(|held| ptr::eq(held, item)))
        .count();
    (addressed, apart)
}

fn nonzero<T>(value: &T) -> bool {
    address(value) != 0
}

fn aligned(value: &u32) -> bool {
    address(value).is_multiple_of(align_of::<u32>())
}

fn ordered_apart(left: &u32, right: &u32) -> Ordering {
    assert!(!ptr::eq(left, right), "two copies lent at once lie apart");
    left.cmp(right)
}

/// What generic code hands the standard library of a generic function made a value.
fn generic_named<T: Copy>(items: &[T]) -> usize {
    items.iter().copied().filter(nonzero).count()
}

fn generic(ends: &[u32], points: &[Point]) {
    println!(
        "generic {:?} {:?}",
        generic_copies(ends),
        generic_copies(points)
    );
    println!(
        "generic named {} {}",
        generic_named(ends),
        generic_named(points)
    );
}

fn functions(ends: &[u32]) {
    println!("aligned {}", ends.iter().copied().filter(aligned).count());
    println!("nonzero {}", ends.iter().copied().filter(nonzero).count());
    println!("ordered {:?}", ends.iter().copied().min_by(ordered_apart));
}

pub fn main() {
    let ends = [1u32, 2, 3];
    let points = [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }];
    copied(&ends);
    cloned(&points);
    owned();
    generic(&ends, &points);
    functions(&ends);
}
