pub const SPECIAL: i32 = 42;

#[derive(Debug, PartialEq)]
pub enum Shape {
    Empty,
    Circle(i32),
    Rectangle { width: i32, height: i32 },
}

#[derive(Debug)]
pub enum Token {
    Number(i32),
    Pair(Option<i32>, Box<Token>),
    End,
}

#[derive(Debug)]
pub struct Person {
    pub name: String,
    pub age: u8,
    pub active: bool,
}

pub fn option_value(value: Option<i32>) -> i32 {
    match std::hint::black_box(value) {
        None => 0,
        Some(number) if std::hint::black_box(number == 0) => number,
        Some(number) => number,
    }
}

pub fn pop_all(mut stack: Vec<i32>) -> Vec<i32> {
    let mut output = Vec::new();
    while let Some(value) = stack.pop() {
        output.push(value);
    }
    output
}

pub fn area(shape: &Shape) -> i32 {
    match shape {
        Shape::Empty => 0,
        Shape::Circle(radius) => radius * radius * 3,
        Shape::Rectangle { width, height } => width * height,
    }
}

pub fn unit_option(value: Option<()>) -> &'static str {
    match value {
        Some(()) => "unit",
        None => "none",
    }
}

pub fn classify_number(value: i32) -> &'static str {
    match value {
        -10 | -1 => "negative special",
        1..=5 => "small",
        number @ 6..=9 if number % 2 == 0 => "even digit",
        6..=9 => "odd digit",
        SPECIAL => "special",
        _ => "other",
    }
}

pub fn classify_char(value: char) -> &'static str {
    match value {
        'a'..='z' => "lower",
        'A'..='Z' => "upper",
        _ => "other",
    }
}

pub fn nested(token: Token) -> i32 {
    match token {
        Token::Pair(Some(value), inner) => value + nested(*inner),
        Token::Number(value) => value,
        Token::Pair(None, inner) => nested(*inner),
        Token::End => 0,
    }
}

pub fn person_summary(person: Person) -> String {
    let Person { name, age, .. } = person;
    format!("{name}:{age}")
}

pub fn slice_ends(values: &[i32]) -> Option<(i32, i32)> {
    match values {
        [first, .., last] => Some((*first, *last)),
        _ => None,
    }
}

pub fn slice_rest(values: &[i32]) -> (i32, Vec<i32>) {
    match values {
        [first, rest @ ..] => (*first, rest.to_vec()),
        [] => (0, Vec::new()),
    }
}

pub fn guarded(value: i32) -> &'static str {
    match value {
        number if number > 10 => "large",
        4 if false => "unreachable guard",
        4 => "four fallback",
        number if number % 2 == 0 => "even",
        _ => "other",
    }
}

pub fn nested_tuple(value: (Option<i32>, Shape)) -> i32 {
    match value {
        (Some(number), Shape::Circle(radius)) => number + radius,
        (None, Shape::Empty) => 0,
        (_, Shape::Rectangle { width, height }) => width * height,
        (Some(number), Shape::Empty) => number,
        (None, Shape::Circle(radius)) => radius,
    }
}

pub fn if_let_else(value: Option<i32>) -> i32 {
    if let Some(number) = std::hint::black_box(value)
        && std::hint::black_box(true)
    {
        number
    } else {
        -1
    }
}

pub fn let_chain(value: Option<i32>) -> bool {
    if let Some(number) = value
        && number > 3
    {
        true
    } else {
        false
    }
}

pub fn reference_pair(&(left, right): &(i32, i32)) -> i32 {
    left + right
}

pub fn ref_bindings(mut value: Option<String>) -> (usize, String) {
    let length = match value {
        Some(ref text) => text.len(),
        None => 0,
    };
    if let Some(ref mut text) = value {
        text.push('!');
    }
    (length, value.unwrap_or_default())
}

pub fn main() {
    for value in [None, Some(0), Some(7)] {
        println!("option_value({value:?}) = {:?}", option_value(value));
    }
    for values in [vec![], vec![1], vec![1, 2, 3]] {
        println!("pop_all({values:?}) = {:?}", pop_all(values.clone()));
    }
    let shapes = [
        Shape::Empty,
        Shape::Circle(3),
        Shape::Rectangle {
            width: 4,
            height: 5,
        },
    ];
    for shape in &shapes {
        println!("area({shape:?}) = {:?}", area(shape));
    }
    println!(
        "unit variants equal = {:?}",
        Shape::Empty == std::hint::black_box(Shape::Empty)
    );
    println!(
        "different variants equal = {:?}",
        Shape::Empty == Shape::Circle(0)
    );
    for value in [None, Some(())] {
        println!("unit_option({value:?}) = {:?}", unit_option(value));
    }
    for value in [-10, -1, 0, 1, 5, 6, 7, 9, 42, 50] {
        println!("classify_number({value}) = {:?}", classify_number(value));
    }
    for value in ['a', 'z', 'Q', '7'] {
        println!("classify_char({value:?}) = {:?}", classify_char(value));
    }
    println!("nested number = {:?}", nested(Token::Number(4)));
    println!(
        "nested pair = {:?}",
        nested(Token::Pair(Some(2), Box::new(Token::Number(4))))
    );
    println!(
        "nested none = {:?}",
        nested(Token::Pair(None, Box::new(Token::End)))
    );
    println!(
        "nested tuple = {:?}",
        nested_tuple((Some(2), Shape::Circle(5)))
    );
    println!(
        "person_summary = {:?}",
        person_summary(Person {
            name: "Ada".to_string(),
            age: 37,
            active: true
        })
    );
    for values in [vec![], vec![1], vec![1, 2], vec![1, 2, 3, 4]] {
        println!("slice_ends({values:?}) = {:?}", slice_ends(&values));
    }
    for values in [vec![], vec![1], vec![1, 2, 3]] {
        println!("slice_rest({values:?}) = {:?}", slice_rest(&values));
    }
    for value in [4, 6, 11, 3] {
        println!("guarded({value}) = {:?}", guarded(value));
    }
    for value in [None, Some(2), Some(5)] {
        println!("if_let_else({value:?}) = {:?}", if_let_else(value));
        println!("let_chain({value:?}) = {:?}", let_chain(value));
    }
    println!("matches small = {:?}", matches!(Some(3), Some(1..=5)));
    println!(
        "matches none = {:?}",
        matches!(
            std::hint::black_box(None::<i32>),
            Some(number) if number > 0
        )
    );
    println!("reference_pair = {:?}", reference_pair(&(2, 5)));
    println!(
        "ref_bindings some = {:?}",
        ref_bindings(Some("hi".to_string()))
    );
    println!("ref_bindings none = {:?}", ref_bindings(None));
}
