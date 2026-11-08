//! Bindings by mutable reference: through a `&mut` the pattern dereferences, by `ref mut` on a
//! whole temporary or a local's own place, of an enum's field through `&mut self`, by a `let`
//! that takes apart a tuple and a struct, of a payload that is a vector, and with a guard. Each
//! writes the place the pattern matched, never a copy of it.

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

fn bump(slot: &mut Option<i32>) {
    if let Some(value) = slot {
        *value += 100;
    }
}

#[expect(
    clippy::toplevel_ref_arg,
    reason = "whole-pattern mutable reference lowering is the behavior under test"
)]
pub fn main() {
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
    bump(&mut count);
    let mut missing: Option<i32> = None;
    bump(&mut missing);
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
