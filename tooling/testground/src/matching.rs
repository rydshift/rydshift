//! Covers: fixtures::if_let_patterns, fixtures::match_expressions, fixtures::guard_patterns,
//! fixtures::never_patterns, fixtures::patterns, fixtures::program_patterns,
//! fixtures::text_literal_patterns.
//! What a match decides: literals, constants, ranges of numbers and chars, alternatives, text,
//! `@` bindings, guards (one never true, one opaque, one an `if let`), variants with tuple and
//! struct fields, structs and tuples with literal fields, nested options and results, boxes taken
//! apart recursively, slices by their ends and rest; `if let` with `else if let` moving out of
//! what it matches, `let` chains, `let else`, `while let`, `matches!`, reference and `ref`
//! bindings, a guard pattern and a never pattern.

const SPECIAL: i32 = 42;

#[derive(Clone, Debug, PartialEq)]
enum Shape {
    Empty,
    Circle(i32),
    Rect { width: i32, height: i32 },
    Named(String),
}

struct Point {
    x: i32,
    y: i32,
}

struct User {
    name: String,
    age: u8,
    email: Option<String>,
}

struct Envelope {
    id: u32,
    payload: Option<Result<Shape, String>>,
}

#[derive(Clone, Debug, PartialEq)]
enum Expr {
    Number(i32),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

fn number(value: i32) -> &'static str {
    match value {
        0 => "zero",
        -10 | -1 => "negative special",
        4 if false => "never",
        1..=5 => "small",
        even @ 6..=9 if even % 2 == 0 => "even digit",
        6..=9 => "odd digit",
        SPECIAL => "special",
        large if std::hint::black_box(large > 100) => "large",
        _ => "other",
    }
}

fn letter(value: char) -> &'static str {
    match value {
        'a' | 'e' | 'i' | 'o' | 'u' => "vowel",
        '0'..='9' => "digit",
        'A'..='Z' | 'a'..='z' => "letter",
        _ => "other",
    }
}

fn word(text: &str) -> &'static str {
    match text {
        "" => "empty",
        "yes" | "y" => "agreed",
        "héllo" => "greeting",
        "🦀" => "crab",
        other if other.starts_with('#') => "comment",
        other if other.len() > 5 => "long",
        _ => "other",
    }
}

fn area(shape: &Shape) -> i32 {
    match shape {
        Shape::Empty | Shape::Named(_) => 0,
        Shape::Circle(radius) => radius * radius * 3,
        Shape::Rect { width, height } => width * height,
    }
}

fn place(point: Point) -> String {
    match point {
        Point { x: 0, y: 0 } => "origin".to_owned(),
        Point { x: 0, y } => format!("y axis {y}"),
        Point { x, y: 0 } => format!("x axis {x}"),
        Point { x, y } => format!("at {x},{y}"),
    }
}

fn paired(value: (Option<i32>, Shape)) -> i32 {
    match value {
        (Some(number), Shape::Circle(radius)) => number + radius,
        (None, Shape::Empty) => 0,
        (_, Shape::Rect { width, height }) => width * height,
        (Some(number), Shape::Empty | Shape::Named(_)) => number,
        (None, Shape::Circle(radius)) => radius,
        (None, Shape::Named(name)) => i32::try_from(name.len()).unwrap_or(-1),
    }
}

fn first_large(values: (i32, i32, i32)) -> i32 {
    match values {
        (first, _, _) if first > 10 => first,
        (_, second, _) if second > 10 => second,
        (first, second, third) => first + second + third,
    }
}

fn describe(envelope: &Envelope) -> String {
    match envelope {
        Envelope {
            id: id @ 1..=9,
            payload: Some(Ok(Shape::Rect { width, height })),
        } if width == height => {
            format!("small square {id} {width}")
        }
        Envelope {
            id,
            payload: Some(Ok(shape @ (Shape::Rect { .. } | Shape::Circle(_)))),
        } => format!("shape {id} {}", area(shape)),
        Envelope {
            id,
            payload: Some(Ok(Shape::Named(name))),
        } => format!("named {id} {name}"),
        Envelope {
            id,
            payload: Some(Ok(Shape::Empty)),
        } => format!("empty {id}"),
        Envelope {
            id,
            payload: Some(Err(error)),
        } => format!("error {id} {error}"),
        Envelope { id, payload: None } => format!("missing {id}"),
    }
}

fn kind(shape: Shape) -> String {
    if let Shape::Rect { width, height } = shape {
        format!("rect {width}x{height}")
    } else if let Shape::Named(name) = shape {
        format!("named {name}")
    } else {
        "plain".to_owned()
    }
}

fn mail(user: User) -> String {
    if let Some(email) = user.email {
        format!("{} at {email}", user.name)
    } else if user.age >= 18 {
        format!("{} adult", user.name)
    } else {
        format!("{} minor", user.name)
    }
}

fn complex(data: Option<(String, Point, Result<i32, String>)>) -> String {
    if let Some((name, Point { x, y }, Ok(value))) = data {
        format!("{name} at {x},{y} is {value}")
    } else {
        "incomplete".to_owned()
    }
}

fn chained(value: Option<Result<i32, &'static str>>) -> &'static str {
    if let Some(Ok(number)) = value
        && number > 0
    {
        "positive"
    } else if let Some(Ok(_)) = value {
        "non-positive"
    } else if let Some(Err("retry")) = value {
        "retry"
    } else if let Some(Err(_)) = value {
        "failed"
    } else {
        "absent"
    }
}

fn ordered(left: Option<i32>, right: Option<i32>) -> String {
    match left {
        Some(first)
            if let Some(second) = right
                && first < second =>
        {
            format!("ordered {first} {second}")
        }
        Some(first) => format!("one {first}"),
        None => "none".to_owned(),
    }
}

fn unit(value: Option<()>) -> &'static str {
    match value {
        Some(()) => "unit",
        None => "none",
    }
}

fn slice(values: &[i32]) -> String {
    match values {
        [] => "empty".to_owned(),
        [only] => format!("one {only}"),
        [first, .., last] if first == last => format!("bookends {first}"),
        [first, rest @ ..] => format!("first {first} rest {rest:?}"),
    }
}

fn first_positive(values: &[i32]) -> Result<i32, String> {
    let Some(value) = values.iter().copied().find(|value| *value > 0) else {
        return Err("no positive value".to_owned());
    };
    Ok(value)
}

fn summed(&(left, right): &(i32, i32)) -> i32 {
    left + right
}

fn refs(mut value: Option<String>) -> (usize, String) {
    let length = match value {
        Some(ref text) => text.len(),
        None => 0,
    };
    if let Some(ref mut text) = value {
        text.push('!');
    }
    (length, value.unwrap_or_default())
}

fn simplify(expression: Expr) -> Expr {
    match expression {
        Expr::Add(left, right) => match (simplify(*left), simplify(*right)) {
            (Expr::Number(0), other) | (other, Expr::Number(0)) => other,
            (Expr::Number(left), Expr::Number(right)) => Expr::Number(left + right),
            (left, right) => Expr::Add(Box::new(left), Box::new(right)),
        },
        Expr::Mul(left, right) => match (simplify(*left), simplify(*right)) {
            (Expr::Number(0), _) | (_, Expr::Number(0)) => Expr::Number(0),
            (Expr::Number(1), other) | (other, Expr::Number(1)) => other,
            (left, right) => Expr::Mul(Box::new(left), Box::new(right)),
        },
        Expr::Neg(inner) => match simplify(*inner) {
            Expr::Number(value) => Expr::Number(-value),
            Expr::Neg(inner) => *inner,
            other => Expr::Neg(Box::new(other)),
        },
        number => number,
    }
}

fn negated(value: &Expr) -> i32 {
    match value {
        Expr::Neg(inner) => match &**inner {
            Expr::Number(number) => -*number,
            _ => 0,
        },
        _ => 0,
    }
}

/// The pinned rustc treats a guard pattern as irrefutable and evaluates neither its subpattern
/// nor its condition.
fn is_one(value: Option<i32>) -> bool {
    matches!(
        value,
        Some(
            1 if {
            println!("condition evaluated");
            false
        },
        )
    )
}

#[expect(
    clippy::empty_loop,
    reason = "rustc lowers the bodyless never-pattern arm to an unreachable loop"
)]
fn never(result: Result<u8, !>) -> u8 {
    match result {
        Ok(value) => value,
        Err(!),
    }
}

pub fn main() {
    println!("{:?}", [-10, -1, 0, 3, 4, 6, 7, 42, 50, 200].map(number));
    println!("{:?}", ['a', 'z', 'Q', '7', '!'].map(letter));
    let owned = String::from("yes");
    println!(
        "{:?} {}",
        ["", "y", "héllo", "hello", "🦀", "#note", "lengthy"].map(word),
        word(&owned)
    );
    let shapes = [
        Shape::Empty,
        Shape::Circle(3),
        Shape::Rect {
            width: 4,
            height: 5,
        },
        Shape::Named("navy".to_owned()),
    ];
    println!(
        "{:?} {} {}",
        shapes.iter().map(area).collect::<Vec<i32>>(),
        Shape::Empty == std::hint::black_box(Shape::Empty),
        Shape::Empty == Shape::Circle(0)
    );
    println!("{:?}", shapes.clone().map(kind));
    println!(
        "{:?}",
        [
            Point { x: 0, y: 0 },
            Point { x: 0, y: 4 },
            Point { x: 3, y: 0 },
            Point { x: 3, y: 4 }
        ]
        .map(place)
    );
    println!("{:?}", shapes.clone().map(|shape| paired((Some(2), shape))));
    println!("{:?}", shapes.map(|shape| paired((None, shape))));
    println!("{:?}", [(11, 1, 1), (1, 12, 1), (1, 2, 3)].map(first_large));
    let envelopes = [
        Envelope {
            id: 3,
            payload: Some(Ok(Shape::Rect {
                width: 4,
                height: 4,
            })),
        },
        Envelope {
            id: 20,
            payload: Some(Ok(Shape::Rect {
                width: 4,
                height: 4,
            })),
        },
        Envelope {
            id: 11,
            payload: Some(Ok(Shape::Named("hello".to_owned()))),
        },
        Envelope {
            id: 12,
            payload: Some(Ok(Shape::Empty)),
        },
        Envelope {
            id: 13,
            payload: Some(Err("bad packet".to_owned())),
        },
        Envelope {
            id: 14,
            payload: None,
        },
    ];
    println!(
        "{:?}",
        envelopes.iter().map(describe).collect::<Vec<String>>()
    );
    match &std::hint::black_box(Shape::Rect {
        width: 2,
        height: 5,
    }) {
        Shape::Rect {
            width: 0 | 1,
            height,
        } => println!("thin {height}"),
        Shape::Rect {
            width: width @ 2..=4,
            height,
        } => println!("range {width},{height}"),
        Shape::Named(_) | Shape::Empty => println!("not a rect"),
        Shape::Rect { .. } | Shape::Circle(_) => println!("other"),
    }
    let users = [
        User {
            name: "Ada".to_owned(),
            age: 30,
            email: Some("ada@example.com".to_owned()),
        },
        User {
            name: "Lin".to_owned(),
            age: 18,
            email: None,
        },
        User {
            name: "Kim".to_owned(),
            age: 12,
            email: None,
        },
    ];
    println!("{:?}", users.map(mail));
    println!(
        "{} {}",
        complex(Some(("point".to_owned(), Point { x: 1, y: 2 }, Ok(3)))),
        complex(Some((
            "bad".to_owned(),
            Point { x: 0, y: 0 },
            Err("no".to_owned())
        )))
    );
    println!(
        "{:?}",
        [
            Some(Ok(2)),
            Some(Ok(0)),
            Some(Err("retry")),
            Some(Err("stop")),
            None
        ]
        .map(chained)
    );
    println!(
        "{} {} {} {}",
        ordered(Some(3), Some(4)),
        ordered(Some(5), Some(4)),
        ordered(Some(3), None),
        ordered(None, Some(4))
    );
    println!("{} {}", unit(Some(())), unit(None));
    println!(
        "{:?}",
        [&[][..], &[7], &[2, 4, 2], &[1, 2, 3, 4]].map(slice)
    );
    let (count, label, flag) = (1, "two", true);
    let [first, middle @ .., last] = [10, 20, 30, 40];
    let User { name, age, .. } = User {
        name: "Bo".to_owned(),
        age: 7,
        email: None,
    };
    println!(
        "{count} {label} {flag} {first} {middle:?} {last} {name} {age} {}",
        summed(&(2, 5))
    );
    println!(
        "{:?} {:?}",
        first_positive(&[-2, 0, 8]),
        first_positive(&[-2, 0])
    );
    let mut stack = vec![5, 4, 3, 2, 1];
    let mut sum = 0;
    while let Some(value @ 1..=3) = stack.pop() {
        sum += value;
    }
    println!("while let {sum} {stack:?}");
    let candidates = [Some(Ok(4)), Some(Ok(-1)), Some(Err("x")), None];
    println!(
        "{:?} {}",
        candidates.map(|candidate| matches!(candidate, Some(Ok(value)) if value % 2 == 0)),
        matches!(Some(3), Some(1..=5))
    );
    println!("{:?} {:?}", refs(Some("hi".to_owned())), refs(None));
    if let ("a", 1) = std::hint::black_box(("a", 1)) {
        println!("a one");
    }
    if let Some("y") = std::hint::black_box(Some("y")) {
        println!("some y");
    }
    let expression = Expr::Add(
        Box::new(Expr::Mul(
            Box::new(Expr::Number(1)),
            Box::new(Expr::Number(9)),
        )),
        Box::new(Expr::Neg(Box::new(Expr::Neg(Box::new(Expr::Number(0)))))),
    );
    println!(
        "{:?} -> {:?} {}",
        expression,
        simplify(expression.clone()),
        negated(&Expr::Neg(Box::new(Expr::Number(7))))
    );
    println!("{} {} {}", is_one(Some(2)), is_one(None), never(Ok(7)));
}

pub fn panic_case_let_else() {
    let Ok(value) = first_positive(&[-3, 0]) else {
        panic!("positive value required");
    };
    println!("{value}");
}
