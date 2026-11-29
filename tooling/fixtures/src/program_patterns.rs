#[derive(Debug, Clone)]
enum Payload {
    Text(String),
    Point { x: i32, y: i32 },
    Empty,
}

#[derive(Debug, Clone)]
struct Envelope {
    id: u32,
    payload: Option<Result<Payload, String>>,
}

fn describe(envelope: &Envelope) -> String {
    match envelope {
        Envelope {
            id: id @ 1..=9,
            payload: Some(Ok(Payload::Point { x, y })),
        } if x == y => format!("small square {id} {x}"),
        Envelope {
            id,
            payload: Some(Ok(Payload::Point { x, y })),
        } if x.abs() + y.abs() > 10 => {
            format!("far {id} {x},{y}")
        }
        Envelope {
            id,
            payload: Some(Ok(Payload::Point { x, y })),
        } => format!("point {id} {x},{y}"),
        Envelope {
            id,
            payload: Some(Ok(Payload::Text(text))),
        } => format!("text {id} {text}"),
        Envelope {
            id,
            payload: Some(Ok(Payload::Empty)),
        } => format!("empty {id}"),
        Envelope {
            id,
            payload: Some(Err(error)),
        } => format!("error {id} {error}"),
        Envelope { id, payload: None } => format!("missing {id}"),
    }
}

fn slice_description(values: &[i32]) -> String {
    match values {
        [] => "empty".to_owned(),
        [only] => format!("one {only}"),
        [first, .., last] if first == last => format!("bookends {first}"),
        [first, second, rest @ ..] => format!("many {first} {second} {rest:?}"),
    }
}

fn first_positive(values: &[i32]) -> Result<i32, String> {
    let Some(value) = values.iter().copied().find(|value| *value > 0) else {
        return Err("no positive value".to_owned());
    };
    Ok(value)
}

fn classify(value: Option<Result<i32, &'static str>>) -> &'static str {
    if let Some(Ok(number)) = value {
        if number > 0 {
            "positive"
        } else {
            "non-positive"
        }
    } else if let Some(Err("retry")) = value {
        "retry"
    } else if let Some(Err(_)) = value {
        "failed"
    } else {
        "absent"
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Number(i32),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

fn simplify(expression: Expr) -> Expr {
    match expression {
        Expr::Add(left, right) => {
            let left = simplify(*left);
            let right = simplify(*right);
            match (left, right) {
                (Expr::Number(0), other) | (other, Expr::Number(0)) => other,
                (Expr::Number(left), Expr::Number(right)) => Expr::Number(left + right),
                (left, right) => Expr::Add(Box::new(left), Box::new(right)),
            }
        }
        Expr::Mul(left, right) => {
            let left = simplify(*left);
            let right = simplify(*right);
            match (left, right) {
                (Expr::Number(0), _) | (_, Expr::Number(0)) => Expr::Number(0),
                (Expr::Number(1), other) | (other, Expr::Number(1)) => other,
                (Expr::Number(left), Expr::Number(right)) => Expr::Number(left * right),
                (left, right) => Expr::Mul(Box::new(left), Box::new(right)),
            }
        }
        Expr::Neg(inner) => match simplify(*inner) {
            Expr::Number(value) => Expr::Number(-value),
            Expr::Neg(inner) => *inner,
            other => Expr::Neg(Box::new(other)),
        },
        number => number,
    }
}

fn boxed_value(value: &Expr) -> i32 {
    match value {
        Expr::Neg(inner) => match &**inner {
            Expr::Number(number) => -*number,
            _ => 0,
        },
        Expr::Number(number) => *number,
        _ => 0,
    }
}

pub fn main() {
    let envelopes = [
        Envelope {
            id: 3,
            payload: Some(Ok(Payload::Point { x: 4, y: 4 })),
        },
        Envelope {
            id: 20,
            payload: Some(Ok(Payload::Point { x: -8, y: 6 })),
        },
        Envelope {
            id: 11,
            payload: Some(Ok(Payload::Text("hello".to_owned()))),
        },
        Envelope {
            id: 12,
            payload: Some(Ok(Payload::Empty)),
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
    for envelope in &envelopes {
        println!("describe {}", describe(envelope));
    }

    let mut payload = Payload::Text("seed".to_owned());
    if let Payload::Text(ref text) = payload {
        println!("ref {text}");
    }
    if let Payload::Text(ref mut text) = payload {
        text.push_str("ling");
    }
    println!("ref mut {payload:?}");

    for values in [&[][..], &[7][..], &[2, 4, 2][..], &[1, 2, 3, 4][..]] {
        println!("slice {}", slice_description(values));
    }
    let tuple = (1, "two", true);
    let (number, word, flag) = tuple;
    let [first, middle @ .., last] = [10, 20, 30, 40];
    println!("tuple {number} {word} {flag} array {first} {middle:?} {last}");

    println!(
        "let else {:?} {:?}",
        first_positive(&[-2, 0, 8]),
        first_positive(&[-2, 0])
    );
    for value in [
        Some(Ok(2)),
        Some(Ok(0)),
        Some(Err("retry")),
        Some(Err("stop")),
        None,
    ] {
        println!("chain {}", classify(value));
    }

    let mut stack = vec![4, 3, 2, 1];
    let mut sum = 0;
    while let Some(value @ 1..=3) = stack.pop() {
        sum += value;
    }
    println!("while let {sum} remaining {stack:?}");

    let candidates = [Some(Ok(4)), Some(Ok(-1)), Some(Err("x")), None];
    for candidate in candidates {
        println!(
            "matches {}",
            matches!(candidate, Some(Ok(value)) if value % 2 == 0)
        );
    }
    let reference = &Payload::Point { x: 2, y: 5 };
    match reference {
        Payload::Point { x: 0 | 1, y } => println!("near y={y}"),
        Payload::Point { x: x @ 2..=4, y } => println!("range {x},{y}"),
        Payload::Text(_) | Payload::Empty => println!("not a point"),
        Payload::Point { .. } => println!("other point"),
    }

    let boxed = Box::new(Expr::Neg(Box::new(Expr::Number(7))));
    println!("boxed {}", boxed_value(&boxed));
    let expression = Expr::Add(
        Box::new(Expr::Mul(
            Box::new(Expr::Number(1)),
            Box::new(Expr::Number(9)),
        )),
        Box::new(Expr::Neg(Box::new(Expr::Neg(Box::new(Expr::Number(0)))))),
    );
    println!(
        "simplify {:?} -> {:?}",
        expression,
        simplify(expression.clone())
    );
}

pub fn panic_case_let_else() {
    let Ok(value) = first_positive(&[-3, 0]) else {
        panic!("positive value required");
    };
    println!("{value}");
}
