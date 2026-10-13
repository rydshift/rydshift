use std::collections::BTreeMap;
use std::fmt::{self, Debug, Display, Formatter};

#[derive(Debug)]
struct Child {
    name: String,
    values: Vec<i32>,
}

#[derive(Debug)]
enum State {
    Ready,
    Working(i32),
    Failed { code: i32 },
}

#[derive(Debug)]
struct Nested {
    child: Child,
    states: Vec<State>,
    labels: BTreeMap<String, i32>,
    pair: (i32, Option<String>),
}

struct Padded(&'static str);

impl Display for Padded {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.pad(self.0)
    }
}

struct Flags;

impl Display for Flags {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "alternate={} width={:?}",
            formatter.alternate(),
            formatter.width()
        )
    }
}

pub fn panic_case_assert_eq_message() {
    let left = std::hint::black_box(1);
    assert_eq!(left, 2, "custom equality message: {}", 17);
}

pub fn panic_case_assert_ne_message() {
    let left = std::hint::black_box(4);
    assert_ne!(left, 4, "custom inequality message: {}", "same");
}

pub fn main() {
    let value = 12.34567;
    println!("right precision = {:?}", format!("{:>8.3}", value));
    println!("left = {:?}", format!("{:<5}", 12));
    println!("center = {:?}", format!("{:^7}", 12));
    println!("sign = {:?}", format!("{:+}", 12));
    println!("alternate hex = {:?}", format!("{:#x}", 255));
    println!("alternate binary = {:?}", format!("{:#b}", 10));
    println!("zero precision = {:?}", format!("{:08.2}", value));
    println!("lower exponent = {:?}", format!("{:e}", 1234.0));

    let nested = Nested {
        child: Child {
            name: "Ada".to_string(),
            values: vec![1, 2, 3],
        },
        states: vec![State::Ready, State::Working(3), State::Failed { code: 7 }],
        labels: BTreeMap::from([("a".to_string(), 1), ("b".to_string(), 2)]),
        pair: (9, Some("nine".to_string())),
    };
    println!(
        "nested fields = {:?}",
        (
            &nested.child.name,
            &nested.child.values,
            nested.states.len(),
            &nested.labels,
            &nested.pair
        )
    );
    for state in &nested.states {
        match state {
            State::Ready => println!("state field = ready"),
            State::Working(value) => println!("state field = working {value}"),
            State::Failed { code } => println!("state field = failed {code}"),
        }
    }
    println!("nested debug = {:?}", nested);
    println!("nested pretty = {:#?}", nested);

    let name = "captured";
    println!("captured = {name}");
    println!("named argument = {value}", value = 17);
    let first = "a";
    let second = "b";
    println!("positional = {0} {1} {0}", first, second);
    let width = 6;
    println!("width argument = {:?}", format!("{:>width$}", 7));
    println!("precision argument = {:?}", format!("{:.*}", 3, 1.23456));
    println!("repeated vec = {:?}", vec![0u8; 5]);
    print!("without newline ");
    println!("then newline");

    println!("padded = {:?}", format!("{:>8}", Padded("pad")));
    println!("flags plain = {}", Flags);
    println!("flags alternate = {:#10}", Flags);

    let assert_left = vec![1, 2];
    let assert_right = vec![1, 2];
    assert_eq!(assert_left, assert_right, "successful custom equality");
    assert_ne!(
        std::hint::black_box(vec![1, 2]),
        vec![2, 1],
        "successful custom inequality"
    );
    println!("assertions passed");
}
