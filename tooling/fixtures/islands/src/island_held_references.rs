//! Shared references to a struct the program reads the addresses of, inside what crosses to an
//! island: fields of a record lent by reference and by value, elements of a slice lent, and one
//! given back inside an option, read for what they refer to on both sides; the program's own still
//! compare by where they lie, and one given back to a point the program lent, inside a record or
//! as an argument of its own, is the program's reference to it, at its address.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: `pointer` was made from `value`, which is alive.
        let _read = unsafe { pointer.read() };
    };
}

/// A point the program compares by where it lies.
#[derive(Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Two points, borrowed.
#[derive(Debug)]
pub struct Pair<'point> {
    pub first: &'point Point,
    pub second: &'point Point,
}

/// The first point's `x` and the second's `y`, added.
pub fn spread(pair: &Pair<'_>) -> i32 {
    set_aside!();
    pair.first.x.wrapping_add(pair.second.y)
}

/// What the points add up to.
pub fn summed(points: &[&Point]) -> (i32, i32) {
    set_aside!();
    points.iter().fold((0, 0), |(x, y), point| {
        (x.wrapping_add(point.x), y.wrapping_add(point.y))
    })
}

/// The point of the pair farther from the origin, if they are not as far.
pub fn farther<'point>(pair: Pair<'point>) -> Option<&'point Point> {
    set_aside!();
    let reach = |point: &Point| point.x.wrapping_abs().wrapping_add(point.y.wrapping_abs());
    match reach(pair.first).cmp(&reach(pair.second)) {
        std::cmp::Ordering::Greater => Some(pair.first),
        std::cmp::Ordering::Less => Some(pair.second),
        std::cmp::Ordering::Equal => None,
    }
}

/// The nearer of two points to the origin, the first where they are as near.
pub fn nearer<'point>(first: &'point Point, second: &'point Point) -> &'point Point {
    set_aside!();
    let reach = |point: &Point| point.x.wrapping_abs().wrapping_add(point.y.wrapping_abs());
    if reach(second) < reach(first) {
        second
    } else {
        first
    }
}

pub fn main() {
    let near = Point { x: 1, y: 2 };
    let far = Point { x: -7, y: 4 };
    let pair = Pair {
        first: &near,
        second: &far,
    };
    println!("spread: {}", spread(&pair));
    println!(
        "own: {} {}",
        std::ptr::eq(pair.first, &near),
        std::ptr::eq(pair.second, &near)
    );
    let points = [&near, &far, &near];
    println!("summed: {:?}", summed(&points));
    println!("elements: {}", std::ptr::eq(points[2], points[0]));
    println!(
        "farther: {:?}",
        farther(Pair {
            first: &near,
            second: &far
        })
    );
    println!(
        "farther again: {:?}",
        farther(Pair {
            first: &far,
            second: &near
        })
    );
    println!(
        "level: {:?}",
        farther(Pair {
            first: &near,
            second: &near
        })
    );
    let given = farther(Pair {
        first: &near,
        second: &far,
    });
    println!(
        "given back: {} {}",
        given.is_some_and(|point| std::ptr::eq(point, &far)),
        given.is_some_and(|point| std::ptr::eq(point, &near))
    );
    let again = farther(Pair {
        first: &far,
        second: &near,
    });
    println!(
        "address: {} {}",
        again.map(|point| point as *const Point) == Some(&far as *const Point),
        again.map(|point| point as *const Point) == Some(&near as *const Point)
    );
    let closer = nearer(&far, &near);
    println!(
        "nearer: {:?} {} {}",
        closer,
        std::ptr::eq(closer, &near),
        std::ptr::eq(closer, &far)
    );
}
