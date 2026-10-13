#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

fn duplicate<T: Copy>(value: T) -> (T, T) {
    (value, value)
}

fn fill<T: Copy>(value: T, count: usize) -> Vec<T> {
    let mut items = Vec::new();
    for _ in 0..count {
        items.push(value);
    }
    items
}

fn swap_pair<T: Copy>(pair: &mut (T, T)) {
    let (first, second) = *pair;
    *pair = (second, first);
}

struct Holder<T> {
    current: T,
    previous: T,
}

impl<T: Copy> Holder<T> {
    fn new(value: T) -> Self {
        Holder {
            current: value,
            previous: value,
        }
    }

    fn set(&mut self, value: T) {
        self.previous = self.current;
        self.current = value;
    }
}

pub fn main() {
    let (mut left, right) = duplicate(Point { x: 1, y: 2 });
    left.x = 10;
    println!("duplicate = {left:?} {right:?}");

    let mut points = fill(Point { x: 0, y: 0 }, 3);
    points[0].x = 7;
    println!("fill = {points:?}");

    let mut pair = (Point { x: 1, y: 1 }, Point { x: 2, y: 2 });
    swap_pair(&mut pair);
    pair.0.y = 9;
    println!("swap = {pair:?}");

    let mut holder = Holder::new(Point { x: 3, y: 3 });
    holder.current.x = 30;
    println!("holder = {:?} {:?}", holder.current, holder.previous);
    holder.set(Point { x: 4, y: 4 });
    holder.current.y = 40;
    println!("holder = {:?} {:?}", holder.current, holder.previous);

    let numbers = duplicate(5);
    println!("numbers = {numbers:?}");

    let original = Shape::Segment {
        from: Point { x: 0, y: 0 },
        to: Point { x: 1, y: 1 },
    };
    let mut moved = original;
    if let Shape::Segment { from, .. } = &mut moved {
        from.x = 5;
    }
    println!("enum copy = {original:?} {moved:?} {:?}", Shape::Empty);
    let dot = Shape::Dot(Point { x: 2, y: 2 });
    let mut other_dot = dot;
    if let Shape::Dot(point) = &mut other_dot {
        point.y = 8;
    }
    println!("enum copy = {dot:?} {other_dot:?}");

    let (mut first, second) = both([Point { x: 1, y: 1 }, Point { x: 2, y: 2 }]);
    first[0].x = 50;
    println!("arrays = {first:?} {second:?}");
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Dot(Point),
    Segment { from: Point, to: Point },
    Empty,
}

fn both<T: Copy>(items: [T; 2]) -> ([T; 2], [T; 2]) {
    let copy = items;
    (items, copy)
}
