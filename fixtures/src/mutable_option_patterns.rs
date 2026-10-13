//! Patterns that borrow mutably through an `Option`: tuples, structs, arrays, nested options,
//! and options that already hold a reference.

#[derive(Debug)]
struct Point {
    across: i32,
    down: i32,
}

#[derive(Debug)]
enum Shape {
    Dot(Point),
    Line(Point, Point),
}

fn bump_tuple(held: &mut Option<(i32, i32)>) {
    if let Some((left, right)) = held {
        *left += 1;
        *right *= 2;
    }
}

fn bump_struct(held: &mut Option<Point>) {
    if let Some(Point { across, down }) = held {
        *across += 10;
        *down -= 1;
    }
}

fn bump_array(held: &mut Option<[i32; 3]>) {
    if let Some([first, .., last]) = held {
        *first += 100;
        *last += 200;
    }
}

fn bump_nested(held: &mut Option<Option<i32>>) -> &'static str {
    match held {
        Some(Some(inner)) => {
            *inner += 1;
            "inner"
        }
        Some(None) => "empty",
        None => "none",
    }
}

fn bump_mixed(held: &mut Option<(i32, Option<i32>)>) {
    if let Some((count, Some(inner))) = held {
        *count += 1;
        *inner += *count;
    }
}

fn bump_shape(held: &mut Option<Shape>) {
    match held {
        Some(Shape::Dot(point)) => point.across += 1,
        Some(Shape::Line(start, Point { down, .. })) => {
            start.down += 1;
            *down += 5;
        }
        None => {}
    }
}

fn bump_whole(held: &mut Option<(i32, i32)>) {
    if let Some(pair) = held {
        pair.0 += 1;
        *pair = (pair.1, pair.0);
    }
}

pub fn main() {
    let mut tuple = Some((1, 2));
    bump_tuple(&mut tuple);
    let mut absent = None;
    bump_tuple(&mut absent);
    println!("{tuple:?}");

    let mut point = Some(Point { across: 1, down: 2 });
    bump_struct(&mut point);
    println!("{point:?}");

    let mut row = Some([1, 2, 3]);
    bump_array(&mut row);
    println!("{row:?}");

    let mut nested = Some(Some(4));
    let first = bump_nested(&mut nested);
    let mut hollow = Some(None);
    let second = bump_nested(&mut hollow);
    let mut missing = None;
    let third = bump_nested(&mut missing);
    println!("{nested:?} {first} {second} {third}");

    let mut mixed = Some((1, Some(10)));
    bump_mixed(&mut mixed);
    let mut unmatched = Some((1, None));
    bump_mixed(&mut unmatched);
    println!("{mixed:?} {unmatched:?}");

    let mut dot = Some(Shape::Dot(Point { across: 0, down: 0 }));
    let mut line = Some(Shape::Line(
        Point { across: 1, down: 1 },
        Point { across: 2, down: 2 },
    ));
    bump_shape(&mut dot);
    bump_shape(&mut line);
    println!("{dot:?} {line:?}");

    let mut whole = Some((1, 5));
    bump_whole(&mut whole);
    println!("{whole:?}");
}
