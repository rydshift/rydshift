//! Structs of plain data across an island's boundary: by value and borrowed, in and out,
//! one inside another, and declared in whatever module.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone)]
struct Label {
    text: String,
    at: Point,
    tags: Vec<String>,
    weight: Option<f64>,
}

#[derive(Debug, Clone, Copy)]
struct Pair(u8, bool);

#[derive(Debug)]
struct Marker;

#[derive(Debug)]
struct Wide {
    low: u64,
    high: i128,
    letter: char,
    parts: (u16, [u8; 3]),
}

mod shapes {
    /// Declared in a module of its own, with a field nothing outside can name.
    #[derive(Debug)]
    pub struct Circle {
        pub centre: super::Point,
        radius: u32,
    }

    impl Circle {
        pub fn new(centre: super::Point, radius: u32) -> Self {
            Circle { centre, radius }
        }
    }

    pub fn grown(circle: Circle, by: u32) -> Circle {
        let _ = std::mem::size_of::<u8>();
        Circle {
            centre: circle.centre,
            radius: circle.radius + by,
        }
    }

    pub fn radius(circle: &Circle) -> u32 {
        let _ = std::mem::align_of::<u8>();
        circle.radius
    }
}

fn origin() -> Point {
    set_aside!();
    Point { x: 0, y: 0 }
}

fn moved(point: Point, by_x: i32, by_y: i32) -> Point {
    set_aside!();
    Point {
        x: point.x + by_x,
        y: point.y + by_y,
    }
}

fn distance(from: &Point, to: &Point) -> u32 {
    set_aside!();
    from.x.abs_diff(to.x) + from.y.abs_diff(to.y)
}

fn described(label: &Label) -> String {
    set_aside!();
    format!(
        "{} at ({}, {}) {:?} {:?}",
        label.text, label.at.x, label.at.y, label.tags, label.weight
    )
}

fn tagged(mut label: Label, tag: &str) -> Label {
    set_aside!();
    label.tags.push(tag.to_owned());
    label.weight = label.weight.map(|weight| weight * 2.0);
    label
}

fn flipped(pair: Pair) -> Pair {
    set_aside!();
    Pair(pair.0.wrapping_add(1), !pair.1)
}

fn marked(marker: Marker, times: u8) -> (Marker, u8) {
    set_aside!();
    (marker, times + 1)
}

fn wide(low: u64) -> Wide {
    set_aside!();
    Wide {
        low,
        high: -i128::from(low),
        letter: '\u{1F600}',
        parts: (7, [1, 2, 3]),
    }
}

fn corners(points: &[Point]) -> Option<(Point, Point)> {
    set_aside!();
    let first = points.first()?;
    let lowest = points.iter().fold(first.clone(), |lowest, point| Point {
        x: lowest.x.min(point.x),
        y: lowest.y.min(point.y),
    });
    let highest = points.iter().fold(first.clone(), |highest, point| Point {
        x: highest.x.max(point.x),
        y: highest.y.max(point.y),
    });
    Some((lowest, highest))
}

fn path(steps: u8) -> Vec<Point> {
    set_aside!();
    (0..i32::from(steps))
        .map(|step| Point {
            x: step,
            y: step * step,
        })
        .collect()
}

pub fn main() {
    let start = origin();
    println!("origin: {start:?}");
    let there = moved(start.clone(), 3, -4);
    println!("moved: {there:?}");
    println!("distance: {}", distance(&start, &there));
    println!("and the first is as it was: {start:?}");
    let label = Label {
        text: String::from("caf\u{e9}"),
        at: there.clone(),
        tags: vec![String::from("one")],
        weight: Some(1.25),
    };
    println!("described: {}", described(&label));
    let again = tagged(label.clone(), "two");
    println!("tagged: {again:?}");
    println!("and the first is as it was: {label:?}");
    let bare = tagged(
        Label {
            text: String::new(),
            at: origin(),
            tags: Vec::new(),
            weight: None,
        },
        "",
    );
    println!("bare: {}", described(&bare));
    let pair = flipped(Pair(255, true));
    println!("flipped: {:?} {} {}", pair, pair.0, pair.1);
    println!("marked: {:?}", marked(Marker, 4));
    let wide = wide(u64::MAX);
    println!(
        "wide: {} {} {:?} {:?}",
        wide.low, wide.high, wide.letter, wide.parts
    );
    println!("corners: {:?}", corners(&path(4)));
    println!("no corners: {:?}", corners(&[]));
    println!("path: {:?}", path(3));
    let circle = shapes::grown(shapes::Circle::new(there, 2), 5);
    println!(
        "circle: {:?} radius {} centre {:?}",
        circle,
        shapes::radius(&circle),
        circle.centre
    );
    println!("equal: {}", moved(origin(), 1, 1) == Point { x: 1, y: 1 });
}

pub fn panic_case_overflow_in_a_field() {
    moved(Point { x: i32::MAX, y: 0 }, 1, 0);
}
