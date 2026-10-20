//! Functions of the standard library and methods of its traits taken as values: each is the
//! function it names, called with what the value is handed.

use std::cmp;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self {
        Point { x, y }
    }
}

fn apply<T, U>(values: Vec<T>, function: impl Fn(T) -> U) -> Vec<U> {
    values.into_iter().map(function).collect()
}

fn make<T>(function: fn() -> T) -> T {
    function()
}

pub fn main() {
    let words = ["alpha", " beta ", "gamma"];
    let owned: Vec<String> = words.iter().copied().map(Into::into).collect();
    println!("{owned:?}");
    let from: Vec<String> = words.iter().copied().map(String::from).collect();
    println!("{from:?}");
    let trimmed: Vec<&str> = words.iter().copied().map(str::trim).collect();
    println!(
        "{trimmed:?} {:?}",
        words.iter().copied().map(str::len).collect::<Vec<_>>()
    );
    let lists = [vec![1_u8, 2], vec![], vec![3]];
    println!("{:?}", lists.iter().map(Vec::len).collect::<Vec<_>>());
    println!("{:?}", lists.iter().map(Vec::is_empty).collect::<Vec<_>>());
    let cloned: Vec<String> = owned.iter().map(Clone::clone).collect();
    println!(
        "{cloned:?} {:?}",
        owned.iter().map(String::as_str).collect::<Vec<_>>()
    );
    let numbers = [-3_i32, 7, -12, 0];
    println!(
        "{:?}",
        numbers.iter().copied().map(i32::abs).collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        numbers
            .iter()
            .copied()
            .map(i32::wrapping_neg)
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        numbers.iter().map(ToString::to_string).collect::<Vec<_>>()
    );
    println!("{}", numbers.iter().copied().fold(i32::MIN, i32::max));
    println!("{:?}", numbers.iter().copied().reduce(cmp::min));
    let bytes = [1_u8, 200, 255];
    println!(
        "{:?}",
        bytes.iter().copied().map(u32::from).collect::<Vec<_>>()
    );
    let parsed: Vec<Result<i32, _>> = ["4", "x", "-9"]
        .into_iter()
        .map(str::parse::<i32>)
        .collect();
    println!("{parsed:?}");
    println!("{}", "letters".chars().all(char::is_alphabetic));
    let options = vec![Some(1_u8), None, Some(3)];
    println!(
        "{:?}",
        options.iter().map(Option::is_some).collect::<Vec<_>>()
    );
    println!("{:?}", apply(options, Option::unwrap_or_default));
    let points: Vec<Point> = apply(vec![(1, 2), (3, 4)], Point::from);
    println!("{points:?}");
    let empty: Vec<u8> = make(Default::default);
    let point: Point = make(Point::default);
    println!("{empty:?} {point:?}");
    let default: fn() -> String = Default::default;
    println!("{:?}", default());
    let noisy = vec![Noisy("first"), Noisy("second")];
    noisy.into_iter().for_each(drop);
    let kept: Vec<Option<Noisy>> = apply(vec![Noisy("third")], Some);
    println!("kept {}", kept.len());
}

pub fn panic_case_unwrap() {
    let options = vec![Some(Noisy("held")), None];
    let values: Vec<Noisy> = options.into_iter().map(Option::unwrap).collect();
    println!("{}", values.len());
}
